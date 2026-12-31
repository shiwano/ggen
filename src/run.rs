use crate::{cli::RunArgs, engine::Started, signals};
use clap::ArgMatches;
use ggen::{error::Error, stdio};
use place::Placement;
use serde_json::{Value, json};
use std::{
    io::{self, Write},
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};

mod place;
pub mod request;

/// How long `run` waits for its job to end after a stop signal.
const STOP_WAIT: Duration = Duration::from_secs(15);

fn read_request(path: &Path) -> Result<Value, String> {
    let text = if path.as_os_str() == "-" {
        io::read_to_string(io::stdin())
    } else {
        std::fs::read_to_string(path)
    };
    let text = text.map_err(|e| format!("--request: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("--request: {e}"))
}

/// The lines that report a job's log and status, without a status line that
/// repeats the last.
#[derive(Default)]
struct Progress(Mutex<String>);

impl Progress {
    fn line(&self, message: &Value) -> Option<String> {
        match message["type"].as_str()? {
            "log" if message["record"]["level"] != "debug" => {
                let text = |key: &str| message["record"][key].as_str().unwrap_or_default();
                Some(format!("{}: {}", text("level"), text("message")))
            }
            "status" => {
                let mut line = message["status"].as_str().unwrap_or_default().to_owned();
                if let Some(position) = message["queuePosition"].as_u64() {
                    line += &format!(" #{position}");
                }
                if let Some(fraction) = message["fraction"].as_f64() {
                    line += &format!(" {}%", (fraction * 100.0).floor());
                }
                let mut last = self.0.lock().unwrap();
                (*last != line).then(|| {
                    last.clone_from(&line);
                    line
                })
            }
            _ => None,
        }
    }
}

/// Removes the staging directory and ends the process if the job has not ended
/// within `STOP_WAIT` of a stop signal.
fn exit_once_stopped(staging: PathBuf) {
    std::thread::spawn(move || {
        while !signals::stopped() {
            std::thread::sleep(Duration::from_millis(100));
        }
        std::thread::sleep(STOP_WAIT);
        let _ = std::fs::remove_dir_all(&staging);
        let _ = writeln!(io::stderr(), "{}", Error::cancelled().to_json());
        signals::exit_now(1);
    });
}

pub fn run(args: RunArgs, matches: &ArgMatches) -> i32 {
    let fail = |message: String| {
        eprintln!("Error: {message}");
        1
    };
    let output = args.output.as_deref();
    let request = args
        .request
        .as_deref()
        .map(read_request)
        .transpose()
        .and_then(|base| request::request(&args.kind, matches, base, &args.formats, output));
    let request = match request {
        Ok(request) => request,
        Err(error) => return fail(error),
    };
    let placement = match Placement::new(output, args.output_dir) {
        Ok(placement) => placement,
        Err(error) => return fail(error),
    };
    signals::watch_stop_signals();
    let staging = placement.staging().to_owned();
    exit_once_stopped(staging.clone());
    let progress = Progress::default();
    let report = move |message: &Value| {
        if let Some(line) = progress.line(message) {
            let _ = writeln!(io::stderr(), "{line}");
        }
    };
    let mut engine = None;
    let message = if let Some(url) = args.url {
        let key = match crate::api_key() {
            Ok(key) => key,
            Err(error) => return fail(error),
        };
        let relay = stdio::Relay::new(&url, key);
        Ok(stdio::run_once(
            relay,
            &request,
            staging,
            report,
            signals::stopped,
        ))
    } else {
        let Started {
            engine: started,
            backend,
            device,
        } = match args.engine.start() {
            Ok(started) => started,
            Err(error) => return fail(error),
        };
        let local = stdio::Local::new(started.jobs.clone(), backend, device);
        engine = Some(started);
        local.map(|local| stdio::run_once(local, &request, staging, report, signals::stopped))
    };
    let status = match message {
        Err(error) => fail(error.to_string()),
        Ok(message) => match result(&message, &placement) {
            Ok(result) => crate::print_result(&result),
            Err(error) => {
                eprintln!("{error}");
                1
            }
        },
    };
    drop(placement);
    if let Some(engine) = engine {
        let _ = engine.stop(status);
    }
    status
}

/// What the final `message` of the job prints: to stdout once its outputs are
/// placed, or to stderr.
fn result(message: &Value, placement: &Placement) -> Result<Value, String> {
    match message["type"].as_str() {
        Some("succeeded") => {
            let mut outputs = message["outputs"].clone();
            placement
                .place(&mut outputs)
                .map_err(|error| format!("Error: {error}"))?;
            Ok(json!({"request": message["request"], "outputs": outputs}))
        }
        Some("cancelled") => Err(Error::cancelled().to_json().to_string()),
        _ => {
            let error = Error::from_detail(&message["error"])
                .unwrap_or_else(|| Error::internal(message["error"].to_string()));
            Err(error.to_json().to_string())
        }
    }
}

#[test]
fn progress_skips_debug_records_and_repeated_statuses() {
    let progress = Progress::default();
    let log = |level: &str| {
        progress.line(&json!({"type": "log", "record": {"level": level, "message": "m"}}))
    };
    assert_eq!(log("debug"), None);
    assert_eq!(log("warn").as_deref(), Some("warn: m"));
    let status = |status: &str, position: Option<u64>, fraction: Option<f64>| {
        progress.line(&json!({"type": "status", "status": status,
            "queuePosition": position, "fraction": fraction}))
    };
    assert_eq!(
        status("queued", Some(2), None).as_deref(),
        Some("queued #2")
    );
    assert_eq!(
        status("running", None, Some(0.128)).as_deref(),
        Some("running 12%")
    );
    assert_eq!(status("running", None, Some(0.129)), None);
    assert_eq!(log("info").as_deref(), Some("info: m"));
    assert_eq!(status("running", None, Some(0.12)), None);
    assert_eq!(status("running", None, None).as_deref(), Some("running"));
    assert_eq!(progress.line(&json!({"type": "health"})), None);
}

#[test]
fn a_result_is_the_placed_outputs_or_the_error_of_the_job() {
    let root = tempfile::tempdir().unwrap();
    let placement = Placement::new(Some(&root.path().join("a.png")), None).unwrap();
    let staged = placement.staging().join("job/image.png");
    std::fs::create_dir_all(staged.parent().unwrap()).unwrap();
    std::fs::write(&staged, b"i").unwrap();
    let succeeded = json!({"type": "succeeded", "request": {"kind": "k"},
        "outputs": [{"type": "image", "file": staged}]});
    assert_eq!(
        result(&succeeded, &placement).unwrap(),
        json!({"request": {"kind": "k"},
            "outputs": [{"type": "image", "file": root.path().join("a.png")}]})
    );
    assert!(
        result(&succeeded, &placement)
            .unwrap_err()
            .starts_with("Error: ")
    );

    let error = |message: Value| {
        let error = result(&message, &placement).unwrap_err();
        Error::from_json(&serde_json::from_str(&error).unwrap()).unwrap()
    };
    assert_eq!(error(json!({"type": "cancelled"})), Error::cancelled());
    let failure = Error::unavailable("gone").at("components.vae");
    assert_eq!(
        error(json!({"type": "failed", "error": failure.detail()})),
        failure
    );
    assert_eq!(error(failure.event()), failure);
    assert_eq!(
        error(json!({"type": "failed", "error": {"reason": "new"}})),
        Error::internal(r#"{"reason":"new"}"#)
    );
}

mod cli;
mod engine;
mod parent;
mod pod;
mod run;
mod signals;

use clap::FromArgMatches;
use cli::{BundleArgs, Cli, FetchArgs, InstancesCommand, ServeArgs, SessionArgs};
use engine::{Started, model_dirs};
use ggen::{
    error::Error,
    server::{
        http::{self, Context},
        jobs::{Jobs, is_terminal},
        uploads::Uploads,
        usage::Unused,
    },
    stdio,
};
use serde_json::{Value, json};
use std::{
    env,
    io::{self, Read, Write},
    net::TcpListener,
    path::PathBuf,
    sync::Arc,
    time::Duration,
};

const API_KEY_ENV: &str = "GGEN_API_KEY";

fn api_key() -> Result<Option<String>, String> {
    match env::var(API_KEY_ENV) {
        Ok(key) if key.is_empty() => Err(format!("{API_KEY_ENV}: empty")),
        Ok(key) => Ok(Some(key)),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(e) => Err(format!("{API_KEY_ENV}: {e}")),
    }
}

fn serve(args: ServeArgs) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let parent = parent::Parent::current()?;
    let key = api_key()?;
    eprintln!(
        "API key: {}",
        if key.is_some() { "required" } else { "none" }
    );
    let listener = TcpListener::bind((args.host, args.port))?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    let uploads =
        Uploads::with_limit(args.max_upload_bytes)?.with_ttl(Duration::from_secs(args.upload_ttl));
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let listener = {
        let _guard = runtime.enter();
        tokio::net::TcpListener::from_std(listener)?
    };
    let Started {
        engine,
        backend,
        device,
    } = args.engine.start()?;
    engine.jobs.set_ttl(Duration::from_secs(args.job_ttl));
    let context = Arc::new(Context::new(http::Options {
        uploads,
        jobs: engine.jobs.clone(),
        backend,
        device,
        api_key: key,
        loopback: args.host.to_canonical().is_loopback(),
        max_job_bytes: args.max_job_bytes,
        lease_ttl: Duration::from_secs(args.lease_ttl),
        leasing: args.exit_when_unused.is_some(),
        shutdown: Box::new(signals::stop),
    }));
    let watched = context.clone();
    context.sweep_uploads();
    runtime.spawn(http::serve(listener, context));
    let listening = json!({"event":"listening","host":args.host,"port":port});
    let flushed = writeln!(io::stdout(), "{listening}").and_then(|()| io::stdout().flush());
    if flushed.is_ok() {
        signals::watch_stop_signals();
        if args.exit_on_stdin_eof {
            std::thread::spawn(move || {
                let mut buffer = [0; 4096];
                while matches!(io::stdin().read(&mut buffer), Ok(n) if n > 0) {}
                signals::stop();
            });
        }
        let unused_limit = args.exit_when_unused.map(Duration::from_secs);
        let mut unused = Unused::default();
        while parent.alive() && !signals::stopped() {
            std::thread::sleep(Duration::from_millis(100));
            if unused_limit.is_some_and(|limit| unused.close_after(limit, &watched.usage)) {
                eprintln!("exiting: unused for {}s", args.exit_when_unused.unwrap());
                break;
            }
        }
    }
    drop(watched);
    runtime.shutdown_background();
    engine.stop(i32::from(flushed.is_err()))?;
    Ok(flushed?)
}

fn session(args: SessionArgs) -> i32 {
    let fail = |message: String| {
        let error = Error::internal(message);
        let _ = writeln!(io::stdout(), "{}", error.event());
        1
    };
    let parent = match parent::Parent::current() {
        Ok(parent) => parent,
        Err(error) => return fail(error.to_string()),
    };
    signals::watch_stop_signals();
    let stopped = move || !parent.alive() || signals::stopped();
    let mut options = stdio::Options {
        output_dir: args.output_dir,
        output_ttl: Duration::from_secs(args.output_ttl),
        max_line_bytes: args.max_job_bytes,
        on_close: || {},
    };
    let input = io::BufReader::new(io::stdin());
    let output = Box::new(io::stdout());
    if let Some(name) = args.runpod_name {
        let key = match api_key() {
            Ok(key) => key,
            Err(error) => return fail(error),
        };
        let spec = ggen::runpod::Spec {
            name: &name,
            gpus: &args.runpod_gpus,
            container_disk: args.runpod_container_disk,
            unused_timeout: args.runpod_unused_timeout,
            server_key: key.as_deref(),
        };
        return pod::session(&spec, options, output, stopped);
    }
    if let Some(url) = args.url {
        let key = match api_key() {
            Ok(key) => key,
            Err(error) => return fail(error),
        };
        options.on_close = || signals::exit_after_grace_period(0);
        return stdio::run(
            stdio::Relay::new(&url, key),
            options,
            input,
            output,
            stopped,
        );
    }
    let Started {
        engine,
        backend,
        device,
    } = match args.engine.start() {
        Ok(started) => started,
        Err(error) => return fail(error),
    };
    let status = match stdio::Local::new(engine.jobs.clone(), backend, device) {
        Ok(local) => stdio::run(local, options, input, output, stopped),
        Err(error) => fail(error.to_string()),
    };
    let _ = engine.stop(status);
    status
}

fn instances(command: InstancesCommand) -> i32 {
    match list_instances(command) {
        Ok(entries) => print_result(&Value::Array(entries)),
        Err(error) => {
            print_result(&error.to_json());
            1
        }
    }
}

/// Prints to stdout; a reader that has gone is no error.
fn print(text: impl std::fmt::Display) -> io::Result<()> {
    let mut stdout = io::stdout();
    match write!(stdout, "{text}").and_then(|()| stdout.flush()) {
        Err(error) if error.kind() != io::ErrorKind::BrokenPipe => Err(error),
        _ => Ok(()),
    }
}

/// Prints a line and returns the exit status.
fn print_result(line: &impl std::fmt::Display) -> i32 {
    match print(format_args!("{line}\n")) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("Error: stdout: {error}");
            1
        }
    }
}

fn list_instances(command: InstancesCommand) -> Result<Vec<Value>, Error> {
    use ggen::runpod::Runpod;
    let mut entries = Vec::new();
    if !Runpod::configured() {
        return Ok(entries);
    }
    let runpod = Runpod::from_env()?;
    for pod in runpod.pods()? {
        let name = pod.name.strip_prefix("ggen-").unwrap_or(&pod.name);
        if let InstancesCommand::Stop(args) = &command
            && !args.names.is_empty()
            && !args.names.iter().any(|n| n == name)
        {
            continue;
        }
        let mut entry = json!({"provider": "runpod", "id": pod.id, "name": name, "gpu": pod.gpu,
            "status": pod.status, "createdAt": pod.created_at, "url": runpod.url(&pod.id),
            "jobs": runpod.jobs(&pod)});
        if let InstancesCommand::Stop(args) = &command {
            if args.force {
                runpod.terminate(&pod.id)?;
            } else if !runpod.stop_if_unused(&pod)? {
                continue;
            }
        }
        entry["status"] = json!(match &command {
            InstancesCommand::Stop(_) => "TERMINATED",
            InstancesCommand::List => &pod.status,
        });
        entries.push(entry);
    }
    Ok(entries)
}

fn fetch(args: FetchArgs) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let dirs = model_dirs(args.model_dir)?;
    exit_on_error(fetch_kinds(
        dirs,
        args.allow_download_hosts,
        args.kinds,
        args.verify,
    ))
}

fn exit_on_error(
    result: Result<(), Error>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Err(error) = result {
        eprintln!("{}", error.to_json());
        std::process::exit(1);
    }
    Ok(())
}

fn fetch_kinds(
    dirs: Vec<PathBuf>,
    hosts: Vec<String>,
    kinds: Vec<String>,
    verify: bool,
) -> Result<(), Error> {
    let (jobs, worker) = Jobs::start(dirs, "cpu".into(), hosts);
    signals::watch_stop_signals();
    let result = kinds
        .iter()
        .enumerate()
        .try_for_each(|(i, kind)| fetch_kind(&jobs, &format!("fetch-{i}"), kind, verify));
    jobs.stop();
    if worker.join().is_err() {
        return Err(Error::internal("job worker panicked"));
    }
    result
}

fn fetch_kind(jobs: &Jobs, id: &str, kind: &str, verify: bool) -> Result<(), Error> {
    let body = json!({"kind": ggen::operations::FETCH, "model": {"kind": kind}, "verify": verify});
    let mut job = jobs.submit(id, body)?.job;
    let mut reported = None;
    while !is_terminal(&job["status"]) {
        if signals::stopped() {
            jobs.cancel(id)?;
        }
        if let Some(fraction) = job["fraction"].as_f64() {
            let percent = (fraction * 100.0).floor() as u64;
            if reported.replace(percent) != Some(percent) {
                eprintln!("{kind}: {percent}%");
            }
        }
        job = jobs.get(id, job["revision"].as_u64(), 200)?;
    }
    if job["status"] != "succeeded" {
        return Err(Error::from_detail(&job["error"]).unwrap_or_else(Error::cancelled));
    }
    eprintln!("{kind}: done");
    Ok(())
}

fn bundle(args: BundleArgs) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if args.kinds.is_empty() && args.binary_dir.is_none() {
        return Err("pass kinds, --binary-dir, or both".into());
    }
    if let Some(binary_dir) = &args.binary_dir {
        let manifest = ggen::bundle::read_manifest(&args.manifest)?;
        let binary_dir = &ggen::bundle::version_dir(&manifest, binary_dir)?;
        let _lock = ggen::bundle::lock(binary_dir)?;
        let reserved = ggen::bundle::reserve_manifest(&manifest, binary_dir)?;
        for (i, backend) in args.backends.iter().enumerate() {
            match ggen::bundle::install(&manifest, &args.platform, backend, binary_dir) {
                Ok(dir) => {
                    let key = format!("{}-{backend}", args.platform);
                    ggen::bundle::record_manifest(&manifest, &[key], binary_dir)?;
                    eprintln!("{}", dir.display());
                }
                Err(error) => {
                    if reserved && i == 0 {
                        ggen::bundle::withdraw_manifest(binary_dir)?;
                    }
                    return Err(error.into());
                }
            }
        }
    }
    if args.kinds.is_empty() {
        return Ok(());
    }
    let dirs = model_dirs(args.model_dir)?;
    exit_on_error(fetch_kinds(
        dirs,
        args.allow_download_hosts,
        args.kinds,
        args.verify,
    ))
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut command = cli::command();
    let args: Vec<String> = env::args_os()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    if let Some(kind) = run::request::named_kind(&command, &args) {
        command = command.mut_subcommand("run", |run| run::request::with_kind_args(run, kind));
    }
    let matches = command.get_matches();
    match Cli::from_arg_matches(&matches).unwrap_or_else(|error| error.exit()) {
        Cli::Serve(args) => serve(args),
        Cli::Session(args) => std::process::exit(session(args)),
        Cli::Run(args) => {
            std::process::exit(run::run(args, matches.subcommand_matches("run").unwrap()))
        }
        Cli::Fetch(args) => fetch(args),
        Cli::Devices => {
            print(format_args!("{}\n", ggen_probe::devices()))?;
            Ok(())
        }
        Cli::Bundle(args) => bundle(args),
        Cli::Instances(command) => std::process::exit(instances(command)),
        Cli::Licenses => {
            print(include_str!(concat!(env!("OUT_DIR"), "/licenses.txt")))?;
            Ok(())
        }
    }
}

use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc,
    time::Duration,
};

mod support;
use support::assert_response;

const TIMEOUT: Duration = Duration::from_secs(20);

struct Process {
    child: Child,
    stdin: Option<ChildStdin>,
    lines: mpsc::Receiver<Value>,
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Process {
    fn spawn(args: &[&str]) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_ggen"))
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let stdout = child.stdout.take().unwrap();
        let (send, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let line = line.unwrap();
                let message = serde_json::from_str(&line).unwrap_or_else(|e| panic!("{line}: {e}"));
                if send.send(message).is_err() {
                    return;
                }
            }
        });
        let stdin = child.stdin.take();
        Self {
            child,
            stdin,
            lines,
        }
    }

    fn session(args: &[&str]) -> Self {
        let session = Self::spawn(&[&["session"], args].concat());
        let ready = session.next();
        assert_eq!(ready["type"], "ready", "{ready}");
        assert_response("SessionEvent", &ready);
        session
    }

    fn write(&mut self, line: &str) {
        let stdin = self.stdin.as_mut().unwrap();
        writeln!(stdin, "{line}").unwrap();
        stdin.flush().unwrap();
    }

    fn send(&mut self, message: Value) {
        assert_response("SessionCommand", &message);
        self.write(&message.to_string());
    }

    fn next(&self) -> Value {
        let message = self.lines.recv_timeout(TIMEOUT).expect("message");
        assert_response("SessionEvent", &message);
        message
    }

    fn until(&self, id: &str, kind: &str) -> Vec<Value> {
        self.until_message(id, |message| message["type"] == kind)
    }

    /// Waits for a status with a fraction, which only a running job has under the fake engine.
    fn until_fraction(&self, id: &str) -> Vec<Value> {
        self.until_message(id, |message| message["fraction"].is_number())
    }

    fn until_message(&self, id: &str, done: impl Fn(&Value) -> bool) -> Vec<Value> {
        let mut messages = Vec::new();
        loop {
            let message = self.next();
            if message["id"] != id {
                continue;
            }
            let done = done(&message);
            messages.push(message);
            if done {
                return messages;
            }
        }
    }

    fn close(&mut self) -> Vec<Value> {
        drop(self.stdin.take());
        let messages: Vec<_> = self.lines.iter().collect();
        assert!(self.child.wait().unwrap().success());
        messages
    }
}

fn png(dir: &Path, width: u32, height: u32) -> PathBuf {
    let path = dir.join(format!("{width}x{height}.png"));
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header().unwrap();
    writer
        .write_image_data(&vec![128; (width * height * 3) as usize])
        .unwrap();
    drop(writer);
    std::fs::write(&path, bytes).unwrap();
    path
}

fn decode_png(path: &str) -> (u32, u32) {
    let decoder = png::Decoder::new(BufReader::new(std::fs::File::open(path).unwrap()));
    let info = decoder.read_info().unwrap();
    (info.info().width, info.info().height)
}

fn image_request() -> Value {
    json!({"kind": "krea2/image.generate",
        "inputs": {"prompt": "a teapot", "width": 512, "height": 256}, "params": {"seed": 3, "steps": 3}})
}

fn video_request(image: &Path) -> Value {
    json!({"kind": "ltx2/video.generate",
        "inputs": {"prompt": "steam", "width": 64, "height": 64, "images": [{"path": image}]},
        "params": {"seed": 7, "length": 9, "steps": 8}, "formats": {"images": "png"}})
}

fn decode_webm(path: &str) -> ggen::codec::webm::Decoded {
    let bytes = std::fs::read(path).unwrap();
    ggen::codec::webm::decode(std::io::Cursor::new(&bytes), |width, height, _| {
        assert_eq!((width, height), (64, 64));
        Ok(())
    })
    .unwrap()
}

fn long_request() -> Value {
    json!({"kind": "stable_audio/audio.generate",
        "inputs": {"prompt": "rain"}, "params": {"steps": 1000}})
}

fn submit(id: &str, request: Value) -> Value {
    json!({"type": "submit", "id": id, "request": request})
}

fn run_jobs(session: &mut Process, image: &Path) -> Vec<Value> {
    session.send(submit("image", image_request()));
    session.send(submit("video", video_request(image)));
    let image_messages = session.until("image", "succeeded");
    let video_messages = session.until("video", "succeeded");
    assert_eq!(image_messages[0]["type"], "status");
    let image_done = image_messages.last().unwrap().clone();
    let video_done = video_messages.last().unwrap().clone();
    let mut rejected = image_request();
    rejected["inputs"]["prompt"] = json!("reject: too long");
    session.send(submit("rejected", rejected));
    let rejected = session.until("rejected", "failed").pop().unwrap();
    assert_eq!(rejected["error"]["field"], "inputs.prompt", "{rejected}");
    let mut random = image_request();
    random["params"].as_object_mut().unwrap().remove("seed");
    session.send(submit("random", random));
    let random = session.until("random", "succeeded").pop().unwrap();
    assert!(random["request"]["params"]["seed"].is_u64());
    let file = image_done["outputs"][0]["file"].as_str().unwrap();
    assert_eq!(decode_png(file), (512, 256));
    let output = |name: &str| {
        video_done["outputs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|output| output["name"] == name)
            .unwrap()
            .clone()
    };
    let frames = output("frames");
    assert_eq!(frames["type"], "images");
    assert_eq!(frames["count"], 9);
    for item in frames["items"].as_array().unwrap() {
        assert_eq!(decode_png(item["file"].as_str().unwrap()), (64, 64));
    }
    let mut audio = video_request(image);
    audio["formats"] = json!({"audio": "wav"});
    session.send(submit("audio", audio));
    let audio_done = session.until("audio", "succeeded").pop().unwrap();
    let [output] = audio_done["outputs"].as_array().unwrap().as_slice() else {
        panic!("{audio_done}");
    };
    let audio = output["file"].as_str().unwrap().to_owned();
    hound::WavReader::open(&audio).unwrap();

    let mut webm = video_request(image);
    webm.as_object_mut().unwrap().remove("formats");
    session.send(submit("webm", webm));
    let webm_done = session.until("webm", "succeeded").pop().unwrap();
    let [video] = webm_done["outputs"].as_array().unwrap().as_slice() else {
        panic!("{webm_done}");
    };
    assert_eq!(
        (
            &video["count"],
            &video["fps"],
            &video["audio"]["sampleRate"]
        ),
        (&json!(9), &json!(24), &json!(24000))
    );
    let file = video["file"].as_str().unwrap();
    assert!(Path::new(file).ends_with("webm/video.webm"), "{file}");
    let decoded = decode_webm(file);
    assert_eq!((decoded.frames, decoded.fps), (9, 24.0));
    assert!(decoded.audio.is_some());
    session.send(submit(
        "upscale",
        json!({"kind": "seedvr2/video.upscale", "inputs": {"videos": [{"path": file}]},
            "params": {"seed": 1, "resolution": 64}}),
    ));
    let upscaled = session.until("upscale", "succeeded").pop().unwrap();
    let video = &upscaled["outputs"][0];
    assert_eq!(
        (&video["count"], &video["fps"], &video["audio"]["channels"]),
        (&json!(9), &json!(24.0), &json!(1))
    );
    assert_eq!(decode_webm(video["file"].as_str().unwrap()).frames, 9);
    session.send(json!({"type": "health", "id": "health"}));
    let mut health = session.until("health", "health").pop().unwrap();
    assert_eq!(health["health"]["loaded"]["family"], "seedvr2");
    health["health"].as_object_mut().unwrap().remove("devices");

    session.send(submit("image", image_request()));
    let again = session.next();
    assert_eq!(again, image_done);
    let mut changed = image_request();
    changed["params"]["steps"] = json!(4);
    session.send(submit("image", changed));
    let conflict = session.next();
    assert_eq!(
        (
            &conflict["type"],
            &conflict["id"],
            &conflict["error"]["code"]
        ),
        (&json!("error"), &json!("image"), &json!("JOB_CONFLICT"))
    );
    session.send(submit(
        "fetch",
        json!({"kind": "fetch", "model": {"kind": "krea2/image.generate"}}),
    ));
    let fetched = session.until("fetch", "succeeded").pop().unwrap();
    assert_eq!(fetched["outputs"], json!([]));
    vec![
        image_done, video_done, webm_done, upscaled, health, conflict, fetched,
    ]
}

fn without_files(message: &Value, dir: &Path) -> Value {
    let text = message
        .to_string()
        .replace(&dir.display().to_string(), "<dir>");
    serde_json::from_str(&text).unwrap()
}

#[test]
fn session_runs_jobs_and_relays_the_same_messages() {
    let models = tempfile::tempdir().unwrap();
    let media = tempfile::tempdir().unwrap();
    let image = png(media.path(), 32, 32);
    let local_dir = tempfile::tempdir().unwrap();
    let models_arg = models.path().to_str().unwrap();
    let mut local = Process::session(&[
        "--engine",
        "fake",
        "--model-dir",
        models_arg,
        "--output-dir",
        local_dir.path().to_str().unwrap(),
    ]);
    let local_messages = run_jobs(&mut local, &image);
    local.close();

    let server = Process::spawn(&[
        "serve",
        "--engine",
        "fake",
        "--exit-on-stdin-eof",
        "--model-dir",
        models_arg,
    ]);
    let listening = server.lines.recv_timeout(TIMEOUT).unwrap();
    let url = format!("http://127.0.0.1:{}", listening["port"]);
    let relay_dir = tempfile::tempdir().unwrap();
    let mut relay = Process::session(&[
        "--url",
        &url,
        "--output-dir",
        relay_dir.path().to_str().unwrap(),
    ]);
    let relay_messages = run_jobs(&mut relay, &image);
    relay.close();
    for (local, relay) in local_messages.iter().zip(&relay_messages) {
        assert_eq!(
            without_files(local, local_dir.path()),
            without_files(relay, relay_dir.path())
        );
    }
}

#[test]
fn a_job_and_its_outputs_expire() {
    let models = tempfile::tempdir().unwrap();
    let mut session = Process::session(&[
        "--engine",
        "fake",
        "--model-dir",
        models.path().to_str().unwrap(),
        "--output-ttl",
        "1",
    ]);
    let mut run = || {
        session.send(submit("a", image_request()));
        let messages = session.until("a", "succeeded");
        PathBuf::from(
            messages.last().unwrap()["outputs"][0]["file"]
                .as_str()
                .unwrap(),
        )
    };
    let first = run();
    let deadline = std::time::Instant::now() + TIMEOUT;
    while first.exists() {
        assert!(std::time::Instant::now() < deadline, "{}", first.display());
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_ne!(run(), first);
    session.close();
}

#[test]
fn a_line_that_fails_to_parse_is_rejected_with_its_id() {
    let models = tempfile::tempdir().unwrap();
    let mut session = Process::session(&[
        "--engine",
        "fake",
        "--model-dir",
        models.path().to_str().unwrap(),
    ]);
    let nested = format!("{}{}", "[".repeat(200), "]".repeat(200));
    for (id, value) in [("nested", nested.as_str()), ("number", "1e400")] {
        session.write(&format!(
            r#"{{"type":"submit","request":{{"kind":"krea2/image.generate","inputs":{{"x":{value}}}}},"id":"{id}"}}"#
        ));
        let error = session.next();
        assert_eq!(error["id"], id, "{error}");
        assert_eq!(error["error"]["code"], "INPUT_INVALID", "{error}");
    }
    session.write(r#"{"type":"submit","id":"syntax","request":{"x":Infinity}}"#);
    let error = session.next();
    assert_eq!(error.get("id"), None, "{error}");
    assert_eq!(error["error"]["code"], "INPUT_INVALID", "{error}");
}

#[test]
fn cancel_and_end_of_input_stop_jobs() {
    let models = tempfile::tempdir().unwrap();
    let mut session = Process::session(&[
        "--engine",
        "fake",
        "--model-dir",
        models.path().to_str().unwrap(),
    ]);
    session.send(json!({"type": "cancel", "id": "missing"}));
    let missing = session.next();
    assert_eq!(missing["error"]["code"], "NOT_FOUND");
    session.write("not json");
    assert_eq!(session.next()["error"]["code"], "INPUT_INVALID");
    session.write(&format!(
        "{{\"type\":\"submit\",\"pad\":\"{}\"}}",
        "x".repeat(17 << 20)
    ));
    assert_eq!(session.next()["error"]["code"], "PAYLOAD_TOO_LARGE");

    session.send(submit("first", long_request()));
    session.until_fraction("first");
    session.send(json!({"type": "cancel", "id": "first"}));
    session.until("first", "cancelled");
    session.send(json!({"type": "cancel", "id": "first"}));

    let mut failing = image_request();
    failing["inputs"]["prompt"] = json!("fail: broken");
    session.send(submit("failing", failing));
    let mut seen = session.until("failing", "failed");
    let failed = seen.pop().unwrap();
    assert_eq!(failed["error"]["message"], "broken");
    let record = json!({"level": "error", "message": "broken"});
    assert_eq!(failed["log"].as_array().unwrap().last(), Some(&record));
    assert_eq!(
        seen.pop().unwrap(),
        json!({"type": "log", "id": "failing", "record": record})
    );

    session.send(submit("second", long_request()));
    session.until_fraction("second");
    let rest = session.close();
    assert_eq!(
        rest.iter()
            .filter(|m| m["type"] != "status")
            .collect::<Vec<_>>(),
        [&json!({"type": "cancelled", "id": "second"})]
    );
}

type Flag = std::sync::Arc<std::sync::atomic::AtomicBool>;

/// Fails the first poll of a job, and holds `GET /v1/health` unanswered while the second flag is set.
fn flaky_proxy(upstream: String) -> (String, Flag, Flag) {
    use std::{
        io::Read,
        net::{TcpListener, TcpStream},
        sync::{Arc, atomic::AtomicBool, atomic::Ordering},
    };
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let failed = Arc::new(AtomicBool::new(false));
    let flag = failed.clone();
    let hang = Arc::new(AtomicBool::new(false));
    let hanging = hang.clone();
    std::thread::spawn(move || {
        for client in listener.incoming() {
            let mut client = client.unwrap();
            let mut reader = BufReader::new(client.try_clone().unwrap());
            let mut head = String::new();
            let mut length = 0;
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap() == 0 {
                    break;
                }
                if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = value.trim().parse().unwrap();
                }
                if line == "\r\n" {
                    break;
                }
                if !line.to_ascii_lowercase().starts_with("connection:") {
                    head.push_str(&line);
                }
            }
            if head.starts_with("GET /v1/health") && hanging.load(Ordering::SeqCst) {
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_secs(60));
                    drop(client);
                });
                continue;
            }
            if head.starts_with("GET /v1/jobs/")
                && head.contains("since=")
                && !flag.swap(true, Ordering::SeqCst)
            {
                let _ = client.write_all(
                    b"HTTP/1.1 503 Service Unavailable\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
                );
                continue;
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let mut server = TcpStream::connect(&upstream).unwrap();
            server.write_all(head.as_bytes()).unwrap();
            server.write_all(b"Connection: close\r\n\r\n").unwrap();
            server.write_all(&body).unwrap();
            let _ = std::io::copy(&mut server, &mut client);
        }
    });
    (url, failed, hang)
}

#[test]
fn relay_keeps_watching_after_a_failed_poll() {
    let models = tempfile::tempdir().unwrap();
    let server = Process::spawn(&[
        "serve",
        "--engine",
        "fake",
        "--exit-on-stdin-eof",
        "--model-dir",
        models.path().to_str().unwrap(),
    ]);
    let listening = server.lines.recv_timeout(TIMEOUT).unwrap();
    let (url, failed, _) = flaky_proxy(format!("127.0.0.1:{}", listening["port"]));
    let mut relay = Process::session(&["--url", &url]);
    relay.send(submit("image", image_request()));
    let done = relay.until("image", "succeeded").pop().unwrap();
    assert_eq!(done["type"], "succeeded", "{done}");
    assert!(failed.load(std::sync::atomic::Ordering::SeqCst));
    relay.close();
}

#[test]
fn relay_refuses_a_server_of_another_version() {
    use std::{io::Read, net::TcpListener};
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for client in listener.incoming() {
            let mut client = client.unwrap();
            let mut request = [0; 4096];
            let _ = client.read(&mut request).unwrap();
            let body = json!({"status": "ready", "version": "0.0.0"}).to_string();
            let _ = write!(
                client,
                "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
        }
    });
    let mut relay = Process::spawn(&["session", "--url", &url]);
    let error = relay.next();
    assert_eq!(error["type"], "error", "{error}");
    assert_eq!(error["error"]["code"], "VERSION_MISMATCH", "{error}");
    assert_eq!(
        error["error"]["message"],
        format!(
            "relay: the server is ggen 0.0.0, not {}",
            env!("CARGO_PKG_VERSION")
        )
    );
    assert!(!relay.child.wait().unwrap().success());
}

#[test]
fn relay_cancels_jobs_while_health_hangs() {
    let models = tempfile::tempdir().unwrap();
    let server = Process::spawn(&[
        "serve",
        "--engine",
        "fake",
        "--exit-on-stdin-eof",
        "--model-dir",
        models.path().to_str().unwrap(),
    ]);
    let listening = server.lines.recv_timeout(TIMEOUT).unwrap();
    let (url, _, hang) = flaky_proxy(format!("127.0.0.1:{}", listening["port"]));
    let mut relay = Process::session(&["--url", &url]);
    relay.send(submit("long", long_request()));
    relay.until_fraction("long");
    hang.store(true, std::sync::atomic::Ordering::SeqCst);
    relay.send(json!({"type": "health", "id": "health"}));
    relay.send(json!({"type": "cancel", "id": "long"}));
    relay.until("long", "cancelled");
    relay.close();
}

#[test]
fn a_resubmission_does_not_read_its_files_again() {
    let models = tempfile::tempdir().unwrap();
    let media = tempfile::tempdir().unwrap();
    let image = png(media.path(), 32, 32);
    let mut session = Process::session(&[
        "--engine",
        "fake",
        "--model-dir",
        models.path().to_str().unwrap(),
    ]);
    session.send(submit("video", video_request(&image)));
    let done = session.until("video", "succeeded").pop().unwrap();
    std::fs::remove_file(&image).unwrap();
    session.send(submit("video", video_request(&image)));
    assert_eq!(session.next(), done);
    let mut changed = video_request(&image);
    changed["params"]["seed"] = json!(9);
    session.send(submit("video", changed));
    assert_eq!(session.next()["error"]["code"], "JOB_CONFLICT");
    session.close();
}

#[test]
fn relay_exits_soon_after_end_of_input_while_the_server_hangs() {
    use std::{
        io::Read,
        net::{TcpListener, TcpStream},
    };
    let models = tempfile::tempdir().unwrap();
    let server = Process::spawn(&[
        "serve",
        "--engine",
        "fake",
        "--exit-on-stdin-eof",
        "--model-dir",
        models.path().to_str().unwrap(),
    ]);
    let listening = server.lines.recv_timeout(TIMEOUT).unwrap();
    let upstream = format!("127.0.0.1:{}", listening["port"]);
    let hanging = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = hanging.local_addr().unwrap();
    std::thread::spawn(move || {
        let mut held = Vec::new();
        for stream in hanging.incoming() {
            let mut stream = stream.unwrap();
            let mut request = [0; 4096];
            let read = stream.read(&mut request).unwrap();
            let request = String::from_utf8_lossy(&request[..read]).into_owned();
            if request.starts_with("GET /v1/health ") {
                let mut server = TcpStream::connect(&upstream).unwrap();
                let request = request.replacen("\r\n", "\r\nConnection: close\r\n", 1);
                server.write_all(request.as_bytes()).unwrap();
                let mut response = Vec::new();
                server.read_to_end(&mut response).unwrap();
                stream.write_all(&response).unwrap();
                continue;
            }
            held.push(stream);
        }
    });
    let url = format!("http://{address}");
    let mut relay = Process::session(&["--url", &url]);
    relay.send(submit("image", image_request()));
    std::thread::sleep(Duration::from_millis(200));
    let started = std::time::Instant::now();
    drop(relay.stdin.take());
    assert!(relay.child.wait().unwrap().success());
    assert!(
        started.elapsed() < Duration::from_secs(8),
        "{:?}",
        started.elapsed()
    );
    #[cfg(unix)]
    {
        let mut relay = Process::session(&["--url", &url]);
        relay.send(submit("image", image_request()));
        std::thread::sleep(Duration::from_millis(200));
        let started = std::time::Instant::now();
        let killed = std::process::Command::new("kill")
            .args(["-TERM", &relay.child.id().to_string()])
            .status()
            .unwrap();
        assert!(killed.success());
        relay.child.wait().unwrap();
        assert!(
            started.elapsed() < Duration::from_secs(8),
            "{:?}",
            started.elapsed()
        );
    }
}

#[test]
fn offline_rejects_components_missing_from_the_model_dir() {
    let dir = tempfile::tempdir().unwrap();
    let model_dir = dir.path().to_str().unwrap();
    let mut session =
        Process::session(&["--engine", "fake", "--offline", "--model-dir", model_dir]);
    session.send(submit("image", image_request()));
    session.send(submit(
        "fetch",
        json!({"kind": "fetch", "model": {"kind": "krea2/image.generate"}}),
    ));
    for id in ["image", "fetch"] {
        let error = session.until(id, "error").pop().unwrap();
        assert_eq!(error["error"]["code"], "MODEL_UNAVAILABLE", "{error}");
    }
    session.close();
}

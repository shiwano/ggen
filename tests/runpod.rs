use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    process::{Child, ChildStdin, Command, Stdio},
    sync::{Arc, Mutex, mpsc},
    time::Duration,
};

mod support;
use support::assert_response;

const KEY: &str = "test-key";
const TIMEOUT: Duration = Duration::from_secs(20);

struct Pod {
    json: Value,
    server: Option<Child>,
}

#[derive(Default)]
struct State {
    pods: Vec<Pod>,
    created: Vec<Value>,
    placeable: Vec<String>,
    broke: bool,
    /// Keeps new Pods `STARTING`.
    starting: bool,
    /// Answers a creation with 500 after creating the Pod.
    lose_creation: bool,
    /// Cuts the answer to a creation short after creating the Pod.
    cut_creation: bool,
    /// Answers a termination with 500.
    undeletable: bool,
    /// Creates an earlier Pod of the same name on this GPU too, as another
    /// session would.
    twin: Option<&'static str>,
    /// Answers the list of Pods without `pods`.
    broken_list: bool,
}

/// The Runpod REST API, whose Pods are fake-engine servers on this machine
/// with the Pod ID as their port.
struct Runpod {
    url: String,
    state: Arc<Mutex<State>>,
    _models: tempfile::TempDir,
}

impl Drop for Runpod {
    fn drop(&mut self) {
        for pod in &mut self.state.lock().unwrap().pods {
            if let Some(server) = &mut pod.server {
                let _ = server.kill();
                let _ = server.wait();
            }
        }
    }
}

fn respond(client: &mut TcpStream, status: u16, body: &Value) {
    let body = if status == 204 {
        String::new()
    } else {
        body.to_string()
    };
    let _ = write!(
        client,
        "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
}

/// Forwards to `port`, but answers the first job submission with an empty
/// body, as Runpod's proxy did to a server that had just started.
fn proxy(port: u16) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let proxy = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let mut emptied = false;
        for client in listener.incoming() {
            let mut client = client.unwrap();
            let mut reader = BufReader::new(client.try_clone().unwrap());
            let (mut head, mut length) = (String::new(), 0);
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap() == 0 {
                    break;
                }
                let lower = line.to_ascii_lowercase();
                if let Some(value) = lower.strip_prefix("content-length:") {
                    length = value.trim().parse().unwrap();
                }
                if line == "\r\n" {
                    break;
                }
                if !lower.starts_with("connection:") {
                    head.push_str(&line);
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            if head.starts_with("PUT /v1/jobs/") && !emptied {
                emptied = true;
                let _ = client.write_all(
                    b"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
                );
                continue;
            }
            let mut server = TcpStream::connect(("127.0.0.1", port)).unwrap();
            server.write_all(head.as_bytes()).unwrap();
            server.write_all(b"Connection: close\r\n\r\n").unwrap();
            server.write_all(&body).unwrap();
            let _ = std::io::copy(&mut server, &mut client);
        }
    });
    proxy
}

fn start_pod(body: &Value, models: &str, status: &str) -> Pod {
    let mut args: Vec<String> = body["cmd"]
        .as_array()
        .unwrap()
        .iter()
        .map(|arg| arg.as_str().unwrap().to_owned())
        .collect();
    for (flag, value) in [("--host", "127.0.0.1"), ("--port", "0")] {
        let at = args.iter().position(|arg| arg == flag).unwrap();
        args[at + 1] = value.into();
    }
    let mut server = Command::new(env!("CARGO_BIN_EXE_ggen"))
        .args(&args)
        .args(["--engine", "fake", "--model-dir", models])
        .args(["--lease-ttl", "1"])
        .env_clear()
        .env(
            "GGEN_API_KEY",
            body["env"]["GGEN_API_KEY"].as_str().unwrap(),
        )
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut line = String::new();
    BufReader::new(server.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let listening: Value = serde_json::from_str(&line).unwrap();
    let id = proxy(listening["port"].as_u64().unwrap() as u16).to_string();
    Pod {
        json: json!({"id": id, "name": body["name"], "image": body["image"], "env": body["env"],
            "disk": body["disk"],
            "gpu": {"id": body["gpu"]["id"]}, "status": status, "createdAt": "2026-12-13T00:00:00Z"}),
        server: Some(server),
    }
}

fn handle(mut client: TcpStream, state: &Mutex<State>, models: &str) {
    let mut reader = BufReader::new(client.try_clone().unwrap());
    let mut request = String::new();
    reader.read_line(&mut request).unwrap();
    let (mut length, mut authorized) = (0, false);
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        let lower = line.to_ascii_lowercase();
        if let Some(value) = lower.strip_prefix("content-length:") {
            length = value.trim().parse().unwrap();
        }
        authorized |= lower.trim() == format!("authorization: bearer {KEY}");
        if line == "\r\n" {
            break;
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    if !authorized {
        return respond(&mut client, 401, &json!({"detail": "unauthorized"}));
    }
    let mut parts = request.split(' ');
    let (method, path) = (parts.next().unwrap(), parts.next().unwrap());
    let mut state = state.lock().unwrap();
    for pod in &mut state.pods {
        if let Some(server) = &mut pod.server
            && server.try_wait().unwrap().is_some()
        {
            pod.json["status"] = json!("EXITED");
        }
    }
    let found = |state: &State| {
        let id = path.strip_prefix("/v2/pods/").unwrap();
        state.pods.iter().position(|pod| pod.json["id"] == id)
    };
    match (method, path) {
        ("GET", "/v2/pods") if state.broken_list => respond(&mut client, 200, &json!({})),
        ("GET", "/v2/pods") => {
            let pods: Vec<_> = state.pods.iter().map(|pod| pod.json.clone()).collect();
            respond(
                &mut client,
                200,
                &json!({"pods": pods, "pagination": {"nextCursor": null, "hasNextPage": false}}),
            );
        }
        ("POST", "/v2/pods") => {
            let body: Value = serde_json::from_slice(&body).unwrap();
            state.created.push(body.clone());
            if state.broke {
                return respond(&mut client, 402, &json!({"detail": "balance too low"}));
            }
            if !state.placeable.iter().any(|gpu| body["gpu"]["id"] == **gpu) {
                return respond(&mut client, 400, &json!({"detail": "no capacity"}));
            }
            let status = if state.starting {
                "STARTING"
            } else {
                "RUNNING"
            };
            if let Some(gpu) = state.twin {
                let mut twin = start_pod(&body, models, status);
                twin.json["gpu"]["id"] = json!(gpu);
                twin.json["createdAt"] = json!("2026-12-12T00:00:00Z");
                state.pods.push(twin);
            }
            let pod = start_pod(&body, models, status);
            if state.cut_creation {
                let _ = write!(
                    client,
                    "HTTP/1.1 201 X\r\nContent-Type: application/json\r\nContent-Length: 1000\r\nConnection: close\r\n\r\n{{\"id\""
                );
            } else {
                let created = if state.lose_creation { 500 } else { 201 };
                respond(&mut client, created, &pod.json);
            }
            state.pods.push(pod);
        }
        ("GET", _) => match found(&state) {
            Some(at) => respond(&mut client, 200, &state.pods[at].json),
            None => respond(&mut client, 404, &json!({"detail": "pod not found"})),
        },
        ("DELETE", _) if state.undeletable => respond(&mut client, 500, &json!({"detail": "down"})),
        ("DELETE", _) => match found(&state) {
            Some(at) => {
                let mut pod = state.pods.remove(at);
                if let Some(server) = &mut pod.server {
                    let _ = server.kill();
                    let _ = server.wait();
                }
                respond(&mut client, 204, &Value::Null);
            }
            None => respond(&mut client, 404, &json!({"detail": "pod not found"})),
        },
        _ => respond(&mut client, 404, &json!({"detail": "no route"})),
    }
}

impl Runpod {
    fn new(placeable: &[&str]) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/v2", listener.local_addr().unwrap());
        let state = Arc::new(Mutex::new(State {
            placeable: placeable.iter().map(|gpu| gpu.to_string()).collect(),
            ..State::default()
        }));
        let models = tempfile::tempdir().unwrap();
        let shared = state.clone();
        let dir = models.path().to_str().unwrap().to_owned();
        std::thread::spawn(move || {
            for client in listener.incoming() {
                let (state, dir) = (shared.clone(), dir.clone());
                std::thread::spawn(move || handle(client.unwrap(), &state, &dir));
            }
        });
        Self {
            url,
            state,
            _models: models,
        }
    }

    fn command(&self, args: &[&str], key: Option<&str>) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ggen"));
        command
            .args(args)
            .env_remove("HF_TOKEN")
            .env_remove("CIVITAI_TOKEN")
            .env_remove("RUNPOD_API_KEY")
            .env("GGEN_RUNPOD_API_URL", &self.url)
            .env("GGEN_RUNPOD_PROXY_URL", "http://127.0.0.1:{id}");
        if let Some(key) = key {
            command.env("RUNPOD_API_KEY", key);
        }
        command
    }

    fn session(&self, name: &str, gpus: &[&str], key: Option<&str>) -> Session {
        self.session_with(name, gpus, key, &[], &[])
    }

    fn session_with(
        &self,
        name: &str,
        gpus: &[&str],
        key: Option<&str>,
        more: &[&str],
        env: &[(&str, &str)],
    ) -> Session {
        let mut args = vec!["session", "--runpod-name", name];
        for gpu in gpus {
            args.extend(["--runpod-gpu", gpu]);
        }
        args.extend(more);
        let mut child = self
            .command(&args, key)
            .envs(env.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let stdout = child.stdout.take().unwrap();
        let (send, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let message: Value = serde_json::from_str(&line.unwrap()).unwrap();
                if send.send(message).is_err() {
                    return;
                }
            }
        });
        Session {
            stdin: child.stdin.take(),
            child,
            lines,
        }
    }

    fn instances(&self, args: &[&str]) -> Value {
        let output = self
            .command(&[&["instances"], args].concat(), Some(KEY))
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        serde_json::from_slice(&output.stdout).unwrap()
    }

    fn pods(&self) -> Vec<Value> {
        let state = self.state.lock().unwrap();
        state.pods.iter().map(|pod| pod.json.clone()).collect()
    }

    fn created(&self) -> Vec<Value> {
        self.state.lock().unwrap().created.clone()
    }
}

struct Session {
    child: Child,
    stdin: Option<ChildStdin>,
    lines: mpsc::Receiver<Value>,
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Session {
    fn next(&self) -> Value {
        let message = self.lines.recv_timeout(TIMEOUT).expect("message");
        assert_response("SessionEvent", &message);
        message
    }

    /// The `provision` events before `ready`.
    fn ready(&self) -> Vec<String> {
        let mut statuses = Vec::new();
        loop {
            let message = self.next();
            match message["type"].as_str() {
                Some("provision") => statuses.push(message["status"].as_str().unwrap().into()),
                Some("ready") => return statuses,
                _ => panic!("{message}"),
            }
        }
    }

    fn run(&mut self, id: &str, steps: u32) {
        let request = json!({"type": "submit", "id": id, "request": {"kind": "krea2/image.generate",
            "inputs": {"prompt": "a teapot", "width": 256, "height": 256}, "params": {"steps": steps}}});
        let stdin = self.stdin.as_mut().unwrap();
        writeln!(stdin, "{request}").unwrap();
        stdin.flush().unwrap();
    }

    fn until(&self, id: &str, kind: &str) {
        loop {
            let message = self.next();
            assert_ne!(message["type"], "failed", "{message}");
            if message["id"] == id && message["type"] == kind {
                return;
            }
        }
    }

    fn close(&mut self) {
        drop(self.stdin.take());
        assert!(self.child.wait().unwrap().success());
    }

    fn kill(&mut self) {
        self.child.kill().unwrap();
        self.child.wait().unwrap();
    }
}

/// Waits until the leases of killed sessions expire.
fn expire_leases() {
    std::thread::sleep(Duration::from_millis(1500));
}

#[test]
fn a_session_starts_a_pod_on_the_first_placeable_gpu_and_terminates_it_on_close() {
    let runpod = Runpod::new(&["B"]);
    let mut session = runpod.session("t1", &["A", "B"], Some(KEY));
    let statuses = session.ready();
    assert_eq!(statuses.first().map(String::as_str), Some("creating"));
    assert!(statuses.iter().any(|status| status == "waiting"));
    session.run("job", 1);
    session.until("job", "succeeded");
    let created = runpod.created();
    assert_eq!(created.len(), 2);
    assert_eq!(created[0]["gpu"]["id"], "A");
    let pod = &created[1];
    assert_eq!(pod["name"], "ggen-t1");
    assert_eq!(pod["gpu"]["id"], "B");
    assert_eq!(
        pod["image"],
        format!("ghcr.io/shiwano/ggen:{}-cuda", env!("CARGO_PKG_VERSION"))
    );
    assert_eq!(pod["cloud"], "SECURE");
    assert_eq!(pod["disk"], 100);
    assert_eq!(
        pod["restarts"],
        json!({"policy": "NEVER", "terminateOnExit": true})
    );
    let cmd = pod["cmd"].to_string();
    assert!(cmd.contains(r#""--exit-when-unused","300""#), "{cmd}");
    let key = pod["env"]["GGEN_API_KEY"].as_str().unwrap();
    assert_eq!(key.len(), 64);
    session.close();
    assert!(runpod.pods().is_empty());
}

#[test]
fn a_session_of_the_same_name_reuses_its_pod_and_replaces_one_of_another_gpu_or_less_disk() {
    let runpod = Runpod::new(&["A", "B"]);
    let mut first = runpod.session("t2", &["A"], Some(KEY));
    first.ready();
    first.kill();
    let mut second = runpod.session("t2", &["A"], Some(KEY));
    assert!(!second.ready().contains(&"creating".to_owned()));
    second.run("job", 1);
    second.until("job", "succeeded");
    second.kill();
    assert_eq!(runpod.created().len(), 1);
    let message = startup_error(&runpod, "t2", &["B"]);
    assert!(message.to_string().contains("in use"), "{message}");
    expire_leases();
    let mut third = runpod.session("t2", &["B"], Some(KEY));
    third.ready();
    let pods = runpod.pods();
    assert_eq!(pods.len(), 1);
    assert_eq!(pods[0]["gpu"]["id"], "B");
    third.kill();
    expire_leases();
    let mut fourth = runpod.session_with(
        "t2",
        &["B"],
        Some(KEY),
        &[
            "--runpod-container-disk",
            "200",
            "--runpod-unused-timeout",
            "60",
        ],
        &[],
    );
    fourth.ready();
    let pods = runpod.pods();
    assert_eq!(pods.len(), 1);
    assert_eq!(pods[0]["disk"], 200);
    let created = runpod.created();
    assert_eq!(created.len(), 3);
    let cmd = created[2]["cmd"].to_string();
    assert!(cmd.contains(r#""--exit-when-unused","60""#), "{cmd}");
    fourth.kill();
    expire_leases();
    let mut fifth = runpod.session_with("t2", &["B"], Some(KEY), &[], &[("HF_TOKEN", "new")]);
    fifth.ready();
    let pods = runpod.pods();
    assert_eq!(pods.len(), 1);
    assert_eq!(pods[0]["env"]["HF_TOKEN"], "new");
    assert_eq!(runpod.created().len(), 4);
    fifth.close();
}

#[test]
fn sessions_that_create_pods_of_the_same_name_at_once_keep_the_earliest() {
    let runpod = Runpod::new(&["A"]);
    runpod.state.lock().unwrap().twin = Some("A");
    let mut session = runpod.session("twin", &["A"], Some(KEY));
    session.ready();
    let pods = runpod.pods();
    assert_eq!(pods.len(), 1);
    assert_eq!(pods[0]["createdAt"], "2026-12-12T00:00:00Z");
    session.run("job", 1);
    session.until("job", "succeeded");
    session.close();
    assert!(runpod.pods().is_empty());

    runpod.state.lock().unwrap().twin = Some("B");
    let mut session = runpod.session("other", &["A"], Some(KEY));
    session.ready();
    let gpus: Vec<_> = runpod
        .pods()
        .iter()
        .map(|pod| pod["gpu"]["id"].clone())
        .collect();
    assert_eq!(gpus, [json!("B"), json!("A")]);
    session.close();
    assert_eq!(runpod.pods().len(), 1);
}

#[test]
fn closing_a_session_with_a_running_job_cancels_it_and_terminates_the_pod() {
    let runpod = Runpod::new(&["A"]);
    let mut session = runpod.session("cancel", &["A"], Some(KEY));
    session.ready();
    session.run("long", 5000);
    session.until("long", "status");
    session.close();
    assert!(runpod.pods().is_empty());
}

#[test]
fn a_starting_pod_is_stopped_only_when_forced() {
    let runpod = Runpod::new(&["A"]);
    runpod.state.lock().unwrap().starting = true;
    let mut session = runpod.session("early", &["A"], Some(KEY));
    while session.next()["status"] != "starting" {}
    session.kill();
    assert_eq!(runpod.instances(&["stop"]), json!([]));
    assert_eq!(runpod.pods().len(), 1);
    let message = startup_error(&runpod, "early", &["B"]);
    assert!(message.to_string().contains("starting"), "{message}");
    assert_eq!(
        runpod
            .instances(&["stop", "--force"])
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert!(runpod.pods().is_empty());
}

#[test]
fn instances_stop_keeps_one_in_use_unless_forced() {
    let runpod = Runpod::new(&["A"]);
    let mut busy = runpod.session("busy", &["A"], Some(KEY));
    busy.ready();
    busy.run("long", 5000);
    busy.until("long", "status");
    busy.kill();
    let mut idle = runpod.session("idle", &["A"], Some(KEY));
    idle.ready();
    idle.kill();
    let held = runpod.session("held", &["A"], Some(KEY));
    held.ready();
    expire_leases();
    let listed = runpod.instances(&["list"]);
    let mut names: Vec<_> = listed
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| (entry["name"].clone(), entry["jobs"].clone()))
        .collect();
    names.sort_by_key(|(name, _)| name.to_string());
    assert_eq!(
        names,
        [
            (json!("busy"), json!(1)),
            (json!("held"), json!(0)),
            (json!("idle"), json!(0))
        ]
    );
    assert_eq!(listed[0]["provider"], "runpod");
    assert_eq!(listed[0]["gpu"], "A");

    let stopped = runpod.instances(&["stop"]);
    assert_eq!(stopped.as_array().unwrap().len(), 1);
    assert_eq!(stopped[0]["name"], "idle");
    assert_eq!(runpod.pods().len(), 2);
    assert_eq!(
        runpod
            .instances(&["stop", "--force"])
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(runpod.pods().is_empty());
}

#[test]
fn sessions_of_the_same_name_share_a_pod_until_the_last_closes() {
    let runpod = Runpod::new(&["A"]);
    let mut first = runpod.session("shared", &["A"], Some(KEY));
    first.ready();
    let mut second = runpod.session("shared", &["A"], Some(KEY));
    second.ready();
    assert_eq!(runpod.created().len(), 1);
    first.close();
    second.run("job", 1);
    second.until("job", "succeeded");
    assert_eq!(runpod.pods().len(), 1);
    second.close();
    assert!(runpod.pods().is_empty());
}

fn startup_error(runpod: &Runpod, name: &str, gpus: &[&str]) -> Value {
    startup_error_with(runpod, name, gpus, Some(KEY))
}

fn startup_error_with(runpod: &Runpod, name: &str, gpus: &[&str], key: Option<&str>) -> Value {
    let session = runpod.session(name, gpus, key);
    loop {
        let message = session.next();
        if message["type"] == "error" {
            assert_eq!(message["error"]["code"], "PROVIDER_FAILED", "{message}");
            return message;
        }
        assert_eq!(message["type"], "provision", "{message}");
    }
}

#[test]
fn provider_failures_end_the_session_with_provider_failed() {
    let runpod = Runpod::new(&["A"]);
    let message = startup_error(&runpod, "e", &["B", "C"]);
    let text = message["error"]["message"].as_str().unwrap();
    assert!(
        text.contains("B: no capacity") && text.contains("C: no capacity"),
        "{text}"
    );
    assert!(
        startup_error_with(&runpod, "e", &["A"], Some("wrong"))
            .to_string()
            .contains("RUNPOD_API_KEY")
    );
    assert!(
        startup_error_with(&runpod, "e", &["A"], None)
            .to_string()
            .contains("RUNPOD_API_KEY")
    );
    runpod.state.lock().unwrap().broke = true;
    assert!(
        startup_error(&runpod, "e", &["A"])
            .to_string()
            .contains("balance")
    );
    runpod.state.lock().unwrap().broken_list = true;
    assert!(
        startup_error(&runpod, "e", &["A"])
            .to_string()
            .contains("no pods")
    );
    assert!(runpod.pods().is_empty());
}

#[test]
fn runpod_arguments_go_together() {
    let runpod = Runpod::new(&[]);
    for args in [
        &["session", "--runpod-gpu", "A"][..],
        &["session", "--runpod-name", "a"],
        &["session", "--runpod-name", "A_", "--runpod-gpu", "A"],
        &[
            "session",
            "--runpod-name",
            "a",
            "--runpod-gpu",
            "A",
            "--runpod-unused-timeout",
            "59",
        ],
        &[
            "session",
            "--runpod-name",
            "a",
            "--runpod-gpu",
            "A",
            "--url",
            "http://x",
        ],
    ] {
        let output = runpod.command(args, Some(KEY)).output().unwrap();
        assert_eq!(output.status.code(), Some(2), "{args:?}");
    }
    let output = runpod
        .command(&["instances", "list"], None)
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), "[]");
}

#[test]
fn a_pod_named_ggen_without_the_server_key_is_neither_listed_nor_stopped() {
    let runpod = Runpod::new(&[]);
    runpod.state.lock().unwrap().pods.push(Pod {
        json: json!({"id": "manual", "name": "ggen-dev", "image": "ggen", "env": {"GGEN_API_KEY": "own"},
            "gpu": {"id": "A"}, "status": "RUNNING", "createdAt": "2026-12-13T00:00:00Z"}),
        server: None,
    });
    assert_eq!(runpod.instances(&["list"]), json!([]));
    assert_eq!(runpod.instances(&["stop", "--force"]), json!([]));
    assert_eq!(runpod.pods().len(), 1);
}

#[test]
fn the_end_of_input_while_the_pod_starts_terminates_it() {
    let runpod = Runpod::new(&["A"]);
    runpod.state.lock().unwrap().starting = true;
    let mut session = runpod.session("eof", &["A"], Some(KEY));
    while session.next()["status"] != "starting" {}
    drop(session.stdin.take());
    assert_eq!(session.next()["error"]["code"], "PROVIDER_FAILED");
    session.child.wait().unwrap();
    assert!(runpod.pods().is_empty());
}

#[test]
fn a_closed_output_while_the_pod_starts_terminates_it() {
    let runpod = Runpod::new(&["A"]);
    runpod.state.lock().unwrap().starting = true;
    let mut child = runpod
        .command(
            &["session", "--runpod-name", "gone", "--runpod-gpu", "A"],
            Some(KEY),
        )
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    while !stdout
        .by_ref()
        .lines()
        .next()
        .unwrap()
        .unwrap()
        .contains("starting")
    {}
    let _stdin = child.stdin.take();
    drop(stdout);
    child.wait().unwrap();
    assert!(runpod.pods().is_empty());
}

#[test]
fn a_session_finds_the_pod_whose_creation_lost_its_answer() {
    for cut in [false, true] {
        let runpod = Runpod::new(&["A"]);
        {
            let mut state = runpod.state.lock().unwrap();
            state.lose_creation = !cut;
            state.cut_creation = cut;
        }
        let mut session = runpod.session("lost", &["A"], Some(KEY));
        session.ready();
        session.run("job", 1);
        session.until("job", "succeeded");
        assert_eq!(runpod.created().len(), 1);
        session.close();
        assert!(runpod.pods().is_empty());
    }
}

#[test]
fn a_session_that_cannot_terminate_its_pod_exits_with_1() {
    let runpod = Runpod::new(&["A"]);
    let mut session = runpod.session("kept", &["A"], Some(KEY));
    session.ready();
    runpod.state.lock().unwrap().undeletable = true;
    drop(session.stdin.take());
    assert_eq!(session.child.wait().unwrap().code(), Some(1));
    assert_eq!(runpod.pods().len(), 1);
}

#[test]
fn a_running_pod_with_jobs_or_without_answers_is_neither_replaced_nor_stopped() {
    let runpod = Runpod::new(&["A", "B"]);
    let mut busy = runpod.session("busy", &["A"], Some(KEY));
    busy.ready();
    busy.run("long", 5000);
    busy.until("long", "status");
    busy.kill();
    let message = startup_error(&runpod, "busy", &["B"]);
    assert!(message.to_string().contains("ggen-busy"), "{message}");

    let mut silent = runpod.session("silent", &["A"], Some(KEY));
    silent.ready();
    silent.kill();
    for pod in &mut runpod.state.lock().unwrap().pods {
        if pod.json["name"] == "ggen-silent" {
            let mut server = pod.server.take().unwrap();
            server.kill().unwrap();
            server.wait().unwrap();
        }
    }
    assert_eq!(runpod.instances(&["stop"]), json!([]));
    assert_eq!(runpod.pods().len(), 2);
    assert_eq!(
        runpod
            .instances(&["stop", "--force"])
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn a_session_creates_a_pod_when_the_one_of_its_name_is_stopping() {
    let runpod = Runpod::new(&["A"]);
    let mut first = runpod.session("again", &["A"], Some(KEY));
    first.ready();
    first.kill();
    expire_leases();
    let pod = runpod.pods().remove(0);
    let response = ureq::post(format!(
        "http://127.0.0.1:{}/v1/shutdown",
        pod["id"].as_str().unwrap()
    ))
    .header(
        "Authorization",
        format!("Bearer {}", pod["env"]["GGEN_API_KEY"].as_str().unwrap()),
    )
    .send_empty()
    .unwrap();
    assert_eq!(response.status(), 202);
    let mut second = runpod.session("again", &["A"], Some(KEY));
    assert!(second.ready().contains(&"creating".to_owned()));
    second.run("job", 1);
    second.until("job", "succeeded");
    assert_eq!(runpod.created().len(), 2);
    second.close();
}

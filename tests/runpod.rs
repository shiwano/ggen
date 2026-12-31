use ggen_fake_providers::{Fake, Options};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc,
    time::Duration,
};

mod support;
use support::assert_response;

const KEY: &str = "test-key";
const TIMEOUT: Duration = Duration::from_secs(20);

/// The fake Runpod, whose Pods are fake-engine servers on this machine.
struct Runpod(Fake);

impl Runpod {
    fn new(placeable: &[&str]) -> Self {
        let options = Options {
            ggen: env!("CARGO_BIN_EXE_ggen").into(),
            api_key: KEY.into(),
            lease_ttl: 1,
        };
        let fake = Fake::start("runpod", options).unwrap();
        fake.set(json!({"placeable": placeable}));
        Self(fake)
    }

    fn set(&self, switches: Value) {
        self.0.set(switches);
    }

    fn command(&self, args: &[&str], key: Option<&str>) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ggen"));
        command
            .args(args)
            .env_remove("HF_TOKEN")
            .env_remove("CIVITAI_TOKEN")
            .env_remove("RUNPOD_API_KEY")
            .env_remove("GGEN_API_KEY")
            .envs(self.0.env().iter().map(|(name, value)| (name, value)));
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
        self.0.instances()
    }

    fn created(&self) -> Vec<Value> {
        self.0.created()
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
            "inputs": {"prompt": "a teapot", "width": 256, "height": 256, "steps": steps}}});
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
    assert!(key.starts_with("ggen_") && key.len() == 69, "{key}");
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
    let token = [("HF_TOKEN", "new")];
    let mut fifth = runpod.session_with("t2", &["B"], Some(KEY), &[], &token);
    fifth.ready();
    assert_eq!(runpod.pods().len(), 1);
    let created = runpod.created();
    assert_eq!(created.len(), 4);
    assert_eq!(created[3]["env"]["HF_TOKEN"], "new");
    let mut sixth = runpod.session_with("t2", &["B"], Some(KEY), &[], &token);
    sixth.ready();
    assert_eq!(runpod.created().len(), 4);
    fifth.close();
    sixth.close();
    assert!(runpod.pods().is_empty());
}

#[test]
fn sessions_that_create_pods_of_the_same_name_at_once_keep_the_earliest() {
    let runpod = Runpod::new(&["A"]);
    runpod.set(json!({"twin": "A"}));
    let mut session = runpod.session("twin", &["A"], Some(KEY));
    session.ready();
    let pods = runpod.pods();
    assert_eq!(pods.len(), 1);
    assert_eq!(pods[0]["createdAt"], "2026-12-12T00:00:00Z");
    session.run("job", 1);
    session.until("job", "succeeded");
    session.close();
    assert!(runpod.pods().is_empty());

    runpod.set(json!({"twin": "B"}));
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
fn sessions_of_the_same_name_started_at_once_settle_on_one_pod() {
    let runpod = Runpod::new(&["A"]);
    runpod.set(json!({"listedAfter": 2}));
    let mut sessions = [
        runpod.session("race", &["A"], Some(KEY)),
        runpod.session("race", &["A"], Some(KEY)),
    ];
    for session in &sessions {
        session.ready();
    }
    assert_eq!(runpod.created().len(), 2);
    let pods = runpod.pods();
    assert_eq!(pods.len(), 1);
    assert_eq!(pods[0]["createdAt"], "2026-12-13T00:00:00.85Z");
    for (i, session) in sessions.iter_mut().enumerate() {
        let id = format!("job{i}");
        session.run(&id, 1);
        session.until(&id, "succeeded");
    }
    sessions[0].close();
    assert_eq!(runpod.pods().len(), 1);
    sessions[1].close();
    assert!(runpod.pods().is_empty());
}

#[test]
fn a_job_waits_out_empty_404s_of_the_pods_proxy() {
    let runpod = Runpod::new(&["A"]);
    runpod.set(json!({"missingJobs": 3}));
    let mut session = runpod.session("missing", &["A"], Some(KEY));
    session.ready();
    session.run("job", 1);
    session.until("job", "succeeded");
    session.close();
    assert!(runpod.pods().is_empty());
}

#[test]
fn a_job_fails_once_its_pod_is_gone() {
    let runpod = Runpod::new(&["A"]);
    let mut session = runpod.session("gone", &["A"], Some(KEY));
    session.ready();
    session.run("long", 1000);
    session.until("long", "status");
    let api = &runpod.0.env()[0].1;
    let id = runpod.pods()[0]["id"].as_str().unwrap().to_owned();
    ureq::delete(format!("{api}/pods/{id}"))
        .header("Authorization", format!("Bearer {KEY}"))
        .call()
        .unwrap();
    let failed = loop {
        let message = session.next();
        if message["type"] == "failed" {
            break message;
        }
    };
    assert_eq!(failed["error"]["code"], "PROVIDER_FAILED", "{failed}");
    assert!(failed.to_string().contains("gone"), "{failed}");
    session.close();
}

#[test]
fn closing_a_session_with_a_running_job_cancels_it_and_terminates_the_pod() {
    let runpod = Runpod::new(&["A"]);
    let mut session = runpod.session("cancel", &["A"], Some(KEY));
    session.ready();
    session.run("long", 1000);
    session.until("long", "status");
    session.close();
    assert!(runpod.pods().is_empty());
}

#[test]
fn a_starting_pod_is_stopped_only_when_forced() {
    let runpod = Runpod::new(&["A"]);
    runpod.set(json!({"starting": true}));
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
    busy.run("long", 1000);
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
    runpod.set(json!({"broke": true}));
    assert!(
        startup_error(&runpod, "e", &["A"])
            .to_string()
            .contains("balance")
    );
    runpod.set(json!({"brokenList": true}));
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
fn a_pod_named_ggen_without_ggen_tokens_is_neither_listed_nor_stopped() {
    let runpod = Runpod::new(&[]);
    runpod.0.insert(
        json!({"id": "manual", "name": "ggen-dev", "image": "ggen", "env": {"GGEN_API_KEY": "own"},
            "gpu": {"id": "A"}, "status": "RUNNING", "createdAt": "2026-12-13T00:00:00Z"}),
    );
    assert_eq!(runpod.instances(&["list"]), json!([]));
    assert_eq!(runpod.instances(&["stop", "--force"]), json!([]));
    assert_eq!(runpod.pods().len(), 1);
}

#[test]
fn pods_are_listed_over_every_page() {
    let runpod = Runpod::new(&[]);
    runpod.set(json!({"pageSize": 2}));
    let names: Vec<_> = (0..5).map(|i| format!("p{i}")).collect();
    for name in &names {
        runpod.0.insert(
            json!({"id": name, "name": format!("ggen-{name}"), "image": "ggen",
                "env": {"GGEN_API_KEY": "key", "GGEN_TOKENS": "digest"},
                "gpu": {"id": "A"}, "status": "EXITED", "createdAt": "2026-12-13T00:00:00Z"}),
        );
    }
    let listed = runpod.instances(&["list"]);
    let listed: Vec<_> = listed
        .as_array()
        .unwrap()
        .iter()
        .map(|pod| pod["name"].as_str().unwrap())
        .collect();
    assert_eq!(listed, names);
}

#[test]
fn the_end_of_input_while_the_pod_starts_terminates_it() {
    let runpod = Runpod::new(&["A"]);
    runpod.set(json!({"starting": true}));
    let mut session = runpod.session("eof", &["A"], Some(KEY));
    while session.next()["status"] != "starting" {}
    for i in 0..8 {
        session.run(&format!("job-{i}"), 1);
        std::thread::sleep(Duration::from_millis(20));
    }
    drop(session.stdin.take());
    assert_eq!(session.next()["error"]["code"], "PROVIDER_FAILED");
    session.child.wait().unwrap();
    assert!(runpod.pods().is_empty());
}

#[test]
fn a_closed_output_while_the_pod_starts_terminates_it() {
    let runpod = Runpod::new(&["A"]);
    runpod.set(json!({"starting": true}));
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
        runpod.set(json!({"loseCreation": !cut, "cutCreation": cut}));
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
    runpod.set(json!({"undeletable": true}));
    drop(session.stdin.take());
    assert_eq!(session.child.wait().unwrap().code(), Some(1));
    assert_eq!(runpod.pods().len(), 1);
}

#[test]
fn a_running_pod_with_jobs_or_without_answers_is_neither_replaced_nor_stopped() {
    let runpod = Runpod::new(&["A", "B"]);
    let mut busy = runpod.session("busy", &["A"], Some(KEY));
    busy.ready();
    busy.run("long", 1000);
    busy.until("long", "status");
    busy.kill();
    let message = startup_error(&runpod, "busy", &["B"]);
    assert!(message.to_string().contains("ggen-busy"), "{message}");

    let mut silent = runpod.session("silent", &["A"], Some(KEY));
    silent.ready();
    silent.kill();
    for pod in runpod.pods() {
        if pod["name"] == "ggen-silent" {
            runpod.0.silence(pod["id"].as_str().unwrap());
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

#[test]
fn a_session_given_ggen_api_key_starts_its_pod_with_it_and_lists_its_url() {
    let runpod = Runpod::new(&["A"]);
    let server_key = [("GGEN_API_KEY", "server-key")];
    let mut owner = runpod.session_with("keyed", &["A"], Some(KEY), &[], &server_key);
    owner.ready();
    owner.run("first", 1);
    owner.until("first", "succeeded");
    assert_eq!(runpod.created()[0]["env"]["GGEN_API_KEY"], "server-key");
    let listed = runpod.instances(&["list"]);
    let id = runpod.pods()[0]["id"].as_str().unwrap().to_owned();
    let url = format!("http://127.0.0.1:{id}");
    assert_eq!(listed[0]["url"], url);
    let mut child = runpod
        .command(&["session", "--url", &url], None)
        .env("GGEN_API_KEY", "server-key")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut stdin = child.stdin.take().unwrap();
    let request = json!({"type": "submit", "id": "relayed", "request": {"kind": "krea2/image.generate",
        "inputs": {"prompt": "a teapot", "width": 256, "height": 256, "steps": 1}}});
    writeln!(stdin, "{request}").unwrap();
    loop {
        let message: Value = serde_json::from_str(&stdout.next().unwrap().unwrap()).unwrap();
        assert_ne!(message["type"], "failed", "{message}");
        if message["type"] == "succeeded" {
            break;
        }
    }
    drop(stdin);
    child.wait().unwrap();
    let mut keyless = runpod.session("keyed", &["A"], Some(KEY));
    assert!(!keyless.ready().contains(&"creating".to_owned()));
    keyless.close();
    owner.close();
    assert!(runpod.pods().is_empty());
}

#[test]
fn a_session_given_another_ggen_api_key_replaces_the_pod_unless_in_use() {
    let runpod = Runpod::new(&["A"]);
    let mut first = runpod.session("rotated", &["A"], Some(KEY));
    first.ready();
    let old = runpod.created()[0]["env"]["GGEN_API_KEY"].clone();
    assert!(old.as_str().unwrap().starts_with("ggen_"), "{old}");
    let new_key = [("GGEN_API_KEY", "new-key")];
    let session = runpod.session_with("rotated", &["A"], Some(KEY), &[], &new_key);
    let message = loop {
        let message = session.next();
        if message["type"] == "error" {
            break message;
        }
    };
    assert!(message.to_string().contains("in use"), "{message}");
    first.kill();
    expire_leases();
    let mut second = runpod.session_with("rotated", &["A"], Some(KEY), &[], &new_key);
    assert!(second.ready().contains(&"creating".to_owned()));
    let pods = runpod.pods();
    assert_eq!(pods.len(), 1);
    assert_eq!(pods[0]["env"]["GGEN_API_KEY"], "new-key");
    second.close();
}

#[test]
fn pods_started_without_ggen_api_key_get_keys_of_their_own() {
    let runpod = Runpod::new(&["A"]);
    let mut first = runpod.session("one", &["A"], Some(KEY));
    first.ready();
    let mut second = runpod.session("two", &["A"], Some(KEY));
    second.ready();
    let created = runpod.created();
    assert_ne!(
        created[0]["env"]["GGEN_API_KEY"],
        created[1]["env"]["GGEN_API_KEY"]
    );
    first.close();
    second.close();
}

#[test]
fn a_ggen_api_key_unfit_for_a_bearer_token_fails_before_a_pod_is_created() {
    let runpod = Runpod::new(&["A"]);
    let session = runpod.session_with("bad", &["A"], Some(KEY), &[], &[("GGEN_API_KEY", "a b")]);
    let message = session.next();
    assert_eq!(message["error"]["code"], "INPUT_INVALID", "{message}");
    assert!(runpod.created().is_empty());
}

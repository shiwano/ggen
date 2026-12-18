mod support;

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ggen_rs::{Builder, Code, Error, GGen, Instance, Raw, Runpod};
use serde_json::{Map, Value, json};
use support::{Dirs, code, contains, view};
use tokio::sync::MutexGuard;

const KEY: &str = "conformance-key";

/// Held by each test that starts a fake for as long as the fake runs. The fake's variables go into
/// this process's environment, which the sessions inherit, so only one fake can run at a time;
/// and `set_var` then runs while every other thread of this test binary either waits for this
/// lock or reads the environment only through `std`, which synchronizes with `set_var`.
static FAKE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// A `ggen-fake-provider runpod` that `ggen` is pointed at until it is dropped.
struct Fake {
    child: Child,
    control: String,
}

impl Fake {
    fn start(_held: &MutexGuard<'_, ()>) -> Self {
        let exe = support::root().join("target/debug").join(if cfg!(windows) {
            "ggen-fake-provider.exe"
        } else {
            "ggen-fake-provider"
        });
        let mut child = Command::new(exe)
            .arg("runpod")
            .arg("--ggen")
            .arg(support::test_binary())
            .args(["--api-key", KEY, "--lease-ttl", "1"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut line = String::new();
        BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        let started: Value = serde_json::from_str(&line).unwrap();
        let env = started["env"].as_object().unwrap().iter();
        for (name, value) in env.map(|(n, v)| (n.as_str(), v.as_str().unwrap())) {
            // SAFETY: `_held` is `FAKE`'s guard; see `FAKE`.
            unsafe { std::env::set_var(name, value) };
        }
        // SAFETY: as above.
        unsafe { std::env::set_var("RUNPOD_API_KEY", KEY) };
        Self {
            child,
            control: started["control"].as_str().unwrap().into(),
        }
    }

    async fn call(&self, method: &'static str, path: &str, body: Option<Value>) -> Value {
        let url = format!("{}/{path}", self.control);
        tokio::task::spawn_blocking(move || {
            let mut response = match body {
                Some(body) => ureq::patch(&url).send(body.to_string()),
                None if method == "GET" => ureq::get(&url).call(),
                None => panic!("{method} without a body"),
            }
            .unwrap_or_else(|e| panic!("{method} {url}: {e}"));
            serde_json::from_str(&response.body_mut().read_to_string().unwrap()).unwrap()
        })
        .await
        .unwrap()
    }

    async fn pods(&self) -> Vec<Value> {
        self.call("GET", "instances", None)
            .await
            .as_array()
            .unwrap()
            .clone()
    }
}

impl Drop for Fake {
    fn drop(&mut self) {
        drop(self.child.stdin.take());
        let _ = self.child.wait();
    }
}

fn instance(i: &Instance) -> Value {
    json!({
        "provider": i.provider, "id": i.id, "name": i.name, "gpu": i.gpu, "status": i.status,
        "createdAt": i.created_at, "url": i.url, "jobs": i.jobs,
    })
}

fn contains_all(failures: &mut Vec<String>, path: &str, actual: &[Value], expected: &Value) {
    let expected = expected.as_array().unwrap();
    if actual.len() != expected.len() {
        return failures.push(format!("{path}: want {expected:?}, got {actual:?}"));
    }
    for (i, (actual, expected)) in actual.iter().zip(expected).enumerate() {
        contains(failures, &format!("{path}[{i}]"), actual, expected);
    }
}

fn string(value: &Value) -> Option<String> {
    value.as_str().map(Into::into)
}

/// What a step gave that `expect` checks.
#[derive(Default)]
struct Done {
    provision: Option<Vec<String>>,
    outputs: Option<Value>,
    instances: Option<Vec<Value>>,
}

async fn step(
    s: &Value,
    sessions: &mut Vec<GGen>,
    fake: &Fake,
    bin: &std::path::Path,
) -> Result<Done, Error> {
    let api_key = |action: &Value| {
        let runpod = Runpod::default();
        let runpod = match string(&action["apiKey"]) {
            Some(key) => runpod.api_key(key),
            None => runpod,
        };
        GGen::builder().binary_dir(bin).runpod(runpod)
    };
    if s["fake"].is_object() {
        fake.call("PATCH", "state", Some(s["fake"].clone())).await;
        return Ok(Done::default());
    }
    if let Some(open) = s["open"].as_object() {
        let gpus: Vec<String> = match &open["gpu"] {
            Value::Array(gpus) => gpus.iter().map(|g| string(g).unwrap()).collect(),
            gpu => vec![string(gpu).unwrap()],
        };
        let mut runpod = Runpod::new(gpus);
        if let Some(name) = open.get("name").and_then(string) {
            runpod = runpod.name(name);
        }
        if let Some(gb) = open.get("containerDisk").and_then(Value::as_u64) {
            runpod = runpod.container_disk(gb as u32);
        }
        if let Some(seconds) = open.get("unusedTimeout").and_then(Value::as_u64) {
            runpod = runpod.unused_timeout(seconds as u32);
        }
        if let Some(key) = open.get("apiKey").and_then(string) {
            runpod = runpod.api_key(key);
        }
        let seen = Arc::new(Mutex::new(Vec::<String>::new()));
        let mut builder = GGen::builder()
            .binary_dir(bin)
            .runpod(runpod)
            .on_provision({
                let seen = seen.clone();
                move |p| {
                    let mut seen = seen.lock().unwrap();
                    if seen.last() != Some(&p.status) {
                        seen.push(p.status.clone());
                    }
                }
            });
        if let Some(token) = open.get("hfToken").and_then(string) {
            builder = builder.hf_token(token);
        }
        if let Some(token) = open.get("civitaiToken").and_then(string) {
            builder = builder.civitai_token(token);
        }
        if let Some(key) = open.get("ggenApiKey").and_then(string) {
            builder = builder.api_key(key);
        }
        sessions.push(builder.open().await?);
        let provision = seen.lock().unwrap().clone();
        return Ok(Done {
            provision: Some(provision),
            ..Done::default()
        });
    }
    if let Some(connect) = s["connect"].as_object() {
        let name = string(&connect["name"]).unwrap();
        let instances = GGen::builder()
            .binary_dir(bin)
            .runpod(Runpod::default())
            .instances()
            .await?;
        let instance = instances
            .into_iter()
            .find(|i| i.name == name)
            .unwrap_or_else(|| panic!("no instance named {name}"));
        let mut builder = GGen::builder().binary_dir(bin).url(instance.url);
        if let Some(key) = connect.get("ggenApiKey").and_then(string) {
            builder = builder.api_key(key);
        }
        sessions.push(builder.open().await?);
        return Ok(Done::default());
    }
    if let Some(generate) = s["generate"].as_object() {
        let raw = Raw {
            kind: string(&generate["kind"]).unwrap(),
            inputs: generate["inputs"].as_object().cloned().unwrap_or_default(),
            params: Map::new(),
            formats: None,
            components: None,
        };
        let result = sessions.last().unwrap().generate(raw).await?;
        let outputs = result
            .outputs
            .iter()
            .map(|(name, output)| (name.clone(), view(output)))
            .collect::<Map<_, _>>();
        return Ok(Done {
            outputs: Some(outputs.into()),
            ..Done::default()
        });
    }
    if s["close"].is_object() {
        sessions.pop().unwrap().close().await;
        return Ok(Done::default());
    }
    if s["instances"].is_object() {
        let listed = api_key(&s["instances"]).instances().await?;
        return Ok(Done {
            instances: Some(listed.iter().map(instance).collect()),
            ..Done::default()
        });
    }
    if let Some(stop) = s["stop"].as_object() {
        let names: Vec<String> = stop
            .get("names")
            .and_then(Value::as_array)
            .map(|names| names.iter().filter_map(string).collect())
            .unwrap_or_default();
        let force = stop.get("force") == Some(&json!(true));
        let stopped = api_key(&s["stop"]).stop_instances(names, force).await?;
        return Ok(Done {
            instances: Some(stopped.iter().map(instance).collect()),
            ..Done::default()
        });
    }
    panic!("no action in {s}");
}

async fn run_case(case: &Value, fake: &Fake, bin: &std::path::Path) -> Vec<String> {
    let mut sessions = Vec::new();
    let mut failures = Vec::new();
    for (i, s) in case["steps"].as_array().unwrap().iter().enumerate() {
        let at = format!("step {i}");
        let expect = &s["expect"];
        let done = match (
            step(s, &mut sessions, fake, bin).await,
            expect["error"].as_object(),
        ) {
            (Ok(done), None) => done,
            (Ok(_), Some(_)) => {
                failures.push(format!("{at}: want a failure"));
                break;
            }
            (Err(e), None) => {
                failures.push(format!("{at}: {e}"));
                break;
            }
            (Err(e), Some(want)) => {
                if want["code"] != e.code.as_str() {
                    failures.push(format!("{at}: want {}, got {e}", want["code"]));
                }
                if let Some(pattern) = want.get("message").and_then(Value::as_str)
                    && !regex::Regex::new(pattern).unwrap().is_match(&e.message)
                {
                    failures.push(format!("{at}: message {e} does not match {pattern}"));
                }
                Done::default()
            }
        };
        if let Some(want) = expect.get("provision") {
            let got = json!(done.provision);
            if got != *want {
                failures.push(format!("{at}.provision: want {want}, got {got}"));
            }
        }
        if let Some(want) = expect.get("outputs") {
            let got = done.outputs.clone().unwrap_or_default();
            contains(&mut failures, &format!("{at}.outputs"), &got, want);
        }
        for key in ["instances", "stopped"] {
            if let Some(want) = expect.get(key) {
                let got = done.instances.clone().unwrap_or_default();
                contains_all(&mut failures, &format!("{at}.{key}"), &got, want);
            }
        }
        if let Some(want) = expect.get("created") {
            let created = fake.call("GET", "created", None).await;
            let created = created.as_array().unwrap();
            contains_all(&mut failures, &format!("{at}.created"), created, want);
        }
        if let Some(want) = expect.get("pods") {
            contains_all(
                &mut failures,
                &format!("{at}.pods"),
                &fake.pods().await,
                want,
            );
        }
    }
    for ggen in sessions.into_iter().rev() {
        ggen.close().await;
    }
    failures
}

#[tokio::test(flavor = "multi_thread")]
async fn conformance() {
    let file: Value = serde_json::from_slice(
        &std::fs::read(support::root().join("tests/conformance/runpod.json")).unwrap(),
    )
    .unwrap();
    let mut dirs = Dirs::default();
    let bin = dirs.binary_dir();
    let mut failures = Vec::new();
    for case in file["cases"].as_array().unwrap() {
        let held = FAKE.lock().await;
        let fake = Fake::start(&held);
        let name = case["name"].as_str().unwrap();
        for failure in run_case(case, &fake, &bin).await {
            failures.push(format!("{name}: {failure}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn the_pod_of_a_session_that_exits_unexpectedly_stops_once_its_lease_expires() {
    let held = FAKE.lock().await;
    let fake = Fake::start(&held);
    let mut dirs = Dirs::default();
    let bin = dirs.binary_dir();
    fake.call("PATCH", "state", Some(json!({ "placeable": ["A"] })))
        .await;
    let ggen = GGen::builder()
        .binary_dir(&bin)
        .runpod(Runpod::new(["A"]).name("crash"))
        .open()
        .await
        .unwrap();
    let killed = Command::new("kill")
        .args(["-9", &ggen.pid().unwrap().to_string()])
        .status()
        .unwrap();
    assert!(killed.success());
    ggen.close().await;
    assert_eq!(fake.pods().await.len(), 1);
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let stopped = GGen::builder()
        .binary_dir(&bin)
        .stop_instances(["crash"], false)
        .await
        .unwrap();
    assert_eq!(stopped.len(), 1, "{stopped:?}");
    assert_eq!(stopped[0].name, "crash");
    assert_eq!(fake.pods().await, Vec::<Value>::new());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_panicking_on_provision_fails_open_and_the_pod_is_stopped() {
    let held = FAKE.lock().await;
    let fake = Fake::start(&held);
    let mut dirs = Dirs::default();
    fake.call("PATCH", "state", Some(json!({ "placeable": ["A"] })))
        .await;
    let open = GGen::builder()
        .binary_dir(dirs.binary_dir())
        .runpod(Runpod::new(["A"]))
        .on_provision(|_| panic!("from on_provision"))
        .open();
    assert!(tokio::spawn(open).await.unwrap_err().is_panic());
    let mut created = false;
    for _ in 0..100 {
        created = created || fake.call("GET", "created", None).await != json!([]);
        if created && fake.pods().await.is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(created);
    assert_eq!(fake.pods().await, Vec::<Value>::new());
}

#[tokio::test(flavor = "multi_thread")]
async fn options_of_another_mode_or_out_of_range_are_input_invalid_on_their_field() {
    let mut dirs = Dirs::default();
    let a = || Runpod::new(["A"]);
    let base = GGen::builder().binary_dir(dirs.binary_dir());
    let model_dir = dirs.new_dir();
    let invalid: Vec<(Builder, &str)> = vec![
        (base.clone().runpod(a()).model_dir(model_dir), "modelDir"),
        (base.clone().runpod(a()).url("http://x"), "url"),
        (base.clone().runpod(a().name("Bad")), "runpod.name"),
        (
            base.clone().runpod(Runpod::new(Vec::<String>::new())),
            "runpod.gpu",
        ),
        (base.clone().runpod(Runpod::new([""])), "runpod.gpu"),
        (
            base.clone().runpod(a().container_disk(0)),
            "runpod.containerDisk",
        ),
        (
            base.clone().runpod(a().unused_timeout(59)),
            "runpod.unusedTimeout",
        ),
        (base.clone().on_provision(|_| {}), "onProvision"),
        (
            base.clone().url("http://x").on_provision(|_| {}),
            "onProvision",
        ),
    ];
    for (builder, field) in invalid {
        let e = code(builder.open().await, Code::InputInvalid);
        assert_eq!(e.field.as_deref(), Some(field), "{e}");
    }
    for builder in [base.clone().runpod(a()), base.clone().on_provision(|_| {})] {
        code(builder.serve().await, Code::InputInvalid);
    }
    let e = code(
        base.stop_instances(["ok", "Bad"], false).await,
        Code::InputInvalid,
    );
    assert_eq!(e.field.as_deref(), Some("names"));
}

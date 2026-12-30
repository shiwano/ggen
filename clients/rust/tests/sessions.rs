mod support;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ggen_rs::{Backend, Builder, Code, Error, GGen, Job, Raw, RawResult, Server};
use serde_json::{Map, Value};
use support::{Dirs, check_outputs, files};
use tokio::sync::Notify;
use tokio::task::JoinHandle;

struct State {
    bin: PathBuf,
    dir: PathBuf,
    sessions: Vec<Arc<GGen>>,
    servers: Vec<Server>,
    started: Option<JoinHandle<Result<RawResult, Error>>>,
}

fn substitute(value: &Value, dir: &str, url: &str) -> Value {
    match value {
        Value::String(text) => text.replace("{dir}", dir).replace("{url}", url).into(),
        Value::Array(items) => items.iter().map(|v| substitute(v, dir, url)).collect(),
        Value::Object(object) => match object.get("$repeat").and_then(Value::as_u64) {
            Some(n) => "a".repeat(n as usize).into(),
            None => object
                .iter()
                .map(|(k, v)| (k.clone(), substitute(v, dir, url)))
                .collect::<Map<_, _>>()
                .into(),
        },
        value => value.clone(),
    }
}

fn job<'a>(ggen: &'a GGen, spec: &Value) -> Job<'a, Raw> {
    ggen.run(Raw {
        kind: spec["kind"].as_str().unwrap().into(),
        inputs: spec["inputs"].as_object().unwrap().clone(),
        formats: None,
        components: spec["components"].as_object().cloned(),
    })
    .id(spec["id"].as_str().unwrap_or_default())
}

fn model_dirs(builder: Builder, spec: &Value) -> Builder {
    let dirs = spec["modelDir"].as_array().into_iter().flatten();
    dirs.fold(builder, |b, dir| b.model_dir(dir.as_str().unwrap()))
}

#[cfg(unix)]
async fn kill(pid: u32) {
    let kill = |signal: &str| {
        std::process::Command::new("kill")
            .args([signal, &pid.to_string()])
            .stderr(std::process::Stdio::null())
            .status()
            .unwrap()
            .success()
    };
    assert!(kill("-9"));
    while kill("-0") {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[cfg(windows)]
async fn kill(pid: u32) {
    let killed = std::process::Command::new("taskkill")
        .args(["/F", "/PID", &pid.to_string()])
        .status()
        .unwrap();
    assert!(killed.success());
}

impl State {
    fn local(&self, spec: &Value) -> Builder {
        let builder = GGen::builder()
            .binary_dir(&self.bin)
            .backend(Backend::Cpu)
            .engine("fake");
        if spec["modelDir"].is_array() {
            model_dirs(builder, spec)
        } else {
            builder.model_dir(self.dir.join("models"))
        }
    }

    async fn act(&mut self, step: &Value) -> Result<Option<RawResult>, Error> {
        if let Some(files) = step["write"].as_object() {
            for (name, text) in files {
                let path = self.dir.join(name);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, text.as_str().unwrap()).unwrap();
            }
        } else if let Some(spec) = step.get("serve") {
            let mut builder = self.local(spec);
            if let Some(host) = spec["host"].as_str() {
                builder = builder.host(host);
            }
            if let Some(key) = spec["apiKey"].as_str() {
                builder = builder.api_key(key);
            }
            self.servers.push(builder.serve().await?);
        } else if let Some(spec) = step.get("open") {
            let mut builder = match spec["url"].as_str() {
                Some(url) => model_dirs(GGen::builder().binary_dir(&self.bin).url(url), spec),
                None => self.local(spec),
            };
            if let Some(device) = spec["device"].as_u64() {
                builder = builder.device(device as u32);
            }
            if let Some(seconds) = spec["outputTtl"].as_u64() {
                builder = builder.output_ttl(seconds);
            }
            if let Some(key) = spec["apiKey"].as_str() {
                builder = builder.api_key(key);
            }
            self.sessions.push(Arc::new(builder.open().await?));
        } else if let Some(spec) = step.get("run") {
            return job(self.sessions.last().unwrap(), spec).await.map(Some);
        } else if let Some(spec) = step.get("start") {
            let (ggen, spec) = (self.sessions.last().unwrap().clone(), spec.clone());
            let running = Arc::new(Notify::new());
            let progressed = running.clone();
            let mut started = tokio::spawn(async move {
                job(&ggen, &spec)
                    .on_progress(move |p| {
                        if p.fraction.is_some() {
                            progressed.notify_one();
                        }
                    })
                    .await
            });
            tokio::select! {
                () = running.notified() => {}
                ended = &mut started => panic!("the job ended: {ended:?}"),
            }
            self.started = Some(started);
        } else if step.get("cancel").is_some() {
            let started = self.started.take().unwrap();
            started.abort();
            assert!(started.await.unwrap_err().is_cancelled());
        } else if let Some(process) = step["kill"].as_str() {
            let pid = match process {
                "server" => self.servers.last().unwrap().pid(),
                _ => self.sessions.last().unwrap().pid(),
            };
            kill(pid.unwrap()).await;
        } else if step.get("close").is_some() {
            self.sessions.pop().unwrap().close().await;
        } else if step.get("closeServer").is_some() {
            self.servers.last().unwrap().close().await;
        } else if step.get("waitServer").is_some() {
            self.servers.last().unwrap().wait().await?;
        } else {
            panic!("no action in {step}");
        }
        Ok(None)
    }

    async fn check(&mut self, step: &Value) -> Result<(), String> {
        let expect = &step["expect"];
        let outcome = self.act(step).await;
        if expect["cancelled"] == true {
            return match outcome {
                Err(e) if e.code == Code::Cancelled => Ok(()),
                other => Err(format!("want a cancellation, got {other:?}")),
            };
        }
        let result = match (outcome, expect.get("error")) {
            (Ok(result), None) => result,
            (Ok(_), Some(want)) => return Err(format!("want {want}, got success")),
            (Err(e), None) => return Err(e.to_string()),
            (Err(e), Some(want)) => {
                if want["code"] != e.code.as_str() {
                    return Err(format!("code: want {}, got {e}", want["code"]));
                }
                if let Some(field) = want["field"].as_str()
                    && e.field.as_deref() != Some(field)
                {
                    return Err(format!("field: want {field}, got {:?}", e.field));
                }
                let stderr = e.stderr.unwrap_or_default();
                if let Some(pattern) = want["stderr"].as_str()
                    && !regex::Regex::new(pattern).unwrap().is_match(&stderr)
                {
                    return Err(format!("stderr {stderr:?} does not match {pattern:?}"));
                }
                return Ok(());
            }
        };
        if let Some(pattern) = expect["url"].as_str() {
            let url = self.servers.last().unwrap().url();
            if !regex::Regex::new(pattern).unwrap().is_match(url) {
                return Err(format!("url {url} does not match {pattern:?}"));
            }
        }
        if let Some(outputs) = expect["outputs"].as_object() {
            let mut failures = Vec::new();
            check_outputs(&mut failures, result.as_ref().unwrap(), outputs).await;
            if !failures.is_empty() {
                return Err(failures.join("; "));
            }
        }
        if expect["expires"] == true {
            let deadline = Instant::now() + Duration::from_secs(30);
            for file in result.unwrap().outputs.values().flat_map(files) {
                let path = file.path().unwrap();
                while path.exists() {
                    if Instant::now() > deadline {
                        return Err(format!("{} outlived outputTtl", path.display()));
                    }
                    tokio::time::sleep(Duration::from_millis(50)).await;
                }
            }
        }
        Ok(())
    }
}

async fn run_case(case: &Value, bin: &Path, dir: PathBuf) -> Result<(), String> {
    let text = dir.to_string_lossy().into_owned();
    let mut state = State {
        bin: bin.into(),
        dir,
        sessions: Vec::new(),
        servers: Vec::new(),
        started: None,
    };
    let mut outcome = Ok(());
    for (i, step) in case["steps"].as_array().unwrap().iter().enumerate() {
        let url = state.servers.last().map_or("", Server::url);
        let step = substitute(step, &text, url);
        outcome = state
            .check(&step)
            .await
            .map_err(|failure| format!("{}: step {i}: {failure}", case["name"]));
        if outcome.is_err() {
            break;
        }
    }
    for ggen in state.sessions.iter().rev() {
        ggen.close().await;
    }
    for server in state.servers.iter().rev() {
        server.close().await;
    }
    outcome
}

#[tokio::test(flavor = "multi_thread")]
async fn sessions() {
    let file: Value = serde_json::from_slice(
        &std::fs::read(support::root().join("tests/conformance/sessions.json")).unwrap(),
    )
    .unwrap();
    let mut dirs = Dirs::default();
    let bin = dirs.binary_dir();
    let runs: Vec<_> = file["cases"]
        .as_array()
        .unwrap()
        .iter()
        .cloned()
        .map(|case| {
            let (bin, dir) = (bin.clone(), dirs.new_dir());
            tokio::spawn(async move { run_case(&case, &bin, dir).await })
        })
        .collect();
    let mut failures = Vec::new();
    for run in runs {
        if let Err(failure) = run.await.unwrap() {
            failures.push(failure);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

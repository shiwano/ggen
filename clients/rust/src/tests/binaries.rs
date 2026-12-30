//! Runs `tests/conformance/binaries.json` against the binary resolution.

use std::any::Any;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::binary::{DownloadProgress, default_binary_dir, executable, hex, platform};
use crate::resolver::{BinaryOptions, Resolved, list_devices, resolve_binary};
use crate::{Backend, Device, Error, GGen, Platform, Raw, Runner, SERVER_VERSION};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A binaryDir whose cpu backend links to the binary under test.
fn runner_dir() -> tempfile::TempDir {
    let binary = match std::env::var_os("GGEN_BIN") {
        Some(bin) if !bin.is_empty() => PathBuf::from(bin),
        _ => root()
            .join("target/debug")
            .join(if cfg!(windows) { "ggen.exe" } else { "ggen" }),
    };
    let dir = tempfile::TempDir::new().unwrap();
    let exe = executable(
        &dir.path().join(SERVER_VERSION),
        platform().unwrap(),
        Backend::Cpu,
    );
    std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&binary, &exe).unwrap();
    #[cfg(windows)]
    std::fs::copy(&binary, &exe).unwrap();
    dir
}

#[derive(Default)]
struct State {
    manifest: Option<(u16, Vec<u8>)>,
    requests: Vec<String>,
}

/// The release server of the cases.
struct Release {
    url: String,
    files: Arc<BTreeMap<String, Vec<u8>>>,
    state: Arc<Mutex<State>>,
}

impl Release {
    fn start(files: Arc<BTreeMap<String, Vec<u8>>>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let state = Arc::new(Mutex::new(State::default()));
        let (served, shared) = (files.clone(), state.clone());
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { return };
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut line = String::new();
                if reader.read_line(&mut line).is_err() {
                    continue;
                }
                loop {
                    let mut header = String::new();
                    if reader.read_line(&mut header).unwrap_or(0) <= 2 {
                        break;
                    }
                }
                let path = line.split(' ').nth(1).unwrap_or_default().to_owned();
                if let Some(name) = path.strip_prefix("/stalled/") {
                    let body = &served[&format!("/archives/{name}")];
                    let head = format!(
                        "HTTP/1.1 200 Status\r\nContent-Length: {}\r\n\r\n",
                        body.len()
                    );
                    let _ = stream.write_all(head.as_bytes());
                    let _ = stream.write_all(&body[..body.len() / 2]);
                    let _ = reader.read(&mut [0]);
                    continue;
                }
                let (status, body) = {
                    let mut state = shared.lock().unwrap();
                    state.requests.push(path.clone());
                    if path == format!("/v{SERVER_VERSION}/manifest.json") {
                        state.manifest.clone().unwrap_or((404, Vec::new()))
                    } else if let Some(code) = path.strip_prefix("/status/") {
                        (code.parse().unwrap(), Vec::new())
                    } else if let Some(file) = served.get(&path) {
                        (200, file.clone())
                    } else {
                        (404, Vec::new())
                    }
                };
                let head = format!(
                    "HTTP/1.1 {status} Status\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.write_all(&body);
            }
        });
        Self { url, files, state }
    }

    fn entry(&self, spec: &Value, path: impl Fn(&str) -> String) -> Value {
        if let Some(status) = spec["status"].as_u64() {
            return json!({
                "url": format!("{}/status/{status}", self.url),
                "sha256": "0".repeat(64),
                "size": 1,
            });
        }
        let stalled = spec["stalled"].as_str();
        let name = spec
            .as_str()
            .or(stalled)
            .or_else(|| spec["archive"].as_str())
            .unwrap();
        let body = &self.files[&path(name)];
        let digest = spec["sha256"]
            .as_str()
            .map_or_else(|| hex(&Sha256::digest(body)), str::to_owned);
        let served = match stalled {
            Some(name) => format!("/stalled/{name}.zip"),
            None => path(name),
        };
        json!({ "url": self.url.clone() + &served, "sha256": digest, "size": body.len() })
    }

    fn manifest(&self, spec: &Value, platform: &str) -> Value {
        let archives: serde_json::Map<String, Value> = spec["archives"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(backend, archive)| {
                (
                    format!("{platform}-{backend}"),
                    self.entry(archive, |name| format!("/archives/{name}.zip")),
                )
            })
            .collect();
        let mut manifest = json!({
            "version": spec["version"].as_str().unwrap_or(SERVER_VERSION),
            "archives": archives,
        });
        if spec["probe"].is_string() {
            manifest["probes"] = json!({
                platform: self.entry(&spec["probe"], |name| format!("/binaries/{name}")),
            });
        }
        manifest
    }
}

fn shell_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

fn script(binary: &Value) -> Vec<u8> {
    let mut lines = vec!["#!/bin/sh".to_owned()];
    if binary["probe"] == true {
        lines.push("[ $# -eq 0 ] || exit 2".into());
    }
    if let Some(code) = binary["exit"].as_i64() {
        lines.push(format!("exit {code}"));
    }
    let version = binary["version"].as_str().unwrap_or(SERVER_VERSION);
    let devices: Vec<Value> = binary["devices"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|b| json!({ "backend": b, "index": 0, "name": b, "memoryTotal": 1 }))
        .collect();
    lines.push(format!(
        r#"[ "$1" = --version ] && {{ echo "ggen {version}"; exit; }}"#
    ));
    if let Some(text) = binary["print"].as_str() {
        lines.push(format!("echo {}", shell_quote(text)));
    } else if let Some(session) = binary.get("session") {
        lines.push(r#"[ "$1" = session ] || exit 2"#.into());
        for line in session["start"].as_array().unwrap() {
            lines.push(format!("printf '%s\\n' {}", shell_quote(&line.to_string())));
        }
        for answer in session["reply"].as_array().into_iter().flatten() {
            lines.push("read -r line".into());
            for line in answer.as_array().unwrap() {
                lines.push(format!("printf '%s\\n' {}", shell_quote(&line.to_string())));
            }
        }
    } else {
        lines.push(format!("echo '{}'", json!({ "devices": devices })));
    }
    (lines.join("\n") + "\n").into_bytes()
}

fn files(fixtures: &Value) -> BTreeMap<String, Vec<u8>> {
    let binaries = fixtures["binaries"].as_object().unwrap();
    let mut files: BTreeMap<String, Vec<u8>> = binaries
        .iter()
        .map(|(name, binary)| (format!("/binaries/{name}"), script(binary)))
        .collect();
    for (name, archive) in fixtures["archives"].as_object().unwrap() {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (path, content) in archive.as_object().unwrap() {
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            let (options, data) = match (content.as_str(), content["random"].as_u64()) {
                (Some(binary), _) => (options.unix_permissions(0o755), script(&binaries[binary])),
                (None, Some(n)) => {
                    let mut bytes = vec![0; (n as usize).div_ceil(2)];
                    getrandom::fill(&mut bytes).unwrap();
                    let mut digits = hex(&bytes).into_bytes();
                    digits.truncate(n as usize);
                    (options.unix_permissions(0o644), digits)
                }
                (None, None) => (
                    options.unix_permissions(0o644),
                    content["text"].as_str().unwrap().as_bytes().to_vec(),
                ),
            };
            zip.start_file(path, options).unwrap();
            zip.write_all(&data).unwrap();
        }
        let bytes = zip.finish().unwrap().into_inner();
        files.insert(format!("/archives/{name}.zip"), bytes);
    }
    files
}

#[tokio::test(flavor = "multi_thread")]
async fn binaries() {
    let fixtures: Value = serde_json::from_slice(
        &std::fs::read(root().join("tests/conformance/binaries.json")).unwrap(),
    )
    .unwrap();
    let platform = platform().unwrap();
    let files = Arc::new(files(&fixtures));
    let runner = runner_dir();
    for case in fixtures["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let skipped = case["skip"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|prefix| platform.starts_with(prefix.as_str().unwrap()));
        if skipped {
            continue;
        }
        let release = Release::start(files.clone());
        let dir = tempfile::TempDir::new().unwrap();
        let mut sessions = Vec::new();
        for (i, step) in case["steps"].as_array().unwrap().iter().enumerate() {
            let text = step
                .to_string()
                .replace("{platform}", platform)
                .replace("{version}", SERVER_VERSION)
                .replace("{binaryDir}", &dir.path().to_string_lossy());
            let step: Value = serde_json::from_str(&text).unwrap();
            run_step(
                &release,
                &step,
                dir.path(),
                platform,
                runner.path(),
                &mut sessions,
            )
            .await
            .unwrap_or_else(|failure| panic!("{name}: step {i}: {failure}"));
        }
        for session in sessions.iter().rev() {
            session.close().await;
        }
    }
}

enum Outcome {
    Resolved(Resolved),
    Devices(Vec<Device>),
    Path(PathBuf),
}

/// What the download progress callback of a step with `"throw": true` panics with.
struct Thrown;

/// The result of a step, or the payload it panicked with.
type Caught<T> = Result<Result<T, Error>, Box<dyn Any + Send>>;

/// Runs `call` on a task of its own, so that a panic in it reaches the step as its payload.
async fn catching<T: Send + 'static>(
    call: impl Future<Output = Result<T, Error>> + Send + 'static,
) -> Caught<T> {
    tokio::spawn(call).await.map_err(|e| e.into_panic())
}

async fn run_step(
    release: &Release,
    step: &Value,
    dir: &Path,
    platform: &str,
    runner: &Path,
    sessions: &mut Vec<GGen>,
) -> Result<(), String> {
    if let Some(spec) = step.get("release") {
        let served = match spec["status"].as_u64() {
            Some(status) => (status as u16, Vec::new()),
            None => (
                200,
                release.manifest(spec, platform).to_string().into_bytes(),
            ),
        };
        release.state.lock().unwrap().manifest = Some(served);
    }
    let version_dir = dir.join(SERVER_VERSION);
    if let Some(spec) = step.get("save") {
        std::fs::create_dir_all(&version_dir).unwrap();
        std::fs::write(
            version_dir.join("manifest.json"),
            release.manifest(spec, platform).to_string(),
        )
        .unwrap();
    }
    for (path, text) in step["write"].as_object().into_iter().flatten() {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text.as_str().unwrap()).unwrap();
    }
    if let Some(path) = step["remove"].as_str() {
        let path = dir.join(path);
        if path.is_dir() {
            std::fs::remove_dir_all(path).unwrap();
        } else {
            std::fs::remove_file(path).unwrap();
        }
    }
    for (path, seconds) in step["age"].as_object().into_iter().flatten() {
        let at = SystemTime::now() - Duration::from_secs(seconds.as_u64().unwrap());
        std::fs::File::open(dir.join(path))
            .and_then(|file| file.set_modified(at))
            .unwrap();
    }
    release.state.lock().unwrap().requests.clear();

    let reports = Arc::new(Mutex::new(Vec::<(DownloadProgress, Instant)>::new()));
    let progress = reports.clone();
    let throws = step["resolve"]["throw"] == true || step["listDevices"]["throw"] == true;
    let idle_timeout = step["resolve"]["idleTimeout"]
        .as_u64()
        .map(Duration::from_millis);
    let options = |download: &Value, prune: &Value| BinaryOptions {
        binary_dir: Some(dir.to_path_buf()),
        prune_binaries: prune.as_bool().unwrap_or(true),
        download: download.as_bool().unwrap_or(true),
        on_download: Some(Arc::new({
            let progress = progress.clone();
            move |d: &DownloadProgress| {
                if throws {
                    std::panic::panic_any(Thrown);
                }
                progress.lock().unwrap().push((*d, Instant::now()))
            }
        })),
        releases: Some(release.url.clone()),
        idle_timeout,
    };
    let outcome: Caught<Outcome> = if let Some(resolve) = step.get("resolve") {
        let backend = resolve["backend"]
            .as_str()
            .filter(|b| *b != "auto")
            .map(|b| b.parse::<Backend>().unwrap());
        catching(resolve_binary(
            options(&resolve["download"], &resolve["pruneBinaries"]),
            backend,
        ))
        .await
        .map(|r| r.map(Outcome::Resolved))
    } else if let Some(list) = step.get("listDevices") {
        catching(list_devices(options(&list["download"], &Value::Null)))
            .await
            .map(|r| r.map(Outcome::Devices))
    } else if let Some(spec) = step.get("open") {
        let opened = GGen::builder()
            .binary_dir(dir)
            .backend(spec["backend"].as_str().unwrap().parse().unwrap())
            .releases(release.url.clone())
            .open()
            .await;
        Ok(opened.map(|ggen| {
            sessions.push(ggen);
            Outcome::Path(PathBuf::new())
        }))
    } else if step.get("instances").is_some() {
        let listed = GGen::builder().binary_dir(dir).instances().await;
        Ok(listed.map(|_| Outcome::Path(PathBuf::new())))
    } else if let Some(spec) = step.get("run") {
        let mut request = Raw::new(spec["kind"].as_str().unwrap());
        request.inputs = spec["inputs"].as_object().unwrap().clone();
        let id = spec["id"].as_str().unwrap();
        let ran = sessions.last().unwrap().run(request).id(id).await;
        Ok(ran.map(|_| Outcome::Path(PathBuf::new())))
    } else if let Some(spec) = step.get("bundle") {
        let models = tempfile::TempDir::new().unwrap();
        let mut bundle = GGen::bundle()
            .model_dir(models.path())
            .verify(spec["verify"] == true);
        for model in spec["models"].as_array().into_iter().flatten() {
            let kind = model.as_str().or_else(|| model["kind"].as_str()).unwrap();
            let components =
                serde_json::from_value(model.get("components").cloned().unwrap_or(json!({})))
                    .unwrap();
            bundle = bundle.model(crate::Model {
                kind: kind.into(),
                components,
            });
        }
        if let Some(name) = spec["platform"].as_str() {
            let platform = [
                Platform::LinuxX86_64,
                Platform::LinuxArm64,
                Platform::WindowsX86_64,
                Platform::DarwinArm64,
            ]
            .into_iter()
            .find(|p| p.as_str() == name)
            .unwrap();
            bundle = bundle.platform(platform);
        }
        if let Some(backends) = spec["backends"].as_array() {
            for backend in backends {
                bundle = bundle.backend(backend.as_str().unwrap().parse().unwrap());
            }
            bundle = bundle.binary_dir(dir);
        }
        Ok(bundle
            .run_with(Runner {
                binary_dir: Some(runner.to_path_buf()),
                backend: Some(Backend::Cpu),
                releases: Some(release.url.clone()),
                engine: Some("fake".into()),
            })
            .await
            .map(|()| Outcome::Path(PathBuf::new())))
    } else if let Some(spec) = step.get("defaultBinaryDir") {
        let env = spec["env"].clone();
        Ok(default_binary_dir(|name| match env.get(name) {
            Some(Value::String(value)) => Some(OsString::from(value)),
            Some(_) => None,
            None => std::env::var_os(name),
        })
        .map(Outcome::Path))
    } else {
        Ok(Ok(Outcome::Path(PathBuf::new())))
    };

    let expect = &step["expect"];
    let outcome = match (outcome, expect["thrown"] == true) {
        (Err(payload), true) if payload.is::<Thrown>() => Err(None),
        (Err(payload), _) => std::panic::resume_unwind(payload),
        (Ok(Err(e)), true) => return Err(format!("want thrown, got {e}")),
        (Ok(Ok(_)), true) => return Err("want thrown, got success".into()),
        (Ok(outcome), false) => outcome.map_err(Some),
    };
    let outcome = match (outcome, expect.get("error")) {
        (Err(None), _) => None,
        (Err(Some(e)), Some(want)) => {
            if want["code"] != e.code.as_str() {
                return Err(format!("code: want {}, got {e}", want["code"]));
            }
            if let Some(pattern) = want["message"].as_str()
                && !regex::Regex::new(pattern).unwrap().is_match(&e.message)
            {
                return Err(format!(
                    "message {:?} does not match {pattern:?}",
                    e.message
                ));
            }
            None
        }
        (Err(Some(e)), None) => return Err(e.to_string()),
        (Ok(_), Some(want)) => return Err(format!("want {want}, got success")),
        (Ok(outcome), None) => Some(outcome),
    };
    if let Some(backend) = expect["backend"].as_str() {
        match &outcome {
            Some(Outcome::Resolved(r)) if r.backend.as_str() == backend => {}
            _ => return Err(format!("backend: want {backend}")),
        }
    }
    if let Some(path) = expect["path"].as_str() {
        let got = match &outcome {
            Some(Outcome::Resolved(r)) => r.path.clone(),
            Some(Outcome::Path(p)) => p.clone(),
            _ => PathBuf::new(),
        };
        if Path::new(path) != got {
            return Err(format!("path: want {path}, got {}", got.display()));
        }
        #[cfg(unix)]
        if matches!(outcome, Some(Outcome::Resolved(_))) {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&got).map(|m| m.permissions().mode());
            if !mode.is_ok_and(|mode| mode & 0o111 != 0) {
                return Err(format!("{} is not executable", got.display()));
            }
        }
    }
    if let Some(devices) = expect["devices"].as_array() {
        let want: Vec<Device> = devices
            .iter()
            .map(|b| Device {
                backend: b.as_str().unwrap().parse().unwrap(),
                index: 0,
                name: b.as_str().unwrap().into(),
                memory_total: 1,
            })
            .collect();
        match &outcome {
            Some(Outcome::Devices(listed)) if *listed == want => {}
            Some(Outcome::Devices(listed)) => {
                return Err(format!("devices: want {want:?}, got {listed:?}"));
            }
            _ => return Err("devices: none listed".into()),
        }
    }
    for (path, text) in expect["files"].as_object().into_iter().flatten() {
        let data = std::fs::read_to_string(dir.join(path)).unwrap_or_default();
        if data != text.as_str().unwrap() {
            return Err(format!("{path}: want {text}, got {data:?}"));
        }
    }
    if let Some(archive) = expect["downloaded"].as_str() {
        let size = release.files[&format!("/archives/{archive}.zip")].len() as u64;
        let last = reports.lock().unwrap().last().map(|(d, _)| *d);
        if !last.is_some_and(|d| d.completed == size && d.total == size) {
            return Err(format!("downloaded: want {size}, got {last:?}"));
        }
    }
    if expect["throttled"] == true {
        let reports = reports.lock().unwrap();
        let first = reports.first().map(|(d, _)| *d);
        if first.is_none_or(|d| d.completed >= d.total) {
            return Err(format!(
                "throttled: the first report {first:?} does not precede the end"
            ));
        }
        for i in 1..reports.len().saturating_sub(1) {
            let gap = reports[i].1 - reports[i - 1].1;
            if gap < Duration::from_millis(250) {
                return Err(format!(
                    "throttled: report {i} came {gap:?} after the one before"
                ));
            }
        }
    }
    if let Some(requests) = expect["requests"].as_array() {
        let got = release.state.lock().unwrap().requests.clone();
        let want: Vec<&str> = requests.iter().map(|r| r.as_str().unwrap()).collect();
        if want != got {
            return Err(format!("requests: want {want:?}, got {got:?}"));
        }
    }
    for (sub, entries) in expect["entries"].as_object().into_iter().flatten() {
        let mut want: Vec<&str> = entries
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e.as_str().unwrap())
            .collect();
        want.sort();
        let mut got: Vec<String> = std::fs::read_dir(dir.join(sub))
            .into_iter()
            .flatten()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        got.sort();
        if want != got {
            return Err(format!("entries of {sub}: want {want:?}, got {got:?}"));
        }
    }
    if let Some(spec) = expect.get("saved") {
        let saved: Value =
            serde_json::from_slice(&std::fs::read(version_dir.join("manifest.json")).unwrap())
                .unwrap();
        let want = release.manifest(spec, platform);
        if saved != want {
            return Err(format!("saved: want {want}, got {saved}"));
        }
    }
    Ok(())
}

#![allow(dead_code)]

mod outputs;

use std::path::{Path, PathBuf};

use ggen_rs::{Builder, Code, Error, GGen, RawResult};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use tempfile::TempDir;

#[allow(unused_imports)]
pub use outputs::{contents, files, view};

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn media(name: &str) -> PathBuf {
    root().join("tests/conformance/media").join(name)
}

pub fn test_binary() -> PathBuf {
    match std::env::var_os("GGEN_BIN") {
        Some(bin) if !bin.is_empty() => PathBuf::from(bin),
        _ => root()
            .join("target/debug")
            .join(if cfg!(windows) { "ggen.exe" } else { "ggen" }),
    }
}

pub fn platform() -> String {
    let os = match std::env::consts::OS {
        "macos" => "darwin",
        os => os,
    };
    let arch = match std::env::consts::ARCH {
        "aarch64" => "arm64",
        arch => arch,
    };
    format!("{os}-{arch}")
}

pub fn executable(binary_dir: &Path, backend: &str) -> PathBuf {
    binary_dir
        .join(ggen_rs::SERVER_VERSION)
        .join(format!("{}-{backend}", platform()))
        .join("bin")
        .join(if cfg!(windows) { "ggen.exe" } else { "ggen" })
}

/// Writes an executable script from another process, so that a fork of a concurrent test does not
/// hold it open for writing when it runs.
#[cfg(unix)]
pub fn write_script(path: &Path, script: &str) {
    let mut cp = std::process::Command::new("sh")
        .args(["-c", "cat > \"$0\" && chmod 755 \"$0\""])
        .arg(path)
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(&mut cp.stdin.take().unwrap(), script.as_bytes()).unwrap();
    assert!(cp.wait().unwrap().success());
}

/// Temporary directories that live as long as the test that made them.
#[derive(Default)]
pub struct Dirs(Vec<TempDir>);

impl Dirs {
    pub fn new_dir(&mut self) -> PathBuf {
        let dir = TempDir::new().unwrap();
        let path = dir.path().to_path_buf();
        self.0.push(dir);
        path
    }

    /// A binaryDir whose cpu backend, and metal on Apple silicon, link to the binary under test.
    pub fn binary_dir(&mut self) -> PathBuf {
        let dir = self.new_dir();
        for backend in ["cpu", "metal"] {
            if backend == "metal" && platform() != "darwin-arm64" {
                continue;
            }
            let exe = executable(&dir, backend);
            std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
            link(&test_binary(), &exe);
        }
        dir
    }

    /// The options of a session of the fake engine on the binary under test.
    pub fn fake(&mut self) -> Builder {
        GGen::builder()
            .binary_dir(self.binary_dir())
            .model_dir(self.new_dir())
            .backend(ggen_rs::Backend::Cpu)
            .engine("fake")
    }
}

#[cfg(unix)]
fn link(from: &Path, to: &Path) {
    std::os::unix::fs::symlink(from, to).unwrap();
}

#[cfg(windows)]
fn link(from: &Path, to: &Path) {
    std::fs::copy(from, to).unwrap();
}

pub fn code(result: Result<impl std::fmt::Debug, Error>, code: Code) -> Error {
    match result {
        Err(e) if e.code == code => e,
        other => panic!("want {code}, got {other:?}"),
    }
}

/// Checks that `result` holds exactly the outputs `expected` and that each file is whole.
pub async fn check_outputs(
    failures: &mut Vec<String>,
    result: &RawResult,
    expected: &Map<String, Value>,
) {
    let got: Vec<&String> = result.outputs.keys().collect();
    let want: Vec<&String> = expected.keys().collect();
    if got != want {
        return failures.push(format!("outputs: want {want:?}, got {got:?}"));
    }
    for (name, metadata) in expected {
        let output = &result.outputs[name];
        contains(failures, name, &view(output), metadata);
        for file in files(output) {
            check_file(failures, file).await;
        }
    }
}

async fn check_file(failures: &mut Vec<String>, file: &ggen_rs::File) {
    let data = match file.bytes().await {
        Ok(data) => data,
        Err(e) => return failures.push(format!("{}: {e}", file.name)),
    };
    if data.len() as u64 != file.size {
        failures.push(format!(
            "{}: size {}, want {}",
            file.name,
            data.len(),
            file.size
        ));
    }
    let digest: String = Sha256::digest(&data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    if digest != file.sha256 {
        failures.push(format!("{}: sha256 mismatch", file.name));
    }
}

/// Whether `actual` equals `expected`, numbers by value.
fn same(actual: &Value, expected: &Value) -> bool {
    match (actual, expected) {
        (Value::Array(a), Value::Array(e)) => {
            a.len() == e.len() && a.iter().zip(e).all(|(a, e)| same(a, e))
        }
        (Value::Object(a), Value::Object(e)) => {
            a.len() == e.len() && e.iter().all(|(k, e)| a.get(k).is_some_and(|a| same(a, e)))
        }
        _ => match (actual.as_f64(), expected.as_f64()) {
            (Some(a), Some(e)) => a == e,
            _ => actual == expected,
        },
    }
}

/// Checks that `actual` holds the expected values; `{"$type": "integer"}` matches any integer and
/// `{"$type": "number"}` any number, `{"$suffix": [...]}` an array that ends with these items.
pub fn contains(failures: &mut Vec<String>, path: &str, actual: &Value, expected: &Value) {
    let Some(want) = expected.as_object() else {
        if !same(actual, expected) {
            failures.push(format!("{path}: want {expected}, got {actual}"));
        }
        return;
    };
    if want.get("$type") == Some(&json!("integer")) {
        if !actual.is_u64() && !actual.is_i64() {
            failures.push(format!("{path}: want an integer, got {actual}"));
        }
        return;
    }
    if want.get("$type") == Some(&json!("number")) {
        if !actual.is_number() {
            failures.push(format!("{path}: want a number, got {actual}"));
        }
        return;
    }
    if let Some(suffix) = want.get("$suffix").and_then(Value::as_array) {
        let ends = actual
            .as_array()
            .is_some_and(|items| items.len() >= suffix.len() && items.ends_with(suffix));
        if !ends {
            failures.push(format!(
                "{path}: want an array ending with {suffix:?}, got {actual}"
            ));
        }
        return;
    }
    if !actual.is_object() {
        failures.push(format!("{path}: want an object, got {actual}"));
        return;
    }
    for (key, value) in want {
        contains(failures, &format!("{path}.{key}"), &actual[key], value);
    }
}

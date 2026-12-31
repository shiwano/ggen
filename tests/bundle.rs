use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    path::Path,
    process::{Command, Output, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

fn ggen(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ggen"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn devices_end_with_the_cpu() {
    let output = ggen(&["devices"]);
    assert!(output.status.success());
    let body: Value = serde_json::from_slice(&output.stdout).unwrap();
    let devices = body["devices"].as_array().unwrap();
    assert_eq!(devices.last().unwrap()["backend"], "cpu");
}

fn zip(entries: &[(&str, &[u8], u32, bool)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut directory = Vec::new();
    for &(name, data, mode, deflate) in entries {
        let body = if deflate {
            let mut encoder =
                flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
            encoder.write_all(data).unwrap();
            encoder.finish().unwrap()
        } else {
            data.to_vec()
        };
        let method: u16 = if deflate { 8 } else { 0 };
        let offset = out.len() as u32;
        out.extend(b"PK\x03\x04");
        out.extend([20, 0, 0, 0]);
        out.extend(method.to_le_bytes());
        out.extend([0; 8]);
        out.extend((body.len() as u32).to_le_bytes());
        out.extend((data.len() as u32).to_le_bytes());
        out.extend((name.len() as u16).to_le_bytes());
        out.extend([0, 0]);
        out.extend(name.as_bytes());
        out.extend(&body);
        directory.extend(b"PK\x01\x02");
        directory.extend([20, 3, 20, 0, 0, 0]);
        directory.extend(method.to_le_bytes());
        directory.extend([0; 8]);
        directory.extend((body.len() as u32).to_le_bytes());
        directory.extend((data.len() as u32).to_le_bytes());
        directory.extend((name.len() as u16).to_le_bytes());
        directory.extend([0; 8]);
        directory.extend((mode << 16).to_le_bytes());
        directory.extend(offset.to_le_bytes());
        directory.extend(name.as_bytes());
    }
    let start = out.len() as u32;
    out.extend(&directory);
    out.extend(b"PK\x05\x06");
    out.extend([0; 4]);
    out.extend((entries.len() as u16).to_le_bytes());
    out.extend((entries.len() as u16).to_le_bytes());
    out.extend((directory.len() as u32).to_le_bytes());
    out.extend(start.to_le_bytes());
    out.extend([0, 0]);
    out
}

fn serve_once(body: Vec<u8>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/ggen.zip", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(&mut stream);
        let mut line = String::new();
        while reader.read_line(&mut line).unwrap() > 2 {
            line.clear();
        }
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        )
        .unwrap();
        stream.write_all(&body).unwrap();
    });
    url
}

fn write_manifest(dir: &Path, url: &str, sha256: &str) -> String {
    let path = dir.join("manifest.json");
    let manifest = json!({"version": "0.1.0", "archives": {
        "linux-x86_64-cpu": {"url": url, "sha256": sha256, "size": 0}}});
    std::fs::write(&path, manifest.to_string()).unwrap();
    path.to_str().unwrap().into()
}

#[test]
fn bundle_places_a_verified_archive_once() {
    let dir = tempfile::tempdir().unwrap();
    let archive = zip(&[
        ("bin/ggen", b"#!/bin/sh\n", 0o100755, false),
        ("lib/libengine.so", &[7; 4096], 0o100644, true),
    ]);
    let digest = format!("{:x}", Sha256::digest(&archive));
    let root = dir.path().join("bin");
    let binary_dir = root.join("0.1.0");
    let binary_dir = binary_dir.to_str().unwrap();
    let bundle = |manifest: &str| {
        ggen(&[
            "bundle",
            "--binary-dir",
            root.to_str().unwrap(),
            "--platform",
            "linux-x86_64",
            "--backend",
            "cpu",
            "--manifest",
            manifest,
        ])
    };

    let mismatch = write_manifest(dir.path(), &serve_once(archive.clone()), &"0".repeat(64));
    let output = bundle(&mismatch);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("SHA-256"));
    assert!(!Path::new(binary_dir).join("linux-x86_64-cpu").exists());
    assert!(
        !Path::new(binary_dir).join("manifest.json").exists(),
        "a failed first placement leaves no claim"
    );

    let placed = Path::new(binary_dir).join("linux-x86_64-cpu");
    std::fs::create_dir_all(placed.join("bin/stale")).unwrap();
    let blocked = write_manifest(dir.path(), &serve_once(archive.clone()), &digest);
    let output = bundle(&blocked);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("remove it"));
    assert!(placed.join("bin/stale").is_dir(), "nothing is removed");
    std::fs::remove_dir_all(&placed).unwrap();
    let manifest = write_manifest(dir.path(), &serve_once(archive), &digest);
    assert!(bundle(&manifest).status.success());
    assert_eq!(
        std::fs::read(placed.join("lib/libengine.so")).unwrap(),
        [7; 4096]
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(placed.join("bin/ggen"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o755);
    }
    let interrupted = Path::new(binary_dir).join(".linux-x86_64-cpu-interrupted");
    std::fs::create_dir_all(&interrupted).unwrap();
    std::fs::write(interrupted.join("archive.zip"), b"partial").unwrap();
    assert!(
        bundle(&manifest).status.success(),
        "the second run downloads nothing"
    );
    assert!(
        !interrupted.exists(),
        "an interrupted run's download is removed"
    );
    let saved: serde_json::Value = serde_json::from_slice(
        &std::fs::read(Path::new(binary_dir).join("manifest.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        saved["archives"]["linux-x86_64-cpu"]["sha256"],
        digest.as_str()
    );
    let mut kept = saved.clone();
    kept["archives"]["linux-x86_64-cuda"] =
        json!({"url": "https://example.com/cuda.zip", "sha256": "1".repeat(64), "size": 1});
    std::fs::write(
        Path::new(binary_dir).join("manifest.json"),
        kept.to_string(),
    )
    .unwrap();
    assert!(bundle(&manifest).status.success());
    let saved: serde_json::Value = serde_json::from_slice(
        &std::fs::read(Path::new(binary_dir).join("manifest.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(saved, kept, "entries of other backends are kept");
    let newer = tempfile::tempdir().unwrap();
    let path = newer.path().join("manifest.json");
    std::fs::write(
        &path,
        json!({"version": "0.2.0", "archives": {}}).to_string(),
    )
    .unwrap();
    let output = bundle(path.to_str().unwrap());
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("in the manifest of 0.2.0"));
    assert!(
        !root.join("0.2.0").join("manifest.json").exists(),
        "another version goes to its own directory"
    );
    std::fs::write(
        &path,
        json!({"version": "../0.1.0", "archives": {}}).to_string(),
    )
    .unwrap();
    let output = bundle(path.to_str().unwrap());
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("is not a version"));
    let other = tempfile::tempdir().unwrap();
    let output = bundle(&write_manifest(
        other.path(),
        "http://127.0.0.1:9/unused.zip",
        &"0".repeat(64),
    ));
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("another archive"));
}

#[test]
fn bundle_resumes_an_interrupted_archive() {
    let dir = tempfile::tempdir().unwrap();
    let archive = zip(&[("bin/ggen", b"#!/bin/sh\n", 0o100755, false)]);
    let digest = format!("{:x}", Sha256::digest(&archive));
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/ggen.zip", listener.local_addr().unwrap());
    let half = archive.len() / 2;
    let server = std::thread::spawn(move || {
        for resumed in [false, true] {
            let (mut stream, _) = listener.accept().unwrap();
            let request: Vec<String> = BufReader::new(&mut stream)
                .lines()
                .map(|line| line.unwrap().to_ascii_lowercase())
                .take_while(|line| !line.is_empty())
                .collect();
            let range = format!("range: bytes={half}-");
            assert_eq!(request.contains(&range), resumed);
            let size = archive.len();
            let (status, part) = if resumed {
                let range = format!("bytes {half}-{}/{size}", size - 1);
                let status = format!("206 Partial Content\r\nContent-Range: {range}");
                (status, &archive[half..])
            } else {
                ("200 OK".to_owned(), &archive[..half])
            };
            let length = if resumed { size - half } else { size };
            write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
            )
            .unwrap();
            stream.write_all(part).unwrap();
        }
    });
    let root = dir.path().join("bin");
    let output = ggen(&[
        "bundle",
        "--binary-dir",
        root.to_str().unwrap(),
        "--platform",
        "linux-x86_64",
        "--backend",
        "cpu",
        "--manifest",
        &write_manifest(dir.path(), &url, &digest),
    ]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    server.join().unwrap();
}

#[test]
fn bundle_refuses_an_unknown_platform_or_backend() {
    let dir = tempfile::tempdir().unwrap();
    let outside = dir.path().join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    let manifest = dir.path().join("manifest.json");
    std::fs::write(&manifest, r#"{"version":"0.0.0","archives":{}}"#).unwrap();
    let binary_dir = dir.path().join("bin");
    for (platform, backend) in [("linux-x86_64", "../../outside"), ("../outside", "cpu")] {
        let output = ggen(&[
            "bundle",
            "--binary-dir",
            binary_dir.to_str().unwrap(),
            "--platform",
            platform,
            "--backend",
            backend,
            "--manifest",
            manifest.to_str().unwrap(),
        ]);
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("invalid value"));
    }
    assert!(outside.is_dir());
}

#[test]
fn bundle_fails_on_a_server_that_never_answers() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/manifest.json", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        let _held: Vec<_> = listener.incoming().collect();
    });
    let dir = tempfile::tempdir().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_ggen"))
        .args([
            "bundle",
            "--binary-dir",
            dir.path().to_str().unwrap(),
            "--platform",
            "linux-x86_64",
            "--backend",
            "cpu",
            "--manifest",
            &url,
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(60);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() > deadline {
            child.kill().unwrap();
            panic!("ggen bundle still waits after 60 seconds");
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let output = child.wait_with_output().unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("timeout"));
}

/// Serves `body` to every request once `open` is set; returns the URL and the count of requests.
fn serve_held(body: Vec<u8>, open: Arc<AtomicBool>) -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/ggen.zip", listener.local_addr().unwrap());
    let count = Arc::new(AtomicUsize::new(0));
    let counted = count.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            counted.fetch_add(1, Ordering::SeqCst);
            let (body, open) = (body.clone(), open.clone());
            std::thread::spawn(move || {
                let mut reader = BufReader::new(&mut stream);
                let mut line = String::new();
                while reader.read_line(&mut line).unwrap() > 2 {
                    line.clear();
                }
                while !open.load(Ordering::SeqCst) {
                    std::thread::sleep(Duration::from_millis(20));
                }
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                )
                .unwrap();
                let _ = stream.write_all(&body);
            });
        }
    });
    (url, count)
}

fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(30);
    while !done() {
        assert!(Instant::now() < deadline, "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn bundle_runs_side_by_side_in_one_binary_dir() {
    let dir = tempfile::tempdir().unwrap();
    let archive = zip(&[("bin/ggen", b"#!/bin/sh\n", 0o100755, false)]);
    let digest = format!("{:x}", Sha256::digest(&archive));
    let root = dir.path().join("bin");
    let binary_dir = root.join("0.1.0");
    let spawn = |backend: &str, url: &str| {
        let key = format!("linux-x86_64-{backend}");
        let manifest = dir.path().join(format!("{backend}.json"));
        std::fs::write(
            &manifest,
            json!({"version": "0.1.0", "archives": {
                key: {"url": url, "sha256": digest, "size": 0}}})
            .to_string(),
        )
        .unwrap();
        Command::new(env!("CARGO_BIN_EXE_ggen"))
            .args([
                "bundle",
                "--binary-dir",
                root.to_str().unwrap(),
                "--platform",
                "linux-x86_64",
                "--backend",
                backend,
                "--manifest",
                manifest.to_str().unwrap(),
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap()
    };
    let run_both = |backends: [&str; 2]| {
        let open = Arc::new(AtomicBool::new(false));
        let (url, requests) = serve_held(archive.clone(), open.clone());
        let first = spawn(backends[0], &url);
        wait_until("the first run requests its archive", || {
            requests.load(Ordering::SeqCst) == 1
        });
        let mut second = spawn(backends[1], &url);
        let mut stderr = second.stderr.take().unwrap();
        let (sender, lines) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(&mut stderr).lines() {
                let _ = sender.send(line.unwrap());
            }
        });
        let mut line = None;
        wait_until("the second run waits or downloads", || {
            line = line.take().or_else(|| lines.try_recv().ok());
            line.is_some() || requests.load(Ordering::SeqCst) > 1
        });
        assert_eq!(requests.load(Ordering::SeqCst), 1, "the second run waits");
        assert!(line.unwrap().starts_with("waiting for another ggen bundle"));
        open.store(true, Ordering::SeqCst);
        let mut first = first.wait_with_output().unwrap();
        let second = second.wait().unwrap();
        first
            .stderr
            .extend(lines.try_iter().flat_map(String::into_bytes));
        assert!(
            first.status.success() && second.success(),
            "{}",
            String::from_utf8_lossy(&first.stderr)
        );
        requests.load(Ordering::SeqCst)
    };

    assert_eq!(
        run_both(["cpu", "cpu"]),
        1,
        "the later run finds the archive placed"
    );
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(run_both(["cpu", "cuda"]), 2);
    let saved: Value =
        serde_json::from_slice(&std::fs::read(binary_dir.join("manifest.json")).unwrap()).unwrap();
    for key in ["linux-x86_64-cpu", "linux-x86_64-cuda"] {
        assert!(binary_dir.join(key).join("bin/ggen").is_file());
        assert_eq!(saved["archives"][key]["sha256"], digest.as_str(), "{key}");
    }
}

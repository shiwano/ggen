use ggen::{error::Code, server::jobs::Jobs};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    time::Duration,
};

mod support;
use support::assert_response;

struct Reply {
    path: &'static str,
    range: Option<&'static str>,
    head: String,
    body: &'static [u8],
    pause_after: Option<usize>,
}

fn reply(
    path: &'static str,
    range: Option<&'static str>,
    head: &str,
    body: &'static [u8],
) -> Reply {
    Reply {
        path,
        range,
        head: head.into(),
        body,
        pause_after: None,
    }
}

/// Reads a request's head, lowercased, answering HEAD requests with the size in `sizes`
/// until another request arrives.
fn accept(listener: &TcpListener, sizes: &[(&str, usize)]) -> (std::net::TcpStream, String) {
    loop {
        let (mut stream, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(&mut stream);
        let mut headers = String::new();
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            if line == "\r\n" {
                break;
            }
            headers.push_str(&line.to_ascii_lowercase());
        }
        let Some(target) = headers.strip_prefix("head ") else {
            return (stream, headers);
        };
        let head = match sizes
            .iter()
            .find(|(path, _)| target.starts_with(&format!("{path} ")))
        {
            Some((_, size)) => format!("200 OK\r\nContent-Length: {size}"),
            None => "404 Not Found\r\nContent-Length: 0".into(),
        };
        write!(stream, "HTTP/1.1 {head}\r\nConnection: close\r\n\r\n").unwrap();
    }
}

fn serve(
    listener: TcpListener,
    sizes: Vec<(&'static str, usize)>,
    replies: Vec<Reply>,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        for reply in replies {
            let (mut stream, headers) = accept(&listener, &sizes);
            assert!(
                headers.starts_with(&format!("get {} ", reply.path.to_ascii_lowercase())),
                "{headers}"
            );
            match reply.range {
                Some(range) => assert!(headers.contains(range), "{headers}"),
                None => assert!(!headers.contains("range:"), "{headers}"),
            }
            write!(
                stream,
                "HTTP/1.1 {}\r\nConnection: close\r\n\r\n",
                reply.head
            )
            .unwrap();
            let split = reply.pause_after.unwrap_or(reply.body.len());
            stream.write_all(&reply.body[..split]).unwrap();
            stream.flush().unwrap();
            if reply.pause_after.is_some() {
                std::thread::sleep(Duration::from_millis(600));
            }
            stream.write_all(&reply.body[split..]).unwrap();
        }
    })
}

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn finish(jobs: &Jobs, id: &str) -> (Value, Vec<(Value, Value)>) {
    let mut seen = Vec::new();
    let mut job = jobs.get(id, None, 0).unwrap();
    while !matches!(
        job["status"].as_str(),
        Some("succeeded" | "failed" | "cancelled")
    ) {
        assert_response("Job", &job);
        seen.push((job["status"].clone(), job["fraction"].clone()));
        job = jobs.get(id, job["revision"].as_u64(), 100).unwrap();
    }
    assert_response("Job", &job);
    (job, seen)
}

const MODEL: &[u8] = b"model-bytes";
const LLM: &[u8] = b"llm-bytes";
const VAE: &[u8] = b"vae-bytes!!";

#[test]
fn fetch_reports_its_fraction_resumes_and_names_gated_repositories() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let component = |name: &str, bytes: &[u8]| {
        json!({"file": format!("weights/{name}"), "url": format!("{base}/owner/repo/{name}"),
            "sha256": sha256(bytes)})
    };
    let body = json!({"kind": "fetch", "model": {"kind": "krea2/image.generate", "components": {
        "diffusionModel": component("model", MODEL),
        "llm": component("llm", LLM),
        "vae": component("vae", VAE),
    }}});
    let unavailable = "503 Service Unavailable\r\nContent-Length: 0";
    let gated = "401 Unauthorized\r\nX-Error-Code: GatedRepo\r\nContent-Length: 0";
    let resume = Some("range: bytes=4-\r\nif-range: \"model\"");
    let server = serve(
        listener,
        vec![
            ("/owner/repo/model", MODEL.len()),
            ("/owner/repo/llm", LLM.len()),
            ("/owner/repo/vae", VAE.len()),
        ],
        vec![
            reply(
                "/owner/repo/model",
                None,
                "200 OK\r\nContent-Length: 11\r\nETag: \"model\"",
                &MODEL[..4],
            ),
            reply("/owner/repo/model", resume, unavailable, b""),
            reply("/owner/repo/model", resume, unavailable, b""),
            reply(
                "/owner/repo/model",
                resume,
                "206 Partial Content\r\nContent-Range: bytes 4-10/11\r\nContent-Length: 7",
                &MODEL[4..],
            ),
            reply("/owner/repo/llm", None, "200 OK\r\nContent-Length: 9", LLM),
            reply("/owner/repo/vae", None, gated, b""),
            Reply {
                pause_after: Some(4),
                ..reply("/owner/repo/vae", None, "200 OK\r\nContent-Length: 11", VAE)
            },
        ],
    );
    let dir = tempfile::tempdir().unwrap();
    let (jobs, worker) = Jobs::start(vec![dir.path().into()], "cpu".into(), Vec::new());

    jobs.submit("interrupted", body.clone()).unwrap();
    let (job, _) = finish(&jobs, "interrupted");
    assert_eq!(job["status"], "failed");
    assert_eq!(job["error"]["code"], Code::ModelUnavailable.as_str());
    assert!(
        job["error"]["message"]
            .as_str()
            .unwrap()
            .starts_with("krea2: "),
        "{job}"
    );
    let (records, count) = jobs.log("interrupted", 0).unwrap();
    assert_eq!(
        records.last().unwrap(),
        &json!({"level": "error", "message": job["error"]["message"]})
    );
    assert_eq!(job["logCount"], count);
    let part = dir.path().join("weights/model.ggen-part");
    assert_eq!(std::fs::read(&part).unwrap(), &MODEL[..4]);
    assert!(!dir.path().join("weights/model.ggen-lock").exists());

    jobs.submit("gated", body.clone()).unwrap();
    let (job, _) = finish(&jobs, "gated");
    let message = job["error"]["message"].as_str().unwrap();
    assert!(message.starts_with("krea2: "), "{message}");
    assert!(
        message.contains(&format!("{base}/owner/repo is gated")),
        "{message}"
    );
    assert!(!part.exists());
    assert_eq!(
        std::fs::read(dir.path().join("weights/model")).unwrap(),
        MODEL
    );

    let created = jobs.submit("fetched", body.clone()).unwrap();
    assert_eq!(
        created.job["request"]["model"]["kind"],
        "krea2/image.generate"
    );
    let (job, seen) = finish(&jobs, "fetched");
    assert_eq!(job["status"], "succeeded", "{job}");
    assert_eq!(job["outputs"], json!([]));
    let fractions: Vec<_> = seen
        .iter()
        .filter(|(status, _)| status == "downloading")
        .filter_map(|(_, fraction)| fraction.as_f64())
        .collect();
    assert!(fractions.is_sorted(), "{seen:?}");
    assert!(fractions.iter().any(|&f| f > 0.5 && f < 1.0), "{seen:?}");
    for (name, bytes) in [("model", MODEL), ("llm", LLM), ("vae", VAE)] {
        assert_eq!(
            std::fs::read(dir.path().join("weights").join(name)).unwrap(),
            bytes
        );
    }
    assert!(!jobs.submit("fetched", body).unwrap().created);
    let present = jobs
        .submit(
            "present",
            json!({"kind": "fetch", "model": {"kind": "krea2/image.generate", "components": {
            "diffusionModel": {"file": "weights/model"}, "llm": {"file": "weights/llm"},
            "vae": {"file": "weights/vae"}}}}),
        )
        .unwrap();
    assert_eq!(
        finish(&jobs, "present").0["status"],
        "succeeded",
        "{}",
        present.job
    );

    let error = jobs
        .submit(
            "unknown",
            json!({"kind": "fetch", "model": {"kind": "missing/image.generate"}}),
        )
        .unwrap_err();
    assert_eq!(
        (error.code, error.field.as_deref()),
        (Code::Unsupported, Some("model.kind"))
    );
    let error = jobs
        .submit(
            "extra",
            json!({"kind": "fetch", "model": {"kind": "krea2/image.generate", "components": {"lora": {}}}}),
        )
        .unwrap_err();
    assert_eq!(error.field.as_deref(), Some("model.components.lora"));

    jobs.stop();
    worker.join().unwrap();
    server.join().unwrap();
}

#[test]
fn fake_engine_fetch_succeeds_without_downloading() {
    let dir = tempfile::tempdir().unwrap();
    let (jobs, worker) = Jobs::fake(vec![dir.path().into()]);
    let created = jobs
        .submit(
            "fetch",
            json!({"kind": "fetch", "model": {"kind": "minimax_h3/video.generate"}}),
        )
        .unwrap();
    assert_eq!(created.job["status"], "succeeded");
    assert_eq!(
        created.job["request"]["model"]["components"]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>(),
        ["audioVae", "diffusionModel", "llm", "vae"]
    );
    let variant = jobs
        .submit(
            "variant",
            json!({"kind": "fetch", "model": {"kind": "minimax_h3:ref2va/video.generate"}}),
        )
        .unwrap();
    let file = |job: &serde_json::Value| {
        job["request"]["model"]["components"]["diffusionModel"]["file"].clone()
    };
    assert_ne!(file(&variant.job), file(&created.job));
    jobs.stop();
    worker.join().unwrap();
}

#[test]
fn waits_for_another_process_fetching_the_same_file() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("weights")).unwrap();
    let lock = std::fs::File::create(dir.path().join("weights/model.ggen-lock")).unwrap();
    lock.lock().unwrap();
    let unreachable = "http://127.0.0.1:9/owner/repo/model";
    let component = |name: &str, bytes: &[u8]| json!({"file": format!("weights/{name}"), "url": unreachable, "sha256": sha256(bytes)});
    for (name, bytes) in [("llm", LLM), ("vae", VAE)] {
        std::fs::write(dir.path().join("weights").join(name), bytes).unwrap();
    }
    let (jobs, worker) = Jobs::start(vec![dir.path().into()], "cpu".into(), Vec::new());
    jobs.submit(
        "waiting",
        json!({"kind": "fetch", "model": {"kind": "krea2/image.generate", "components": {
            "diffusionModel": component("model", MODEL), "llm": component("llm", LLM),
            "vae": component("vae", VAE)}}}),
    )
    .unwrap();
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(
        jobs.get("waiting", None, 0).unwrap()["status"],
        "downloading"
    );
    std::fs::write(dir.path().join("weights/model"), MODEL).unwrap();
    drop(lock);
    let (job, _) = finish(&jobs, "waiting");
    assert_eq!(job["status"], "succeeded", "{job}");
    jobs.stop();
    worker.join().unwrap();
}

#[test]
fn a_finished_download_keeps_a_file_placed_meanwhile() {
    let dir = tempfile::tempdir().unwrap();
    let weights = dir.path().join("weights");
    std::fs::create_dir_all(&weights).unwrap();
    for (name, bytes) in [("llm", LLM), ("vae", VAE)] {
        std::fs::write(weights.join(name), bytes).unwrap();
    }
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/owner/repo/model", listener.local_addr().unwrap());
    let placed = weights.join("model");
    let server = std::thread::spawn(move || {
        let (mut stream, _) = accept(&listener, &[]);
        std::fs::write(&placed, MODEL).unwrap();
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 5\r\n\r\nother")
            .unwrap();
    });
    let (jobs, worker) = Jobs::start(vec![dir.path().into()], "cpu".into(), Vec::new());
    jobs.submit(
        "placed",
        json!({"kind": "fetch", "model": {"kind": "krea2/image.generate", "components": {
            "diffusionModel": {"file": "weights/model", "url": url},
            "llm": {"file": "weights/llm"}, "vae": {"file": "weights/vae"}}}}),
    )
    .unwrap();
    let (job, _) = finish(&jobs, "placed");
    assert_eq!(job["status"], "succeeded", "{job}");
    assert_eq!(std::fs::read(weights.join("model")).unwrap(), MODEL);
    assert!(!weights.join("model.ggen-part").exists());
    server.join().unwrap();
    jobs.stop();
    worker.join().unwrap();
}

#[test]
fn the_fake_engine_checks_download_hosts() {
    let dir = tempfile::tempdir().unwrap();
    let (jobs, worker) = Jobs::fake_with_hosts(
        vec![dir.path().into()],
        vec!["example.com".into(), "huggingface.co".into()],
    );
    let body = |host: &str| {
        json!({"kind": "fetch", "model": {"kind": "krea2/image.generate", "components": {"diffusionModel":
            {"file": "weights/model", "url": format!("https://{host}/owner/repo/model")}}}})
    };
    let error = jobs.submit("other", body("other.example")).unwrap_err();
    assert_eq!(
        error.field.as_deref(),
        Some("model.components.diffusionModel.url")
    );
    for file in ["weights/model.ggen-part", "weights/model.ggen-lock"] {
        let mut reserved = body("example.com");
        reserved["model"]["components"]["diffusionModel"]["file"] = json!(file);
        let error = jobs.submit("reserved", reserved).unwrap_err();
        assert_eq!(
            error.field.as_deref(),
            Some("model.components.diffusionModel.file")
        );
    }
    jobs.submit("allowed", body("example.com")).unwrap();
    jobs.stop();
    worker.join().unwrap();
}

#[test]
fn verifying_replaces_an_unreadable_record() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("model"), MODEL).unwrap();
    let record = dir.path().join("model.ggen.json");
    std::fs::write(&record, b"\xff").unwrap();
    let component = json!({"file": "model", "sha256": sha256(MODEL)});
    let body = |verify: bool| {
        json!({"kind": "fetch", "verify": verify, "model": {"kind": "krea2/image.generate",
            "components": {"diffusionModel": component, "llm": component, "vae": component}}})
    };
    let (jobs, worker) = Jobs::start(vec![dir.path().into()], "cpu".into(), Vec::new());
    jobs.submit("recorded", body(false)).unwrap();
    assert_eq!(finish(&jobs, "recorded").0["status"], "failed");
    jobs.submit("verified", body(true)).unwrap();
    let (job, _) = finish(&jobs, "verified");
    assert_eq!(job["status"], "succeeded", "{job}");
    let record: Value = serde_json::from_slice(&std::fs::read(record).unwrap()).unwrap();
    assert_eq!(record["sha256"], sha256(MODEL));
    jobs.stop();
    worker.join().unwrap();
}

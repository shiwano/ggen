use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

mod support;
use support::assert_response;

struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn jobs_and_uploads_over_http() {
    let dir = tempfile::tempdir().unwrap();
    let mut server = Server(
        Command::new(env!("CARGO_BIN_EXE_ggen"))
            .args([
                "serve",
                "--exit-on-stdin-eof",
                "--backend",
                "cpu",
                "--max-upload-bytes",
                "100000",
                "--max-job-bytes",
                "4096",
                "--model-dir",
            ])
            .arg(dir.path())
            .env("GGEN_API_KEY", "fixture")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut line = String::new();
    BufReader::new(server.0.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let event: Value = serde_json::from_str(&line).unwrap();
    let base = format!("http://127.0.0.1:{}/v1", event["port"]);
    let client = ureq::Agent::config_builder()
        .proxy(None)
        .http_status_as_error(false)
        .build()
        .new_agent();
    assert_eq!(
        client
            .get(format!("{base}/health"))
            .call()
            .unwrap()
            .status(),
        401
    );
    let auth = "Bearer fixture";
    let get = |path: &str| {
        client
            .get(format!("{base}/{path}"))
            .header("Authorization", auth)
            .call()
            .unwrap()
    };
    let json = |mut response: ureq::http::Response<ureq::Body>| -> Value {
        serde_json::from_reader(response.body_mut().as_reader()).unwrap()
    };
    let health = get("health");
    assert_eq!(health.status(), 200);
    assert_response("Health", &json(health));
    let operations = get("operations");
    assert_eq!(operations.status(), 200);
    let operations = json(operations);
    for operation in operations["operations"].as_array().unwrap() {
        assert_response("OperationDefinition", operation);
    }
    let document: Value =
        serde_json::from_str(&get("openapi.json").body_mut().read_to_string().unwrap()).unwrap();
    assert_eq!(&document, ggen::openapi::openapi());
    let upload = format!(
        "{base}/uploads/sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let put = |data: &[u8]| {
        client
            .put(&upload)
            .header("Authorization", auth)
            .header("Content-Type", "image/png")
            .send(data)
            .unwrap()
            .status()
    };
    assert_eq!(put(b"wrong"), 422);
    let mut too_large = client
        .put(&upload)
        .header("Authorization", auth)
        .header("Content-Type", "image/png")
        .send(vec![0; 100_001].as_slice())
        .unwrap();
    assert_eq!(too_large.status(), 413);
    let body: Value = serde_json::from_reader(too_large.body_mut().as_reader()).unwrap();
    assert_eq!(body["error"]["code"], "PAYLOAD_TOO_LARGE");
    assert_eq!(body["error"]["field"], "upload");
    let stored = client
        .put(&upload)
        .header("Authorization", auth)
        .header("Content-Type", "image/PNG; charset=binary")
        .send(b"abc")
        .unwrap();
    assert_eq!(stored.status(), 200);
    let stored = json(stored);
    assert_response("Upload", &stored);
    assert_eq!(json(get("uploads"))["uploads"], json!([stored]));
    let head = || {
        client
            .head(&upload)
            .header("Authorization", auth)
            .call()
            .unwrap()
            .status()
    };
    let delete = || {
        client
            .delete(&upload)
            .header("Authorization", auth)
            .call()
            .unwrap()
    };
    assert_eq!(head(), 200);
    assert_eq!(
        client
            .head(upload.replace("sha256:", "sha256%3A"))
            .header("Authorization", auth)
            .call()
            .unwrap()
            .status(),
        200
    );
    assert_eq!(delete().status(), 200);
    assert_eq!(head(), 404);
    let mut missing = delete();
    assert_eq!(missing.status(), 404);
    let body: Value = serde_json::from_reader(missing.body_mut().as_reader()).unwrap();
    assert_eq!(body["error"]["code"], "NOT_FOUND");
    assert_response("Error", &body);
    assert_eq!(put(b"abc"), 200);
    assert_eq!(head(), 200);
    let mut body = support::with_default_components(
        serde_json::from_str(include_str!(
            "../examples/requests/krea2-image-generate.json"
        ))
        .unwrap(),
    );
    for comp in body["components"].as_object_mut().unwrap().values_mut() {
        comp.as_object_mut().unwrap().remove("url");
    }
    let submit = |body: &Value| {
        client
            .put(format!("{base}/jobs/a"))
            .header("Authorization", auth)
            .send(body.to_string())
            .unwrap()
            .status()
    };
    assert_eq!(submit(&body), 422);
    assert_eq!(get("jobs/a").status(), 404);
    for comp in body["components"].as_object().unwrap().values() {
        let file = dir.path().join(comp["file"].as_str().unwrap());
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, []).unwrap();
    }
    assert_eq!(submit(&body), 201);
    assert_eq!(submit(&body), 200);
    let job = get("jobs/a");
    assert_eq!(job.status(), 200);
    assert_response("Job", &json(job));
    let invalid = get("jobs/a?since=x");
    assert_eq!(invalid.status(), 422);
    assert_response("Error", &json(invalid));
    body["params"]["seed"] = json!(0);
    assert_eq!(submit(&body), 409);
    let mut large = body.clone();
    large["inputs"]["prompt"] = json!("a".repeat(4096));
    let mut rejected = client
        .put(format!("{base}/jobs/large"))
        .header("Authorization", auth)
        .send(large.to_string())
        .unwrap();
    assert_eq!(rejected.status(), 413);
    let error: Value = serde_json::from_reader(rejected.body_mut().as_reader()).unwrap();
    assert_eq!(error["error"]["field"], "body");
    assert_response("Error", &error);
    let jobs = json(get("jobs"));
    assert_eq!(jobs["jobs"][0]["id"], "a");
    assert_eq!(jobs["jobs"][0]["kind"], "krea2/image.generate");
    let invalid = get("jobs?status=succeeded,done");
    assert_eq!(invalid.status(), 422);
    assert_eq!(json(invalid)["error"]["field"], "status");
    let mut job = json(get("jobs/a"));
    while !matches!(job["status"].as_str(), Some("succeeded" | "failed")) {
        job = json(get(&format!(
            "jobs/a?since={}&waitMs=1000",
            job["revision"]
        )));
    }
    let poll = format!("jobs/a?since={}&waitMs=2000", job["revision"]);
    let waiting: Vec<_> = (0..48)
        .map(|_| {
            let url = format!("{base}/{poll}");
            std::thread::spawn(move || {
                let client = ureq::Agent::config_builder()
                    .proxy(None)
                    .build()
                    .new_agent();
                let started = std::time::Instant::now();
                let call = client.get(url).header("Authorization", auth).call();
                (call.unwrap().status(), started.elapsed())
            })
        })
        .collect();
    std::thread::sleep(std::time::Duration::from_millis(300));
    let started = std::time::Instant::now();
    assert_eq!(get("health").status(), 200);
    assert!(started.elapsed() < std::time::Duration::from_millis(1000));
    for waiter in waiting {
        let (status, elapsed) = waiter.join().unwrap();
        assert_eq!(status, 200);
        assert!(
            elapsed >= std::time::Duration::from_millis(1500),
            "{elapsed:?}"
        );
    }
    let mut raw =
        std::net::TcpStream::connect(base.trim_start_matches("http://").trim_end_matches("/v1"))
            .unwrap();
    write!(
        raw,
        "PUT /v1/uploads/sha256:{} HTTP/1.1\r\nHost: localhost\r\nAuthorization: {auth}\r\n\
         Content-Type: image/png\r\nContent-Length: 1099511627776\r\n\r\n",
        "0".repeat(64)
    )
    .unwrap();
    let mut status = String::new();
    BufReader::new(&raw).read_line(&mut status).unwrap();
    assert!(status.starts_with("HTTP/1.1 413"), "{status}");
    assert_eq!(get("health").status(), 200);
    let mut h3 = support::with_default_components(
        serde_json::from_str(include_str!(
            "../examples/requests/minimax_h3.ref2va-video-generate.json"
        ))
        .unwrap(),
    );
    h3["inputs"]["images"] = json!([{"upload": "sha256:7a583d0b8c402d8ed8a0fa5d1a678717ab57dc23d789244b10879d2d4d5b2b61"}]);
    h3["inputs"]["guideImages"] = json!([]);
    h3["inputs"]["guideAudios"] = json!([]);
    for (slot, component) in h3["components"].as_object_mut().unwrap() {
        *component = json!({"file": slot});
        std::fs::write(dir.path().join(slot), []).unwrap();
    }
    let submit_h3 = |body: &Value| {
        client
            .put(format!("{base}/jobs/h3"))
            .header("Authorization", auth)
            .send(body.to_string())
            .unwrap()
            .status()
    };
    assert_eq!(submit_h3(&h3), 422);
    h3["inputs"]["images"][0]["upload"] =
        json!("sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    assert_eq!(submit_h3(&h3), 422);
    assert_eq!(get("jobs/h3").status(), 404);
    #[cfg(feature = "native")]
    {
        let mut seedvr2 = support::with_default_components(
            serde_json::from_str(include_str!(
                "../examples/requests/seedvr2-video-upscale.json"
            ))
            .unwrap(),
        );
        for component in seedvr2["components"].as_object_mut().unwrap().values_mut() {
            component.as_object_mut().unwrap().remove("sha256");
            let file = dir.path().join(component["file"].as_str().unwrap());
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, b"invalid").unwrap();
        }
        let id = seedvr2["inputs"]["videos"][0]["frames"][0]["upload"]
            .as_str()
            .unwrap();
        let upload = client
            .put(format!("{base}/uploads/{id}"))
            .header("Authorization", auth)
            .header("Content-Type", "image/png")
            .send(include_bytes!("models/media/reference.png").as_slice())
            .unwrap();
        assert_eq!(upload.status(), 200);
        let submission = client
            .put(format!("{base}/jobs/upscale"))
            .header("Authorization", auth)
            .send(seedvr2.to_string())
            .unwrap();
        assert_eq!(submission.status(), 201);
        let read_json = |mut response: ureq::http::Response<ureq::Body>| -> Value {
            serde_json::from_reader(response.body_mut().as_reader()).unwrap()
        };
        let mut job = read_json(submission);
        while matches!(
            job["status"].as_str(),
            Some("queued" | "loading" | "running")
        ) {
            assert_response("Job", &job);
            let poll = format!("jobs/upscale?since={}&waitMs=1000", job["revision"]);
            job = read_json(get(&poll));
        }
        assert_eq!(job["status"], "failed");
        assert_response("Job", &job);
        assert!(job["startedAt"].is_null());
        assert!(read_json(get("health"))["loaded"].is_null());
    }
    drop(server.0.stdin.take());
    assert!(server.0.wait().unwrap().success());
}

#[test]
fn a_loopback_server_answers_only_local_hosts() {
    answers_only_local_hosts("127.0.0.1");
}

#[cfg(not(windows))]
#[test]
fn an_ipv4_mapped_loopback_server_answers_only_local_hosts() {
    answers_only_local_hosts("::ffff:127.0.0.1");
}

fn answers_only_local_hosts(address: &str) {
    let dir = tempfile::tempdir().unwrap();
    let mut server = Server(
        Command::new(env!("CARGO_BIN_EXE_ggen"))
            .args([
                "serve",
                "--exit-on-stdin-eof",
                "--engine",
                "fake",
                "--host",
                address,
                "--model-dir",
            ])
            .arg(dir.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut line = String::new();
    BufReader::new(server.0.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let port = serde_json::from_str::<Value>(&line).unwrap()["port"]
        .as_u64()
        .unwrap();
    let status = |host: Option<&str>| {
        let mut stream = std::net::TcpStream::connect(("127.0.0.1", port as u16)).unwrap();
        let host = host.map_or(String::new(), |host| format!("Host: {host}\r\n"));
        write!(
            stream,
            "GET /v1/health HTTP/1.1\r\n{host}Connection: close\r\n\r\n"
        )
        .unwrap();
        let mut status = String::new();
        BufReader::new(stream).read_line(&mut status).unwrap();
        status.split(' ').nth(1).unwrap().to_owned()
    };
    for host in [
        "localhost",
        &format!("LocalHost:{port}"),
        &format!("127.0.0.1:{port}"),
        "[::1]",
        &format!("[::1]:{port}"),
    ] {
        assert_eq!(status(Some(host)), "200", "{host}");
    }
    for host in [
        Some("attacker.example"),
        Some(&*format!("attacker.example:{port}")),
        Some("localhost.attacker.example"),
        Some("[attacker.example]"),
        None,
    ] {
        assert_eq!(status(host), "401", "{host:?}");
    }
    let mut stream = std::net::TcpStream::connect(("127.0.0.1", port as u16)).unwrap();
    write!(
        stream,
        "POST /v1/unload HTTP/1.1\r\nHost: localhost\r\nOrigin: https://attacker.example\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut status = String::new();
    BufReader::new(stream).read_line(&mut status).unwrap();
    assert_eq!(status.split(' ').nth(1), Some("401"));
    drop(server.0.stdin.take());
    assert!(server.0.wait().unwrap().success());
}

fn idle_server(seconds: &str, models: &std::path::Path) -> (Server, u16) {
    let mut server = Server(
        Command::new(env!("CARGO_BIN_EXE_ggen"))
            .args(["serve", "--engine", "fake", "--exit-when-unused", seconds])
            .args(["--lease-ttl", "1"])
            .arg("--model-dir")
            .arg(models)
            .env_remove("GGEN_API_KEY")
            .stdout(Stdio::piped())
            .stderr(std::fs::File::create(models.join("stderr")).unwrap())
            .spawn()
            .unwrap(),
    );
    let mut line = String::new();
    BufReader::new(server.0.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let port = serde_json::from_str::<Value>(&line).unwrap()["port"]
        .as_u64()
        .unwrap();
    (server, port as u16)
}

fn local_agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .proxy(None)
        .http_status_as_error(false)
        .build()
        .new_agent()
}

fn exited_within(server: &mut Server, models: &std::path::Path, limit: Duration) -> bool {
    let deadline = Instant::now() + limit;
    loop {
        if let Some(status) = server.0.try_wait().unwrap() {
            let stderr = std::fs::read_to_string(models.join("stderr")).unwrap();
            assert!(status.success(), "{status:?}: {stderr}");
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn an_idle_server_exits_even_while_its_health_is_polled() {
    let models = tempfile::tempdir().unwrap();
    let started = Instant::now();
    let (mut server, port) = idle_server("3", models.path());
    let health = format!("http://127.0.0.1:{port}/v1/health");
    let agent = local_agent();
    let mut answered = 0;
    let deadline = Instant::now() + Duration::from_secs(10);
    while server.0.try_wait().unwrap().is_none() && Instant::now() < deadline {
        if agent.get(&health).call().is_ok_and(|r| r.status() == 200) {
            answered += 1;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(exited_within(&mut server, models.path(), Duration::ZERO));
    assert!(answered > 0);
    assert!(started.elapsed() >= Duration::from_secs(3));
}

#[test]
fn a_job_or_an_upload_keeps_an_idle_server_running() {
    let models = tempfile::tempdir().unwrap();
    let (mut server, port) = idle_server("1", models.path());
    let base = format!("http://127.0.0.1:{port}/v1");

    let data = vec![0u8; 3000];
    let id = format!("sha256:{:x}", Sha256::digest(&data));
    let mut upload = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(
        upload,
        "PUT /v1/uploads/{id} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: image/png\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        data.len()
    )
    .unwrap();
    for chunk in data.chunks(1000) {
        upload.write_all(chunk).unwrap();
        std::thread::sleep(Duration::from_millis(800));
        assert!(server.0.try_wait().unwrap().is_none());
    }
    let mut status = String::new();
    BufReader::new(&upload).read_line(&mut status).unwrap();
    assert!(status.contains(" 200 "), "{status}");

    let request = json!({"kind": "krea2/image.generate",
        "inputs": {"prompt": "a teapot", "width": 256, "height": 256}, "params": {"steps": 125}});
    let response = local_agent()
        .put(format!("{base}/jobs/slow"))
        .header("Content-Type", "application/json")
        .send(request.to_string())
        .unwrap();
    assert_eq!(response.status(), 201);
    std::thread::sleep(Duration::from_millis(2000));
    assert!(server.0.try_wait().unwrap().is_none());
    assert!(exited_within(
        &mut server,
        models.path(),
        Duration::from_secs(10)
    ));
}

#[test]
fn refused_outputs_and_uploads_do_not_keep_an_idle_server_running() {
    let models = tempfile::tempdir().unwrap();
    let started = Instant::now();
    let (mut server, port) = idle_server("2", models.path());
    let base = format!("http://127.0.0.1:{port}/v1");
    let agent = local_agent();
    let mut refused = (0, 0);
    let deadline = Instant::now() + Duration::from_secs(10);
    while server.0.try_wait().unwrap().is_none() && Instant::now() < deadline {
        if let Ok(response) = agent
            .get(format!("{base}/jobs/missing/outputs/image"))
            .call()
        {
            match response.status().as_u16() {
                404 => refused.0 += 1,
                503 => {}
                status => panic!("{status}"),
            }
        }
        if let Ok(response) = agent
            .put(format!("{base}/uploads/invalid"))
            .header("Content-Type", "image/png")
            .send(&b"x"[..])
        {
            match response.status().as_u16() {
                422 => refused.1 += 1,
                503 => {}
                status => panic!("{status}"),
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(exited_within(&mut server, models.path(), Duration::ZERO));
    assert!(refused.0 > 0 && refused.1 > 0, "{refused:?}");
    assert!(started.elapsed() < Duration::from_secs(8));
}

#[test]
fn a_lease_keeps_an_unused_server_running_until_it_is_returned_or_expires() {
    let models = tempfile::tempdir().unwrap();
    let (mut server, port) = idle_server("1", models.path());
    let base = format!("http://127.0.0.1:{port}/v1");
    let agent = local_agent();
    let lease = |id: &str| {
        agent
            .put(format!("{base}/leases/{id}"))
            .send_empty()
            .unwrap()
    };
    let mut response = lease("a");
    assert_eq!(response.status(), 200);
    let body: Value = serde_json::from_str(&response.body_mut().read_to_string().unwrap()).unwrap();
    assert_eq!(body["expiresInMs"], 1000);
    for _ in 0..10 {
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(lease("a").status(), 200);
    }
    assert!(server.0.try_wait().unwrap().is_none());
    let response = agent.delete(format!("{base}/leases/a")).call().unwrap();
    assert_eq!(response.status(), 200);
    assert!(exited_within(
        &mut server,
        models.path(),
        Duration::from_secs(5)
    ));

    let (mut server, port) = idle_server("1", models.path());
    let base = format!("http://127.0.0.1:{port}/v1");
    let response = agent.put(format!("{base}/leases/b")).send_empty().unwrap();
    assert_eq!(response.status(), 200);
    assert!(!exited_within(
        &mut server,
        models.path(),
        Duration::from_millis(1500)
    ));
    assert!(exited_within(
        &mut server,
        models.path(),
        Duration::from_secs(5)
    ));
}

#[test]
fn shutdown_is_refused_while_a_lease_lives_and_ends_the_server_otherwise() {
    let models = tempfile::tempdir().unwrap();
    let (mut server, port) = idle_server("600", models.path());
    let base = format!("http://127.0.0.1:{port}/v1");
    let agent = local_agent();
    let shutdown = || agent.post(format!("{base}/shutdown")).send_empty().unwrap();
    assert_eq!(
        agent
            .put(format!("{base}/leases/a"))
            .send_empty()
            .unwrap()
            .status(),
        200
    );
    let mut refused = shutdown();
    assert_eq!(refused.status(), 409);
    let body: Value = serde_json::from_str(&refused.body_mut().read_to_string().unwrap()).unwrap();
    assert_eq!(body["error"]["code"], "JOB_CONFLICT");
    assert_eq!(
        agent
            .delete(format!("{base}/leases/a"))
            .call()
            .unwrap()
            .status(),
        200
    );
    assert_eq!(shutdown().status(), 202);
    let late = agent.put(format!("{base}/leases/b")).send_empty();
    assert!(late.is_err() || late.unwrap().status() == 503);
    assert!(exited_within(
        &mut server,
        models.path(),
        Duration::from_secs(5)
    ));
}

#[test]
fn a_server_without_exit_when_unused_serves_neither_leases_nor_shutdown() {
    let models = tempfile::tempdir().unwrap();
    let mut server = Server(
        Command::new(env!("CARGO_BIN_EXE_ggen"))
            .args(["serve", "--engine", "fake"])
            .arg("--model-dir")
            .arg(models.path())
            .env_remove("GGEN_API_KEY")
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut line = String::new();
    BufReader::new(server.0.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let port = serde_json::from_str::<Value>(&line).unwrap()["port"]
        .as_u64()
        .unwrap();
    let base = format!("http://127.0.0.1:{port}/v1");
    let agent = local_agent();
    assert_eq!(
        agent
            .post(format!("{base}/shutdown"))
            .send_empty()
            .unwrap()
            .status(),
        404
    );
    assert_eq!(
        agent
            .put(format!("{base}/leases/a"))
            .send_empty()
            .unwrap()
            .status(),
        404
    );
    std::thread::sleep(Duration::from_millis(700));
    assert!(server.0.try_wait().unwrap().is_none());
}

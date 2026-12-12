use ggen::error::{Code, Error};
use ggen::joblog::Level;
use ggen::output::{Artifact, OutputWriter};
use ggen::server::jobs::Jobs;
use ggen::server::uploads::Uploads;
use ggen::session::Session;
use serde_json::{Value, json};
use std::{collections::HashMap, path::PathBuf};

mod support;
use support::assert_response;

struct TestSession;
impl Session for TestSession {
    fn generate(
        &mut self,
        _: &Value,
        progress: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        progress("sample", 1, 1);
        Ok(vec![image(b"output")])
    }
}
fn load(_: &str, _: &HashMap<String, PathBuf>, _: &str) -> Result<Box<dyn Session>, Error> {
    Ok(Box::new(TestSession))
}

fn image(pixels: &[u8]) -> Artifact {
    OutputWriter::new()
        .unwrap()
        .image("image".into(), |f| {
            let mut encoder = png::Encoder::new(f, pixels.len() as u32, 1);
            encoder.set_color(png::ColorType::Grayscale);
            let mut writer = encoder.write_header().map_err(std::io::Error::other)?;
            writer
                .write_image_data(pixels)
                .map_err(std::io::Error::other)
        })
        .unwrap()
}

fn output(jobs: &Jobs, id: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut jobs.output(id, "image", None).unwrap().0, &mut bytes).unwrap();
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut pixels).unwrap();
    pixels
}

#[test]
fn retries_and_outputs_follow_job_lifetime() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("weights"), []).unwrap();
    let c = json!({"file":"weights"});
    let mut request = json!({"kind":"krea2/image.generate","components":{"diffusionModel":c,"llm":c,"vae":c},
        "inputs":{"width":256,"height":256,"prompt":"a cat"},"params":{"seed":1}});
    let (jobs, t) = Jobs::with_loader(vec![dir.path().into()], "cpu".into(), load);
    for id in [".", ".."] {
        assert_eq!(
            jobs.submit(id, request.clone()).unwrap_err().code,
            Code::InputInvalid
        );
    }
    assert!(jobs.submit("a", request.clone()).unwrap().created);
    let mut job = jobs.get("a", None, 0).unwrap();
    while job["status"] != "succeeded" {
        assert_response("Job", &job);
        assert_ne!(job["status"], "failed");
        job = jobs.get("a", job["revision"].as_u64(), 1000).unwrap();
    }
    assert_response("Job", &job);
    assert_eq!(job["kind"], "krea2/image.generate");
    assert_eq!(job["request"]["params"]["steps"], 8);
    assert_eq!(job["request"]["components"]["vae"], c);
    assert_eq!(job["configId"], jobs.loaded()["configId"]);
    let listed = jobs.list(None).unwrap();
    assert_eq!(listed["jobs"][0]["id"], "a");
    for summary in listed["jobs"].as_array().unwrap() {
        assert_response("JobSummary", summary);
    }
    assert_eq!(jobs.list(Some("succeeded,failed")).unwrap(), listed);
    assert_eq!(jobs.list(Some("queued")).unwrap()["jobs"], json!([]));
    assert_eq!(
        jobs.list(Some("done")).unwrap_err().field.as_deref(),
        Some("status")
    );
    assert!(!jobs.submit("a", request.clone()).unwrap().created);
    request["params"]["seed"] = json!(2);
    let conflict = jobs.submit("a", request).unwrap_err();
    assert_eq!(conflict.code, Code::JobConflict);
    assert_response("Error", &conflict.to_json());
    assert_eq!(output(&jobs, "a"), b"output");
    assert_eq!(jobs.cancel("a").unwrap()["status"], "succeeded");
    assert_response("LoadedSession", &jobs.loaded());
    jobs.unload().unwrap();
    assert_eq!(jobs.loaded(), Value::Null);
    jobs.delete("a").unwrap();
    assert_eq!(jobs.get("a", None, 0).unwrap_err().code, Code::NotFound);
    jobs.stop();
    t.join().unwrap();
}

struct CancelSession;
impl Session for CancelSession {
    fn generate(
        &mut self,
        request: &Value,
        progress: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        if request["params"]["seed"] == 1 {
            while progress("sample", 0, 1) {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            let path = request["inputs"]["images"][0].as_str().unwrap();
            assert_eq!(
                std::fs::read(path).unwrap(),
                include_bytes!("models/media/reference.png").as_slice()
            );
            return Err(Error::internal("interrupted"));
        }
        Ok(vec![image(&[42])])
    }
}
fn cancel_loader(
    _: &str,
    _: &HashMap<String, PathBuf>,
    _: &str,
) -> Result<Box<dyn Session>, Error> {
    Ok(Box::new(CancelSession))
}

#[test]
fn delete_and_resubmit_while_cancel_unwinds() {
    let dir = tempfile::tempdir().unwrap();
    let mut request = support::with_default_components(
        serde_json::from_str(include_str!(
            "../examples/requests/minimax_h3.ref2va-video-generate.json"
        ))
        .unwrap(),
    );
    request["inputs"]["images"] = json!([{"upload": "sha256:7a583d0b8c402d8ed8a0fa5d1a678717ab57dc23d789244b10879d2d4d5b2b61"}]);
    request["inputs"]["guideImages"] = json!([]);
    request["inputs"]["guideAudios"] = json!([]);
    request["formats"] = json!({"images": "png"});
    for (slot, component) in request["components"].as_object_mut().unwrap() {
        *component = json!({"file": slot});
        std::fs::write(dir.path().join(slot), []).unwrap();
    }
    let uploads = Uploads::new().unwrap();
    let upload_id = request["inputs"]["images"][0]["upload"]
        .as_str()
        .unwrap()
        .to_owned();
    let bytes = include_bytes!("models/media/reference.png").as_slice();
    uploads.put(&upload_id, "image/png", bytes).unwrap();
    let original_path = uploads.path(&upload_id).unwrap();
    request["params"]["seed"] = json!(1);
    let (jobs, t) = Jobs::with_loader(vec![dir.path().into()], "cpu".into(), cancel_loader);
    let mut info = jobs
        .submit_with_uploads("id", request.clone(), Some(&uploads))
        .unwrap()
        .job;
    while info["status"] != "running" {
        assert_response("Job", &info);
        info = jobs.get("id", info["revision"].as_u64(), 1000).unwrap();
    }
    assert_response("Job", &info);
    assert_eq!(jobs.unload().unwrap_err().code, Code::JobConflict);
    assert_eq!(jobs.delete("id").unwrap_err().code, Code::JobConflict);
    assert!(uploads.delete(&upload_id));
    assert!(original_path.is_file());
    assert_eq!(
        jobs.submit_with_uploads("missing", request.clone(), Some(&uploads))
            .unwrap_err()
            .code,
        Code::InputInvalid
    );
    uploads.put(&upload_id, "image/png", bytes).unwrap();
    let new_path = uploads.path(&upload_id).unwrap();
    assert_ne!(original_path, new_path);
    assert_response("Job", &jobs.cancel("id").unwrap());
    jobs.delete("id").unwrap();
    request["params"]["seed"] = json!(2);
    let mut info = jobs
        .submit_with_uploads("id", request, Some(&uploads))
        .unwrap()
        .job;
    while info["status"] != "succeeded" {
        assert_ne!(info["status"], "failed");
        let revision = info["revision"].as_u64();
        info = jobs.get("id", revision, 10_000).unwrap();
        assert_ne!(info["revision"].as_u64(), revision);
    }
    assert_eq!(output(&jobs, "id"), vec![42]);
    assert!(!original_path.exists());
    assert!(new_path.is_file());
    jobs.stop();
    t.join().unwrap();
    assert!(uploads.delete(&upload_id));
    assert!(!new_path.exists());
}

#[test]
fn resident_configuration_runs_before_older_jobs() {
    use std::sync::atomic::{AtomicU8, Ordering};
    static ORDER: AtomicU8 = AtomicU8::new(0);
    struct Recording;
    impl Session for Recording {
        fn generate(
            &mut self,
            request: &Value,
            progress: &mut dyn FnMut(&str, i64, i64) -> bool,
        ) -> Result<Vec<Artifact>, Error> {
            if request["params"]["seed"] == 1 {
                while progress("sample", 0, 1) {
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
            }
            Ok(vec![image(&[ORDER.fetch_add(1, Ordering::SeqCst)])])
        }
    }
    let dir = tempfile::tempdir().unwrap();
    for f in ["a", "b"] {
        std::fs::write(dir.path().join(f), []).unwrap();
    }
    let (jobs, thread) = Jobs::with_loader(vec![dir.path().into()], "cpu".into(), |_, _, _| {
        Ok(Box::new(Recording))
    });
    let make = |file: &str, seed: u64| {
        let c = json!({"file":file});
        json!({"kind":"krea2/image.generate","components":{"diffusionModel":c,"llm":c,"vae":c},
            "inputs":{"width":256,"height":256,"prompt":"a"},"params":{"seed":seed}})
    };
    let wait = |id: &str, status: &str| {
        let mut job = jobs.get(id, None, 0).unwrap();
        while job["status"] != status {
            assert_ne!(job["status"], "failed");
            job = jobs.get(id, job["revision"].as_u64(), 1000).unwrap();
        }
    };
    jobs.submit("hold", make("a", 1)).unwrap();
    wait("hold", "running");
    jobs.submit("older", make("b", 2)).unwrap();
    jobs.submit("resident", make("a", 2)).unwrap();
    assert_eq!(jobs.get("resident", None, 0).unwrap()["queuePosition"], 0);
    assert_eq!(jobs.get("older", None, 0).unwrap()["queuePosition"], 1);
    jobs.cancel("hold").unwrap();
    wait("older", "succeeded");
    assert_eq!(output(&jobs, "resident"), vec![1]);
    assert_eq!(output(&jobs, "older"), vec![2]);
    jobs.stop();
    thread.join().unwrap();
}

#[cfg(unix)]
#[test]
fn valid_model_precedes_a_broken_symlink() {
    let first = tempfile::tempdir().unwrap();
    let second = tempfile::tempdir().unwrap();
    std::fs::write(first.path().join("weights"), []).unwrap();
    std::os::unix::fs::symlink("missing", second.path().join("weights")).unwrap();
    let c = json!({"file":"weights"});
    let request = json!({"kind":"krea2/image.generate",
        "components":{"diffusionModel":c,"llm":c,"vae":c},
        "inputs":{"width":256,"height":256,"prompt":"test"},"params":{"seed":1}});
    let (jobs, worker) = Jobs::with_loader(
        vec![first.path().into(), second.path().into()],
        "cpu".into(),
        load,
    );
    let mut job = jobs.submit("ordered", request).unwrap().job;
    while job["status"] != "succeeded" {
        assert_ne!(job["status"], "failed", "{job}");
        job = jobs.get("ordered", job["revision"].as_u64(), 1000).unwrap();
    }
    jobs.stop();
    worker.join().unwrap();
}

struct RepeatSession;
impl Session for RepeatSession {
    fn generate(
        &mut self,
        request: &Value,
        progress: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        for _ in 0..request["params"]["seed"].as_u64().unwrap() {
            progress("sample", 0, 1);
        }
        Ok(Vec::new())
    }
}

#[test]
fn unchanged_progress_keeps_the_revision() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("weights"), []).unwrap();
    let c = json!({"file":"weights"});
    let revision = |repeats: u64| {
        let (jobs, t) = Jobs::with_loader(vec![dir.path().into()], "cpu".into(), |_, _, _| {
            Ok(Box::new(RepeatSession))
        });
        let request = json!({"kind":"krea2/image.generate","components":{"diffusionModel":c,"llm":c,"vae":c},
            "inputs":{"width":256,"height":256,"prompt":"a cat"},"params":{"seed":repeats}});
        jobs.submit("a", request).unwrap();
        let mut job = jobs.get("a", None, 0).unwrap();
        while job["status"] != "succeeded" {
            assert_ne!(job["status"], "failed");
            job = jobs.get("a", job["revision"].as_u64(), 1000).unwrap();
        }
        jobs.stop();
        t.join().unwrap();
        job["revision"].as_u64().unwrap()
    };
    assert_eq!(revision(1), revision(50));
}

struct LoggingSession;
impl Session for LoggingSession {
    fn generate(
        &mut self,
        request: &Value,
        _: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        ggen::joblog::write(Level::Info, "first\nsec");
        ggen::joblog::write(Level::Warn, "third");
        if request["params"]["seed"] == 2 {
            return Err(Error::internal("broken"));
        }
        Ok(vec![image(b"output")])
    }
}

#[test]
fn log_records_count_toward_the_revision() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("weights"), []).unwrap();
    let c = json!({"file":"weights"});
    let (jobs, t) = Jobs::with_loader(vec![dir.path().into()], "cpu".into(), |_, _, _| {
        Ok(Box::new(LoggingSession))
    });
    let run = |id: &str, seed: u64| {
        let request = json!({"kind":"krea2/image.generate","components":{"diffusionModel":c,"llm":c,"vae":c},
            "inputs":{"width":256,"height":256,"prompt":"a cat"},"params":{"seed":seed}});
        jobs.submit(id, request).unwrap();
        let mut job = jobs.get(id, None, 0).unwrap();
        let mut counts = vec![job["logCount"].as_u64().unwrap()];
        while !matches!(job["status"].as_str(), Some("succeeded" | "failed")) {
            job = jobs.get(id, job["revision"].as_u64(), 1000).unwrap();
            assert_response("Job", &job);
            counts.push(job["logCount"].as_u64().unwrap());
        }
        assert!(counts.is_sorted());
        let (records, next) = jobs.log(id, 1).unwrap();
        assert_eq!(next as u64, *counts.last().unwrap());
        records
    };
    assert_eq!(
        run("ok", 1),
        [
            json!({"level": "info", "message": "sec"}),
            json!({"level": "warn", "message": "third"}),
        ]
    );
    assert_eq!(
        run("failing", 2)[2],
        json!({"level": "error", "message": "broken"})
    );
    jobs.stop();
    t.join().unwrap();
}

#[test]
fn loras_are_resolved_and_change_the_session() {
    static LOADS: std::sync::Mutex<Vec<Vec<String>>> = std::sync::Mutex::new(Vec::new());
    let dir = tempfile::tempdir().unwrap();
    for f in ["weights", "turbo"] {
        std::fs::write(dir.path().join(f), []).unwrap();
    }
    let (jobs, thread) = Jobs::with_loader(vec![dir.path().into()], "cpu".into(), |_, paths, _| {
        let mut keys: Vec<_> = paths.keys().cloned().collect();
        keys.sort();
        LOADS.lock().unwrap().push(keys);
        Ok(Box::new(TestSession))
    });
    let run = |id: &str, strength: f64| {
        let c = json!({"file":"weights"});
        let request = json!({"kind":"minimax_h3:ref2va/video.generate",
            "components":{"diffusionModel":{"file":"weights","loras":[{"file":"turbo","strength":strength}]},
                "llm":c,"vae":c,"audioVae":c},
            "inputs":{"prompt":"a","width":320,"height":192},"params":{"seed":1},
            "formats":{"images":"png"}});
        jobs.submit(id, request).unwrap();
        let mut job = jobs.get(id, None, 0).unwrap();
        while job["status"] != "succeeded" {
            assert_ne!(job["status"], "failed", "{job}");
            job = jobs.get(id, job["revision"].as_u64(), 1000).unwrap();
        }
    };
    run("first", 1.0);
    run("same", 1.0);
    run("weaker", 0.5);
    std::fs::write(dir.path().join("turbo"), b"new adapter").unwrap();
    run("replaced", 0.5);
    let loads = LOADS.lock().unwrap();
    assert_eq!(loads.len(), 3);
    assert_eq!(
        loads[0],
        [
            "audioVae",
            "diffusionModel",
            "diffusionModel.loras[0]",
            "llm",
            "vae"
        ]
    );
    jobs.stop();
    thread.join().unwrap();
}

#[test]
fn a_variant_loads_its_own_session_and_is_reported_as_loaded() {
    static LOADS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("weights"), []).unwrap();
    let (jobs, thread) = Jobs::with_loader(vec![dir.path().into()], "cpu".into(), |_, _, _| {
        LOADS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Ok(Box::new(TestSession))
    });
    let run = |id: &str, kind: &str| {
        let c = json!({"file":"weights"});
        let request = json!({"kind":kind,
            "components":{"diffusionModel":c,"llm":c,"vae":c,"audioVae":c},
            "inputs":{"prompt":"a","width":320,"height":192},"params":{"seed":1},
            "formats":{"images":"png"}});
        jobs.submit(id, request).unwrap();
        let mut job = jobs.get(id, None, 0).unwrap();
        while job["status"] != "succeeded" {
            assert_ne!(job["status"], "failed", "{job}");
            job = jobs.get(id, job["revision"].as_u64(), 1000).unwrap();
        }
        let mut loaded = jobs.loaded();
        assert_eq!(loaded["configId"], job["configId"]);
        assert_response("LoadedSession", &loaded);
        loaded.as_object_mut().unwrap().remove("configId");
        loaded
    };
    assert_eq!(
        run("ref2va", "minimax_h3:ref2va/video.generate"),
        json!({"family": "minimax_h3", "variant": "ref2va"})
    );
    assert_eq!(
        run("default", "minimax_h3/video.generate"),
        json!({"family": "minimax_h3"})
    );
    assert_eq!(LOADS.load(std::sync::atomic::Ordering::Relaxed), 2);
    jobs.stop();
    thread.join().unwrap();
}

#[test]
fn only_reused_generation_retries_out_of_memory() {
    use std::sync::{OnceLock, mpsc};
    use std::time::Duration;

    enum Event {
        Load(mpsc::Sender<()>),
        Generate(Value, mpsc::Sender<Result<Vec<Artifact>, Error>>),
    }
    static EVENTS: OnceLock<mpsc::Sender<Event>> = OnceLock::new();
    struct ControlledSession;
    impl Session for ControlledSession {
        fn generate(
            &mut self,
            request: &Value,
            _: &mut dyn FnMut(&str, i64, i64) -> bool,
        ) -> Result<Vec<Artifact>, Error> {
            let (reply, wait) = mpsc::channel();
            EVENTS
                .get()
                .unwrap()
                .send(Event::Generate(request.clone(), reply))
                .unwrap();
            wait.recv().unwrap()
        }
    }

    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("weights"), []).unwrap();
    let (send, events) = mpsc::channel();
    EVENTS.set(send).unwrap();
    let (jobs, worker) = Jobs::with_loader(vec![dir.path().into()], "cpu".into(), |_, _, _| {
        let (reply, wait) = mpsc::channel();
        EVENTS.get().unwrap().send(Event::Load(reply)).unwrap();
        wait.recv().unwrap();
        Ok(Box::new(ControlledSession))
    });
    let component = json!({"file":"weights"});
    let request = json!({"kind":"krea2/image.generate",
        "components":{"diffusionModel":component,"llm":component,"vae":component},
        "inputs":{"width":256,"height":256,"prompt":"test"},"params":{"seed":1}});
    let submit = |id| jobs.submit(id, request.clone()).unwrap();
    let next = || events.recv_timeout(Duration::from_secs(5)).unwrap();
    let load = || match next() {
        Event::Load(reply) => reply,
        _ => panic!("expected load"),
    };
    let generate = || match next() {
        Event::Generate(request, reply) => (request, reply),
        _ => panic!("expected generate"),
    };
    let wait = |id, status| {
        let mut job = jobs.get(id, None, 0).unwrap();
        while job["status"] != status {
            let revision = job["revision"].as_u64();
            job = jobs.get(id, revision, 5000).unwrap();
            assert_ne!(revision, job["revision"].as_u64());
        }
        job
    };
    let oom = || Err(Error::out_of_memory("test allocation"));

    submit("warmup");
    load().send(()).unwrap();
    generate().1.send(Ok(Vec::new())).unwrap();
    wait("warmup", "succeeded");

    for (id, succeeds) in [("recover", true), ("exhausted", false)] {
        submit(id);
        let (first, reply) = generate();
        let started = jobs.get(id, None, 0).unwrap()["startedAt"].clone();
        reply.send(oom()).unwrap();
        let resume = load();
        let loading = jobs.get(id, None, 0).unwrap();
        assert_eq!(loading["status"], "loading");
        assert_eq!(loading["fraction"], Value::Null);
        assert_eq!(jobs.loaded(), Value::Null);
        resume.send(()).unwrap();
        let (retry, reply) = generate();
        assert_eq!(first, retry);
        if succeeds {
            reply.send(Ok(vec![image(b"recovered")])).unwrap();
            assert_eq!(wait(id, "succeeded")["startedAt"], started);
            assert_eq!(output(&jobs, id), b"recovered");
        } else {
            reply.send(oom()).unwrap();
            assert_eq!(
                wait(id, "failed")["error"]["code"],
                Code::OutOfMemory.as_str()
            );
        }
        let retries: Vec<_> = (jobs.log(id, 0).unwrap().0.into_iter())
            .filter(|r| {
                r["message"]
                    .as_str()
                    .unwrap()
                    .starts_with("Retrying generation")
            })
            .collect();
        assert_eq!(retries.len(), 1);
        assert_eq!(retries[0]["level"], "warn");
    }

    submit("cancel");
    let (_, reply) = generate();
    jobs.cancel("cancel").unwrap();
    reply.send(oom()).unwrap();
    submit("next");
    generate().1.send(Ok(Vec::new())).unwrap();
    wait("next", "succeeded");
    assert_eq!(jobs.get("cancel", None, 0).unwrap()["status"], "cancelled");
    assert!(jobs.log("cancel", 0).unwrap().0.is_empty());

    submit("cancel-reload");
    generate().1.send(oom()).unwrap();
    let resume = load();
    jobs.cancel("cancel-reload").unwrap();
    resume.send(()).unwrap();
    submit("non-oom");
    generate()
        .1
        .send(Err(Error::internal("test failure")))
        .unwrap();
    assert_eq!(
        wait("non-oom", "failed")["error"]["code"],
        Code::Internal.as_str()
    );
    assert_eq!(
        jobs.get("cancel-reload", None, 0).unwrap()["status"],
        "cancelled"
    );

    jobs.unload().unwrap();
    submit("fresh");
    load().send(()).unwrap();
    generate().1.send(oom()).unwrap();
    assert_eq!(
        wait("fresh", "failed")["error"]["code"],
        Code::OutOfMemory.as_str()
    );

    jobs.stop();
    worker.join().unwrap();
}

#[test]
fn session_reloads_when_weights_change_in_place() {
    use sha2::{Digest, Sha256};

    struct Weights(Vec<u8>);
    impl Session for Weights {
        fn generate(
            &mut self,
            _: &Value,
            _: &mut dyn FnMut(&str, i64, i64) -> bool,
        ) -> Result<Vec<Artifact>, Error> {
            Ok(vec![image(&self.0)])
        }
    }

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("weights");
    let (jobs, worker) = Jobs::with_loader(vec![dir.path().into()], "cpu".into(), |_, paths, _| {
        Ok(Box::new(Weights(std::fs::read(&paths["diffusionModel"])?)))
    });
    let run = |id: &str, bytes: &[u8], pinned: bool, modified: u64| {
        std::fs::write(&path, bytes).unwrap();
        std::fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(modified))
            .unwrap();
        let mut model = json!({"file":"weights"});
        if pinned {
            model["sha256"] = json!(format!("{:x}", Sha256::digest(bytes)));
        }
        let c = json!({"file":"weights"});
        let body = json!({"kind":"krea2/image.generate",
            "components":{"diffusionModel":model,"llm":c,"vae":c},
            "inputs":{"width":256,"height":256,"prompt":"a cat"},"params":{"seed":1}});
        let mut job = jobs.submit(id, body).unwrap().job;
        while job["status"] != "succeeded" {
            assert_ne!(job["status"], "failed", "{job}");
            job = jobs.get(id, job["revision"].as_u64(), 1000).unwrap();
        }
        assert_eq!(output(&jobs, id), bytes);
        job["configId"].clone()
    };
    assert_ne!(run("a", b"a", true, 1), run("b", b"b", true, 2));
    assert_eq!(run("c", b"c", false, 3), run("d", b"d", false, 4));
    jobs.stop();
    worker.join().unwrap();
}

#[test]
fn model_records_check_the_requested_sha256() {
    use sha2::{Digest, Sha256};
    use std::io::{Read, Write};

    let dir = tempfile::tempdir().unwrap();
    let weights = dir.path().join("weights");
    let record = dir.path().join("weights.ggen.json");
    std::fs::write(&weights, b"abc").unwrap();
    let digest = format!("{:x}", Sha256::digest(b"abc"));
    let wrong = "0".repeat(64);
    let mtime = weights
        .metadata()
        .unwrap()
        .modified()
        .unwrap()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u64;
    let write_record = |mtime: u64, sha256: &str| {
        std::fs::write(
            &record,
            json!({"size":3,"mtimeNs":mtime,"sha256":sha256}).to_string(),
        )
        .unwrap();
    };
    let recorded =
        || -> Value { serde_json::from_slice(&std::fs::read(&record).unwrap()).unwrap() };
    let request = |model: Value| {
        let c = json!({"file":"weights"});
        json!({"kind":"krea2/image.generate","components":{"diffusionModel":model,"llm":c,"vae":c},
            "inputs":{"width":256,"height":256,"prompt":"a cat"},"params":{"seed":1}})
    };
    let (jobs, worker) = Jobs::with_loader(vec![dir.path().into()], "cpu".into(), load);
    let finish = |id: &str, model: Value| {
        let mut job = jobs.submit(id, request(model)).unwrap().job;
        while !matches!(job["status"].as_str(), Some("succeeded" | "failed")) {
            job = jobs.get(id, job["revision"].as_u64(), 1000).unwrap();
        }
        job
    };

    let job = finish("unrecorded", json!({"file":"weights","sha256":wrong}));
    assert_eq!(job["status"], "failed", "{job}");
    assert_eq!(job["error"]["code"], "MODEL_UNAVAILABLE");
    assert_eq!(recorded()["sha256"], digest);

    let error = jobs
        .submit("current", request(json!({"file":"weights","sha256":wrong})))
        .unwrap_err();
    assert_eq!(error.code, Code::ModelUnavailable);
    assert_eq!(error.field.as_deref(), Some("components.diffusionModel"));
    let job = finish("current", json!({"file":"weights","sha256":digest}));
    assert_eq!(job["status"], "succeeded", "{job}");

    write_record(0, &wrong);
    let job = finish("stale", json!({"file":"weights","sha256":digest}));
    assert_eq!(job["status"], "succeeded", "{job}");
    assert_eq!(
        recorded(),
        json!({"size":3,"mtimeNs":mtime,"sample":digest,"sha256":digest})
    );

    std::fs::write(
        &record,
        json!({"size":3,"mtimeNs":0,"sample":digest,"sha256":wrong}).to_string(),
    )
    .unwrap();
    let error = jobs
        .submit("moved", request(json!({"file":"weights","sha256":digest})))
        .unwrap_err();
    assert_eq!(error.code, Code::ModelUnavailable);
    assert_eq!(
        recorded(),
        json!({"size":3,"mtimeNs":mtime,"sample":digest,"sha256":wrong})
    );

    write_record(0, &digest);
    let job = finish("mismatch", json!({"file":"weights","sha256":wrong}));
    assert_eq!(job["status"], "failed", "{job}");
    assert_eq!(job["error"]["code"], "MODEL_UNAVAILABLE");
    assert_eq!(recorded()["mtimeNs"], mtime);

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/weights", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let mut stream = loop {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0; 1024];
            let _ = stream.read(&mut request).unwrap();
            if !request.starts_with(b"HEAD ") {
                break stream;
            }
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\nConnection: close\r\n\r\n")
                .unwrap();
        };
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\nConnection: close\r\n\r\nabc")
            .unwrap();
    });
    let job = finish(
        "download",
        json!({"file":"downloaded","url":url,"sha256":digest.to_ascii_uppercase()}),
    );
    server.join().unwrap();
    assert_eq!(job["status"], "succeeded", "{job}");
    let downloaded: Value =
        serde_json::from_slice(&std::fs::read(dir.path().join("downloaded.ggen.json")).unwrap())
            .unwrap();
    assert_eq!(downloaded["sha256"], digest);
    assert_eq!(downloaded["sample"], digest);
    assert_eq!(downloaded["size"], 3);

    jobs.stop();
    worker.join().unwrap();
}

#[test]
fn verified_fetches_rehash_recorded_weights() {
    use sha2::{Digest, Sha256};

    let dir = tempfile::tempdir().unwrap();
    let weights = dir.path().join("weights");
    std::fs::write(&weights, b"abd").unwrap();
    let mtime = weights.metadata().unwrap().modified().unwrap();
    let digest = format!("{:x}", Sha256::digest(b"abc"));
    let nanos = mtime
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u64;
    std::fs::write(
        dir.path().join("weights.ggen.json"),
        json!({"size":3,"mtimeNs":nanos,"sha256":digest}).to_string(),
    )
    .unwrap();
    let (jobs, worker) = Jobs::with_loader(vec![dir.path().into()], "cpu".into(), load);
    let finish = |id: &str, verify: bool| {
        let c = json!({"file":"weights","sha256":digest});
        let body = json!({"kind":"fetch","verify":verify,"model":{"kind":"krea2/image.generate",
            "components":{"diffusionModel":c,"llm":c,"vae":c}}});
        let mut job = jobs.submit(id, body).unwrap().job;
        while !matches!(job["status"].as_str(), Some("succeeded" | "failed")) {
            job = jobs.get(id, job["revision"].as_u64(), 1000).unwrap();
        }
        job
    };

    assert_eq!(finish("trusted", false)["status"], "succeeded");
    let job = finish("verified", true);
    assert_eq!(job["status"], "failed", "{job}");
    assert_eq!(job["error"]["code"], "MODEL_UNAVAILABLE");

    std::fs::write(&weights, b"abc").unwrap();
    let nanos = weights
        .metadata()
        .unwrap()
        .modified()
        .unwrap()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u64;
    std::fs::write(
        dir.path().join("weights.ggen.json"),
        json!({"size":3,"mtimeNs":nanos,"sha256":"0".repeat(64)}).to_string(),
    )
    .unwrap();
    let job = finish("rehashed", true);
    assert_eq!(job["status"], "succeeded", "{job}");

    let error = jobs
        .submit(
            "invalid",
            json!({"kind":"fetch","verify":1,"model":{"kind":"krea2/image.generate"}}),
        )
        .unwrap_err();
    assert_eq!(error.code, Code::InputInvalid);
    assert_eq!(error.field.as_deref(), Some("verify"));

    jobs.stop();
    worker.join().unwrap();
}

#[test]
fn omitted_seed_is_filled_at_submission_and_resubmission_returns_the_job() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("weights"), []).unwrap();
    let c = json!({"file":"weights"});
    let request = json!({"kind":"krea2/image.generate","components":{"diffusionModel":c,"llm":c,"vae":c},
        "inputs":{"width":256,"height":256,"prompt":"a cat"},"params":{}});
    let (jobs, t) = Jobs::with_loader(vec![dir.path().into()], "cpu".into(), load);
    let first = jobs.submit("a", request.clone()).unwrap();
    assert!(first.created);
    let seed = &first.job["request"]["params"]["seed"];
    assert!(seed.is_u64(), "{seed}");
    let again = jobs.submit("a", request.clone()).unwrap();
    assert!(!again.created);
    assert_eq!(&again.job["request"]["params"]["seed"], seed);
    let other = jobs.submit("b", request).unwrap();
    assert_ne!(&other.job["request"]["params"]["seed"], seed);
    jobs.stop();
    t.join().unwrap();
}

#[test]
fn finished_jobs_expire_after_the_ttl() {
    let dir = tempfile::tempdir().unwrap();
    let (jobs, worker) = Jobs::fake(vec![dir.path().into()]);
    jobs.set_ttl(std::time::Duration::from_millis(300));
    let request = json!({"kind": "krea2/image.generate",
        "inputs": {"prompt": "a", "width": 256, "height": 256}, "params": {"seed": 1, "steps": 1}});
    let submitted = jobs.submit("a", request.clone()).unwrap();
    assert_eq!(submitted.job["expiresAt"], Value::Null);
    let mut job = submitted.job;
    while job["status"] != "succeeded" {
        job = jobs.get("a", job["revision"].as_u64(), 1000).unwrap();
    }
    let finished =
        chrono::DateTime::parse_from_rfc3339(job["finishedAt"].as_str().unwrap()).unwrap();
    let expires = chrono::DateTime::parse_from_rfc3339(job["expiresAt"].as_str().unwrap()).unwrap();
    assert_eq!((expires - finished).num_milliseconds(), 300);
    assert!(!jobs.submit("a", request.clone()).unwrap().created);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while jobs.get("a", None, 0).is_ok() {
        assert!(std::time::Instant::now() < deadline, "job did not expire");
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert_eq!(jobs.get("a", None, 0).unwrap_err().code, Code::NotFound);
    assert!(jobs.submit("a", request).unwrap().created);
    jobs.stop();
    worker.join().unwrap();
}

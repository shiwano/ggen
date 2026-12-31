use super::weights::Meter;
use super::worker::Injected;
use super::*;
use crate::{error::Code, output::Artifact, server::uploads::Uploads, session::Session};
use sha2::{Digest, Sha256};

#[test]
fn statuses_match_the_job_schema() {
    let statuses: Vec<_> = Status::ALL.iter().map(|status| status.as_str()).collect();
    let schema = &crate::openapi::openapi()["components"]["schemas"]["JobStatus"];
    assert_eq!(schema["enum"], json!(statuses));
}

#[test]
fn session_release_keeps_job_state_accessible() {
    use std::sync::mpsc::{self, Sender};

    struct BlockingDrop(Sender<Sender<()>>);

    impl Session for BlockingDrop {
        fn run(
            &mut self,
            _: &Value,
            _: &mut dyn FnMut(&str, i64, i64) -> bool,
        ) -> Result<Vec<Artifact>, Error> {
            Ok(Vec::new())
        }
    }

    impl Drop for BlockingDrop {
        fn drop(&mut self) {
            let (release, wait) = mpsc::channel();
            if self.0.send(release).is_ok() {
                let _ = wait.recv();
            }
        }
    }

    let timeout = Duration::from_secs(5);
    let dir = tempfile::tempdir().unwrap();
    for file in ["first", "second"] {
        std::fs::write(dir.path().join(file), []).unwrap();
    }
    let (release_started, releases) = mpsc::channel();
    let (jobs, worker) = Jobs::spawn(
        vec![dir.path().into()],
        "cpu".into(),
        Vec::new(),
        true,
        Injected(move |_: &str, _: &Paths, _: &str| -> LoadedSession {
            Ok(Box::new(BlockingDrop(release_started.clone())))
        }),
    );
    let submit = |file: &str| {
        let component = json!({"file":file});
        jobs.submit(
            file,
            json!({"kind":"krea2/image.generate",
                "components":{"diffusionModel":component,"llm":component,"vae":component},
                "inputs":{"width":256,"height":256,"prompt":"test","seed":1}}),
        )
        .unwrap();
    };
    let wait_for_success = |id: &str| {
        let mut info = jobs.get(id, None, 0).unwrap();
        while info["status"] != "succeeded" {
            assert_ne!(info["status"], "failed");
            let revision = info["revision"].as_u64();
            info = jobs.get(id, revision, timeout.as_millis() as u64).unwrap();
            assert_ne!(info["revision"].as_u64(), revision);
        }
    };
    let inspect = || {
        let (send, recv) = mpsc::channel();
        let jobs = jobs.clone();
        std::thread::spawn(move || {
            let loaded = jobs.loaded();
            let status = jobs.get("second", None, 0).unwrap()["status"].clone();
            let state = jobs.state.lock().unwrap();
            let _ = send.send((loaded, status, state.unloaded == state.unload));
        });
        recv.recv_timeout(timeout).unwrap()
    };

    submit("first");
    wait_for_success("first");
    submit("second");
    let release = releases.recv_timeout(timeout).unwrap();
    assert_eq!(inspect(), (Value::Null, json!("loading"), true));
    release.send(()).unwrap();
    wait_for_success("second");

    let unload = {
        let jobs = jobs.clone();
        std::thread::spawn(move || jobs.unload())
    };
    let release = releases.recv_timeout(timeout).unwrap();
    assert_eq!(inspect(), (Value::Null, json!("succeeded"), false));
    release.send(()).unwrap();
    unload.join().unwrap().unwrap();
    assert_eq!(inspect(), (Value::Null, json!("succeeded"), true));

    jobs.stop();
    worker.join().unwrap();
}

#[test]
fn offline_locate_never_downloads() {
    let dir = tempfile::tempdir().unwrap();
    let jobs = Jobs::new(vec![dir.path().into()], vec!["127.0.0.1".into()], true);
    jobs.set_offline();
    let component = json!({"file": "127.0.0.1/model.gguf", "url": "http://127.0.0.1:9/model.gguf"});
    let meter = Meter {
        id: "job",
        seq: 0,
        index: None,
        sizes: None,
        verify: false,
    };
    let error = jobs
        .resolve(&meter, "model", &component, true)
        .unwrap_err()
        .message;
    assert!(error.contains("--offline"), "{error}");
    assert!(!dir.path().join("127.0.0.1").exists());
}

#[test]
fn locate_tells_a_stop_and_a_local_error_from_an_unavailable_model() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("model.gguf"), b"weights").unwrap();
    let jobs = |dir: &std::path::Path| Jobs::new(vec![dir.into()], vec!["127.0.0.1".into()], true);
    let meter = Meter {
        id: "job",
        seq: 0,
        index: None,
        sizes: None,
        verify: true,
    };

    let stopped = jobs(dir.path());
    stopped.stop();
    let component = json!({"file": "model.gguf", "sha256": "0".repeat(64)});
    let error = stopped.resolve(&meter, "model", &component, true);
    assert_eq!(error.unwrap_err().code, Code::Cancelled);

    let component = json!({"file": "127.0.0.1/model.gguf", "url": "http://127.0.0.1:9/model.gguf"});
    let error = jobs(&dir.path().join("model.gguf")).resolve(&meter, "model", &component, true);
    assert_eq!(error.unwrap_err().code, Code::Internal);
}

#[test]
fn drama_queue_prioritizes_only_jobs_that_can_reuse_the_speech_session() {
    let dir = tempfile::tempdir().unwrap();
    for file in ["older.gguf", "speech.gguf", "asr.gguf"] {
        std::fs::write(dir.path().join(file), []).unwrap();
    }
    let jobs = Jobs::new(vec![dir.path().into()], Vec::new(), true);
    let uploads = Uploads::new().unwrap();
    let mut wav = Vec::new();
    std::io::Read::read_to_end(
        &mut crate::output::pcm_wav(
            &mut crate::output::OutputWriter::new().unwrap(),
            "audio",
            1,
            16000,
            &[0.0; 16],
        )
        .unwrap()
        .reader()
        .unwrap(),
        &mut wav,
    )
    .unwrap();
    let upload = format!("sha256:{:x}", Sha256::digest(&wav));
    uploads.put(&upload, "audio/wav", wav.as_slice()).unwrap();
    let mut body = json!({
        "kind":"fish_drama3/audio.speech",
        "components":{"model":{"file":"older.gguf"}},
        "inputs":{"prompt":"Hello."}
    });
    jobs.submit("older", body.clone()).unwrap();
    body["components"]["model"]["file"] = json!("speech.gguf");
    body["components"]["asr"] = json!({"file":"asr.gguf"});
    body["inputs"]["references"] = json!([{"audio":{"upload":upload}}]);
    jobs.submit_with_uploads("transcribe", body.clone(), Some(&uploads))
        .unwrap();
    body["inputs"]["references"][0]["text"] = json!("Good morning.");
    jobs.submit_with_uploads("reuse", body, Some(&uploads))
        .unwrap();

    let mut state = jobs.state.lock().unwrap();
    state.loaded = Some(Loaded {
        config: state.jobs["transcribe"].config.clone(),
        family: "fish_drama3".into(),
        variant: None,
    });
    assert_eq!(state.jobs["transcribe"].config, state.jobs["reuse"].config);
    assert_eq!(state.queue(), ["reuse", "older", "transcribe"]);
}

#[test]
fn integral_floats_are_submitted_as_integers() {
    assert_eq!(
        integral_numbers(json!({"steps":8.0,"cfgScale":4.5,"frames":[{"frame":2.0}],"big":1e300})),
        json!({"steps":8,"cfgScale":4.5,"frames":[{"frame":2}],"big":1e300})
    );
}

#[test]
fn stopping_when_idle_waits_for_jobs_and_refuses_later_submissions() {
    let dir = tempfile::tempdir().unwrap();
    let (jobs, worker) = Jobs::fake(vec![dir.path().into()]);
    let request = |prompt: &str| {
        json!({"kind": "krea2/image.generate",
            "inputs": {"prompt": prompt, "width": 256, "height": 256, "steps": 50}})
    };
    jobs.submit("first", request("first")).unwrap();
    assert!(!jobs.stop_if_idle(0));
    assert!(!jobs.stop_if_idle(1));
    let mut info = jobs.get("first", None, 0).unwrap();
    while info["status"] != "succeeded" {
        info = jobs.get("first", info["revision"].as_u64(), 1000).unwrap();
    }
    assert!(!jobs.stop_if_idle(0));
    assert!(jobs.stop_if_idle(1));
    let error = jobs.submit("second", request("second")).unwrap_err();
    assert_eq!(error.code, Code::ServerStopping);
    worker.join().unwrap();
}

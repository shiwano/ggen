use super::*;

#[test]
fn directory_names_differ_by_case_and_stay_inside_the_output_directory() {
    assert_eq!(directory_name("take-1"), "take-1");
    assert_eq!(directory_name("Take"), "_54ake");
    assert_eq!(directory_name(".."), "_2e_2e");
    assert_eq!(directory_name("a_b"), "a_5fb");
    assert_eq!(directory_name("nul"), "_6eul");
    assert_eq!(directory_name("com1"), "_63om1");
    assert_eq!(directory_name("com"), "com");
    let long = directory_name(&"A".repeat(128));
    assert_eq!(long.len(), 117);
    assert_ne!(long, directory_name(&format!("{}B", "A".repeat(127))));
}

#[test]
fn lines_longer_than_the_limit_are_reported_and_skipped() {
    let (send, lines) = mpsc::channel();
    read_lines(&b"{}\n0123456789\n\r\n{\"a\":1}"[..], 8, send);
    let lines: Vec<_> = lines
        .into_iter()
        .map(|line| match line {
            Line::Text(text) => String::from_utf8(text).unwrap(),
            Line::TooLarge => "!".into(),
        })
        .collect();
    assert_eq!(lines, ["{}", "!", "{\"a\":1}"]);
}

#[test]
fn media_types_are_detected_from_content() {
    assert_eq!(media_type(b"\x89PNG\r\n\x1a\n...."), Some("image/png"));
    assert_eq!(media_type(b"RIFF\0\0\0\0WAVE"), Some("audio/wav"));
    assert_eq!(media_type(b"\x1a\x45\xdf\xa3\x01"), Some("video/webm"));
    assert_eq!(media_type(b"GIF89a"), None);
}

/// Succeeds at once with its outputs, each of which reads as a WAV header.
#[derive(Default)]
struct Finishing {
    outputs: Value,
    /// Breaks the next read of an output.
    broken: AtomicBool,
    submits: AtomicU64,
    reads: AtomicU64,
    deleted: AtomicU64,
}

impl Finishing {
    fn new(outputs: Value) -> Arc<Self> {
        Arc::new(Self {
            outputs,
            ..Self::default()
        })
    }

    fn speech() -> Arc<Self> {
        Self::new(json!([{"name": "audio", "type": "audio", "mediaType": "audio/wav"}]))
    }
}

struct Broken;

impl Read for Broken {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::other("connection reset"))
    }
}

impl Backend for Arc<Finishing> {
    fn health(&self) -> Result<Value, Error> {
        Ok(json!({}))
    }
    fn upload(&self, _: &str, _: &str, _: &Upload) -> Result<(), Error> {
        Ok(())
    }
    fn submit(&self, _: &str, _: &Value) -> Result<Value, Error> {
        self.submits.fetch_add(1, Ordering::Relaxed);
        Ok(json!({"status": "succeeded", "outputs": self.outputs}))
    }
    fn cancel(&self, _: &str) -> Result<Value, Error> {
        unreachable!()
    }
    fn wait(&self, _: &str, _: u64) -> Result<Wait, Error> {
        unreachable!()
    }
    fn output(&self, _: &str, _: &str, _: Option<usize>) -> Result<Box<dyn Read>, Error> {
        self.reads.fetch_add(1, Ordering::Relaxed);
        let data = io::Cursor::new(b"RIFF".to_vec());
        if self.broken.swap(false, Ordering::Relaxed) {
            Ok(Box::new(data.chain(Broken)))
        } else {
            Ok(Box::new(data))
        }
    }
    fn log(&self, _: &str, _: usize) -> Result<Vec<Value>, Error> {
        Ok(vec![])
    }
    fn delete(&self, _: &str) {
        self.deleted.fetch_add(1, Ordering::Relaxed);
    }
}

fn shared<B: Backend>(
    backend: B,
    dir: &Path,
    ttl: Option<Duration>,
) -> (Arc<Shared<B>>, mpsc::Receiver<Value>) {
    let (send, messages) = mpsc::channel();
    let shared = Shared::new(backend, dir.to_owned(), ttl, move |message| {
        let _ = send.send(message.clone());
    });
    (Arc::new(shared), messages)
}

#[test]
fn outputs_that_failed_to_save_are_fetched_again_on_resubmit() {
    let backend = Finishing::speech();
    backend.broken.store(true, Ordering::Relaxed);
    let dir = tempfile::tempdir().unwrap();
    let (shared, messages) = shared(backend.clone(), dir.path(), None);
    let request = json!({"kind": "a/audio.speech"});
    let files = || std::fs::read_dir(dir.path().join("a")).unwrap().count();

    shared.submit(&Submission::new("a", &request));
    assert_eq!(messages.try_recv().unwrap()["type"], "failed");
    assert_eq!(backend.deleted.load(Ordering::Relaxed), 0);
    assert_eq!(files(), 0);

    shared.submit(&Submission::new("a", &request));
    for watcher in std::mem::take(&mut *shared.watchers.lock().unwrap()) {
        watcher.join().unwrap();
    }
    let succeeded = messages.try_recv().unwrap();
    assert_eq!(succeeded["type"], "succeeded", "{succeeded}");
    let file = succeeded["outputs"][0]["file"].as_str().unwrap();
    assert_eq!(std::fs::read(file).unwrap(), b"RIFF");
    assert_eq!(backend.deleted.load(Ordering::Relaxed), 1);
    assert_eq!(files(), 1);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |path| std::fs::metadata(path).unwrap().permissions().mode();
        let created = dir.path().join("created");
        File::create(&created).unwrap();
        assert_eq!(mode(Path::new(file)), mode(&created));
    }

    shared.submit(&Submission::new("a", &request));
    assert_eq!(messages.try_recv().unwrap(), succeeded);
    assert_eq!(backend.reads.load(Ordering::Relaxed), 2);
    assert_eq!(backend.submits.load(Ordering::Relaxed), 1);

    backend.broken.store(true, Ordering::Relaxed);
    shared.submit(&Submission::new("b", &request));
    assert_eq!(messages.try_recv().unwrap()["type"], "failed");
    shared.entries.lock().unwrap().get_mut("b").unwrap().expires = Some(Instant::now());
    shared.expire();
    assert_eq!(backend.deleted.load(Ordering::Relaxed), 2);
}

#[test]
fn a_job_run_again_after_it_expired_writes_to_another_path() {
    let dir = tempfile::tempdir().unwrap();
    let ttl = Some(Duration::from_secs(3600));
    let (shared, messages) = shared(Finishing::speech(), dir.path(), ttl);
    let run = |id: &str| {
        shared.submit(&Submission::new(id, &json!({"kind": "a/audio.speech"})));
        let message = messages.try_recv().unwrap();
        PathBuf::from(message["outputs"][0]["file"].as_str().unwrap())
    };
    let first = run("a");
    let other = run("b");
    shared.expire();
    assert_eq!(run("a"), first);
    assert!(first.exists());

    shared.entries.lock().unwrap().get_mut("a").unwrap().expires = Some(Instant::now());
    shared.expire();
    assert!(!first.exists());
    assert!(other.exists());
    let again = run("a");
    assert_ne!(again, first);
    assert!(again.exists());
}

#[test]
fn malformed_outputs_fail_the_job() {
    for outputs in [
        json!([{"type": "audio", "mediaType": "audio/wav"}]),
        json!([{"name": 1, "type": "audio", "mediaType": "audio/wav"}]),
        json!([{"name": "audio", "mediaType": "audio/wav"}]),
        json!([{"name": "audio", "type": "audio"}]),
        json!([{"name": "images", "type": "images", "mediaType": "image/png", "items": [1]}]),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let (shared, messages) = shared(Finishing::new(outputs.clone()), dir.path(), None);
        shared.submit(&Submission::new("a", &json!({"kind": "a/image.generate"})));
        let message = messages.try_recv().unwrap();
        assert_eq!(message["type"], "failed", "{outputs}: {message}");
        assert_eq!(
            message["error"]["code"],
            Code::Internal.as_str(),
            "{outputs}: {message}"
        );
    }
}

/// Calls its function on each `upload`, `submit`, `cancel`, `wait` and `delete` with the method
/// and the upload or job id. An upload it answers lasts until it is stopped.
struct Gated<F>(F);

impl<F: Fn(&str, &str) -> Option<Value> + Send + Sync + 'static> Backend for Gated<F> {
    fn health(&self) -> Result<Value, Error> {
        Ok(json!({}))
    }
    fn upload(&self, id: &str, _: &str, file: &Upload) -> Result<(), Error> {
        if (self.0)("upload", id).is_none() {
            return Ok(());
        }
        while !file.stopped() {
            std::thread::sleep(Duration::from_millis(10));
        }
        Err(Error::cancelled())
    }
    fn submit(&self, id: &str, _: &Value) -> Result<Value, Error> {
        Ok((self.0)("submit", id).unwrap())
    }
    fn cancel(&self, id: &str) -> Result<Value, Error> {
        (self.0)("cancel", id);
        Ok(json!({}))
    }
    fn wait(&self, id: &str, _: u64) -> Result<Wait, Error> {
        Ok((self.0)("wait", id).map_or_else(
            || Wait::NoAnswer(Error::internal("relay: HTTP 503")),
            Wait::Job,
        ))
    }
    fn output(&self, _: &str, _: &str, _: Option<usize>) -> Result<Box<dyn Read>, Error> {
        unreachable!()
    }
    fn log(&self, _: &str, _: usize) -> Result<Vec<Value>, Error> {
        Ok(vec![])
    }
    fn delete(&self, id: &str) {
        (self.0)("delete", id);
    }
}

fn gated<F: Fn(&str, &str) -> Option<Value> + Send + Sync + 'static>(
    on: F,
) -> (Arc<Shared<Gated<F>>>, mpsc::Receiver<Value>) {
    shared(Gated(on), Path::new(""), None)
}

#[test]
fn other_jobs_report_while_a_submit_waits_for_the_backend() {
    let (entered, entering) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let (advance, advancing) = mpsc::channel::<()>();
    let (entered, released, advancing) = (
        Mutex::new(entered),
        Mutex::new(released),
        Mutex::new(advancing),
    );
    let progressed = AtomicBool::new(false);
    let (shared, messages) = gated(move |method, id| match (method, id) {
        ("submit", "slow") => {
            entered.lock().unwrap().send(()).unwrap();
            released.lock().unwrap().recv().unwrap();
            Some(json!({"status": "queued", "revision": 1}))
        }
        ("submit", _) => Some(json!({"status": "running", "revision": 1})),
        ("wait", "fast") if !progressed.swap(true, Ordering::Relaxed) => {
            advancing.lock().unwrap().recv().unwrap();
            Some(json!({"status": "running", "revision": 2, "fraction": 0.5}))
        }
        ("wait", _) => Some(json!({"status": "cancelled", "revision": 3})),
        _ => None,
    });
    let request = json!({"kind": "a/audio.speech"});
    let timeout = Duration::from_secs(10);
    shared.submit(&Submission::new("fast", &request));
    assert_eq!(messages.recv_timeout(timeout).unwrap()["type"], "status");
    let slow = std::thread::spawn({
        let shared = shared.clone();
        move || shared.submit(&Submission::new("slow", &request))
    });
    entering.recv_timeout(timeout).unwrap();
    advance.send(()).unwrap();
    let status = messages.recv_timeout(timeout).unwrap();
    assert_eq!(
        (&status["type"], &status["id"], &status["fraction"]),
        (&json!("status"), &json!("fast"), &json!(0.5))
    );
    let cancelled = messages.recv_timeout(timeout).unwrap();
    assert_eq!(
        (&cancelled["type"], &cancelled["id"]),
        (&json!("cancelled"), &json!("fast"))
    );
    release.send(()).unwrap();
    slow.join().unwrap();
    shared.close();
}

#[test]
fn a_job_fails_once_its_server_stops_answering() {
    let (mut shared, messages) = gated(|method, _| {
        (method == "submit").then(|| json!({"status": "running", "revision": 1}))
    });
    Arc::get_mut(&mut shared).unwrap().no_answer_limit = Duration::from_secs(1);
    let timeout = Duration::from_secs(10);
    shared.submit(&Submission::new("a", &json!({"kind": "a/audio.speech"})));
    assert_eq!(messages.recv_timeout(timeout).unwrap()["type"], "status");
    let failed = messages.recv_timeout(timeout).unwrap();
    assert_eq!(failed["type"], "failed", "{failed}");
    assert_eq!(failed["error"]["code"], Code::Internal.as_str(), "{failed}");
    assert_eq!(
        failed["error"]["message"],
        "relay: HTTP 503; the server did not answer for 1 seconds"
    );
    shared.close();
}

#[test]
fn an_answer_restarts_the_limit_on_unanswered_waits() {
    let waits = AtomicU64::new(0);
    let (mut shared, messages) = gated(move |method, _| match method {
        "submit" => Some(json!({"status": "running", "revision": 1})),
        "wait" => match waits.fetch_add(1, Ordering::Relaxed) {
            1 => Some(json!({"status": "running", "revision": 1})),
            4 => Some(json!({"status": "cancelled", "revision": 2})),
            _ => None,
        },
        _ => None,
    });
    Arc::get_mut(&mut shared).unwrap().no_answer_limit = Duration::from_secs(1);
    shared.submit(&Submission::new("a", &json!({"kind": "a/audio.speech"})));
    let last = std::iter::repeat_with(|| messages.recv_timeout(Duration::from_secs(10)).unwrap())
        .find(|message| message["type"] != "status")
        .unwrap();
    assert_eq!(last["type"], "cancelled", "{last}");
    shared.close();
}

#[test]
fn a_job_that_ends_during_a_resubmit_is_deleted_after_it() {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let submits = AtomicBool::new(false);
    let (entered, entering) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let (finish, finishing) = mpsc::channel::<()>();
    let (entered, released, finishing) = (
        Mutex::new(entered),
        Mutex::new(released),
        Mutex::new(finishing),
    );
    let (shared, messages) = gated({
        let calls = calls.clone();
        move |method, _| {
            if method != "wait" {
                calls.lock().unwrap().push(method.to_owned());
            }
            match method {
                "submit" if !submits.swap(true, Ordering::Relaxed) => {
                    Some(json!({"status": "running", "revision": 1}))
                }
                "submit" => {
                    entered.lock().unwrap().send(()).unwrap();
                    released.lock().unwrap().recv().unwrap();
                    calls.lock().unwrap().push("submitted".into());
                    Some(json!({"status": "cancelled", "revision": 2}))
                }
                "wait" => {
                    finishing.lock().unwrap().recv().unwrap();
                    Some(json!({"status": "cancelled", "revision": 2}))
                }
                _ => None,
            }
        }
    });
    let request = json!({"kind": "a/audio.speech"});
    shared.submit(&Submission::new("a", &request));
    let timeout = Duration::from_secs(10);
    assert_eq!(messages.recv_timeout(timeout).unwrap()["type"], "status");
    let resubmit = std::thread::spawn({
        let shared = shared.clone();
        move || shared.submit(&Submission::new("a", &request))
    });
    entering.recv_timeout(timeout).unwrap();
    finish.send(()).unwrap();
    let cancelled = messages.recv_timeout(timeout).unwrap();
    assert_eq!(cancelled["type"], "cancelled");
    assert!(!calls.lock().unwrap().contains(&"delete".to_owned()));
    release.send(()).unwrap();
    resubmit.join().unwrap();
    shared.close();
    assert_eq!(
        *calls.lock().unwrap(),
        ["submit", "submit", "submitted", "delete"]
    );
    assert!(messages.try_recv().is_err());
}

#[test]
fn queued_and_uploading_jobs_are_cancelled_at_once() {
    let (uploading, uploads) = mpsc::channel();
    let uploading = Mutex::new(uploading);
    let calls = Arc::new(Mutex::new(Vec::new()));
    let (shared, messages) = gated({
        let calls = calls.clone();
        move |method, id| {
            if method == "upload" {
                uploading.lock().unwrap().send(()).unwrap();
                return Some(json!({}));
            }
            calls.lock().unwrap().push(format!("{method} {id}"));
            (method == "submit").then(|| json!({"status": "cancelled", "revision": 1}))
        }
    });
    let submitter = std::thread::spawn({
        let shared = shared.clone();
        move || shared.run_queue()
    });
    let image = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(image.path(), b"\x89PNG\r\n\x1a\n....").unwrap();
    let plain = json!({"kind": "a/image.edit"});
    let timeout = Duration::from_secs(10);
    let next = || {
        let message = messages.recv_timeout(timeout).unwrap();
        let text = |key: &str| message[key].as_str().unwrap().to_owned();
        (text("type"), text("id"))
    };
    let cancelled = |id: &str| ("cancelled".to_owned(), id.to_owned());

    shared.enqueue(
        "uploading",
        &json!({"kind": "a/image.edit", "inputs": {"image": {"path": image.path()}}}),
    );
    uploads.recv_timeout(timeout).unwrap();
    shared.enqueue("queued", &plain);
    shared.enqueue("queued", &json!({"kind": "a/audio.speech"}));
    shared.enqueue("last", &plain);
    shared.cancel("queued");
    assert_eq!(next(), cancelled("queued"));
    shared.cancel("unknown");
    assert_eq!(next(), ("error".into(), "unknown".into()));
    shared.cancel("uploading");
    assert_eq!(next(), cancelled("uploading"));
    assert_eq!(next(), ("error".into(), "queued".into()));
    assert_eq!(next(), cancelled("last"));
    let expire_queued = || {
        shared
            .entries
            .lock()
            .unwrap()
            .get_mut("queued")
            .unwrap()
            .expires = Some(Instant::now());
        shared.expire();
        shared.entries.lock().unwrap().contains_key("queued")
    };
    shared.enqueue(
        "uploading again",
        &json!({"kind": "a/image.edit", "inputs": {"image": {"path": image.path()}}}),
    );
    uploads.recv_timeout(timeout).unwrap();
    shared.enqueue("queued", &plain);
    assert!(expire_queued());
    shared.cancel("uploading again");
    assert_eq!(next(), cancelled("uploading again"));
    assert_eq!(next(), cancelled("queued"));

    shared.close_queue();
    submitter.join().unwrap();
    assert!(!expire_queued());
    shared.close();
    assert!(messages.try_recv().is_err());
    assert_eq!(*calls.lock().unwrap(), ["submit last", "delete last"]);
}

#[test]
fn a_cancel_during_the_first_submit_follows_it() {
    let (entered, entering) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let (entered, released) = (Mutex::new(entered), Mutex::new(released));
    let calls = Arc::new(Mutex::new(Vec::new()));
    let (shared, messages) = gated({
        let calls = calls.clone();
        move |method, _| {
            calls.lock().unwrap().push(method.to_owned());
            match method {
                "submit" => {
                    entered.lock().unwrap().send(()).unwrap();
                    released.lock().unwrap().recv().unwrap();
                    Some(json!({"status": "queued", "revision": 1}))
                }
                "wait" => Some(json!({"status": "cancelled", "revision": 2})),
                _ => None,
            }
        }
    });
    let submitter = std::thread::spawn({
        let shared = shared.clone();
        move || shared.run_queue()
    });
    let timeout = Duration::from_secs(10);
    shared.enqueue("a", &json!({"kind": "a/audio.speech"}));
    entering.recv_timeout(timeout).unwrap();
    shared.cancel("a");
    assert_eq!(*calls.lock().unwrap(), ["submit"]);
    release.send(()).unwrap();
    assert_eq!(messages.recv_timeout(timeout).unwrap()["type"], "status");
    assert_eq!(messages.recv_timeout(timeout).unwrap()["type"], "cancelled");
    shared.close_queue();
    submitter.join().unwrap();
    shared.close();
    assert_eq!(
        *calls.lock().unwrap(),
        ["submit", "cancel", "wait", "delete"]
    );
}

#[test]
fn closing_stdin_during_an_upload_cancels_the_pending_jobs() {
    #[derive(Default)]
    struct Slow {
        submitted: Mutex<Vec<String>>,
        cancelled: Mutex<Vec<String>>,
        uploading: Mutex<Option<mpsc::Sender<()>>>,
    }
    impl Backend for Arc<Slow> {
        fn health(&self) -> Result<Value, Error> {
            Ok(json!({}))
        }
        fn upload(&self, _: &str, _: &str, file: &Upload) -> Result<(), Error> {
            let (mut file, _) = file.open()?;
            if let Some(uploading) = self.uploading.lock().unwrap().take() {
                uploading.send(()).unwrap();
            }
            loop {
                io::copy(&mut (&mut file).take(1), &mut io::sink())?;
                std::thread::sleep(Duration::from_millis(10));
            }
        }
        fn submit(&self, id: &str, _: &Value) -> Result<Value, Error> {
            self.submitted.lock().unwrap().push(id.into());
            Ok(json!({"status": "running", "revision": 1}))
        }
        fn cancel(&self, id: &str) -> Result<Value, Error> {
            self.cancelled.lock().unwrap().push(id.into());
            Ok(json!({}))
        }
        fn wait(&self, id: &str, _: u64) -> Result<Wait, Error> {
            if self.cancelled.lock().unwrap().iter().any(|c| c == id) {
                return Ok(Wait::Job(json!({"status": "cancelled", "revision": 2})));
            }
            std::thread::sleep(Duration::from_millis(10));
            Ok(Wait::Job(json!({"status": "running", "revision": 1})))
        }
        fn output(&self, _: &str, _: &str, _: Option<usize>) -> Result<Box<dyn Read>, Error> {
            unreachable!()
        }
        fn log(&self, _: &str, _: usize) -> Result<Vec<Value>, Error> {
            Ok(vec![])
        }
    }
    #[derive(Clone, Default)]
    struct Captured(Arc<Mutex<Vec<u8>>>);
    impl Write for Captured {
        fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(buffer);
            Ok(buffer.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let (uploading, uploaded) = mpsc::channel();
    let backend = Arc::new(Slow {
        uploading: Mutex::new(Some(uploading)),
        ..Default::default()
    });
    let image = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(image.path(), b"\x89PNG\r\n\x1a\n....").unwrap();
    let (input, mut stdin) = io::pipe().unwrap();
    let output = Captured::default();
    let (send, ended) = mpsc::channel();
    std::thread::spawn({
        let (backend, output) = (backend.clone(), output.clone());
        move || {
            let options = Options {
                output_dir: None,
                output_ttl: Duration::from_secs(3600),
                max_line_bytes: 1 << 20,
                on_close: || {},
            };
            let status = run(
                backend,
                options,
                io::BufReader::new(input),
                Box::new(output),
                || false,
            );
            send.send(status).unwrap();
        }
    });
    let submit = |id: &str, inputs: Value| {
        json!({"type": "submit", "id": id,
            "request": {"kind": "a/image.edit", "inputs": inputs}})
    };
    writeln!(stdin, "{}", submit("a", json!({}))).unwrap();
    writeln!(
        stdin,
        "{}",
        submit("b", json!({"image": {"path": image.path()}}))
    )
    .unwrap();
    let timeout = Duration::from_secs(10);
    uploaded.recv_timeout(timeout).unwrap();
    for i in 0..8 {
        writeln!(stdin, "{}", submit(&format!("c{i}"), json!({}))).unwrap();
    }
    drop(stdin);
    assert_eq!(ended.recv_timeout(timeout).unwrap(), 0);
    assert_eq!(*backend.submitted.lock().unwrap(), ["a"]);
    assert_eq!(*backend.cancelled.lock().unwrap(), ["a"]);
    let output = String::from_utf8(output.0.lock().unwrap().clone()).unwrap();
    let cancelled: Vec<_> = output
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|message| message["type"] == "cancelled")
        .map(|message| message["id"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(cancelled.len(), 10, "{output}");
    assert!(cancelled.contains(&"a".into()) && cancelled.contains(&"b".into()));
}

mod support;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use ggen_rs::{
    AudioFormat, Code, GGen, Krea2ImageGenerate, Krea2ImageGenerateInputs,
    Krea2ImageGenerateParams, Ltx2VideoGenerate, Ltx2VideoGenerateInputs, Ltx2VideoGenerateParams,
    Media, Output, Progress, Qwen3TtsAudioSpeech, Qwen3TtsAudioSpeechInputs, Raw,
    StableAudioAudioGenerate, StableAudioAudioGenerateInputs, StableAudioAudioGenerateParams,
    VideoFormats, VideoInput, VoiceReference,
};
use serde_json::json;
use support::{Dirs, code};

fn image(seed: u64) -> Krea2ImageGenerate {
    Krea2ImageGenerate {
        inputs: Krea2ImageGenerateInputs {
            prompt: "A white ceramic teapot.".into(),
            width: 256,
            height: 256,
        },
        params: Krea2ImageGenerateParams {
            seed: Some(seed),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn rain() -> StableAudioAudioGenerate {
    StableAudioAudioGenerate {
        inputs: StableAudioAudioGenerateInputs {
            prompt: "Rain.".into(),
            ..Default::default()
        },
        params: StableAudioAudioGenerateParams {
            steps: Some(1000),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn speech() -> Qwen3TtsAudioSpeech {
    Qwen3TtsAudioSpeech {
        inputs: Qwen3TtsAudioSpeechInputs {
            prompt: "Hello.".into(),
            references: vec![VoiceReference {
                audio: support::media("voice.wav").into(),
                text: None,
            }],
        },
        ..Default::default()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn outputs_can_be_read_streamed_and_saved_and_unsaved_ones_go_at_close() {
    let mut dirs = Dirs::default();
    let ggen = dirs.fake().open().await.unwrap();
    let out = dirs.new_dir();
    let first = ggen.run(image(1)).id("kept").await.unwrap();
    let second = ggen.run(image(2)).await.unwrap();
    let data = first.image.bytes().await.unwrap();
    assert_eq!(data.len() as u64, first.image.size);
    let mut streamed = Vec::new();
    tokio::io::AsyncReadExt::read_to_end(&mut first.image.open().await.unwrap(), &mut streamed)
        .await
        .unwrap();
    assert_eq!(streamed, data);

    let saved = out.join("nested/teapot.png");
    first.image.save(&saved).await.unwrap();
    assert_eq!(first.image.path().unwrap(), saved);
    let again = ggen.run(image(1)).id("kept").await.unwrap();
    assert_eq!(again.image.path().unwrap(), saved);
    let moved = out.join("moved.png");
    again.image.save(&moved).await.unwrap();
    assert_eq!(first.image.path().unwrap(), moved);

    let other = ggen.run(image(3)).await.unwrap();
    let overwritten = out.join("overwritten.png");
    other.image.save(&overwritten).await.unwrap();
    first.image.save(&overwritten).await.unwrap();
    assert!(
        other.image.path().is_err(),
        "an overwritten file has a path"
    );

    let unsaved = second.image.path().unwrap();
    ggen.close().await;
    assert!(!unsaved.exists(), "{} outlived close", unsaved.display());
    assert!(overwritten.exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_job_and_its_unsaved_outputs_go_after_output_ttl() {
    let mut dirs = Dirs::default();
    let ggen = dirs.fake().output_ttl(2).open().await.unwrap();
    let saved = dirs.new_dir().join("teapot.png");
    let kept = ggen.run(image(1)).id("kept").await.unwrap().image;
    kept.save(&saved).await.unwrap();
    let unsaved = ggen.run(image(1)).id("unsaved").await.unwrap().image;
    let unsaved = unsaved.path().unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while unsaved.exists() {
        assert!(std::time::Instant::now() < deadline);
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    assert_eq!(kept.path().unwrap(), saved);
    assert!(saved.exists());
    let again = ggen.run(image(1)).id("kept").await.unwrap().image;
    assert_ne!(again.path().unwrap(), saved);
    ggen.close().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn jobs_run_concurrently_and_report_status_and_progress() {
    let mut dirs = Dirs::default();
    let ggen = dirs.fake().open().await.unwrap();
    let seen = Mutex::new(Vec::<Progress>::new());
    let mut req = image(1);
    req.params.steps = Some(40);
    let (res, voice) = tokio::join!(
        ggen.run(req)
            .on_progress(|p| seen.lock().unwrap().push(p.clone()))
            .into_future(),
        ggen.run(speech()).into_future(),
    );
    let (res, voice) = (res.unwrap(), voice.unwrap());
    assert_eq!((res.image.width, voice.audio.channels), (256, 1));
    let seen = seen.into_inner().unwrap();
    assert_eq!(seen[0].status, "queued");
    assert!(
        seen.iter()
            .any(|p| p.status == "running" && p.fraction.is_some()),
        "{seen:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn jobs_run_from_spawned_tasks() {
    let mut dirs = Dirs::default();
    let ggen = Arc::new(dirs.fake().open().await.unwrap());
    let tasks: Vec<_> = (0..3)
        .map(|i| {
            let ggen = ggen.clone();
            tokio::spawn(async move { ggen.run(image(i)).await.map(|r| r.image.width) })
        })
        .collect();
    for task in tasks {
        assert_eq!(task.await.unwrap().unwrap(), 256);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn dropping_the_future_cancels_the_job() {
    let mut dirs = Dirs::default();
    let ggen = dirs.fake().open().await.unwrap();
    let started = tokio::sync::Notify::new();
    let cancelled = tokio::select! {
        biased;
        _ = ggen.run(rain()).id("dropped").on_progress(|p| {
            if p.fraction.is_some() {
                started.notify_one();
            }
        }).into_future() => false,
        () = started.notified() => true,
    };
    assert!(cancelled);
    code(wait_until_ended(&ggen, "dropped").await, Code::Cancelled);
    ggen.run(image(1)).await.unwrap();
    let timed_out =
        tokio::time::timeout(Duration::from_millis(50), ggen.run(rain()).into_future()).await;
    assert!(timed_out.is_err());
}

/// Resubmits the job of `id`, which fails with a conflict while the job runs, until it ended.
async fn wait_until_ended(
    ggen: &GGen,
    id: &str,
) -> ggen_rs::Result<ggen_rs::StableAudioAudioGenerateResult> {
    for _ in 0..500 {
        match ggen.run(rain()).id(id).await {
            Err(e) if e.code == Code::JobConflict => {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            ended => return ended,
        }
    }
    panic!("job {id} still runs");
}

#[tokio::test(flavor = "multi_thread")]
async fn close_cancels_running_jobs() {
    let mut dirs = Dirs::default();
    let ggen = Arc::new(dirs.fake().open().await.unwrap());
    let running = {
        let ggen = ggen.clone();
        tokio::spawn(async move { ggen.run(rain()).await.map(|_| ()) })
    };
    tokio::time::sleep(Duration::from_millis(100)).await;
    ggen.close().await;
    code(running.await.unwrap(), Code::Cancelled);
    ggen.close().await;
    code(ggen.run(image(1)).await, Code::ProcessExited);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_process_that_died_fails_jobs_with_process_exited_and_its_stderr() {
    let mut dirs = Dirs::default();
    let ggen = Arc::new(dirs.fake().open().await.unwrap());
    let running = {
        let ggen = ggen.clone();
        tokio::spawn(async move { ggen.run(rain()).await.map(|_| ()) })
    };
    tokio::time::sleep(Duration::from_millis(100)).await;
    let killed = std::process::Command::new("kill")
        .args(["-9", &ggen.pid().unwrap().to_string()])
        .status()
        .unwrap();
    assert!(killed.success());
    let during = code(running.await.unwrap(), Code::ProcessExited);
    let after = code(ggen.run(image(1)).await, Code::ProcessExited);
    assert_eq!(during.stderr, after.stderr);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_job_id_resubmitted_while_running_is_a_conflict() {
    let mut dirs = Dirs::default();
    let ggen = dirs.fake().open().await.unwrap();
    let mut req = image(1);
    req.params.steps = Some(10);
    let started = tokio::sync::Notify::new();
    let running = ggen
        .run(req)
        .id("same")
        .on_progress(|_| started.notify_one())
        .into_future();
    let conflict = async {
        started.notified().await;
        ggen.run(image(1)).id("same").await
    };
    let (running, conflict) = tokio::join!(running, conflict);
    running.unwrap();
    code(conflict, Code::JobConflict);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_result_is_the_type_of_its_kind_and_formats() {
    let mut dirs = Dirs::default();
    let ggen = dirs.fake().open().await.unwrap();
    let mut video = Ltx2VideoGenerate {
        inputs: Ltx2VideoGenerateInputs {
            prompt: "Steam.".into(),
            width: 64,
            height: 64,
            ..Default::default()
        },
        params: Ltx2VideoGenerateParams {
            length: Some(9),
            ..Default::default()
        },
        ..Default::default()
    };
    let webm = ggen.run(&video).await.unwrap();
    assert!(webm.video.is_some() && webm.frames.is_none() && webm.audio.is_none());
    assert_eq!(webm.request.formats, VideoFormats::Video);

    video.formats = VideoFormats::Frames;
    let frames = ggen.run(&video).await.unwrap();
    assert!(frames.video.is_none() && frames.image.is_none() && frames.audio.is_none());
    assert_eq!(frames.frames.unwrap().items.len(), 9);
    assert_eq!(frames.request.formats, VideoFormats::Frames);
    assert!(frames.request.params.seed.is_some());
    assert!(frames.request.params.steps.unwrap() > 0);

    video.formats = VideoFormats::Frame(3);
    let frame = ggen.run(&video).await.unwrap();
    assert!(frame.frames.is_none() && frame.video.is_none());
    assert_eq!(frame.image.unwrap().media_type, "image/png");
    assert_eq!(frame.request.formats, VideoFormats::Frame(3));

    video.formats = VideoFormats::VideoFrames(vec![0, -1]);
    let beside = ggen.run(&video).await.unwrap();
    assert_eq!(beside.video.unwrap().count, 9);
    assert_eq!(beside.frames.unwrap().items.len(), 2);
    assert_eq!(
        beside.request.formats,
        VideoFormats::VideoFrames(vec![0, 8])
    );

    video.formats = VideoFormats::Audio(AudioFormat::Wav);
    let audio = ggen.run(&video).await.unwrap();
    assert!(audio.video.is_none() && audio.frames.is_none());
    assert_eq!(audio.audio.unwrap().media_type, "audio/wav");
    assert_eq!(audio.request.formats, VideoFormats::Audio(AudioFormat::Wav));
}

#[test]
fn video_formats_encode_one_output() {
    for (formats, json) in [
        (VideoFormats::Video, json!({"video": "webm"})),
        (
            VideoFormats::VideoFrames(vec![-1]),
            json!({"video": "webm", "frames": [-1]}),
        ),
        (VideoFormats::Frames, json!({"images": "png"})),
        (VideoFormats::Frame(3), json!({"image": "png", "frame": 3})),
        (
            VideoFormats::Audio(AudioFormat::Ogg),
            json!({"audio": "ogg"}),
        ),
        (VideoFormats::Raster, json!({"raster": "f32"})),
    ] {
        assert_eq!(serde_json::to_value(&formats).unwrap(), json);
        assert_eq!(
            serde_json::from_value::<VideoFormats>(json).unwrap(),
            formats
        );
    }
    assert_eq!(
        serde_json::from_value::<VideoFormats>(json!({})).unwrap(),
        VideoFormats::Video
    );
    for json in [
        json!({"video": "png"}),
        json!({"image": "png", "frame": 3, "audio": "wav"}),
        json!({"image": "png"}),
        json!({"images": "png", "frame": 3}),
        json!({"images": "png", "frames": [3]}),
        json!({"images": "png", "image": "png", "frame": 3}),
        json!({"frame": 3}),
        json!({"raster": "f32", "images": "png"}),
    ] {
        assert!(
            serde_json::from_value::<VideoFormats>(json.clone()).is_err(),
            "{json}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_progress_callback_that_panics_cancels_only_its_own_job() {
    let mut dirs = Dirs::default();
    let ggen = Arc::new(dirs.fake().open().await.unwrap());
    let panicked = {
        let ggen = ggen.clone();
        tokio::spawn(async move {
            ggen.run(rain())
                .id("panicked")
                .on_progress(|p| {
                    if p.fraction.is_some() {
                        panic!("callback");
                    }
                })
                .await
                .map(|_| ())
        })
    };
    assert!(panicked.await.unwrap_err().is_panic());
    ggen.run(image(1)).await.unwrap();
    code(wait_until_ended(&ggen, "panicked").await, Code::Cancelled);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_request_over_the_session_line_limit_is_refused_before_sending() {
    let mut dirs = Dirs::default();
    let ggen = dirs.fake().open().await.unwrap();
    let mut req = image(1);
    req.inputs.prompt = "a".repeat(17 << 20);
    code(ggen.run(req).await, Code::PayloadTooLarge);
    ggen.run(image(1)).await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn raw_requests_take_media_paths() {
    let mut dirs = Dirs::default();
    let ggen = dirs.fake().open().await.unwrap();
    let mut raw = Raw::new("qwen3_tts/audio.speech");
    raw.inputs.insert("prompt".into(), json!("Hello."));
    raw.inputs.insert(
        "references".into(),
        json!([{"audio": support::media("voice.wav")}]),
    );
    let res = ggen.run(raw).await.unwrap();
    let Output::Audio(audio) = &res.outputs["audio"] else {
        panic!("{:?}", res.outputs);
    };
    assert_eq!(audio.channels, 1);
    assert_eq!(res.request["kind"], "qwen3_tts/audio.speech");
}

#[test]
fn video_inputs_encode_a_file_or_frames() {
    let inputs: Vec<VideoInput> = vec![
        VideoInput::from("clip.webm"),
        VideoInput::Frames {
            frames: vec!["0.png".into(), "1.png".into()],
            fps: 24.0,
            audio: None,
        },
        VideoInput::Frames {
            frames: vec!["0.png".into()],
            fps: 29.97,
            audio: Some("voice.wav".into()),
        },
    ];
    let data = serde_json::to_string(&inputs).unwrap();
    assert_eq!(
        data,
        r#"[{"path":"clip.webm"},{"fps":24.0,"frames":[{"path":"0.png"},{"path":"1.png"}]},{"audio":{"path":"voice.wav"},"fps":29.97,"frames":[{"path":"0.png"}]}]"#
    );
    let decoded: Vec<VideoInput> = serde_json::from_str(&data).unwrap();
    assert_eq!(decoded, inputs);
    let whole: VideoInput = serde_json::from_str(r#"{"frames":[],"fps":24}"#).unwrap();
    assert!(matches!(whole, VideoInput::Frames { fps: 24.0, .. }));
    let uploaded: VideoInput = serde_json::from_str(r#"{"upload":"sha256:00"}"#).unwrap();
    assert_eq!(
        uploaded,
        VideoInput::File(Media {
            path: None,
            upload: Some("sha256:00".into()),
        })
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_request_of_a_result_has_the_upload_of_each_media_input() {
    let mut dirs = Dirs::default();
    let ggen = dirs.fake().open().await.unwrap();
    let res = ggen.run(speech()).await.unwrap();
    let references = &res.request.inputs.references;
    assert_eq!(references.len(), 1);
    assert!(references[0].audio.path.is_none());
    assert!(
        references[0]
            .audio
            .upload
            .as_ref()
            .unwrap()
            .starts_with("sha256:")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn download_false_fetches_no_weights() {
    let mut dirs = Dirs::default();
    let ggen = dirs.fake().download(false).open().await.unwrap();
    code(ggen.run(image(1)).await, Code::ModelUnavailable);
}

#[tokio::test(flavor = "multi_thread")]
async fn device_selects_the_index_of_a_device_of_the_backend() {
    let mut dirs = Dirs::default();
    dirs.fake().device(0).open().await.unwrap();
    let e = dirs.fake().device(1).open().await.err().unwrap();
    assert!(e.message.contains("unavailable device index"), "{e}");
}

#[tokio::test(flavor = "multi_thread")]
async fn options_of_a_local_session_are_refused_with_url_and_api_key_without_it() {
    let mut dirs = Dirs::default();
    let relay = GGen::builder()
        .binary_dir(dirs.binary_dir())
        .url("http://127.0.0.1:1")
        .device(1)
        .backend(ggen_rs::Backend::Cpu)
        .model_dir(dirs.new_dir())
        .open()
        .await;
    let relay = code(relay, Code::InputInvalid);
    assert_eq!(relay.field.as_deref(), Some("modelDir"));
    assert_eq!(relay.message, "modelDir, backend, device: only without url");
    let local = GGen::builder()
        .binary_dir(dirs.binary_dir())
        .api_key("secret")
        .open()
        .await;
    assert_eq!(
        code(local, Code::InputInvalid).field.as_deref(),
        Some("apiKey")
    );
}

#[tokio::test]
async fn bundle_takes_binary_dir_and_backends_together() {
    let mut dirs = Dirs::default();
    let cases = [
        (GGen::bundle().binary_dir(dirs.new_dir()), "backends"),
        (GGen::bundle().backend(ggen_rs::Backend::Cpu), "binaryDir"),
    ];
    for (bundle, field) in cases {
        let e = code(bundle.await, Code::InputInvalid);
        assert_eq!(e.field.as_deref(), Some(field));
        assert_eq!(e.message, "binaryDir, backends: only together");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn health_reports_the_device_and_the_loaded_model_and_fails_once_closed() {
    let mut dirs = Dirs::default();
    let ggen = dirs.fake().open().await.unwrap();
    let idle = ggen.health().await.unwrap();
    assert_eq!(idle.backend, ggen_rs::Backend::Cpu);
    assert_eq!(idle.device, 0);
    assert!(idle.loaded.is_none());
    assert_eq!(ggen.backend(), ggen_rs::Backend::Cpu);
    ggen.run(image(1)).await.unwrap();
    let loaded = ggen.health().await.unwrap();
    assert_eq!(loaded.loaded.unwrap().family, "krea2");
    ggen.close().await;
    assert!(ggen.health().await.is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn fetch_downloads_the_weights_of_a_kind() {
    let mut dirs = Dirs::default();
    let ggen = dirs.fake().open().await.unwrap();
    ggen.fetch("krea2/image.generate").await.unwrap();
    let vae = ggen_rs::FetchRequest::from("krea2/image.generate").component(
        "vae",
        ggen_rs::Component {
            file: Some("my/vae.safetensors".into()),
            ..Default::default()
        },
    );
    let e = code(ggen.fetch(vae).await, Code::ModelUnavailable);
    assert_eq!(e.field.as_deref(), Some("model.components.vae"));
    let e = code(ggen.fetch("nope/image.generate").await, Code::Unsupported);
    assert_eq!(e.field.as_deref(), Some("model.kind"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_missing_binary_with_download_false_is_binary_unavailable() {
    let mut dirs = Dirs::default();
    for backend in [Some(ggen_rs::Backend::Cpu), None] {
        let mut builder = GGen::builder().binary_dir(dirs.new_dir()).download(false);
        if let Some(backend) = backend {
            builder = builder.backend(backend);
        }
        code(builder.open().await, Code::BinaryUnavailable);
    }
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn an_interrupted_start_ends_the_process() {
    let mut dirs = Dirs::default();
    let dir = dirs.new_dir();
    let exe = support::executable(&dir, "cpu");
    std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
    let pid_file = dir.join("pid");
    let script = format!(
        "#!/bin/sh\n[ \"$1\" = --version ] && {{ echo \"ggen {}\"; exit; }}\necho $$ > {}\nexec sleep 30\n",
        ggen_rs::SERVER_VERSION,
        pid_file.display()
    );
    support::write_script(&exe, &script);
    let start = GGen::builder()
        .binary_dir(&dir)
        .backend(ggen_rs::Backend::Cpu)
        .open();
    let started = tokio::time::timeout(Duration::from_secs(1), start).await;
    assert!(started.is_err(), "{started:?}");
    let pid = std::fs::read_to_string(&pid_file).unwrap();
    for _ in 0..250 {
        let alive = std::process::Command::new("kill")
            .args(["-0", pid.trim()])
            .stderr(std::process::Stdio::null())
            .status()
            .unwrap()
            .success();
        if !alive {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("process {} still runs", pid.trim());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_binary_dir_that_is_a_file_is_binary_unavailable() {
    let mut dirs = Dirs::default();
    let file = dirs.new_dir().join("file");
    std::fs::write(&file, "").unwrap();
    let open = GGen::builder()
        .binary_dir(file)
        .backend(ggen_rs::Backend::Cpu)
        .open()
        .await;
    code(open, Code::BinaryUnavailable);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_session_that_fails_to_start_reports_its_error() {
    let mut dirs = Dirs::default();
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let open = GGen::builder()
        .binary_dir(dirs.binary_dir())
        .url(format!("http://127.0.0.1:{port}"))
        .open()
        .await;
    assert!(open.is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn url_relays_jobs_to_a_server_with_the_api_key() {
    let mut dirs = Dirs::default();
    let model_dir = dirs.new_dir();
    let server = support::serve(
        &[
            "--engine",
            "fake",
            "--model-dir",
            model_dir.to_str().unwrap(),
        ],
        &[("GGEN_API_KEY", "secret")],
    );
    let url = format!("http://127.0.0.1:{}", server.port);
    let bin = dirs.binary_dir();
    let ggen = GGen::builder()
        .binary_dir(&bin)
        .url(&url)
        .api_key("secret")
        .download(false)
        .open()
        .await
        .unwrap();
    assert_eq!(ggen.run(image(1)).await.unwrap().image.height, 256);
    let health = ggen.health().await.unwrap();
    assert_eq!(health.loaded.unwrap().family, "krea2");
    ggen.close().await;
    let wrong = GGen::builder()
        .binary_dir(&bin)
        .url(&url)
        .api_key("wrong")
        .open()
        .await;
    assert!(wrong.is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn serve_starts_a_server_that_url_relays_to_and_close_ends_it() {
    let mut dirs = Dirs::default();
    let server = dirs
        .fake()
        .host("0.0.0.0")
        .api_key("secret")
        .serve()
        .await
        .unwrap();
    assert_eq!(server.backend(), ggen_rs::Backend::Cpu);
    assert_eq!(server.host(), "0.0.0.0");
    assert_eq!(server.url(), format!("http://127.0.0.1:{}", server.port()));
    let ggen = GGen::builder()
        .binary_dir(dirs.binary_dir())
        .url(server.url())
        .api_key("secret")
        .download(false)
        .open()
        .await
        .unwrap();
    assert_eq!(ggen.run(image(1)).await.unwrap().image.height, 256);
    ggen.close().await;
    server.close().await;
    server.wait().await.unwrap();
    assert!(!alive(server.pid().unwrap()));
}

#[tokio::test(flavor = "multi_thread")]
async fn an_empty_api_key_starts_no_server() {
    let mut dirs = Dirs::default();
    assert!(dirs.fake().api_key("").serve().await.is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_server_that_fails_to_start_reports_its_error() {
    let mut dirs = Dirs::default();
    let error = code(
        dirs.fake().host("localhost").serve().await,
        Code::ProcessExited,
    );
    assert!(
        error
            .stderr
            .as_deref()
            .unwrap_or_default()
            .contains("localhost"),
        "{error:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn url_is_refused_by_serve_and_host_and_port_by_open() {
    let mut dirs = Dirs::default();
    let serve = dirs.fake().url("http://127.0.0.1:1").serve().await;
    assert_eq!(
        code(serve, Code::InputInvalid).field.as_deref(),
        Some("url")
    );
    let open = dirs.fake().port(8080).open().await;
    assert_eq!(
        code(open, Code::InputInvalid).field.as_deref(),
        Some("port")
    );
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn a_server_whose_first_line_is_not_the_listening_event_is_process_exited() {
    let mut dirs = Dirs::default();
    let dir = dirs.new_dir();
    let exe = support::executable(&dir, "cpu");
    std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
    let script = format!(
        "#!/bin/sh\n[ \"$1\" = --version ] && {{ echo \"ggen {}\"; exit; }}\necho null\nexec sleep 60\n",
        ggen_rs::SERVER_VERSION,
    );
    support::write_script(&exe, &script);
    let serve = GGen::builder()
        .binary_dir(&dir)
        .backend(ggen_rs::Backend::Cpu)
        .serve()
        .await;
    code(serve, Code::ProcessExited);
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn an_event_of_the_wrong_types_fails_what_waits_for_it() {
    let mut dirs = Dirs::default();
    let mut script_binary = |body: &str| {
        let dir = dirs.new_dir();
        let exe = support::executable(&dir, "cpu");
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        let script = format!(
            "#!/bin/sh\n[ \"$1\" = --version ] && {{ echo \"ggen {}\"; exit; }}\n{body}",
            ggen_rs::SERVER_VERSION,
        );
        support::write_script(&exe, &script);
        GGen::builder()
            .binary_dir(dir)
            .backend(ggen_rs::Backend::Cpu)
            .download(false)
    };
    for ready in [
        r#"{"type":1}"#,
        r#"{"type":"ready","health":{"backend":1}}"#,
    ] {
        let open = script_binary(&format!("echo '{ready}'\nexec cat >/dev/null\n"))
            .open()
            .await;
        code(open, Code::Internal);
    }
    let ggen = script_binary(
        r#"echo '{"type":"ready","health":{"status":"ok","version":"","backend":"cpu","device":0,"devices":[]}}'
while read -r line; do
  id=$(printf '%s' "$line" | sed 's/.*"id":"\([^"]*\)".*/\1/')
  case "$line" in
    *'"type":"health"'*) echo "{\"type\":\"health\",\"id\":\"$id\",\"health\":1}" ;;
    *'"type":"cancel"'*) ;;
    '{"id":"status",'*) echo '{"type":"status","id":"status","status":1}' ;;
    '{"id":"release",'*) echo '{"type":"cancelled","id":"status"}'; echo '{"type":"cancelled","id":"release"}' ;;
    '{"id":"done",'*) echo '{"type":"succeeded","id":"done","outputs":1}' ;;
  esac
done
"#,
    )
    .open()
    .await
    .unwrap();
    code(ggen.health().await, Code::Internal);
    code(ggen.run(rain()).id("status").await, Code::Internal);
    code(ggen.run(rain()).id("status").await, Code::JobConflict);
    code(ggen.run(rain()).id("release").await, Code::Cancelled);
    code(ggen.run(rain()).id("status").await, Code::Internal);
    code(ggen.run(rain()).id("done").await, Code::Internal);
    code(ggen.run(rain()).id("done").await, Code::Internal);
    ggen.close().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_server_killed_from_outside_fails_wait_with_process_exited() {
    let mut dirs = Dirs::default();
    let server = dirs.fake().serve().await.unwrap();
    let killed = std::process::Command::new("kill")
        .args(["-9", &server.pid().unwrap().to_string()])
        .status()
        .unwrap();
    assert!(killed.success());
    code(server.wait().await, Code::ProcessExited);
}

fn alive(pid: u32) -> bool {
    std::process::Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap()
        .success()
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unknown_kind_is_rejected() {
    let mut dirs = Dirs::default();
    let ggen = dirs.fake().open().await.unwrap();
    let mut raw = Raw::new("constructor");
    raw.inputs.insert("prompt".into(), json!("x"));
    assert!(ggen.run(raw).await.is_err());
}

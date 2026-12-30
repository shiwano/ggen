use ggen::{error::Code, server::jobs::Jobs, server::uploads::Uploads};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::Read;

fn finished(jobs: &Jobs, id: &str) -> Value {
    let mut job = jobs.get(id, None, 0).unwrap();
    while !matches!(
        job["status"].as_str(),
        Some("succeeded" | "failed" | "cancelled")
    ) {
        job = jobs.get(id, job["revision"].as_u64(), 1000).unwrap();
    }
    assert_eq!(job["status"], "succeeded", "{job}");
    job
}

fn output(jobs: &Jobs, id: &str, name: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    jobs.output(id, name, None)
        .unwrap()
        .0
        .read_to_end(&mut bytes)
        .unwrap();
    bytes
}

fn speech() -> Value {
    json!({"kind": "stable_audio/audio.generate",
        "inputs": {"prompt": "rain", "seed": 5, "steps": 1, "duration": 2}, "formats": {"audio": "ogg"}})
}

fn video() -> Value {
    json!({"kind": "ltx2/video.generate",
        "inputs": {"prompt": "a", "width": 64, "height": 32, "seed": 5, "steps": 8, "length": 9}})
}

#[test]
fn outputs_are_the_same_after_session_reuse_and_on_a_fresh_server() {
    let dir = tempfile::tempdir().unwrap();
    let (jobs, worker) = Jobs::fake(vec![dir.path().into()]);
    let image = json!({"kind": "krea2/image.generate",
        "inputs": {"prompt": "a", "width": 256, "height": 256, "steps": 1}});
    jobs.submit("speech", speech()).unwrap();
    jobs.submit("video", video()).unwrap();
    jobs.submit("image", image).unwrap();
    jobs.submit("speech-again", speech()).unwrap();
    jobs.submit("video-again", video()).unwrap();
    let speech_output = finished(&jobs, "speech")["outputs"][0].clone();
    let video_output = finished(&jobs, "video")["outputs"][0].clone();
    finished(&jobs, "image");
    assert_eq!(
        (
            &speech_output["mediaType"],
            &speech_output["sampleRate"],
            &speech_output["channels"]
        ),
        (&json!("audio/ogg"), &json!(24000), &json!(1))
    );
    assert_eq!(&output(&jobs, "speech", "audio")[..4], b"OggS");
    assert_eq!(
        video_output,
        json!({"name": "video", "type": "video", "mediaType": "video/webm",
            "path": "/v1/jobs/video/outputs/video", "size": video_output["size"],
            "sha256": video_output["sha256"], "count": 9, "width": 64, "height": 32, "fps": 24,
            "audio": {"sampleRate": 24000, "channels": 1}})
    );
    let webm = output(&jobs, "video", "video");
    let mut frames = 0;
    let decoded = ggen::codec::webm::decode(std::io::Cursor::new(&webm), |width, height, _| {
        assert_eq!((width, height), (64, 32));
        frames += 1;
        Ok(())
    })
    .unwrap();
    assert_eq!((frames, decoded.fps), (9, 24.0));
    assert_eq!(decoded.audio.unwrap().sample_rate, 24000);
    for (id, expected) in [
        ("speech-again", &speech_output),
        ("video-again", &video_output),
    ] {
        assert_eq!(
            finished(&jobs, id)["outputs"][0]["sha256"],
            expected["sha256"]
        );
    }
    jobs.stop();
    worker.join().unwrap();

    let (fresh, worker) = Jobs::fake(vec![dir.path().into()]);
    fresh.submit("speech", speech()).unwrap();
    fresh.submit("video", video()).unwrap();
    for (id, expected) in [("speech", &speech_output), ("video", &video_output)] {
        assert_eq!(
            finished(&fresh, id)["outputs"][0]["sha256"],
            expected["sha256"]
        );
    }
    fresh.stop();
    worker.join().unwrap();
}

#[test]
fn formats_are_validated_at_submission() {
    let dir = tempfile::tempdir().unwrap();
    let (jobs, worker) = Jobs::fake(vec![dir.path().into()]);
    let h3 = || {
        json!({"kind": "minimax_h3:ref2va/video.generate", "inputs": {"prompt": "a", "width": 64,
            "height": 64, "length": 22}})
    };
    let image = json!({"kind": "krea2/image.generate", "inputs": {"prompt": "a", "width": 256,
        "height": 256}});
    let rejected = [
        (image.clone(), json!({"audio": "ogg"}), "formats.audio"),
        (
            image.clone(),
            json!({"image": "png", "frame": 0}),
            "formats.frame",
        ),
        (video(), json!({"video": "mp4"}), "formats.video"),
        (video(), json!({"video": "png"}), "formats.video"),
        (video(), json!({"video": "webm", "audio": "wav"}), "formats"),
        (video(), json!({"frame": 0}), "formats.frame"),
        (
            video(),
            json!({"image": "png", "frame": -10}),
            "formats.frame",
        ),
        (
            video(),
            json!({"image": "png", "frame": 9}),
            "formats.frame",
        ),
        (video(), json!("png"), "formats"),
        (video(), json!({"image": "png"}), "formats.frame"),
        (
            video(),
            json!({"images": "png", "frame": 0}),
            "formats.frame",
        ),
        (h3(), json!({"image": "png", "frame": 22}), "formats.frame"),
        (
            video(),
            json!({"video": "webm", "frames": []}),
            "formats.frames",
        ),
        (
            video(),
            json!({"video": "webm", "frames": -1}),
            "formats.frames",
        ),
        (
            video(),
            json!({"video": "webm", "frames": [0.5]}),
            "formats.frames",
        ),
        (
            video(),
            json!({"images": "png", "frames": [0]}),
            "formats.frames",
        ),
        (image.clone(), json!({"frames": [0]}), "formats.frames"),
        (
            video(),
            json!({"video": "webm", "frames": [0, 9]}),
            "formats.frames[1]",
        ),
        (
            video(),
            json!({"video": "webm", "frames": [-10]}),
            "formats.frames[0]",
        ),
        (
            video(),
            json!({"video": "webm", "frames": [8, -1]}),
            "formats.frames[1]",
        ),
    ];
    for (i, (mut request, formats, field)) in rejected.into_iter().enumerate() {
        request["formats"] = formats;
        let error = jobs.submit(&format!("bad-{i}"), request).unwrap_err();
        assert_eq!(
            (error.code, error.field.as_deref()),
            (Code::InputInvalid, Some(field)),
            "{i}"
        );
    }
    let outputs = |id: &str, formats: Value| {
        let mut request = video();
        request["formats"] = formats.clone();
        let job = jobs.submit(id, request).unwrap().job;
        assert_eq!(job["request"]["formats"], formats);
        finished(&jobs, id)["outputs"].as_array().unwrap().clone()
    };
    let frames = outputs("frames", json!({"images": "png"}));
    assert_eq!(
        (frames.len(), &frames[0]["name"], &frames[0]["count"]),
        (1, &json!("frames"), &json!(9))
    );
    let frame = outputs("frame", json!({"image": "png", "frame": 3}));
    let item = &frames[0]["items"][3];
    assert_eq!(
        frame,
        [
            json!({"name": "image", "type": "image", "mediaType": "image/png",
            "path": "/v1/jobs/frame/outputs/image", "size": item["size"],
            "sha256": item["sha256"], "width": 64, "height": 32})
        ]
    );
    let plain = outputs("plain", json!({"video": "webm"}));
    let mut request = video();
    request["formats"] = json!({"frames": [-1, 0]});
    let job = jobs.submit("beside", request.clone()).unwrap().job;
    assert_eq!(
        job["request"]["formats"],
        json!({"video": "webm", "frames": [8, 0]})
    );
    assert!(!jobs.submit("beside", request).unwrap().created);
    let beside = finished(&jobs, "beside")["outputs"].clone();
    assert_eq!(beside[0]["sha256"], plain[0]["sha256"]);
    let items = &frames[0]["items"];
    assert_eq!(
        beside[1],
        json!({"name": "frames", "type": "images", "mediaType": "image/png",
            "path": "/v1/jobs/beside/outputs/frames", "count": 2,
            "items": [items[8], items[0]], "width": 64, "height": 32})
    );
    let mut last = video();
    last["formats"] = json!({"image": "png", "frame": -1});
    let job = jobs.submit("last", last).unwrap().job;
    assert_eq!(job["request"]["formats"]["frame"], 8);
    assert_eq!(
        finished(&jobs, "last")["outputs"][0]["sha256"],
        items[8]["sha256"]
    );
    let audio = outputs("audio", json!({"audio": "ogg"}));
    assert_eq!(
        (audio.len(), &audio[0]["name"], &audio[0]["mediaType"]),
        (1, &json!("audio"), &json!("audio/ogg"))
    );
    let mut rounded = h3();
    rounded["formats"] = json!({"image": "png", "frame": 21});
    jobs.submit("rounded", rounded).unwrap();
    let defaults = jobs.submit("defaults", video()).unwrap().job;
    assert_eq!(defaults["request"]["formats"], json!({"video": "webm"}));
    let defaults = jobs.submit("image-defaults", image).unwrap().job;
    assert_eq!(defaults["request"]["formats"], json!({"image": "png"}));
    jobs.stop();
    worker.join().unwrap();
}

#[test]
fn depth_anything3_confidence_has_one_channel_per_pixel() {
    let dir = tempfile::tempdir().unwrap();
    let (jobs, worker) = Jobs::fake(vec![dir.path().into()]);
    let uploads = Uploads::new().unwrap();
    let bytes = include_bytes!("models/media/reference.png").as_slice();
    let id = format!("sha256:{:x}", Sha256::digest(bytes));
    uploads.put(&id, "image/png", bytes).unwrap();
    let request = json!({"kind": "depth_anything3/image.geometry",
        "inputs": {"images": [{"upload": id}]}});
    jobs.submit_with_uploads("geometry", request, Some(&uploads))
        .unwrap();
    let job = finished(&jobs, "geometry");
    let confidence = job["outputs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["name"] == "confidence")
        .unwrap();
    assert_eq!(confidence["channels"], 1);
    assert_eq!(output(&jobs, "geometry", "confidence").len(), 320 * 192 * 4);
    jobs.stop();
    worker.join().unwrap();
}

#[test]
fn an_omitted_input_stays_absent_when_uploads_are_resolved() {
    let dir = tempfile::tempdir().unwrap();
    let (jobs, worker) = Jobs::fake(vec![dir.path().into()]);
    let uploads = Uploads::new().unwrap();
    let bytes = include_bytes!("models/media/reference.png").as_slice();
    let id = format!("sha256:{:x}", Sha256::digest(bytes));
    uploads.put(&id, "image/png", bytes).unwrap();
    let request = json!({"kind": "sam/image.segment",
        "inputs": {"images": [{"upload": id}], "points": [{"x": 4, "y": 2}]}});
    jobs.submit_with_uploads("segment", request, Some(&uploads))
        .unwrap();
    let job = finished(&jobs, "segment");
    assert!(job["request"]["inputs"].get("box").is_none());
    jobs.stop();
    worker.join().unwrap();
}

fn upload(uploads: &Uploads, bytes: &[u8]) -> String {
    let id = format!("sha256:{:x}", Sha256::digest(bytes));
    uploads.put(&id, "video/webm", bytes).unwrap();
    id
}

#[test]
fn webm_uploads_are_decoded_at_submission() {
    let dir = tempfile::tempdir().unwrap();
    let (jobs, worker) = Jobs::fake(vec![dir.path().into()]);
    let uploads = Uploads::new().unwrap();
    jobs.submit("source", video()).unwrap();
    finished(&jobs, "source");
    let webm = upload(&uploads, &output(&jobs, "source", "video"));
    let mut short = video();
    short["inputs"]["length"] = json!(1);
    jobs.submit("short", short).unwrap();
    finished(&jobs, "short");
    let short = upload(&uploads, &output(&jobs, "short", "video"));
    let invalid = upload(&uploads, b"not a webm");

    let h3 = |video: &str| {
        json!({"kind": "minimax_h3:ref2va/video.generate", "inputs": {"prompt": "a", "width": 64,
            "height": 64, "videos": [{"upload": video}], "seed": 1, "length": 22}})
    };
    let upscale = |video: &str| {
        json!({"kind": "seedvr2/video.upscale",
        "inputs": {"videos": [{"upload": video}], "seed": 1, "resolution": 64}})
    };
    let created = jobs
        .submit_with_uploads("h3", h3(&webm), Some(&uploads))
        .unwrap();
    assert_eq!(
        created.job["request"]["inputs"]["videos"],
        json!([{"upload": webm}])
    );
    finished(&jobs, "h3");
    jobs.submit_with_uploads("upscale", upscale(&webm), Some(&uploads))
        .unwrap();
    let output = &finished(&jobs, "upscale")["outputs"][0];
    assert_eq!(
        (
            &output["count"],
            &output["fps"],
            &output["audio"]["channels"]
        ),
        (&json!(9), &json!(24.0), &json!(1))
    );
    let interpolate = |video: Value, formats: Value| {
        json!({"kind": "rife/video.interpolate", "inputs": {"videos": [video]},
            "formats": formats})
    };
    let source = json!({"upload": webm});
    jobs.submit_with_uploads(
        "interpolate",
        interpolate(source.clone(), json!({})),
        Some(&uploads),
    )
    .unwrap();
    let output = &finished(&jobs, "interpolate")["outputs"][0];
    assert_eq!(
        (
            &output["count"],
            &output["fps"],
            &output["audio"]["channels"]
        ),
        (&json!(18), &json!(48.0), &json!(1))
    );
    jobs.submit_with_uploads(
        "frames",
        interpolate(source.clone(), json!({"images": "png"})),
        Some(&uploads),
    )
    .unwrap();
    let output = &finished(&jobs, "frames")["outputs"][0];
    assert_eq!(
        (&output["count"], &output["fps"]),
        (&json!(18), &json!(48.0))
    );
    let error = jobs
        .submit_with_uploads(
            "fast",
            interpolate(json!({"fps": 121, "frames": [{"upload": webm}]}), json!({})),
            Some(&uploads),
        )
        .unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.videos[0].fps"));
    let rejected = [
        (
            h3(&short),
            "inputs.videos[0].frames",
            "needs at least 5 frames at 24 fps",
        ),
        (upscale(&invalid), "inputs.videos[0]", "invalid WebM file"),
    ];
    for (i, (request, field, message)) in rejected.into_iter().enumerate() {
        let error = jobs
            .submit_with_uploads(&format!("bad-{i}"), request, Some(&uploads))
            .unwrap_err();
        assert_eq!(
            (error.code, error.field.as_deref()),
            (Code::InputInvalid, Some(field))
        );
        assert!(error.message.ends_with(message), "{}", error.message);
    }
    let mut huge = upscale(&webm);
    huge["inputs"]["resolution"] = json!(8192);
    let error = jobs
        .submit_with_uploads("huge", huge, Some(&uploads))
        .unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.resolution"));
    assert!(error.message.contains("16384x8192"), "{}", error.message);
    let mut mixed = upscale(&webm);
    mixed["inputs"]["videos"][0]["fps"] = json!(24);
    mixed["inputs"]["videos"][0]["frames"] = json!([{"upload": webm}]);
    let error = jobs
        .submit_with_uploads("mixed", mixed, Some(&uploads))
        .unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.videos"));
    let missing = upscale(&format!("sha256:{}", "0".repeat(64)));
    let error = jobs
        .submit_with_uploads("missing", missing, Some(&uploads))
        .unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.videos[0]"));
    jobs.stop();
    worker.join().unwrap();
}

#[test]
fn input_audio_that_vorbis_cannot_encode_is_rejected_at_submission() {
    let dir = tempfile::tempdir().unwrap();
    let (jobs, worker) = Jobs::fake(vec![dir.path().into()]);
    let uploads = Uploads::new().unwrap();
    let put = |media_type: &str, bytes: &[u8]| {
        let id = format!("sha256:{:x}", Sha256::digest(bytes));
        uploads.put(&id, media_type, bytes).unwrap();
        id
    };
    let mut png = Vec::new();
    ggen::codec::write_png(&mut png, 64, 32, &vec![0; 64 * 32 * 3]).unwrap();
    let mut wav = std::io::Cursor::new(Vec::new());
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 384_000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::new(&mut wav, spec).unwrap();
    for _ in 0..3840 {
        writer.write_sample(0i16).unwrap();
    }
    writer.finalize().unwrap();
    let frame = put("image/png", &png);
    let audio = put("audio/wav", wav.get_ref());
    let request = |formats: Value| {
        json!({"kind": "seedvr2/video.upscale", "inputs": {"videos": [{"fps": 24,
            "frames": [{"upload": frame}], "audio": {"upload": audio}}], "seed": 1, "resolution": 64},
            "formats": formats})
    };
    for (i, formats) in [json!({}), json!({"audio": "ogg"})].into_iter().enumerate() {
        let error = jobs
            .submit_with_uploads(&format!("rejected-{i}"), request(formats), Some(&uploads))
            .unwrap_err();
        assert_eq!(error.field.as_deref(), Some("inputs.videos[0].audio"));
    }
    for formats in [json!({"audio": "wav"}), json!({"images": "png"})] {
        let id = formats.as_object().unwrap().keys().next().unwrap().clone();
        jobs.submit_with_uploads(&id, request(formats), Some(&uploads))
            .unwrap();
        finished(&jobs, &id);
    }
    jobs.stop();
    worker.join().unwrap();
}

#[test]
fn input_audio_a_family_cannot_take_is_rejected_at_submission() {
    let dir = tempfile::tempdir().unwrap();
    let (jobs, worker) = Jobs::fake(vec![dir.path().into()]);
    let uploads = Uploads::new().unwrap();
    let wav = |channels: u16, frames: usize| {
        let mut wav = std::io::Cursor::new(Vec::new());
        let spec = hound::WavSpec {
            channels,
            sample_rate: 16_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::new(&mut wav, spec).unwrap();
        for _ in 0..frames * usize::from(channels) {
            writer.write_sample(0i16).unwrap();
        }
        writer.finalize().unwrap();
        let bytes = wav.into_inner();
        let id = format!("sha256:{:x}", Sha256::digest(&bytes));
        uploads.put(&id, "audio/wav", &bytes[..]).unwrap();
        id
    };
    let request = |audio: String| {
        json!({"kind": "cohere_asr2/audio.transcribe",
            "inputs": {"audios": [{"upload": audio}]}})
    };
    let error = jobs
        .submit_with_uploads("short", request(wav(1, 160)), Some(&uploads))
        .unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.audios[0]"));
    jobs.submit_with_uploads("long", request(wav(1, 320)), Some(&uploads))
        .unwrap();
    finished(&jobs, "long");
    let separate = |audio: String| {
        json!({"kind": "bs_roformer/audio.separate",
            "inputs": {"audios": [{"upload": audio}]}})
    };
    let error = jobs
        .submit_with_uploads("surround", separate(wav(3, 300)), Some(&uploads))
        .unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.audios[0]"));
    jobs.submit_with_uploads("stereo", separate(wav(2, 300)), Some(&uploads))
        .unwrap();
    finished(&jobs, "stereo");
    let enhance = |audio: String| {
        json!({"kind": "sidon/audio.enhance",
            "inputs": {"audios": [{"upload": audio}]}})
    };
    let error = jobs
        .submit_with_uploads("silent", enhance(wav(1, 300)), Some(&uploads))
        .unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.audios[0]"));
    let analyze = |audio: String| {
        json!({"kind": "beat_this/audio.beats",
            "inputs": {"audios": [{"upload": audio}]}})
    };
    let error = jobs
        .submit_with_uploads("beats-short", analyze(wav(1, 383)), Some(&uploads))
        .unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.audios[0]"));
    jobs.submit_with_uploads("beats", analyze(wav(1, 384)), Some(&uploads))
        .unwrap();
    finished(&jobs, "beats");
    jobs.stop();
    worker.join().unwrap();
}

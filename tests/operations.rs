use ggen::error::Code;
use ggen::operations::{operations, validate, validate_with_hosts};
use serde_json::{Value, json};
use std::{fs, path::Path};

mod support;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn sample(kind: &Value) -> Value {
    let (model, operation) = kind.as_str().unwrap().split_once('/').unwrap();
    let path = root().join(format!(
        "docs/samples/{}-{}/request.json",
        model.replace(':', "."),
        operation.replace('.', "-")
    ));
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn set_inputs(body: &mut Value, inputs: Value) {
    let given = body["inputs"].as_object_mut().unwrap();
    given.extend(inputs.as_object().unwrap().clone());
}

#[test]
fn every_registered_operation_has_a_valid_sample() {
    for operation in operations()["operations"].as_array().unwrap() {
        let body = sample(&operation["kind"]);
        assert!(body.get("components").is_none());
        assert_eq!(validate(&body, &[]).unwrap()["kind"], operation["kind"]);
    }
}

#[test]
fn seedvr2_rejects_invalid_params_before_loading() {
    let example: Value =
        serde_json::from_str(include_str!("requests/seedvr2-video-upscale.json")).unwrap();
    for (param, value) in [("temporalChunkSize", 4), ("windowSize", 1)] {
        let mut body = example.clone();
        body["inputs"][param] = json!(value);
        assert_eq!(
            validate(&body, &[]).unwrap_err().field.unwrap(),
            format!("inputs.{param}")
        );
    }
}

#[test]
fn seedvr2_temporal_chunk_size_errors_name_the_nearest_sizes() {
    let mut body: Value =
        serde_json::from_str(include_str!("requests/seedvr2-video-upscale.json")).unwrap();
    for (size, message) in [
        (1, None),
        (5, None),
        (2, Some("must be 4n + 1, such as 1 or 5")),
        (8, Some("must be 4n + 1, such as 5 or 9")),
    ] {
        body["inputs"]["temporalChunkSize"] = json!(size);
        let error = validate(&body, &[]).err().map(|e| e.to_string());
        assert_eq!(error.is_some(), message.is_some(), "{size}");
        if let (Some(error), Some(message)) = (error, message) {
            assert!(error.contains(message), "{error}");
        }
    }
}

#[test]
fn ltx2_length_is_8n_plus_1() {
    let mut body: Value =
        serde_json::from_str(include_str!("requests/ltx2-video-generate.json")).unwrap();
    for (length, valid) in [(1, true), (9, true), (121, true), (8, false), (120, false)] {
        body["inputs"]["length"] = json!(length);
        assert_eq!(
            validate(&body, &[]).err().and_then(|e| e.field).as_deref(),
            (!valid).then_some("inputs.length"),
            "{length}"
        );
    }
}

#[test]
fn minimax_h3_length_is_17n_plus_5() {
    for model in [
        "minimax_h3",
        "minimax_h3:base",
        "minimax_h3:ref2va",
        "minimax_h3:ref2va_base",
    ] {
        let mut body = sample(&json!(format!("{model}/video.generate")));
        for (length, message) in [
            (5, None),
            (22, None),
            (124, None),
            (1, Some("must be 17n + 5, such as 5")),
            (120, Some("must be 17n + 5, such as 107 or 124")),
        ] {
            body["inputs"]["length"] = json!(length);
            let error = validate(&body, &[]).err();
            assert_eq!(error.is_some(), message.is_some(), "{model} {length}");
            if let (Some(error), Some(message)) = (error, message) {
                assert_eq!(error.field.as_deref(), Some("inputs.length"));
                assert!(error.to_string().contains(message), "{error}");
            }
        }
    }
}

#[test]
fn video_duration_resolves_to_a_length() {
    for (kind, inputs, length) in [
        ("minimax_h3", json!({"duration": 0.2}), 5),
        ("minimax_h3", json!({"duration": 5}), 124),
        ("minimax_h3", json!({"duration": 124. / 24.}), 124),
        ("minimax_h3", json!({}), 124),
        ("minimax_h3:base", json!({"duration": 5}), 124),
        ("minimax_h3:ref2va", json!({"duration": 5}), 124),
        ("minimax_h3:ref2va_base", json!({"duration": 5}), 124),
        ("ltx2", json!({"duration": 0.01}), 1),
        ("ltx2", json!({"duration": 5}), 121),
        ("ltx2", json!({"duration": 5, "fps": 25}), 129),
        ("ltx2", json!({}), 121),
        ("ltx2:base", json!({"duration": 5}), 121),
    ] {
        let mut body = sample(&json!(format!("{kind}/video.generate")));
        body["inputs"].as_object_mut().unwrap().remove("length");
        set_inputs(&mut body, inputs);
        let request = validate(&body, &[]).unwrap();
        assert_eq!(request["inputs"]["length"], length, "{body}");
        assert!(request["inputs"].get("duration").is_none());
    }
}

#[test]
fn video_duration_is_rejected_with_a_length_or_out_of_range() {
    for kind in ["minimax_h3/video.generate", "ltx2/video.generate"] {
        for inputs in [
            json!({"duration": 5, "length": 121}),
            json!({"duration": 0}),
            json!({"duration": 1e9}),
        ] {
            let mut body = sample(&json!(kind));
            body["inputs"].as_object_mut().unwrap().remove("length");
            set_inputs(&mut body, inputs);
            assert_eq!(
                validate(&body, &[]).unwrap_err().field.as_deref(),
                Some("inputs.duration"),
                "{body}"
            );
        }
    }
}

#[test]
fn guide_frames_are_checked_against_the_duration() {
    let mut body = sample(&json!("minimax_h3:ref2va/video.generate"));
    body["inputs"].as_object_mut().unwrap().remove("length");
    body["inputs"]["duration"] = json!(5);
    for (frame, valid) in [(123, true), (124, false)] {
        body["inputs"]["guideImages"] = json!([{"frame": frame, "upload": "0".repeat(64)}]);
        assert_eq!(validate(&body, &[]).is_ok(), valid, "{frame}");
    }
}

#[test]
fn ace_step_seed_fits_engine_uint32() {
    let mut body: Value =
        serde_json::from_str(include_str!("requests/ace_step-audio-generate.json")).unwrap();
    body["inputs"]["seed"] = json!(u32::MAX);
    validate(&body, &[]).unwrap();
    body["inputs"]["seed"] = json!(u64::from(u32::MAX) + 1);
    assert_eq!(
        validate(&body, &[]).unwrap_err().field.unwrap(),
        "inputs.seed"
    );
}

#[test]
fn ace_step_duration_is_whole_seconds() {
    let mut body: Value =
        serde_json::from_str(include_str!("requests/ace_step-audio-generate.json")).unwrap();
    for (duration, valid) in [
        (1.0, true),
        (600.0, true),
        (601.0, false),
        (1.5, false),
        (0.99, false),
        (0.5, false),
    ] {
        body["inputs"]["duration"] = json!(duration);
        assert_eq!(
            validate(&body, &[]).err().and_then(|e| e.field).as_deref(),
            (!valid).then_some("inputs.duration"),
            "{duration}"
        );
    }
}

#[test]
fn drama_asr_is_resolved_only_for_untranscribed_references() {
    let mut request: Value =
        serde_json::from_str(include_str!("requests/fish_drama3-audio-speech.json")).unwrap();
    let normalize = |request: &Value| validate(request, &[]).unwrap();
    assert!(normalize(&request)["components"]["asr"].is_null());
    request["inputs"]["references"] = json!([
        {"audio": {"upload": "a"}, "text": "Good morning."},
        {"audio": {"upload": "b"}},
    ]);
    assert!(normalize(&request)["components"]["asr"]["url"].is_string());
    request["inputs"]["references"][1]["text"] = json!("Good evening.");
    request["components"]["asr"] = json!({"file":"unavailable.gguf"});
    assert!(normalize(&request)["components"]["asr"].is_null());
}

#[test]
fn drama_speaker_tags_need_a_reference() {
    let mut request: Value =
        serde_json::from_str(include_str!("requests/fish_drama3-audio-speech.json")).unwrap();
    let field = |request: &Value| validate(request, &[]).err().and_then(|e| e.field);
    let reference = |text: Option<&str>| {
        let mut reference = json!({"audio": {"upload": "a"}});
        if let Some(text) = text {
            reference["text"] = json!(text);
        }
        reference
    };
    request["inputs"]["prompt"] = json!("<|speaker:0|> Hi.");
    assert_eq!(field(&request), None);
    request["inputs"]["prompt"] = json!("<|speaker:0|> Hi. <|speaker:1|> Hello.");
    assert_eq!(field(&request).as_deref(), Some("inputs.prompt"));
    request["inputs"]["references"] = json!([reference(None), reference(None)]);
    assert_eq!(field(&request), None);
    for prompt in [
        "<|speaker:2|> Hi.",
        "<|speaker:01|> Hi.",
        "<|speaker|> Hi.",
        "<|speaker:1 Hi.",
    ] {
        request["inputs"]["prompt"] = json!(prompt);
        assert_eq!(
            field(&request).as_deref(),
            Some("inputs.prompt"),
            "{prompt}"
        );
    }
    request["inputs"]["prompt"] = json!("Hi.");
    request["inputs"]["previousTakes"][0]["text"] = json!("<|speaker:2|> Good morning.");
    assert_eq!(
        field(&request).as_deref(),
        Some("inputs.previousTakes[0].text")
    );
    request["inputs"]["previousTakes"][0]["text"] = json!("<|speaker:1|> Good morning.");
    assert_eq!(field(&request), None);
    request["inputs"]["references"][1] = reference(Some("<|speaker:1|> Hello."));
    assert_eq!(
        field(&request).as_deref(),
        Some("inputs.references[1].text")
    );
}

#[test]
fn qwen3_tts_asr_is_resolved_only_for_untranscribed_audio() {
    let mut request: Value =
        serde_json::from_str(include_str!("requests/qwen3_tts-audio-speech.json")).unwrap();
    assert!(validate(&request, &[]).unwrap()["components"]["asr"].is_null());
    request["inputs"]["references"][0]
        .as_object_mut()
        .unwrap()
        .remove("text");
    assert!(validate(&request, &[]).unwrap()["components"]["asr"]["url"].is_string());
    request["inputs"]["references"] = json!([]);
    assert_eq!(
        validate(&request, &[]).unwrap_err().field.unwrap(),
        "inputs.references"
    );
}

#[test]
fn qwen3_asr_aligner_is_resolved_only_for_timed_aligned_languages() {
    let mut request: Value =
        serde_json::from_str(include_str!("requests/qwen3_asr-audio-transcribe.json")).unwrap();
    assert!(validate(&request, &[]).unwrap()["components"]["aligner"]["url"].is_string());
    request["inputs"]["language"] = json!("th");
    assert!(validate(&request, &[]).unwrap()["components"]["aligner"].is_null());
    request["inputs"]["language"] = json!("ja");
    assert!(validate(&request, &[]).unwrap()["components"]["aligner"]["url"].is_string());
    request["inputs"]["timestamps"] = json!(false);
    assert!(validate(&request, &[]).unwrap()["components"]["aligner"].is_null());
    request["components"] = json!({"aligner": {"path": "aligner.gguf"}});
    assert_eq!(
        validate(&request, &[]).unwrap_err().field.unwrap(),
        "components.aligner.path"
    );
}

#[test]
fn a_voice_takes_text_only_where_the_model_uses_it() {
    for (family, uses_text) in [
        ("fish_drama3", true),
        ("qwen3_tts", true),
        ("voxcpm2", true),
        ("zonos2", false),
        ("zonos3", false),
        ("irodori_tts", false),
    ] {
        let mut body = sample(&json!(format!("{family}/audio.speech")));
        body["inputs"]["references"] = json!([{"audio": {"upload": "voice"}}]);
        validate(&body, &[]).unwrap();
        body["inputs"]["references"][0]["text"] = json!("Good morning.");
        assert_eq!(
            validate(&body, &[]).err().and_then(|e| e.field).as_deref(),
            (!uses_text).then_some("inputs.references"),
            "{family}"
        );
    }
}

#[test]
fn blank_required_text_is_rejected() {
    for (kind, key) in [
        ("minimax_music3/audio.generate", "lyrics"),
        ("zonos2/audio.speech", "prompt"),
        ("fish_drama3/audio.speech", "prompt"),
    ] {
        let mut request = sample(&json!(kind));
        request["inputs"][key] = json!(" \n");
        assert_eq!(
            validate(&request, &[]).err().and_then(|e| e.field),
            Some(format!("inputs.{key}")),
            "{kind}"
        );
    }
}

#[test]
fn stable_audio_prompts_are_single_and_non_empty() {
    let example: Value =
        serde_json::from_str(include_str!("requests/stable_audio-audio-generate.json")).unwrap();
    for (key, value, valid) in [
        ("prompt", "", false),
        ("prompt", " ", false),
        ("prompt", "rain | thunder", false),
        ("negativePrompt", "rain|", false),
        ("negativePrompt", "", true),
        ("negativePrompt", "rain", true),
    ] {
        let mut body = example.clone();
        body["inputs"][key] = json!(value);
        let field = format!("inputs.{key}");
        assert_eq!(
            validate(&body, &[]).err().map(|e| (e.code, e.field)),
            (!valid).then_some((Code::InputInvalid, Some(field))),
            "{key}: {value:?}"
        );
    }
}

#[test]
fn zonos3_guidance_requires_a_speaker() {
    let mut request: Value =
        serde_json::from_str(include_str!("requests/zonos3-audio-speech.json")).unwrap();
    request["inputs"]
        .as_object_mut()
        .unwrap()
        .remove("references");
    request["inputs"]["cfgScale"] = json!(2);
    assert_eq!(
        validate(&request, &[]).unwrap_err().field.unwrap(),
        "inputs.cfgScale"
    );
    request["inputs"]["references"] = json!([{"audio": {"upload": "voice"}}]);
    validate(&request, &[]).unwrap();
}

#[test]
fn anyline_bounds_are_in_order() {
    let mut body = sample(&json!("anyline/image.lineart"));
    for (lower, upper, field) in [
        (200, 100, Some("inputs.lowerBound")),
        (100, 100, None),
        (0, 255, None),
    ] {
        set_inputs(&mut body, json!({"lowerBound": lower, "upperBound": upper}));
        assert_eq!(
            validate(&body, &[]).err().and_then(|e| e.field).as_deref(),
            field
        );
    }
}

#[test]
fn irodori_tts_guidance_is_one_the_engine_can_apply() {
    let kind = json!("irodori_tts/audio.speech");
    let request = |voice: Value, guidance: Value| {
        let mut request = json!({"kind": kind, "inputs": {"prompt": "おはよう。"}});
        set_inputs(&mut request, voice);
        set_inputs(&mut request, guidance);
        validate(&request, &[]).err().and_then(|e| e.field)
    };
    let voice = json!({"references": [{"audio": {"upload": "voice"}}]});
    let joint = json!({"cfgMode": "joint"});
    assert_eq!(request(json!({}), joint.clone()), None);
    assert_eq!(
        request(voice.clone(), joint).as_deref(),
        Some("inputs.speakerCfgScale")
    );
    for scale in [0, 3] {
        let guidance = json!({"cfgMode": "joint", "speakerCfgScale": scale});
        assert_eq!(request(voice.clone(), guidance), None);
    }
    assert_eq!(
        request(
            json!({"instruct": "low voice"}),
            json!({"cfgMode": "joint", "captionCfgScale": 2})
        )
        .as_deref(),
        Some("inputs.captionCfgScale")
    );
    assert_eq!(
        request(json!({}), json!({"cfgMinT": 0.8, "cfgMaxT": 0.2})).as_deref(),
        Some("inputs.cfgMinT")
    );
}

#[test]
fn ideogram4_prompt_is_a_json_caption() {
    let mut request: Value =
        serde_json::from_str(include_str!("requests/ideogram4-image-generate.json")).unwrap();
    for prompt in [
        "A white ceramic teapot.",
        "[]",
        r#"{"high_level_description":"A teapot."}"#,
        r#"{"compositional_deconstruction":"A teapot."}"#,
    ] {
        request["inputs"]["prompt"] = json!(prompt);
        assert_eq!(
            validate(&request, &[]).unwrap_err().field.unwrap(),
            "inputs.prompt",
            "{prompt}"
        );
    }
    request["inputs"]["prompt"] =
        json!(r#"{"compositional_deconstruction":{"background":"","elements":[]}}"#);
    validate(&request, &[]).unwrap();
}

#[test]
fn h3_reference_size_defaults_to_match_and_accepts_max() {
    let mut request: Value = serde_json::from_str(include_str!(
        "requests/minimax_h3.ref2va-video-generate.json"
    ))
    .unwrap();
    assert_eq!(
        validate(&request, &[]).unwrap()["inputs"]["refImageSize"],
        "match"
    );
    request["inputs"]["refImageSize"] = json!("max");
    assert_eq!(
        validate(&request, &[]).unwrap()["inputs"]["refImageSize"],
        "max"
    );
    request["inputs"]["refImageSize"] = json!("invalid");
    assert_eq!(
        validate(&request, &[]).unwrap_err().field.unwrap(),
        "inputs.refImageSize"
    );
}

#[test]
fn request_schemas_agree_with_validation() {
    let dir = tempfile::tempdir().unwrap();
    let dirs = [dir.path().to_owned()];
    let schema = support::validator("JobRequest", false);
    let registry = operations();
    let definitions = registry["operations"].as_array().unwrap();
    let samples = definitions.iter().map(|op| sample(&op["kind"]));
    let requests = fs::read_dir(root().join("tests/requests")).unwrap();
    let requests = requests
        .map(|entry| serde_json::from_slice(&fs::read(entry.unwrap().path()).unwrap()).unwrap());
    for example in samples.chain(requests) {
        let definition = definitions
            .iter()
            .find(|op| op["kind"] == example["kind"])
            .unwrap();
        let explicit = support::with_default_components(example.clone());
        let matches = definitions
            .iter()
            .filter(|op| {
                let name = ggen::openapi::request_name(op);
                support::validator(&name, false).is_valid(&example)
            })
            .count();
        assert_eq!(matches, 1, "{}", definition["kind"]);
        let mut cases = vec![
            ("unchanged".to_owned(), example.clone()),
            ("explicit components".to_owned(), explicit.clone()),
        ];
        let mut null_components = example.clone();
        null_components["components"] = Value::Null;
        cases.push(("null components".to_owned(), null_components));
        let example = explicit;
        let mut body = example.clone();
        body["unknown"] = json!(1);
        cases.push(("top-level unknown".to_owned(), body));
        let mut body = example.clone();
        body["kind"] = json!("unknown/image.generate");
        cases.push(("unregistered kind".to_owned(), body));
        for group in ["components", "inputs"] {
            let mut body = example.clone();
            body[group]["unknown"] = json!(1);
            cases.push((format!("{group}.unknown"), body));
            for (key, field) in definition[group].as_object().unwrap() {
                let mut body = example.clone();
                let fields = body[group].as_object_mut().unwrap();
                fields.remove(key);
                cases.push((format!("{group}.{key} removed"), body));
                let mut set = |label: &str, value: Value| {
                    let mut body = example.clone();
                    body[group][key] = value;
                    cases.push((format!("{group}.{key} {label}"), body));
                };
                if field.get("enum").is_some() {
                    set("outside enum", json!("invalid"));
                }
                match field["type"].as_str() {
                    Some("integer") => {
                        if let Some(min) = field["min"].as_i64() {
                            set("below min", json!(min - 1));
                        }
                        if let Some(max) = field["max"].as_i64().and_then(|n| n.checked_add(1)) {
                            set("above max", json!(max));
                        }
                        set("fractional", json!(1.5));
                        if let Some(n) = example[group][key].as_i64().or(field["min"].as_i64()) {
                            set("integral float", json!(n as f64));
                        }
                    }
                    Some("number") => {
                        if let Some(min) = field["min"].as_f64() {
                            set("below min", json!(min - 1.0));
                        }
                        if let Some(max) = field["max"].as_f64() {
                            set("above max", json!(max + 1.0));
                        }
                    }
                    Some("string") => set("wrong type", json!(1)),
                    Some("video[]") => {
                        let upload = json!({"upload": format!("sha256:{}", "0".repeat(64))});
                        set("wrong type", json!("invalid"));
                        set(
                            "upload with fps",
                            json!([{"upload": upload["upload"], "fps": 24}]),
                        );
                        set(
                            "integral float fps",
                            json!([{"fps": 24.0, "frames": vec![upload.clone(); 5]}]),
                        );
                        set(
                            "frames with an unknown key",
                            json!([{"fps": 24, "frames": [upload], "unknown": 1}]),
                        );
                    }
                    Some("reference[]") => {
                        let audio = json!({"upload": format!("sha256:{}", "0".repeat(64))});
                        set("wrong type", json!("invalid"));
                        set("empty", json!([]));
                        set("without text", json!([{"audio": audio}]));
                        set("with text", json!([{"text": "a", "audio": audio}]));
                        set("blank text", json!([{"text": " ", "audio": audio}]));
                        set("text without audio", json!([{"text": "a"}]));
                        set(
                            "reference with an unknown key",
                            json!([{"audio": audio, "unknown": 1}]),
                        );
                        if let Some(max) = field["maxItems"].as_u64() {
                            set(
                                "above maxItems",
                                json!(vec![json!({"audio": audio}); max as usize + 1]),
                            );
                        }
                    }
                    Some("take[]") => {
                        let audio = json!({"upload": format!("sha256:{}", "0".repeat(64))});
                        set("wrong type", json!("invalid"));
                        set("blank text", json!([{"text": " ", "audio": audio}]));
                        set("text without audio", json!([{"text": "a"}]));
                        set("audio without text", json!([{"audio": audio}]));
                        set(
                            "take with an unknown key",
                            json!([{"text": "a", "audio": audio, "unknown": 1}]),
                        );
                        if let Some(max) = field["maxItems"].as_u64() {
                            set(
                                "above maxItems",
                                json!(vec![json!({"text": "a", "audio": audio}); max as usize + 1]),
                            );
                        }
                    }
                    Some(_) => set("wrong type", json!("invalid")),
                    _ => {}
                }
            }
        }
        for formats in [
            json!({"audio": "ogg"}),
            json!({"images": "png"}),
            json!({"images": "png", "frame": 1}),
            json!({"image": "png"}),
            json!({"image": "png", "frame": 1}),
            json!({"image": "png", "frame": 1.0}),
            json!({"frame": 1}),
            json!({"video": "png"}),
            json!({"video": "webm", "audio": "wav"}),
        ] {
            let mut body = example.clone();
            body["formats"] = formats.clone();
            cases.push((format!("formats {formats}"), body));
        }
        for (label, body) in cases {
            assert_eq!(
                schema.is_valid(&body),
                validate(&body, &dirs).is_ok(),
                "{} {label}",
                definition["kind"]
            );
        }
    }
}

#[test]
fn model_cases_are_valid_and_reference_committed_media() {
    use sha2::{Digest, Sha256};
    fn uploads(value: &Value, found: &mut Vec<String>) {
        match value {
            Value::Object(fields) => {
                if let Some(Value::String(id)) = fields.get("upload") {
                    found.push(id.clone());
                }
                fields.values().for_each(|v| uploads(v, found));
            }
            Value::Array(items) => items.iter().for_each(|v| uploads(v, found)),
            _ => {}
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/models");
    let media: Vec<String> = fs::read_dir(root.join("media"))
        .unwrap()
        .map(|e| {
            format!(
                "sha256:{:x}",
                Sha256::digest(fs::read(e.unwrap().path()).unwrap())
            )
        })
        .collect();
    for family in fs::read_dir(root.join("cases")).unwrap() {
        for entry in fs::read_dir(family.unwrap().path()).unwrap() {
            let path = entry.unwrap().path();
            let body: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            validate(&body, &[]).unwrap_or_else(|e| panic!("{}: {e:?}", path.display()));
            let mut found = Vec::new();
            uploads(&body["inputs"], &mut found);
            for id in found {
                assert!(media.contains(&id), "{}: {id}", path.display());
            }
        }
    }
}

#[test]
fn loras_nest_under_their_target_model() {
    let dir = tempfile::tempdir().unwrap();
    let dirs = [dir.path().to_owned()];
    fs::write(dir.path().join("turbo.safetensors"), b"").unwrap();
    let schema = support::validator("JobRequest", false);
    let example: Value = serde_json::from_str(include_str!(
        "requests/minimax_h3.ref2va-video-generate.json"
    ))
    .unwrap();
    let defaults = validate(&example, &dirs).unwrap()["components"].clone();
    let with = |components: Value| {
        let mut body = example.clone();
        body["components"] = components;
        body
    };
    let lora = json!({"file": "turbo.safetensors"});

    let body = with(json!({"diffusionModel": {"loras": [lora]}}));
    assert!(schema.is_valid(&body));
    let normalized = validate(&body, &dirs).unwrap()["components"].clone();
    assert_eq!(
        normalized["diffusionModel"]["file"],
        defaults["diffusionModel"]["file"]
    );
    assert_eq!(
        normalized["diffusionModel"]["url"],
        defaults["diffusionModel"]["url"]
    );
    assert_eq!(
        normalized["diffusionModel"]["loras"],
        json!([{"file": "turbo.safetensors", "strength": 1.0}])
    );
    assert_eq!(normalized["llm"], defaults["llm"]);

    let body = with(json!({"llm": {"loras": [{"file": "turbo.safetensors", "strength": 0.5}]}}));
    assert!(schema.is_valid(&body));
    assert_eq!(
        validate(&body, &dirs).unwrap()["components"]["llm"]["loras"][0]["strength"],
        0.5
    );

    assert!(
        validate(&with(json!({"diffusionModel": {"loras": []}})), &dirs).unwrap()["components"]
            ["diffusionModel"]
            .get("loras")
            .is_none()
    );

    for (components, field) in [
        (json!({"vae": {"loras": [lora]}}), "components.vae.loras"),
        (
            json!({"diffusionModel": {"loras": [{"strength": 1.0}]}}),
            "components.diffusionModel.loras[0].file",
        ),
        (
            json!({"diffusionModel": {"loras": [{"file": "turbo.safetensors", "strength": "1"}]}}),
            "components.diffusionModel.loras[0].strength",
        ),
        (
            json!({"diffusionModel": {"loras": lora}}),
            "components.diffusionModel.loras",
        ),
        (
            json!({"diffusionModel": {"url": "https://example.com/dit.safetensors"}}),
            "components.diffusionModel.url",
        ),
        (
            json!({"diffusionModel": {"loras": [{"file": "missing.safetensors"}]}}),
            "components.diffusionModel.loras[0]",
        ),
        (
            json!({"diffusionModel": {"path": "dit.safetensors"}}),
            "components.diffusionModel.path",
        ),
        (
            json!({"diffusionModel": {"loras": [{"file": "turbo.safetensors", "scale": 0.5}]}}),
            "components.diffusionModel.loras[0].scale",
        ),
    ] {
        assert_eq!(
            validate(&with(components), &dirs)
                .unwrap_err()
                .field
                .unwrap(),
            field
        );
    }
    for components in [
        json!({"diffusionModel": {"loras": [{"strength": 1.0}]}}),
        json!({"diffusionModel": {"loras": [{"file": "turbo.safetensors", "strength": "1"}]}}),
        json!({"diffusionModel": {"loras": lora}}),
        json!({"diffusionModel": {"url": "https://example.com/dit.safetensors"}}),
        json!({"vae": {"loras": [lora]}}),
        json!({"diffusionModel": {"path": "dit.safetensors"}}),
        json!({"diffusionModel": {"loras": [{"file": "turbo.safetensors", "scale": 0.5}]}}),
    ] {
        assert!(!schema.is_valid(&with(components)));
    }
}

#[test]
fn default_loras_apply_until_replaced() {
    let dir = tempfile::tempdir().unwrap();
    for file in ["dit.safetensors", "style.safetensors"] {
        std::fs::write(dir.path().join(file), b"weights").unwrap();
    }
    let registry = operations();
    let kind = "minimax_h3/video.generate";
    let operation = registry["operations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["kind"] == kind)
        .unwrap();
    let default = &operation["components"]["diffusionModel"]["default"];
    let mut turbo = default["loras"].clone();
    turbo[0]["strength"] = json!(1.0);
    let mut style = json!({"file": "style.safetensors"});
    let request = |components: Value| {
        json!({"kind": kind, "components": components,
            "inputs": {"prompt": "a", "width": 64, "height": 32}})
    };
    let fetch = |components: Value| json!({"kind": "fetch", "model": {"kind": kind, "components": components}});
    let dirs = [dir.path().to_path_buf()];
    let model = |body: &Value| {
        let body = validate(body, &dirs).unwrap();
        let components = body
            .get("components")
            .unwrap_or(&body["model"]["components"]);
        components["diffusionModel"].clone()
    };
    for components in [json!({}), json!({"diffusionModel": {}})] {
        for body in [request(components.clone()), fetch(components)] {
            let model = model(&body);
            assert_eq!(model["file"], default["file"]);
            assert_eq!(model["loras"], turbo);
        }
    }
    let replaced = json!({"diffusionModel": {"loras": [style]}});
    style["strength"] = json!(1.0);
    for body in [request(replaced.clone()), fetch(replaced)] {
        let model = model(&body);
        assert_eq!(model["file"], default["file"]);
        assert_eq!(model["loras"], json!([style]));
    }
    for (given, file) in [
        (json!({"loras": []}), &default["file"]),
        (
            json!({"file": "dit.safetensors"}),
            &json!("dit.safetensors"),
        ),
    ] {
        let components = json!({"diffusionModel": given});
        for body in [request(components.clone()), fetch(components)] {
            let model = model(&body);
            assert_eq!(&model["file"], file);
            assert!(model.get("loras").is_none());
        }
    }
}

#[test]
fn a_fetch_takes_the_components_of_its_kind() {
    let schema = support::validator("JobRequest", false);
    let lora = json!({"loras": []});
    for (components, valid) in [
        (json!({}), true),
        (json!({"diffusionModel": lora, "vae": {}}), true),
        (json!({"vae": lora}), false),
        (json!({"unknown": {}}), false),
    ] {
        let body = json!({"kind": "fetch",
            "model": {"kind": "krea2/image.generate", "components": components}});
        assert_eq!(validate(&body, &[]).is_ok(), valid, "{body}");
        assert_eq!(schema.is_valid(&body), valid, "{body}");
    }
}

#[test]
fn h3_rejects_unusable_references_before_loading() {
    let example: Value = serde_json::from_str(include_str!(
        "requests/minimax_h3.ref2va-video-generate.json"
    ))
    .unwrap();
    let frames = |count: usize| vec![json!({"upload": "frame"}); count];
    let guide = |frame: i64| json!([{"upload": "guide", "frame": frame}]);
    for (group, key, value, field) in [
        ("inputs", "fps", json!(30), Some("inputs.fps")),
        ("inputs", "guideImages", guide(21), None),
        (
            "inputs",
            "guideImages",
            guide(22),
            Some("inputs.guideImages"),
        ),
        (
            "inputs",
            "guideAudios",
            guide(22),
            Some("inputs.guideAudios"),
        ),
        (
            "inputs",
            "videos",
            json!([{"fps": 24, "frames": frames(5)}]),
            None,
        ),
        (
            "inputs",
            "videos",
            json!([{"fps": 24, "frames": frames(5)}, {"fps": 24, "frames": frames(4)}]),
            Some("inputs.videos[1].frames"),
        ),
        (
            "inputs",
            "videos",
            json!([{"fps": 60, "frames": frames(10)}]),
            Some("inputs.videos[0].frames"),
        ),
    ] {
        let mut body = example.clone();
        body["inputs"]["guideImages"] = guide(0);
        body["inputs"]["videos"] = json!([]);
        body["inputs"]["length"] = json!(22);
        body[group][key] = value;
        let field = field.map(str::to_owned);
        assert_eq!(validate(&body, &[]).err().and_then(|e| e.field), field);
    }
}

#[test]
fn kind_selects_the_operation_and_rejects_unknown_keys() {
    let example: Value =
        serde_json::from_str(include_str!("requests/krea2-image-generate.json")).unwrap();
    let mut body = example.clone();
    body["kind"] = json!("krea2/video.generate");
    let error = validate(&body, &[]).unwrap_err();
    assert_eq!(error.code, Code::Unsupported);
    assert_eq!(error.field.as_deref(), Some("kind"));
    for key in ["family", "operation", "extra"] {
        let mut body = example.clone();
        body[key] = json!("krea2");
        let error = validate(&body, &[]).unwrap_err();
        assert_eq!(error.code, Code::InputInvalid);
        assert_eq!(error.field.as_deref(), Some(key));
    }
    let mut body = example;
    body.as_object_mut().unwrap().remove("kind");
    assert_eq!(
        validate(&body, &[]).unwrap_err().field.as_deref(),
        Some("kind")
    );
}

#[test]
fn download_hosts_restrict_every_url() {
    let dir = tempfile::tempdir().unwrap();
    let dirs = [dir.path().to_owned()];
    let example: Value =
        serde_json::from_str(include_str!("requests/krea2-image-generate.json")).unwrap();
    let hosts = ["HuggingFace.co".to_owned()];
    validate_with_hosts(&example, &dirs, &hosts).unwrap();
    let other = ["example.com".to_owned()];
    assert_eq!(
        validate_with_hosts(&example, &dirs, &other)
            .unwrap_err()
            .field
            .as_deref(),
        Some("components.diffusionModel.url")
    );
    let mut body = support::with_default_components(example);
    for component in body["components"].as_object_mut().unwrap().values_mut() {
        let file = dir.path().join(component["file"].as_str().unwrap());
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, []).unwrap();
    }
    body["components"]["llm"]["url"] = json!("https://example.com:8443/llm.safetensors");
    assert_eq!(
        validate_with_hosts(&body, &dirs, &hosts)
            .unwrap_err()
            .field
            .as_deref(),
        Some("components.llm.url")
    );
    validate_with_hosts(
        &body,
        &dirs,
        &["example.com".into(), "huggingface.co".into()],
    )
    .unwrap();
}

#[test]
fn qwen_image2_1_requires_dimensions_in_multiples_of_32() {
    for example in [
        include_str!("requests/qwen_image2_1-image-generate.json"),
        include_str!("requests/qwen_image2_1-image-edit.json"),
    ] {
        let mut body: Value = serde_json::from_str(example).unwrap();
        body["inputs"]["width"] = json!(272);
        assert_eq!(
            validate(&body, &[]).unwrap_err().field.as_deref(),
            Some("inputs.width")
        );
    }
}

#[test]
fn fibo2_rejects_references_beyond_the_context_before_loading() {
    let example: Value =
        serde_json::from_str(include_str!("requests/fibo2-image-edit.json")).unwrap();
    let image = json!({"upload": "image"});
    for (width, height, images, field) in [
        (1536, 1536, 1, None),
        (2048, 2016, 1, None),
        (2048, 2048, 1, Some("inputs.images")),
        (4096, 4096, 1, Some("inputs.images")),
        (4096, 4096, 3, None),
    ] {
        let mut body = example.clone();
        body["inputs"]["width"] = json!(width);
        body["inputs"]["height"] = json!(height);
        body["inputs"]["images"] = json!(vec![image.clone(); images]);
        assert_eq!(
            validate(&body, &[]).err().and_then(|e| e.field).as_deref(),
            field,
            "{width}x{height} {images}"
        );
    }
}

#[test]
fn sampling_params_outside_the_engine_range_are_rejected() {
    let registry = operations();
    let mut checked = 0;
    for definition in registry["operations"].as_array().unwrap() {
        let example = sample(&definition["kind"]);
        let inputs = &definition["inputs"];
        if inputs["cfgScale"]["max"] != 1000 {
            continue;
        }
        checked += 1;
        for (param, value) in [
            ("steps", json!(10001)),
            ("cfgScale", json!(-1)),
            ("cfgScale", json!(1000.5)),
        ] {
            let mut body = example.clone();
            body["inputs"][param] = value;
            assert_eq!(
                validate(&body, &[]).unwrap_err().field.unwrap(),
                format!("inputs.{param}"),
                "{}",
                example["kind"]
            );
        }
    }
    assert_eq!(checked, 18);
}

#[test]
fn schedulers_reject_steps_the_engine_cannot_schedule() {
    let mut body = sample(&json!("krea2/image.generate"));
    for (scheduler, steps, field) in [
        ("karras", 1, Some("inputs.steps")),
        ("exponential", 1, Some("inputs.steps")),
        ("karras", 2, None),
        ("lcm", 50, None),
        ("lcm", 51, Some("inputs.steps")),
        ("smoothstep", 77, None),
        ("smoothstep", 78, Some("inputs.steps")),
        ("simple", 1, None),
        ("simple", 1000, None),
        ("simple", 1001, Some("inputs.steps")),
    ] {
        body["inputs"]["scheduler"] = json!(scheduler);
        body["inputs"]["steps"] = json!(steps);
        assert_eq!(
            validate(&body, &[]).err().and_then(|e| e.field).as_deref(),
            field,
            "{scheduler} {steps}"
        );
    }
}

#[test]
fn operations_of_a_variant_share_component_defaults() {
    let registry = operations();
    let operations = registry["operations"].as_array().unwrap();
    for (i, a) in operations.iter().enumerate() {
        for b in &operations[i + 1..] {
            if a["family"] != b["family"] || a["variant"] != b["variant"] {
                continue;
            }
            for (key, component) in a["components"].as_object().unwrap() {
                let Some(other) = b["components"].get(key) else {
                    continue;
                };
                for field in ["default", "license"] {
                    assert_eq!(
                        component[field], other[field],
                        "{} and {}: components.{key}.{field}",
                        a["kind"], b["kind"]
                    );
                }
            }
        }
    }
}

#[test]
fn sam_takes_points_or_a_box() {
    let request: Value =
        serde_json::from_str(include_str!("requests/sam-image-segment.json")).unwrap();
    validate(&request, &[]).unwrap();
    let subject = |fields: Value| {
        let mut request = request.clone();
        for key in ["points", "box"] {
            request["inputs"].as_object_mut().unwrap().remove(key);
        }
        set_inputs(&mut request, fields);
        request
    };
    let mut request = subject(json!({}));
    assert_eq!(
        validate(&request, &[]).unwrap_err().field.unwrap(),
        "inputs.points"
    );
    request = subject(json!({"box": {"x0": 4, "y0": 0, "x1": 4, "y1": 8}}));
    assert_eq!(
        validate(&request, &[]).unwrap_err().field.unwrap(),
        "inputs.box"
    );
    request = subject(json!({"box": {"x0": 0, "y0": 0, "x1": 4, "y1": 8}}));
    validate(&request, &[]).unwrap();
    for fields in [
        json!({"points": [{"x": -1, "y": 0}]}),
        json!({"points": [{"x": 0, "y": 0, "label": 1}]}),
        json!({"points": [{"x": 0, "y": 0, "foreground": 1}]}),
        json!({"box": {"x0": 0, "y0": 0, "x1": 4}}),
        json!({"points": vec![json!({"x": 0, "y": 0}); 257]}),
    ] {
        request = subject(fields);
        assert_eq!(
            validate(&request, &[]).unwrap_err().code,
            Code::InputInvalid
        );
    }
}

#[test]
fn imaging_estimates_default_to_float_rasters() {
    let request: Value =
        serde_json::from_str(include_str!("requests/moge3-image-geometry.json")).unwrap();
    assert_eq!(
        validate(&request, &[]).unwrap()["formats"],
        json!({"raster": "f32"})
    );
    let mut request: Value =
        serde_json::from_str(include_str!("requests/siglip2-image-embed.json")).unwrap();
    assert_eq!(
        validate(&request, &[]).unwrap()["formats"],
        json!({"embedding": "json"})
    );
    request["formats"] = json!({"image": "png"});
    assert_eq!(
        validate(&request, &[]).unwrap_err().field.unwrap(),
        "formats.image"
    );
    let mut request: Value =
        serde_json::from_str(include_str!("requests/rf_detr-image-detect.json")).unwrap();
    assert_eq!(
        validate(&request, &[]).unwrap()["formats"],
        json!({"detections": "json"})
    );
    request["inputs"]["scoreThreshold"] = json!(1.5);
    assert_eq!(
        validate(&request, &[]).unwrap_err().field.unwrap(),
        "inputs.scoreThreshold"
    );
}

#[test]
fn rife_takes_cuts_from_the_second_frame_on() {
    let mut request: Value =
        serde_json::from_str(include_str!("requests/rife-video-interpolate.json")).unwrap();
    assert_eq!(
        validate(&request, &[]).unwrap()["inputs"]["cuts"],
        json!([])
    );
    request["inputs"]["cuts"] = json!([1, 2.0]);
    assert_eq!(
        validate(&request, &[]).unwrap()["inputs"]["cuts"],
        json!([1, 2])
    );
    for cuts in [json!([0]), json!([1.5]), json!(["1"]), json!(1)] {
        request["inputs"]["cuts"] = cuts;
        assert_eq!(
            validate(&request, &[]).unwrap_err().field.unwrap(),
            "inputs.cuts"
        );
    }
}

#[test]
fn fgt_takes_track_ids_of_up_to_255() {
    let mut request: Value =
        serde_json::from_str(include_str!("requests/fgt-video-inpaint.json")).unwrap();
    let inputs = &validate(&request, &[]).unwrap()["inputs"];
    assert_eq!(inputs["trackIds"], json!([]));
    assert_eq!(inputs["maskGrow"], 8);
    request["inputs"]["trackIds"] = json!([1, 255]);
    assert!(validate(&request, &[]).is_ok());
    for (ids, field) in [
        (json!([0]), "inputs.trackIds"),
        (json!([1, 256]), "inputs.trackIds[1]"),
    ] {
        request["inputs"]["trackIds"] = ids;
        assert_eq!(validate(&request, &[]).unwrap_err().field.unwrap(), field);
    }
}

#[test]
fn sam3_takes_a_prompt_of_up_to_512_bytes() {
    for request in [
        include_str!("requests/sam3-image-segment.json"),
        include_str!("requests/sam3_1-image-segment.json"),
        include_str!("requests/sam3_1-video-segment.json"),
    ] {
        let mut request: Value = serde_json::from_str(request).unwrap();
        request["inputs"]["prompt"] = json!("a".repeat(512));
        validate(&request, &[]).unwrap();
        request["inputs"]["prompt"] = json!("a".repeat(513));
        assert_eq!(
            validate(&request, &[]).unwrap_err().field.unwrap(),
            "inputs.prompt"
        );
    }
}

#[test]
fn pose_takes_up_to_300_boxes() {
    let mut request: Value =
        serde_json::from_str(include_str!("requests/rtmw-image-pose.json")).unwrap();
    let normalized = validate(&request, &[]).unwrap();
    assert_eq!(normalized["formats"], json!({"poses": "json"}));
    let region = json!({"x0": 0, "y0": 0, "x1": 4, "y1": 8});
    request["inputs"]["boxes"] = json!(vec![region.clone(); 300]);
    validate(&request, &[]).unwrap();
    for (boxes, field) in [
        (json!([]), "inputs.boxes"),
        (json!(vec![region.clone(); 301]), "inputs.boxes"),
        (json!([{"x0": 0, "y0": 0, "x1": 4}]), "inputs.boxes"),
        (
            json!([region, {"x0": 4, "y0": 0, "x1": 4, "y1": 8}]),
            "inputs.boxes[1]",
        ),
    ] {
        request["inputs"]["boxes"] = boxes;
        assert_eq!(validate(&request, &[]).unwrap_err().field.unwrap(), field);
    }
}

#[test]
fn tracked_points_take_no_foreground() {
    let mut request: Value =
        serde_json::from_str(include_str!("requests/cotracker3-video-track.json")).unwrap();
    validate(&request, &[]).unwrap();
    for points in [
        json!([{"x": 1, "y": 1, "foreground": true}]),
        json!([]),
        json!(vec![json!({"x": 1, "y": 1}); 257]),
    ] {
        request["inputs"]["points"] = points;
        assert_eq!(
            validate(&request, &[]).unwrap_err().field.unwrap(),
            "inputs.points"
        );
    }
}

#[test]
fn a_model_dir_that_cannot_be_read_is_unavailable() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("file");
    fs::write(&file, []).unwrap();
    let mut body = sample(&json!("krea2/image.generate"));
    body["components"] = json!({"vae": {"file": "dir/vae.safetensors"}});
    let error = validate(&body, &[file]).unwrap_err();
    assert_eq!(error.code, Code::ModelUnavailable);
    assert!(error.field.unwrap().starts_with("components."));

    #[cfg(unix)]
    {
        let models = dir.path().join("models");
        fs::create_dir(&models).unwrap();
        std::os::unix::fs::symlink(dir.path(), models.join("dir")).unwrap();
        let error = validate(&body, &[models]).unwrap_err();
        assert_eq!(error.code, Code::InputInvalid, "a link leads outside");
        assert_eq!(error.field.as_deref(), Some("components.vae.file"));
    }
}

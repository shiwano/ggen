use super::{sample, set_inputs, support};
use ggen::error::Code;
use ggen::operations::validate;
use serde_json::{Value, json};

#[test]
fn ace_step_seed_fits_engine_uint32() {
    let mut body = support::request("ace_step-audio-generate");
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
    let mut body = support::request("ace_step-audio-generate");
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
    let mut request = support::request("fish_drama3-audio-speech");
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
    let mut request = support::request("fish_drama3-audio-speech");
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
    let mut request = support::request("qwen3_tts-audio-speech");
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
    let mut request = support::request("qwen3_asr-audio-transcribe");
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
        ("chatterbox", false),
        ("cosyvoice3", true),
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
    let example = support::request("stable_audio-audio-generate");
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
fn chatterbox_reads_japanese_in_kana_only() {
    for (language, prompt, valid) in [
        ("ja", "おはよう ございます。", true),
        ("ja", "お早うございます。", false),
        ("ja", "㍿ググ", false),
        ("ja", "㌔メートル", true),
        ("zh", "早上好。", true),
    ] {
        let mut request = sample(&json!("chatterbox/audio.speech"));
        set_inputs(
            &mut request,
            json!({"language": language, "prompt": prompt}),
        );
        assert_eq!(
            validate(&request, &[]).err().and_then(|e| e.field),
            (!valid).then(|| "inputs.prompt".to_owned()),
            "{prompt}"
        );
    }
}

#[test]
fn chatterbox_exaggeration_has_at_most_three_decimals() {
    for (value, valid) in [(0.5, true), (0.123, true), (1.9, true), (0.5000005, false)] {
        let mut request = sample(&json!("chatterbox/audio.speech"));
        request["inputs"]["exaggeration"] = json!(value);
        assert_eq!(
            validate(&request, &[]).err().and_then(|e| e.field),
            (!valid).then(|| "inputs.exaggeration".to_owned()),
            "{value}"
        );
    }
}

#[test]
fn zonos3_guidance_requires_a_speaker() {
    let mut request = support::request("zonos3-audio-speech");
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

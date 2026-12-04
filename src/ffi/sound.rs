use super::audio::*;
use crate::{
    error::{Code, Error},
    output::{Artifact, OutputWriter, pcm_wav},
    session::Session,
};
use serde_json::Value;
use std::{
    ffi::{CStr, CString},
    path::Path,
    ptr,
    sync::LazyLock,
};
use zyphra_textnorm::Normalizer;

static ZONOS3_TEXTNORM: LazyLock<Normalizer> = LazyLock::new(|| {
    Normalizer::with_markup_tags([
        "laugh", "breath", "sigh", "cough", "panting", "shouting", "crying",
    ])
});

fn zonos3_text(text: &str, language: &str) -> String {
    let grammar = match language {
        "en_us" | "en_gb" => "en",
        "fr_fr" => "fr",
        "pt_br" => "pt",
        "cmn" => "zh",
        other => other,
    };
    ZONOS3_TEXTNORM.normalize(text, grammar)
}

fn check(status: audiocpp_status) -> Result<(), Error> {
    if status == audiocpp_status_AUDIOCPP_OK {
        return Ok(());
    }
    let message = unsafe { CStr::from_ptr(audiocpp_last_error()) }
        .to_string_lossy()
        .into_owned();
    let code = if status == audiocpp_status_AUDIOCPP_ERR_OUT_OF_MEMORY {
        Code::OutOfMemory
    } else {
        Code::Internal
    };
    Err(Error::new(code, message))
}

fn string(value: &str) -> Result<CString, Error> {
    CString::new(value).map_err(|_| Error::internal("embedded NUL"))
}

pub struct AudioSession {
    session: *mut audiocpp_session,
    _package: tempfile::TempDir,
}
impl Drop for AudioSession {
    fn drop(&mut self) {
        unsafe { audiocpp_session_free(self.session) }
    }
}

struct Request(*mut audiocpp_request);
impl Drop for Request {
    fn drop(&mut self) {
        unsafe { audiocpp_request_free(self.0) }
    }
}
struct Output(*mut audiocpp_result);
impl Drop for Output {
    fn drop(&mut self) {
        unsafe { audiocpp_result_free(self.0) }
    }
}

impl AudioSession {
    pub fn from_components(
        family: &str,
        paths: &std::collections::HashMap<String, std::path::PathBuf>,
        layout: &serde_json::Map<String, Value>,
        backend: &str,
    ) -> Result<Self, Error> {
        let package = tempfile::tempdir().map_err(|e| Error::internal(e.to_string()))?;
        if family == "fish_drama3" {
            return Self::open(family, &paths["model"], package, backend);
        }
        for (key, definition) in layout {
            let Some(file) = definition["packageFile"].as_str() else {
                continue;
            };
            let source = &paths[key.as_str()];
            let target = package.path().join(file);
            std::fs::create_dir_all(target.parent().unwrap())
                .map_err(|e| Error::internal(e.to_string()))?;
            #[cfg(unix)]
            std::os::unix::fs::symlink(
                source
                    .canonicalize()
                    .map_err(|e| Error::internal(e.to_string()))?,
                &target,
            )
            .map_err(|e| Error::internal(e.to_string()))?;
            #[cfg(windows)]
            if std::fs::hard_link(source, &target).is_err() {
                std::fs::copy(source, &target).map_err(|e| Error::internal(e.to_string()))?;
            }
        }
        let main = package
            .path()
            .join(layout["model"]["packageFile"].as_str().unwrap());
        let path = if matches!(family, "yue2" | "minimax_music3") {
            package.path().to_owned()
        } else {
            main
        };
        Self::open(family, path.as_path(), package, backend)
    }

    fn open(
        family: &str,
        path: &Path,
        package: tempfile::TempDir,
        backend: &str,
    ) -> Result<Self, Error> {
        let family = if family == "qwen3_tts_design" {
            "qwen3_tts"
        } else {
            family
        };
        let model_spec = match family {
            "fish_drama3" => include_str!("../../engines/audio.cpp/model_specs/fish_drama3.json"),
            "qwen3_asr" => include_str!("../../engines/audio.cpp/model_specs/qwen3_asr.json"),
            "stable_audio" => include_str!("../../engines/audio.cpp/model_specs/stable_audio.json"),
            "zonos2" => include_str!("../../engines/audio.cpp/model_specs/zonos2.json"),
            "ace_step" => include_str!("../../engines/audio.cpp/model_specs/ace_step.json"),
            "yue2" => include_str!("../../engines/audio.cpp/model_specs/yue2.json"),
            "qwen3_tts" => include_str!("../../engines/audio.cpp/model_specs/qwen3_tts.json"),
            "zonos3" => include_str!("../../engines/audio.cpp/model_specs/zonos3.json"),
            "voxcpm2" => include_str!("../../engines/audio.cpp/model_specs/voxcpm2.json"),
            "irodori_tts" => include_str!("../../engines/audio.cpp/model_specs/irodori_tts.json"),
            "minimax_music3" => {
                include_str!("../../engines/audio.cpp/model_specs/minimax_music3.json")
            }
            "moss_soundeffect" => {
                include_str!("../../engines/audio.cpp/model_specs/moss_soundeffect.json")
            }
            _ => return Err(Error::internal("unknown audio family")),
        };
        let spec_path = package.path().join(format!("{family}.json"));
        std::fs::write(&spec_path, model_spec).map_err(|e| Error::internal(e.to_string()))?;
        let spec_path = string(
            spec_path
                .to_str()
                .ok_or_else(|| Error::internal("invalid spec path"))?,
        )?;
        let file = string(
            path.to_str()
                .ok_or_else(|| Error::internal("invalid package path"))?,
        )?;
        let task = match family {
            "zonos2" => c"clon",
            "fish_drama3" | "qwen3_tts" | "zonos3" | "voxcpm2" | "irodori_tts" => c"tts",
            "qwen3_asr" => c"asr",
            _ => c"gen",
        };
        let family = string(family)?;
        let device = backend
            .trim_start_matches(|c: char| !c.is_ascii_digit())
            .parse()
            .unwrap_or(0);
        let backend = string(crate::backend_kind(backend))?;
        unsafe {
            let mut registry = ptr::null_mut();
            check(audiocpp_registry_create(ptr::null(), &mut registry))?;
            let mut model = ptr::null_mut();
            let config = audiocpp_model_config {
                family_hint: family.as_ptr(),
                config_id: ptr::null(),
                weight_id: ptr::null(),
                model_spec_override: spec_path.as_ptr(),
            };
            let status = check(audiocpp_model_load(
                registry,
                file.as_ptr(),
                &config,
                ptr::null(),
                &mut model,
            ));
            audiocpp_registry_free(registry);
            status?;
            let settings = audiocpp_backend_config {
                backend: backend.as_ptr(),
                device,
                threads: std::thread::available_parallelism().map_or(1, |n| n.get().min(16) as i32),
            };
            let mut session = ptr::null_mut();
            let status = check(audiocpp_session_create(
                model,
                task.as_ptr(),
                c"offline".as_ptr(),
                &settings,
                ptr::null(),
                &mut session,
            ));
            audiocpp_model_free(model);
            status?;
            Ok(Self {
                session,
                _package: package,
            })
        }
    }

    fn run(&mut self, request: &Request) -> Result<Output, Error> {
        let mut result = Output(ptr::null_mut());
        check(unsafe { audiocpp_session_run(self.session, request.0, &mut result.0) })?;
        Ok(result)
    }
}

pub fn transcribe(
    model: &Path,
    backend: &str,
    file: &str,
    active: &mut dyn FnMut() -> bool,
) -> Result<String, Error> {
    let (channels, rate, samples) = crate::codec::read_wav(Path::new(file))?;
    let package = tempfile::tempdir().map_err(|e| Error::internal(e.to_string()))?;
    let mut asr = AudioSession::open("qwen3_asr", model, package, backend)?;
    let req = Request::new()?;
    check(unsafe {
        audiocpp_request_set_audio(
            req.0,
            samples.as_ptr(),
            samples.len() / usize::from(channels),
            rate as i32,
            channels.into(),
        )
    })?;
    if !active() {
        return Err(Error::cancelled());
    }
    let result = asr.run(&req)?;
    let mut text = ptr::null();
    check(unsafe { audiocpp_result_text(result.0, &mut text, ptr::null_mut()) })?;
    if text.is_null() {
        return Err(Error::internal("missing reference transcript"));
    }
    let transcript = unsafe { CStr::from_ptr(text) }.to_string_lossy();
    if transcript.trim().is_empty() {
        return Err(Error::rejected_after_load("empty reference transcript"));
    }
    Ok(transcript.trim().to_owned())
}

impl Request {
    fn new() -> Result<Self, Error> {
        let request = unsafe { audiocpp_request_create() };
        if request.is_null() {
            return Err(Error::out_of_memory("request allocation failed"));
        }
        Ok(Self(request))
    }

    fn option(&self, key: &str, value: &str) -> Result<(), Error> {
        let key = string(key)?;
        let value = string(value)?;
        check(unsafe { audiocpp_request_set_option(self.0, key.as_ptr(), value.as_ptr()) })
    }
}

impl Session for AudioSession {
    fn generate(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        let req = Request::new()?;
        let inputs = &body["inputs"];
        let params = &body["params"];
        let voxcpm2 = body["family"] == "voxcpm2";
        let zonos3 = body["family"] == "zonos3";
        let prompt = inputs["prompt"].as_str().unwrap_or("");
        let normalized;
        let prompt = if zonos3 {
            normalized = zonos3_text(prompt, params["language"].as_str().unwrap_or("en_us"));
            &normalized
        } else {
            prompt
        };
        let text = match inputs["instruct"].as_str().filter(|s| !s.trim().is_empty()) {
            Some(instruct) if voxcpm2 => string(&format!("({instruct}){prompt}"))?,
            _ => string(prompt)?,
        };
        let steps = if body["family"] == "moss_soundeffect" {
            "num_steps"
        } else {
            "num_inference_steps"
        };
        check(unsafe { audiocpp_request_set_text(req.0, text.as_ptr(), ptr::null()) })?;
        if zonos3 {
            req.option("text_normalization", "false")?;
        }
        if voxcpm2
            && inputs["referenceText"]
                .as_str()
                .is_some_and(|s| !s.trim().is_empty())
        {
            req.option("ultimate_clone", "true")?;
        }
        for (key, value) in [
            ("reference_text", &inputs["referenceText"]),
            ("negative_prompt", &inputs["negativePrompt"]),
            ("instruct", &inputs["instruct"]),
            ("duration_sec", &params["duration"]),
            (steps, &params["steps"]),
            ("guidance_scale", &params["cfgScale"]),
            ("seed", &params["seed"]),
            ("lyrics", &inputs["lyrics"]),
            ("language", &params["language"]),
            ("bpm", &params["bpm"]),
            ("keyscale", &params["keyscale"]),
            ("timesignature", &params["timesignature"]),
            ("max_tokens", &params["maxTokens"]),
            ("repetition_penalty", &params["repetitionPenalty"]),
            ("accurate_mode", &params["accurateMode"]),
            (
                "clean_speaker_background",
                &params["cleanSpeakerBackground"],
            ),
        ] {
            if value.is_null()
                || (body["family"] == "yue2" && key == "bpm")
                || (voxcpm2 && key == "instruct")
            {
                continue;
            }
            if let Some(s) = value.as_str() {
                req.option(key, s)?;
            } else {
                req.option(key, &value.to_string())?;
            }
        }
        if let Some(file) = inputs["audios"][0].as_str() {
            let (ch, rate, samples) = crate::codec::read_wav(Path::new(file))?;
            check(unsafe {
                audiocpp_request_set_voice_audio(
                    req.0,
                    samples.as_ptr(),
                    samples.len() / usize::from(ch),
                    rate as i32,
                    ch.into(),
                )
            })?;
        }
        if let Some(frames) = params["maxFrames"].as_u64() {
            let cap = if frames == 0 {
                150 + 4 * text.as_bytes().len() as u64
            } else {
                frames
            };
            req.option("max_tokens", &cap.to_string())?;
        }
        let yue2 = body["family"] == "yue2";
        let mut step = (0, if yue2 { 2 } else { 1 });
        if !notify("sample", step.0, step.1) {
            return Err(Error::cancelled());
        }
        if yue2 {
            req.option("style", inputs["prompt"].as_str().unwrap_or(""))?;
            req.option("cot", params["mode"].as_str().unwrap_or("full"))?;
            req.option("stop_after", "abc")?;
            let plan = self.run(&req)?;
            let score = plan.score()?;
            let bpm = params["bpm"]
                .as_i64()
                .ok_or_else(|| Error::internal("missing tempo"))?;
            req.option("abc", &score_with_tempo(&score, bpm))?;
            req.option("stop_after", "audio")?;
            step.0 = 1;
            if !notify("sample", step.0, step.1) {
                return Err(Error::cancelled());
            }
        }
        let result = self.run(&req)?;
        let (mut samples, mut frames, mut rate, mut channels) = (ptr::null(), 0, 0, 0);
        check(unsafe {
            audiocpp_result_audio(
                result.0,
                &mut samples,
                &mut frames,
                &mut rate,
                &mut channels,
            )
        })?;
        let ch = u16::try_from(channels)
            .ok()
            .filter(|n| *n > 0)
            .ok_or_else(|| Error::internal("invalid channel count"))?;
        let rate = u32::try_from(rate)
            .ok()
            .filter(|n| *n > 0)
            .ok_or_else(|| Error::internal("invalid sample rate"))?;
        let count = frames
            .checked_mul(usize::from(ch))
            .filter(|n| *n > 0 && *n <= isize::MAX as usize / 4)
            .ok_or_else(|| Error::internal("invalid audio size"))?;
        if samples.is_null() {
            return Err(Error::internal("missing audio data"));
        }
        let mut samples = unsafe { std::slice::from_raw_parts(samples, count) };
        if let Some(seconds) = params["maxDuration"].as_f64() {
            let limit = ((seconds * rate as f64).round() as usize).saturating_mul(ch as usize);
            samples = &samples[..samples.len().min(limit)];
        }
        let trimmed;
        if params["shortenLongPauses"] == true {
            trimmed = shorten_pauses(samples, rate as usize, usize::from(ch));
            samples = &trimmed;
        }
        Ok(vec![
            pcm_wav(
                &mut OutputWriter::new().map_err(|e| Error::internal(e.to_string()))?,
                ch,
                rate,
                samples,
            )
            .map_err(|e| Error::internal(e.to_string()))?,
        ])
    }
}

fn shorten_pauses(samples: &[f32], rate: usize, channels: usize) -> Vec<f32> {
    let window = (rate / 20).max(1) * channels;
    let max_pause = (rate * 3 / 4) * channels;
    let mut output = Vec::with_capacity(samples.len());
    let mut last_sound = 0;
    for chunk in samples.chunks(window) {
        let energy: f32 = chunk.iter().map(|x| x * x).sum();
        if energy >= 0.003_f32.powi(2) * chunk.len() as f32 {
            output.extend_from_slice(chunk);
            last_sound = output.len();
        } else if last_sound > 0 {
            let remaining = max_pause.saturating_sub(output.len() - last_sound);
            output.extend_from_slice(&chunk[..remaining.min(chunk.len())]);
        }
    }
    if last_sound == 0 {
        return samples.to_vec();
    }
    output.truncate(last_sound + (rate * 3 / 20) * channels);
    output
}

impl Output {
    fn score(&self) -> Result<String, Error> {
        unsafe {
            for i in 0..audiocpp_result_artifact_count(self.0) {
                let (mut id, mut payload, mut len) = (ptr::null(), ptr::null(), 0);
                check(audiocpp_result_artifact(
                    self.0,
                    i,
                    ptr::null_mut(),
                    &mut id,
                    &mut payload,
                    &mut len,
                ))?;
                if !id.is_null() && CStr::from_ptr(id).to_bytes() == b"score" && !payload.is_null()
                {
                    return std::str::from_utf8(std::slice::from_raw_parts(payload.cast(), len))
                        .map(str::to_owned)
                        .map_err(|e| Error::internal(e.to_string()));
                }
            }
        }
        Err(Error::internal("YuE2 returned no ABC score"))
    }
}

fn score_with_tempo(score: &str, bpm: i64) -> String {
    let tempo = format!("Q:1/4={bpm}");
    let mut lines: Vec<_> = score.lines().collect();
    if lines.iter().any(|line| line.starts_with("Q:")) {
        for line in &mut lines {
            if line.starts_with("Q:") {
                *line = &tempo;
            }
        }
    } else {
        let key = lines
            .iter()
            .position(|line| line.starts_with("K:"))
            .unwrap_or(0);
        lines.insert(key, &tempo);
    }
    lines.join("\n") + "\n"
}

#[test]
fn yue2_replaces_or_inserts_quarter_note_tempo() {
    assert_eq!(
        score_with_tempo("X:1\nQ:120\nK:C\nABC", 95),
        "X:1\nQ:1/4=95\nK:C\nABC\n"
    );
    assert_eq!(
        score_with_tempo("X:1\nK:C\nABC", 95),
        "X:1\nQ:1/4=95\nK:C\nABC\n"
    );
}

#[test]
fn drama_pause_trimming_preserves_speech_and_stereo_frame_boundaries() {
    let mut audio = vec![0.0; 20];
    let speech = [0.2, -0.1].repeat(5);
    audio.extend_from_slice(&speech);
    audio.extend([0.0; 200]);
    audio.extend_from_slice(&speech);
    audio.extend([0.0; 100]);
    let mut expected = speech.clone();
    expected.extend([0.0; 150]);
    expected.extend_from_slice(&speech);
    expected.extend([0.0; 30]);
    assert_eq!(shorten_pauses(&audio, 100, 2), expected);
    assert_eq!(shorten_pauses(&[0.0; 20], 100, 2), [0.0; 20]);
}

#[test]
fn zonos3_text_is_normalized_for_the_language() {
    assert_eq!(
        zonos3_text("It costs $42.\n<laugh/>", "en_us"),
        "It costs forty two dollars. <laugh/>"
    );
    assert_eq!(zonos3_text("我有3本书", "cmn"), "我有三本书");
}

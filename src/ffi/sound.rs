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

const QWEN3_ASR_LANGUAGES: [(&str, &str); 30] = [
    ("ar", "Arabic"),
    ("cs", "Czech"),
    ("da", "Danish"),
    ("de", "German"),
    ("el", "Greek"),
    ("en", "English"),
    ("es", "Spanish"),
    ("fa", "Persian"),
    ("fi", "Finnish"),
    ("fil", "Filipino"),
    ("fr", "French"),
    ("hi", "Hindi"),
    ("hu", "Hungarian"),
    ("id", "Indonesian"),
    ("it", "Italian"),
    ("ja", "Japanese"),
    ("ko", "Korean"),
    ("mk", "Macedonian"),
    ("ms", "Malay"),
    ("nl", "Dutch"),
    ("pl", "Polish"),
    ("pt", "Portuguese"),
    ("ro", "Romanian"),
    ("ru", "Russian"),
    ("sv", "Swedish"),
    ("th", "Thai"),
    ("tr", "Turkish"),
    ("vi", "Vietnamese"),
    ("yue", "Cantonese"),
    ("zh", "Chinese"),
];

fn qwen3_asr_language(code: &str) -> Result<&'static str, Error> {
    QWEN3_ASR_LANGUAGES
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, label)| *label)
        .ok_or_else(|| Error::internal("unknown Qwen3-ASR language"))
}

fn qwen3_asr_code(label: &str) -> Option<&'static str> {
    QWEN3_ASR_LANGUAGES
        .iter()
        .find(|(_, l)| l.eq_ignore_ascii_case(label))
        .map(|(code, _)| *code)
}

fn seconds(sample: i64, rate: u32) -> f64 {
    (sample as f64 / f64::from(rate) * 1000.).round() / 1000.
}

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
    _package: crate::temp::Dir,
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

fn memory_total(backend: &str) -> usize {
    crate::device::devices()
        .into_iter()
        .find(|device| device.id == backend)
        .map_or(0, |device| device.memory_total)
}

/// The engine's options for a GPU too small for its defaults. They depend on the total, not the
/// free memory, so that a machine always gives the same output.
fn small_gpu_options<'a>(
    small_gpu: &'a Value,
    backend: &str,
    memory_total: usize,
) -> Vec<(&'a str, String)> {
    let small = small_gpu["belowGib"]
        .as_u64()
        .is_some_and(|gib| (1..gib << 30).contains(&(memory_total as u64)));
    if !small || crate::backend_kind(backend) == "cpu" {
        return Vec::new();
    }
    small_gpu["sessionOptions"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(key, value)| (key.as_str(), value.as_str().unwrap().to_owned()))
        .collect()
}

struct SessionOptions(*mut audiocpp_options);
impl Drop for SessionOptions {
    fn drop(&mut self) {
        unsafe { audiocpp_options_free(self.0) }
    }
}
impl SessionOptions {
    fn new(options: &[(&str, String)]) -> Result<Self, Error> {
        let created = Self(unsafe { audiocpp_options_create() });
        if created.0.is_null() {
            return Err(Error::out_of_memory("options allocation failed"));
        }
        for (key, value) in options {
            let key = string(key)?;
            let value = string(value)?;
            check(unsafe { audiocpp_options_set(created.0, key.as_ptr(), value.as_ptr()) })?;
        }
        Ok(created)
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
        let package = crate::temp::Dir::new().map_err(|e| Error::internal(e.to_string()))?;
        let mut options =
            small_gpu_options(&layout["model"]["smallGpu"], backend, memory_total(backend));
        if family == "fish_drama3" {
            return Self::open(family, &paths["model"], package, backend, &options);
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
        if let Some(aligner) = paths.get("aligner") {
            let aligner = aligner
                .to_str()
                .ok_or_else(|| Error::internal("invalid option path"))?;
            options.push(("qwen3_asr.forced_aligner_path", aligner.to_owned()));
        }
        Self::open(family, path.as_path(), package, backend, &options)
    }

    fn open(
        family: &str,
        path: &Path,
        package: crate::temp::Dir,
        backend: &str,
        options: &[(&str, String)],
    ) -> Result<Self, Error> {
        let model_spec = match family {
            "fish_drama3" => include_str!("../../engines/audio.cpp/model_specs/fish_drama3.json"),
            "qwen3_asr" => include_str!("../../engines/audio.cpp/model_specs/qwen3_asr.json"),
            "cohere_asr2" => include_str!("../../engines/audio.cpp/model_specs/cohere_asr2.json"),
            "moss_transcribe_diarize" => {
                include_str!("../../engines/audio.cpp/model_specs/moss_transcribe_diarize.json")
            }
            "bs_roformer" => include_str!("../../engines/audio.cpp/model_specs/bs_roformer.json"),
            "htdemucs" => include_str!("../../engines/audio.cpp/model_specs/htdemucs.json"),
            "voice_isolator" => {
                include_str!("../../engines/audio.cpp/model_specs/voice_isolator.json")
            }
            "sidon" => include_str!("../../engines/audio.cpp/model_specs/sidon.json"),
            "beat_this" => include_str!("../../engines/audio.cpp/model_specs/beat_this.json"),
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
            "qwen3_asr" | "cohere_asr2" | "moss_transcribe_diarize" => c"asr",
            "bs_roformer" | "htdemucs" => c"sep",
            "voice_isolator" | "sidon" => c"s2s",
            "beat_this" => c"midi",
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
            let session_options = SessionOptions::new(options);
            let status = session_options.and_then(|session_options| {
                let mut session = ptr::null_mut();
                check(audiocpp_session_create(
                    model,
                    task.as_ptr(),
                    c"offline".as_ptr(),
                    &settings,
                    session_options.0,
                    &mut session,
                ))
                .map(|()| session)
            });
            audiocpp_model_free(model);
            let session = status?;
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

    fn enhance(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        let file = body["inputs"]["audios"][0]
            .as_str()
            .ok_or_else(|| Error::internal("missing audio"))?;
        let (channels, rate, samples) = crate::codec::read_wav(Path::new(file))?;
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
        if !notify("sample", 0, 1) {
            return Err(Error::cancelled());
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
        let (ch, rate, samples) = audio_parts(samples, frames, rate, channels)?;
        Ok(vec![
            pcm_wav(&mut OutputWriter::new()?, "audio", ch, rate, samples)
                .map_err(|e| Error::internal(e.to_string()))?,
        ])
    }

    fn beats(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        const RATE: u32 = 22_050;
        let file = body["inputs"]["audios"][0]
            .as_str()
            .ok_or_else(|| Error::internal("missing audio"))?;
        let (channels, rate, samples) = crate::codec::read_wav(Path::new(file))?;
        let samples = crate::codec::resample(channels, rate, RATE, samples)?;
        let req = Request::new()?;
        check(unsafe {
            audiocpp_request_set_audio(
                req.0,
                samples.as_ptr(),
                samples.len() / usize::from(channels),
                RATE as i32,
                channels.into(),
            )
        })?;
        if !notify("sample", 0, 1) {
            return Err(Error::cancelled());
        }
        let output = self.run(&req)?.custom(c"beat_this.beats.v1")?;
        let times = |key: &str| {
            output[key]
                .as_array()
                .filter(|times| times.iter().all(Value::is_number))
                .cloned()
                .ok_or_else(|| Error::internal(format!("missing {key}")))
        };
        let beats = serde_json::json!({"beats": times("beats")?, "downbeats": times("downbeats")?});
        Ok(vec![
            OutputWriter::new()
                .map_err(|e| Error::internal(e.to_string()))?
                .beats(&beats)?,
        ])
    }

    fn separate(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        const RATE: u32 = 44_100;
        let stems = crate::operations::lookup(body["kind"].as_str().unwrap_or(""))
            .and_then(|operation| operation["outputs"].as_object())
            .ok_or_else(|| Error::internal("unknown kind"))?;
        let expected = stems.keys().cloned().collect::<Vec<_>>().join(", ");
        let file = body["inputs"]["audios"][0]
            .as_str()
            .ok_or_else(|| Error::internal("missing audio"))?;
        let (channels, rate, samples) = crate::codec::read_wav(Path::new(file))?;
        let samples = crate::codec::resample(channels, rate, RATE, samples)?;
        let req = Request::new()?;
        check(unsafe {
            audiocpp_request_set_audio(
                req.0,
                samples.as_ptr(),
                samples.len() / usize::from(channels),
                RATE as i32,
                channels.into(),
            )
        })?;
        if !notify("sample", 0, 1) {
            return Err(Error::cancelled());
        }
        let result = self.run(&req)?;
        let mut out = OutputWriter::new()?;
        let mut artifacts = Vec::new();
        for i in 0..unsafe { audiocpp_result_named_audio_count(result.0) } {
            let (mut id, mut samples, mut frames, mut rate, mut channels) =
                (ptr::null(), ptr::null(), 0, 0, 0);
            check(unsafe {
                audiocpp_result_named_audio(
                    result.0,
                    i,
                    &mut id,
                    &mut samples,
                    &mut frames,
                    &mut rate,
                    &mut channels,
                )
            })?;
            if id.is_null() {
                return Err(Error::internal("missing output name"));
            }
            let name = unsafe { CStr::from_ptr(id) }.to_string_lossy();
            if !stems.contains_key(&*name) || artifacts.iter().any(|a: &Artifact| a.name == name) {
                return Err(Error::rejected_after_load(format!(
                    "must give {expected}, not {name}"
                ))
                .at("components.model"));
            }
            let (ch, rate, samples) = audio_parts(samples, frames, rate, channels)?;
            artifacts.push(
                pcm_wav(&mut out, &name, ch, rate, samples)
                    .map_err(|e| Error::internal(e.to_string()))?,
            );
        }
        if artifacts.len() != stems.len() {
            return Err(
                Error::rejected_after_load(format!("must give {expected}")).at("components.model")
            );
        }
        Ok(artifacts)
    }

    fn transcribe(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        let qwen3 = body["family"] == "qwen3_asr";
        let params = &body["params"];
        let file = body["inputs"]["audios"][0]
            .as_str()
            .ok_or_else(|| Error::internal("missing audio"))?;
        let (channels, rate, samples) = crate::codec::read_wav(Path::new(file))?;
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
        if let Some(code) = params["language"].as_str() {
            req.option(
                "language",
                if qwen3 {
                    qwen3_asr_language(code)?
                } else {
                    code
                },
            )?;
        }
        let diarize = body["family"] == "moss_transcribe_diarize";
        let timestamps =
            params["timestamps"] == true && (!qwen3 || body["components"]["aligner"].is_object());
        if !diarize {
            req.option("return_timestamps", &timestamps.to_string())?;
        }
        if qwen3 {
            req.option("audio_chunk_mode", "fixed")?;
        }
        if let Some(mode) = params["transcriptMode"].as_str() {
            req.option("transcript_mode", mode)?;
        }
        if let Some(tokens) = params["maxTokens"].as_i64() {
            req.option("max_tokens", &tokens.to_string())?;
        }
        if let Some(beams) = params["numBeams"].as_i64() {
            req.option("num_beams", &beams.to_string())?;
        }
        if !notify("sample", 0, 1) {
            return Err(Error::cancelled());
        }
        let result = self.run(&req)?;
        if diarize {
            return diarized(&result, rate);
        }
        let (mut text, mut language) = (ptr::null(), ptr::null());
        let status = unsafe { audiocpp_result_text(result.0, &mut text, &mut language) };
        if status != audiocpp_status_AUDIOCPP_ERR_NOT_AVAILABLE {
            check(status)?;
        }
        let text = if text.is_null() {
            String::new()
        } else {
            unsafe { CStr::from_ptr(text) }
                .to_string_lossy()
                .trim()
                .to_owned()
        };
        let language = (!language.is_null())
            .then(|| unsafe { CStr::from_ptr(language) }.to_string_lossy())
            .filter(|l| !l.is_empty());
        let language = match language {
            _ if text.is_empty() => None,
            Some(label) if qwen3 => qwen3_asr_code(&label).map(str::to_owned),
            language => language.map(|l| l.into_owned()),
        };
        let aligned = !qwen3
            || language.as_deref().is_some_and(|code| {
                crate::operations::rules::QWEN3_ALIGNER_LANGUAGES.contains(&code)
            });
        let mut spans = Vec::new();
        if timestamps && aligned {
            for i in 0..unsafe { audiocpp_result_word_count(result.0) } {
                let (mut word, mut start, mut end) = (ptr::null(), 0, 0);
                check(unsafe {
                    audiocpp_result_word(
                        result.0,
                        i,
                        &mut word,
                        &mut start,
                        &mut end,
                        ptr::null_mut(),
                    )
                })?;
                if word.is_null() {
                    continue;
                }
                let word = unsafe { CStr::from_ptr(word) }.to_string_lossy();
                spans.push(serde_json::json!({
                    "text": word.trim(),
                    "start": seconds(start, rate),
                    "end": seconds(end, rate),
                    "speaker": null,
                }));
            }
        }
        let transcript = serde_json::json!({"text": text, "language": language, "spans": spans});
        Ok(vec![
            OutputWriter::new()
                .map_err(|e| Error::internal(e.to_string()))?
                .transcript(&transcript)?,
        ])
    }
}

pub fn transcribe(
    model: &Path,
    backend: &str,
    files: &[String],
    active: &mut dyn FnMut() -> bool,
) -> Result<Vec<String>, Error> {
    let package = crate::temp::Dir::new().map_err(|e| Error::internal(e.to_string()))?;
    let mut asr = AudioSession::open("qwen3_asr", model, package, backend, &[])?;
    let mut transcripts = Vec::with_capacity(files.len());
    for file in files {
        let (channels, rate, samples) = crate::codec::read_wav(Path::new(file))?;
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
        transcripts.push(transcript.trim().to_owned());
    }
    Ok(transcripts)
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
    fn run(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        if body["operation"] == "audio.transcribe" {
            return self.transcribe(body, notify);
        }
        if body["operation"] == "audio.separate" {
            return self.separate(body, notify);
        }
        if body["operation"] == "audio.enhance" {
            return self.enhance(body, notify);
        }
        if body["operation"] == "audio.beats" {
            return self.beats(body, notify);
        }
        let req = Request::new()?;
        let inputs = &body["inputs"];
        let params = &body["params"];
        let voxcpm2 = body["family"] == "voxcpm2";
        let fish_drama3 = body["family"] == "fish_drama3";
        let zonos3 = body["family"] == "zonos3";
        let prompt = inputs["prompt"].as_str().unwrap_or("");
        let normalized;
        let prompt = if zonos3 {
            normalized = zonos3_text(prompt, params["language"].as_str().unwrap());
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
        let shift = if body["family"] == "moss_soundeffect" {
            "sigma_shift"
        } else {
            "shift"
        };
        check(unsafe { audiocpp_request_set_text(req.0, text.as_ptr(), ptr::null()) })?;
        if zonos3 {
            req.option("text_normalization", "false")?;
        }
        if voxcpm2 && inputs["references"][0]["text"].is_string() {
            req.option("ultimate_clone", "true")?;
        }
        for (key, value) in [
            ("reference_text", &inputs["references"][0]["text"]),
            ("negative_prompt", &inputs["negativePrompt"]),
            ("instruct", &inputs["instruct"]),
            ("duration_sec", &params["duration"]),
            ("duration_sec", &params["maxDuration"]),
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
            ("repetition_window", &params["repetitionWindow"]),
            ("repetition_codebooks", &params["repetitionCodebooks"]),
            ("loudness", &params["loudness"]),
            ("fmax", &params["fmax"]),
            ("subtalker_temperature", &params["subtalkerTemperature"]),
            ("subtalker_top_k", &params["subtalkerTopK"]),
            ("subtalker_top_p", &params["subtalkerTopP"]),
            ("guidance_mode", &params["cfgMode"]),
            ("guidance_min_t", &params["cfgMinT"]),
            ("guidance_max_t", &params["cfgMaxT"]),
            ("t_schedule_mode", &params["scheduler"]),
            ("sway_coeff", &params["swayCoefficient"]),
            ("accurate_mode", &params["accurateMode"]),
            (shift, &params["shift"]),
            ("temperature", &params["temperature"]),
            ("top_k", &params["topK"]),
            ("top_p", &params["topP"]),
            ("min_p", &params["minP"]),
            ("speaking_rate_bucket", &params["speakingRateBucket"]),
            ("speaking_rate_bps", &params["speakingRate"]),
            ("text_guidance_scale", &params["textCfgScale"]),
            ("speaker_guidance_scale", &params["speakerCfgScale"]),
            ("caption_guidance_scale", &params["captionCfgScale"]),
            ("duration_scale", &params["durationScale"]),
            ("ar_guidance_scale", &params["arCfgScale"]),
            ("lyrics_guidance_scale", &params["lyricsCfgScale"]),
            ("apg_scale", &params["apgScale"]),
            ("sampler_mode", &params["sampler"]),
            ("enable_thinking", &params["thinking"]),
            ("lm_temperature", &params["lmTemperature"]),
            ("lm_guidance_scale", &params["lmCfgScale"]),
            ("lm_top_k", &params["lmTopK"]),
            ("lm_top_p", &params["lmTopP"]),
            ("lm_repetition_penalty", &params["lmRepetitionPenalty"]),
            ("abc_temperature", &params["abcTemperature"]),
            ("abc_top_k", &params["abcTopK"]),
            ("abc_top_p", &params["abcTopP"]),
            ("abc_repetition_penalty", &params["abcRepetitionPenalty"]),
            ("semantic_temperature", &params["semanticTemperature"]),
            ("semantic_top_k", &params["semanticTopK"]),
            ("semantic_top_p", &params["semanticTopP"]),
            (
                "semantic_repetition_penalty",
                &params["semanticRepetitionPenalty"],
            ),
            (
                "clean_speaker_background",
                &params["cleanSpeakerBackground"],
            ),
        ] {
            if value.is_null()
                || (body["family"] == "yue2" && matches!(key, "bpm" | "duration_sec"))
                || (voxcpm2 && key == "instruct")
                || (fish_drama3 && key == "reference_text")
            {
                continue;
            }
            if let Some(s) = value.as_str() {
                req.option(key, s)?;
            } else {
                req.option(key, &value.to_string())?;
            }
        }
        let mut conditioning = None;
        let mut written = 0;
        let mut float_wav = |file: &Value| -> Result<String, Error> {
            let (channels, rate, samples) =
                crate::codec::read_wav(Path::new(file.as_str().unwrap_or("")))?;
            let dir = match &mut conditioning {
                Some(dir) => dir,
                None => conditioning
                    .insert(crate::temp::Dir::new().map_err(|e| Error::internal(e.to_string()))?),
            };
            let path = dir.path().join(format!("{written}.wav"));
            written += 1;
            let spec = hound::WavSpec {
                channels,
                sample_rate: rate,
                bits_per_sample: 32,
                sample_format: hound::SampleFormat::Float,
            };
            let error = |e: hound::Error| Error::internal(e.to_string());
            let mut writer = hound::WavWriter::create(&path, spec).map_err(error)?;
            for sample in samples {
                writer.write_sample(sample).map_err(error)?;
            }
            writer.finalize().map_err(error)?;
            path.to_str()
                .map(str::to_owned)
                .ok_or_else(|| Error::internal("invalid conditioning path"))
        };
        let mut conditioning_option =
            |key: &str, items: &Value, text: &dyn Fn(usize, &Value) -> String| {
                let Some(items) = items.as_array().filter(|items| !items.is_empty()) else {
                    return Ok(());
                };
                let items = items
                    .iter()
                    .enumerate()
                    .map(|(i, item)| {
                        Ok(serde_json::json!({
                            "text": text(i, item),
                            "audio_path": float_wav(&item["audio"])?,
                        }))
                    })
                    .collect::<Result<Vec<_>, Error>>()?;
                req.option(key, &Value::Array(items).to_string())
            };
        if fish_drama3 {
            conditioning_option("references", &inputs["references"], &|i, reference| {
                format!(
                    "<|speaker:{i}|> {}",
                    reference["text"].as_str().unwrap_or("")
                )
            })?;
        }
        conditioning_option("previous_takes", &inputs["previousTakes"], &|_, take| {
            take["text"].as_str().unwrap_or("").to_owned()
        })?;
        if let Some(file) = inputs["references"][0]["audio"].as_str()
            && !fish_drama3
        {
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
            req.option("cot", params["mode"].as_str().unwrap())?;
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
        if body["family"] == "fish_drama3"
            && result.custom(c"drama3_generation_v1")?["reached_limit"] == true
        {
            return Err(Error::rejected_after_load(
                "the speech reached the frame limit before it ended: raise maxFrames, or shorten the prompt, references or previousTakes",
            )
            .at("params.maxFrames"));
        }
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
        let (ch, rate, mut samples) = audio_parts(samples, frames, rate, channels)?;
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
                "audio",
                ch,
                rate,
                samples,
            )
            .map_err(|e| Error::internal(e.to_string()))?,
        ])
    }
}

fn diarized(result: &Output, rate: u32) -> Result<Vec<Artifact>, Error> {
    let mut spans = Vec::new();
    let mut lines = Vec::new();
    for i in 0..unsafe { audiocpp_result_speaker_turn_count(result.0) } {
        let (mut start, mut end, mut speaker, mut text) = (0, 0, ptr::null(), ptr::null());
        check(unsafe {
            audiocpp_result_speaker_turn(
                result.0,
                i,
                &mut start,
                &mut end,
                &mut speaker,
                ptr::null_mut(),
                &mut text,
            )
        })?;
        if text.is_null() || speaker.is_null() {
            return Err(Error::internal("speaker turn without text or speaker"));
        }
        let text = unsafe { CStr::from_ptr(text) }.to_string_lossy();
        let text = text.trim();
        lines.push(text.to_owned());
        spans.push(serde_json::json!({
            "text": text,
            "start": seconds(start, rate),
            "end": seconds(end, rate),
            "speaker": unsafe { CStr::from_ptr(speaker) }.to_string_lossy(),
        }));
    }
    let transcript =
        serde_json::json!({"text": lines.join("\n"), "language": null, "spans": spans});
    Ok(vec![
        OutputWriter::new()
            .map_err(|e| Error::internal(e.to_string()))?
            .transcript(&transcript)?,
    ])
}

fn audio_parts<'a>(
    samples: *const f32,
    frames: usize,
    rate: i32,
    channels: i32,
) -> Result<(u16, u32, &'a [f32]), Error> {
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
    Ok((ch, rate, unsafe { crate::raw::slice(samples, count) }))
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
    fn custom(&self, name: &CStr) -> Result<Value, Error> {
        let (mut schema, mut data) = (ptr::null(), ptr::null());
        check(unsafe { audiocpp_result_custom_schema(self.0, &mut schema, &mut data) })?;
        if schema.is_null() || data.is_null() || unsafe { CStr::from_ptr(schema) } != name {
            return Err(Error::internal(format!(
                "missing {} output",
                name.to_string_lossy()
            )));
        }
        serde_json::from_slice(unsafe { CStr::from_ptr(data) }.to_bytes())
            .map_err(|e| Error::internal(e.to_string()))
    }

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
                    return std::str::from_utf8(crate::raw::slice(payload.cast(), len))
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

#[test]
fn small_gpu_options_apply_below_the_size_only() {
    let small_gpu = serde_json::json!({"belowGib": 20, "sessionOptions": {"key": "24"}});
    let options = |backend, gib: usize| small_gpu_options(&small_gpu, backend, gib << 30);
    assert_eq!(options("cuda0", 16), [("key", "24".to_owned())]);
    assert!(options("cuda0", 20).is_empty());
    assert!(options("cuda0", 0).is_empty());
    assert!(options("cpu", 16).is_empty());
    assert!(small_gpu_options(&Value::Null, "cuda0", 16 << 30).is_empty());
}

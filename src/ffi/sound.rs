use super::{audio::*, fields::Fields};
use crate::{
    error::{Code, Error},
    operations::{Component, SmallGpu},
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

/// The families that audio.cpp runs, with the model spec of each.
const MODEL_SPECS: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/model_specs.rs"));

const REVOICE: &str = "audio.revoice";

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

/// The samples of a WAV, interleaved.
struct Audio {
    channels: u16,
    rate: u32,
    samples: Vec<f32>,
}
impl Audio {
    fn read(file: &str) -> Result<Self, Error> {
        let (channels, rate, samples) = crate::codec::read_wav(Path::new(file))?;
        Ok(Self {
            channels,
            rate,
            samples,
        })
    }

    fn resampled(self, rate: u32) -> Result<Self, Error> {
        let samples = crate::codec::resample(self.channels, self.rate, rate, self.samples)?;
        Ok(Self {
            rate,
            samples,
            ..self
        })
    }

    fn frames(&self) -> usize {
        self.samples.len() / usize::from(self.channels)
    }
}

struct Registry(*mut audiocpp_registry);
impl Registry {
    fn new() -> Result<Self, Error> {
        let mut registry = Self(ptr::null_mut());
        check(unsafe { audiocpp_registry_create(ptr::null(), &mut registry.0) })?;
        Ok(registry)
    }

    fn load(&self, family: &CStr, spec: &CStr, file: &CStr) -> Result<Model, Error> {
        let config = audiocpp_model_config {
            family_hint: family.as_ptr(),
            config_id: ptr::null(),
            weight_id: ptr::null(),
            model_spec_override: spec.as_ptr(),
        };
        let mut model = Model(ptr::null_mut());
        check(unsafe {
            audiocpp_model_load(self.0, file.as_ptr(), &config, ptr::null(), &mut model.0)
        })?;
        Ok(model)
    }
}
impl Drop for Registry {
    fn drop(&mut self) {
        unsafe { audiocpp_registry_free(self.0) }
    }
}

struct Model(*mut audiocpp_model);
impl Drop for Model {
    fn drop(&mut self) {
        unsafe { audiocpp_model_free(self.0) }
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
    small_gpu: Option<&'a SmallGpu>,
    backend: &str,
    memory_total: usize,
) -> Vec<(&'a str, String)> {
    small_gpu
        .filter(|small| (1..small.below_gib << 30).contains(&(memory_total as u64)))
        .filter(|_| crate::backend_kind(backend) != "cpu")
        .into_iter()
        .flat_map(|small| &small.session_options)
        .map(|(key, value)| (key.as_str(), value.clone()))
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
        operation: &str,
        paths: &std::collections::HashMap<String, std::path::PathBuf>,
        layout: &std::collections::BTreeMap<String, Component>,
        backend: &str,
    ) -> Result<Self, Error> {
        let package = crate::temp::Dir::new()?;
        let main = layout
            .get("model")
            .ok_or_else(|| Error::internal("missing model"))?;
        let mut options =
            small_gpu_options(main.small_gpu.as_ref(), backend, memory_total(backend));
        if family == "fish_drama3" {
            return Self::open(
                family,
                operation,
                &paths["model"],
                package,
                backend,
                &options,
            );
        }
        for (key, definition) in layout {
            let Some(file) = &definition.package_file else {
                continue;
            };
            let source = &paths[key.as_str()];
            let target = package.path().join(file);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)?;
            }
            #[cfg(unix)]
            std::os::unix::fs::symlink(source.canonicalize()?, &target)?;
            #[cfg(windows)]
            if std::fs::hard_link(source, &target).is_err() {
                std::fs::copy(source, &target)?;
            }
        }
        let path = if matches!(family, "yue2" | "minimax_music3") {
            package.path().to_owned()
        } else {
            let file = main.package_file.as_ref();
            package
                .path()
                .join(file.ok_or_else(|| Error::internal("missing package file"))?)
        };
        if let Some(aligner) = paths.get("aligner") {
            let aligner = aligner
                .to_str()
                .ok_or_else(|| Error::internal("invalid option path"))?;
            options.push(("qwen3_asr.forced_aligner_path", aligner.to_owned()));
        }
        Self::open(
            family,
            operation,
            path.as_path(),
            package,
            backend,
            &options,
        )
    }

    fn open(
        family: &str,
        operation: &str,
        path: &Path,
        package: crate::temp::Dir,
        backend: &str,
        options: &[(&str, String)],
    ) -> Result<Self, Error> {
        let (_, model_spec) = MODEL_SPECS
            .iter()
            .find(|(name, _)| *name == family)
            .ok_or_else(|| Error::internal("unknown audio family"))?;
        let spec_path = package.path().join(format!("{family}.json"));
        std::fs::write(&spec_path, model_spec)?;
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
            _ if operation == REVOICE => c"vc",
            "zonos2" | "chatterbox" | "cosyvoice3" => c"clon",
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
        let model = Registry::new()?.load(&family, &spec_path, &file)?;
        let settings = audiocpp_backend_config {
            backend: backend.as_ptr(),
            device,
            threads: std::thread::available_parallelism().map_or(1, |n| n.get().min(16) as i32),
        };
        let options = SessionOptions::new(options)?;
        let mut session = ptr::null_mut();
        check(unsafe {
            audiocpp_session_create(
                model.0,
                task.as_ptr(),
                c"offline".as_ptr(),
                &settings,
                options.0,
                &mut session,
            )
        })?;
        Ok(Self {
            session,
            _package: package,
        })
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
        let audio = Audio::read(body["inputs"].first("audios")?)?;
        let req = Request::with_audio(&audio)?;
        if !notify("sample", 0, 1) {
            return Err(Error::cancelled());
        }
        let result = self.run(&req)?;
        let (channels, rate, samples) = result.audio()?;
        let mut out = OutputWriter::new()?;
        Ok(vec![pcm_wav(&mut out, "audio", channels, rate, samples)?])
    }

    fn revoice(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        let family = body.text("family")?;
        let inputs = &body["inputs"];
        let req = Request::with_audio(&Audio::read(inputs.first("audios")?)?)?;
        req.generation_options(family, REVOICE, inputs)?;
        req.conditioning(family, inputs, &mut Conditioning::default())?;
        if !notify("sample", 0, 1) {
            return Err(Error::cancelled());
        }
        let result = self.run(&req)?;
        let (channels, rate, samples) = result.audio()?;
        let mut out = OutputWriter::new()?;
        Ok(vec![pcm_wav(&mut out, "audio", channels, rate, samples)?])
    }

    fn beats(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        const RATE: u32 = 22_050;
        let audio = Audio::read(body["inputs"].first("audios")?)?.resampled(RATE)?;
        let req = Request::with_audio(&audio)?;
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
        Ok(vec![OutputWriter::new()?.beats(&beats)?])
    }

    fn separate(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        const RATE: u32 = 44_100;
        let stems = crate::operations::lookup(body["kind"].as_str().unwrap_or(""))
            .map(|operation| &operation.outputs)
            .ok_or_else(|| Error::internal("unknown kind"))?;
        let expected = stems.keys().cloned().collect::<Vec<_>>().join(", ");
        let audio = Audio::read(body["inputs"].first("audios")?)?.resampled(RATE)?;
        let req = Request::with_audio(&audio)?;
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
            artifacts.push(pcm_wav(&mut out, &name, ch, rate, samples)?);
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
        let inputs = &body["inputs"];
        let audio = Audio::read(inputs.first("audios")?)?;
        let req = Request::with_audio(&audio)?;
        if let Some(code) = inputs["language"].as_str() {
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
            inputs["timestamps"] == true && (!qwen3 || body["components"]["aligner"].is_object());
        if !diarize {
            req.option("return_timestamps", &timestamps.to_string())?;
        }
        if qwen3 {
            req.option("audio_chunk_mode", "fixed")?;
        }
        if let Some(mode) = inputs["transcriptMode"].as_str() {
            req.option("transcript_mode", mode)?;
        }
        if let Some(tokens) = inputs["maxTokens"].as_i64() {
            req.option("max_tokens", &tokens.to_string())?;
        }
        if let Some(beams) = inputs["numBeams"].as_i64() {
            req.option("num_beams", &beams.to_string())?;
        }
        if !notify("sample", 0, 1) {
            return Err(Error::cancelled());
        }
        let result = self.run(&req)?;
        if diarize {
            return diarized(&result, audio.rate);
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
                    "start": seconds(start, audio.rate),
                    "end": seconds(end, audio.rate),
                    "speaker": null,
                }));
            }
        }
        let transcript = serde_json::json!({"text": text, "language": language, "spans": spans});
        Ok(vec![OutputWriter::new()?.transcript(&transcript)?])
    }
}

pub fn transcribe(
    model: &Path,
    backend: &str,
    files: &[String],
    active: &mut dyn FnMut() -> bool,
) -> Result<Vec<String>, Error> {
    let package = crate::temp::Dir::new()?;
    let mut asr = AudioSession::open(
        "qwen3_asr",
        "audio.transcribe",
        model,
        package,
        backend,
        &[],
    )?;
    let mut transcripts = Vec::with_capacity(files.len());
    for file in files {
        let req = Request::with_audio(&Audio::read(file)?)?;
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

    fn with_audio(audio: &Audio) -> Result<Self, Error> {
        let request = Self::new()?;
        check(unsafe {
            audiocpp_request_set_audio(
                request.0,
                audio.samples.as_ptr(),
                audio.frames(),
                audio.rate as i32,
                audio.channels.into(),
            )
        })?;
        Ok(request)
    }

    fn option(&self, key: &str, value: &str) -> Result<(), Error> {
        let key = string(key)?;
        let value = string(value)?;
        check(unsafe { audiocpp_request_set_option(self.0, key.as_ptr(), value.as_ptr()) })
    }
}

impl Request {
    /// What `body` asks to generate.
    fn generation(body: &Value, conditioning: &mut Conditioning) -> Result<Self, Error> {
        let req = Self::new()?;
        let family = body.text("family")?;
        let inputs = &body["inputs"];
        let text = generated_text(family, inputs)?;
        // Chatterbox reads the language of the text, not the option.
        let language = match family {
            "chatterbox" => Some(string(inputs.text("language")?)?),
            _ => None,
        };
        let language = language.as_ref().map_or(ptr::null(), |code| code.as_ptr());
        check(unsafe { audiocpp_request_set_text(req.0, text.as_ptr(), language) })?;
        req.generation_options(family, body.text("operation")?, inputs)?;
        req.conditioning(family, inputs, conditioning)?;
        if let Some(frames) = inputs["maxFrames"].as_u64() {
            let cap = if frames == 0 {
                150 + 4 * text.as_bytes().len() as u64
            } else {
                frames
            };
            req.option("max_tokens", &cap.to_string())?;
        }
        Ok(req)
    }

    fn generation_options(
        &self,
        family: &str,
        operation: &str,
        inputs: &Value,
    ) -> Result<(), Error> {
        let (steps, shift) = if family == "moss_soundeffect" {
            ("num_steps", "sigma_shift")
        } else {
            ("num_inference_steps", "shift")
        };
        if (family, operation) == ("cosyvoice3", "audio.speech") {
            let template = if inputs["instruct"].is_string() {
                "instruct"
            } else if inputs["references"][0]["text"].is_string() {
                "zero_shot"
            } else {
                "cross_lingual"
            };
            self.option("template_name", template)?;
        }
        if family == "zonos3" {
            self.option("text_normalization", "false")?;
        }
        if family == "voxcpm2" && inputs["references"][0]["text"].is_string() {
            self.option("ultimate_clone", "true")?;
        }
        for (key, value) in [
            ("reference_text", &inputs["references"][0]["text"]),
            ("negative_prompt", &inputs["negativePrompt"]),
            ("instruct", &inputs["instruct"]),
            ("duration_sec", &inputs["duration"]),
            ("duration_sec", &inputs["maxDuration"]),
            (steps, &inputs["steps"]),
            ("guidance_scale", &inputs["cfgScale"]),
            ("flow_guidance_scale", &inputs["flowCfgScale"]),
            ("exaggeration", &inputs["exaggeration"]),
            ("speed", &inputs["speed"]),
            ("seed", &inputs["seed"]),
            ("lyrics", &inputs["lyrics"]),
            ("language", &inputs["language"]),
            ("bpm", &inputs["bpm"]),
            ("keyscale", &inputs["keyscale"]),
            ("timesignature", &inputs["timesignature"]),
            ("max_tokens", &inputs["maxTokens"]),
            ("repetition_penalty", &inputs["repetitionPenalty"]),
            ("repetition_window", &inputs["repetitionWindow"]),
            ("repetition_codebooks", &inputs["repetitionCodebooks"]),
            ("loudness", &inputs["loudness"]),
            ("fmax", &inputs["fmax"]),
            ("subtalker_temperature", &inputs["subtalkerTemperature"]),
            ("subtalker_top_k", &inputs["subtalkerTopK"]),
            ("subtalker_top_p", &inputs["subtalkerTopP"]),
            ("guidance_mode", &inputs["cfgMode"]),
            ("guidance_min_t", &inputs["cfgMinT"]),
            ("guidance_max_t", &inputs["cfgMaxT"]),
            ("t_schedule_mode", &inputs["scheduler"]),
            ("sway_coeff", &inputs["swayCoefficient"]),
            ("accurate_mode", &inputs["accurateMode"]),
            (shift, &inputs["shift"]),
            ("temperature", &inputs["temperature"]),
            ("top_k", &inputs["topK"]),
            ("top_p", &inputs["topP"]),
            ("min_p", &inputs["minP"]),
            ("speaking_rate_bucket", &inputs["speakingRateBucket"]),
            ("speaking_rate_bps", &inputs["speakingRate"]),
            ("text_guidance_scale", &inputs["textCfgScale"]),
            ("speaker_guidance_scale", &inputs["speakerCfgScale"]),
            ("caption_guidance_scale", &inputs["captionCfgScale"]),
            ("duration_scale", &inputs["durationScale"]),
            ("ar_guidance_scale", &inputs["arCfgScale"]),
            ("lyrics_guidance_scale", &inputs["lyricsCfgScale"]),
            ("apg_scale", &inputs["apgScale"]),
            ("sampler_mode", &inputs["sampler"]),
            ("enable_thinking", &inputs["thinking"]),
            ("lm_temperature", &inputs["lmTemperature"]),
            ("lm_guidance_scale", &inputs["lmCfgScale"]),
            ("lm_top_k", &inputs["lmTopK"]),
            ("lm_top_p", &inputs["lmTopP"]),
            ("lm_repetition_penalty", &inputs["lmRepetitionPenalty"]),
            ("abc_temperature", &inputs["abcTemperature"]),
            ("abc_top_k", &inputs["abcTopK"]),
            ("abc_top_p", &inputs["abcTopP"]),
            ("abc_repetition_penalty", &inputs["abcRepetitionPenalty"]),
            ("semantic_temperature", &inputs["semanticTemperature"]),
            ("semantic_top_k", &inputs["semanticTopK"]),
            ("semantic_top_p", &inputs["semanticTopP"]),
            (
                "semantic_repetition_penalty",
                &inputs["semanticRepetitionPenalty"],
            ),
            (
                "clean_speaker_background",
                &inputs["cleanSpeakerBackground"],
            ),
        ] {
            if value.is_null()
                || (family == "yue2" && matches!(key, "bpm" | "duration_sec"))
                || (family == "voxcpm2" && key == "instruct")
                || (family == "fish_drama3" && key == "reference_text")
            {
                continue;
            }
            if let Some(s) = value.as_str() {
                self.option(key, s)?;
            } else {
                self.option(key, &value.to_string())?;
            }
        }
        Ok(())
    }

    /// The voices to clone and the takes to continue.
    fn conditioning(
        &self,
        family: &str,
        inputs: &Value,
        conditioning: &mut Conditioning,
    ) -> Result<(), Error> {
        let fish_drama3 = family == "fish_drama3";
        if fish_drama3 {
            self.items(
                "references",
                &inputs["references"],
                conditioning,
                |i, text| format!("<|speaker:{i}|> {text}"),
            )?;
        }
        self.items(
            "previous_takes",
            &inputs["previousTakes"],
            conditioning,
            |_, text| text.to_owned(),
        )?;
        if let Some(file) = inputs["references"][0]["audio"].as_str()
            && !fish_drama3
        {
            let audio = Audio::read(file)?;
            check(unsafe {
                audiocpp_request_set_voice_audio(
                    self.0,
                    audio.samples.as_ptr(),
                    audio.frames(),
                    audio.rate as i32,
                    audio.channels.into(),
                )
            })?;
        }
        Ok(())
    }

    /// The `items` that pair a text with an audio, as the engine reads them.
    fn items(
        &self,
        key: &str,
        items: &Value,
        conditioning: &mut Conditioning,
        text: impl Fn(usize, &str) -> String,
    ) -> Result<(), Error> {
        let Some(items) = items.as_array().filter(|items| !items.is_empty()) else {
            return Ok(());
        };
        let items = items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                Ok(serde_json::json!({
                    "text": text(i, item["text"].as_str().unwrap_or("")),
                    "audio_path": conditioning.write(&Audio::read(item.text("audio")?)?)?,
                }))
            })
            .collect::<Result<Vec<_>, Error>>()?;
        self.option(key, &Value::Array(items).to_string())
    }
}

fn generated_text(family: &str, inputs: &Value) -> Result<CString, Error> {
    let prompt = inputs["prompt"].as_str().unwrap_or("");
    if family == "zonos3" {
        return string(&zonos3_text(prompt, inputs.text("language")?));
    }
    let instruct = inputs["instruct"].as_str();
    match instruct.filter(|instruct| !instruct.trim().is_empty()) {
        Some(instruct) if family == "voxcpm2" => string(&format!("({instruct}){prompt}")),
        _ => string(prompt),
    }
}

/// The Float32 WAVs a request names by their paths, kept until it has run.
#[derive(Default)]
struct Conditioning {
    dir: Option<crate::temp::Dir>,
    written: usize,
}
impl Conditioning {
    fn write(&mut self, audio: &Audio) -> Result<String, Error> {
        let dir = match &mut self.dir {
            Some(dir) => dir,
            None => self.dir.insert(crate::temp::Dir::new()?),
        };
        let path = dir.path().join(format!("{}.wav", self.written));
        self.written += 1;
        let spec = hound::WavSpec {
            channels: audio.channels,
            sample_rate: audio.rate,
            bits_per_sample: 32,
            sample_format: hound::SampleFormat::Float,
        };
        let mut writer = hound::WavWriter::create(&path, spec)?;
        for sample in &audio.samples {
            writer.write_sample(*sample)?;
        }
        writer.finalize()?;
        path.to_str()
            .map(str::to_owned)
            .ok_or_else(|| Error::internal("invalid conditioning path"))
    }
}

impl AudioSession {
    fn generate(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        let inputs = &body["inputs"];
        let mut conditioning = Conditioning::default();
        let req = Request::generation(body, &mut conditioning)?;
        let yue2 = body["family"] == "yue2";
        let passes = if yue2 { 2 } else { 1 };
        if !notify("sample", 0, passes) {
            return Err(Error::cancelled());
        }
        if yue2 {
            self.compose(&req, inputs)?;
            if !notify("sample", 1, passes) {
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
            .at("inputs.maxFrames"));
        }
        let (channels, rate, mut samples) = result.audio()?;
        if let Some(seconds) = inputs["maxDuration"].as_f64() {
            let limit =
                ((seconds * rate as f64).round() as usize).saturating_mul(channels as usize);
            samples = &samples[..samples.len().min(limit)];
        }
        let trimmed;
        if inputs["shortenLongPauses"] == true {
            trimmed = shorten_pauses(samples, rate as usize, usize::from(channels));
            samples = &trimmed;
        }
        let mut out = OutputWriter::new()?;
        Ok(vec![pcm_wav(&mut out, "audio", channels, rate, samples)?])
    }

    /// Writes the score that the next run of `req` performs, at the tempo asked for.
    fn compose(&mut self, req: &Request, inputs: &Value) -> Result<(), Error> {
        req.option("style", inputs.text("prompt")?)?;
        req.option("cot", inputs.text("mode")?)?;
        req.option("stop_after", "abc")?;
        let score = self.run(req)?.score()?;
        req.option("abc", &score_with_tempo(&score, inputs.integer("bpm")?))?;
        req.option("stop_after", "audio")
    }
}

impl Session for AudioSession {
    fn run(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        match body["operation"].as_str() {
            Some("audio.transcribe") => self.transcribe(body, notify),
            Some("audio.separate") => self.separate(body, notify),
            Some("audio.enhance") => self.enhance(body, notify),
            Some(REVOICE) => self.revoice(body, notify),
            Some("audio.beats") => self.beats(body, notify),
            _ => self.generate(body, notify),
        }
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
    Ok(vec![OutputWriter::new()?.transcript(&transcript)?])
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

    fn audio(&self) -> Result<(u16, u32, &[f32]), Error> {
        let (mut samples, mut frames, mut rate, mut channels) = (ptr::null(), 0, 0, 0);
        check(unsafe {
            audiocpp_result_audio(self.0, &mut samples, &mut frames, &mut rate, &mut channels)
        })?;
        audio_parts(samples, frames, rate, channels)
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
    let small_gpu = SmallGpu {
        below_gib: 20,
        session_options: [("key".to_owned(), "24".to_owned())].into(),
    };
    let options = |backend, gib: usize| small_gpu_options(Some(&small_gpu), backend, gib << 30);
    assert_eq!(options("cuda0", 16), [("key", "24".to_owned())]);
    assert!(options("cuda0", 20).is_empty());
    assert!(options("cuda0", 0).is_empty());
    assert!(options("cpu", 16).is_empty());
    assert!(small_gpu_options(None, "cuda0", 16 << 30).is_empty());
}

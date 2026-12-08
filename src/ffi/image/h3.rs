use super::*;
use crate::operations::rules;
use sha2::{Digest, Sha256};
use std::{collections::VecDeque, fmt::Write, path::PathBuf, time::SystemTime};

pub(super) fn loaders(
    dit: &str,
    llm: &str,
    vae: &str,
    audio: &str,
    loras: &Loras,
    backend: &str,
) -> Loaders {
    let options = format!(
        "backend = {}, family = \"minimax_h3\"",
        Value::from(backend)
    );
    Loaders {
        dit: Value::from(dit),
        llm: Value::from(llm),
        vae: Value::from(vae),
        audio: Value::from(audio),
        options,
        loras: loras.clone(),
    }
}

pub(super) struct Loaders {
    dit: Value,
    llm: Value,
    vae: Value,
    audio: Value,
    options: String,
    loras: Loras,
}

fn apply_loras<'a>(
    base: &str,
    loras: &'a [(String, f32)],
    mode: &str,
    files: &mut Vec<&'a str>,
    adapters: &mut String,
) -> String {
    loras
        .iter()
        .fold(base.to_owned(), |model, (path, strength)| {
            let index = files.iter().position(|f| f == path).unwrap_or_else(|| {
                files.push(path);
                write!(
                    adapters,
                    "\nlora_{} = load_lora({})",
                    files.len() - 1,
                    Value::from(path.as_str())
                )
                .unwrap();
                files.len() - 1
            });
            format!("apply_lora({model}, lora_{index}, weight = {strength}, mode = \"{mode}\")")
        })
}

impl Loaders {
    fn source(&self) -> String {
        let (mut files, mut adapters) = (Vec::new(), String::new());
        let model = apply_loras(
            "base_model",
            &self.loras.dit,
            "immediately",
            &mut files,
            &mut adapters,
        );
        let text = apply_loras(
            "base_text",
            &self.loras.text,
            "auto",
            &mut files,
            &mut adapters,
        );
        let options = &self.options;
        format!(
            "base_model = load_dit({}, {options})\nbase_text = load_text_encoder({}, {options})\nvae = load_vae({}, {options})\naudio_vae = load_audio_vae({}, {options}){adapters}\nmodel = {model}\ntext = {text}",
            self.dit, self.llm, self.vae, self.audio
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct ReferenceKey {
    pixels: [u8; 32],
    source_size: [i64; 2],
    resized: [i64; 2],
}

impl ReferenceKey {
    fn new(tensor: &Tensor, width: i64, height: i64) -> Self {
        let source = tensor.0.as_ptr();
        let (pixels, source_size) = unsafe {
            let bytes = std::slice::from_raw_parts(
                sd_tensor_data(source).cast::<u8>(),
                sd_tensor_byte_size(source),
            );
            (
                Sha256::digest(bytes).into(),
                [sd_tensor_dim(source, 1), sd_tensor_dim(source, 2)],
            )
        };
        Self {
            pixels,
            source_size,
            resized: [width, height],
        }
    }
}

#[derive(Default)]
pub(super) struct ReferenceCache {
    entries: VecDeque<CachedReference>,
    bytes: usize,
    vae_revision: Option<(PathBuf, SystemTime, u64)>,
}

struct CachedReference {
    key: ReferenceKey,
    tensor: Tensor,
    bytes: usize,
}

impl ReferenceCache {
    const MAX_ENTRIES: usize = 4;
    const MAX_BYTES: usize = 64 * 1024 * 1024;

    fn refresh(&mut self, vae: &str) {
        let revision = std::fs::canonicalize(vae).ok().and_then(|path| {
            let metadata = path.metadata().ok()?;
            Some((path, metadata.modified().ok()?, metadata.len()))
        });
        if revision.is_none() || self.vae_revision != revision {
            *self = Self {
                vae_revision: revision,
                ..Self::default()
            };
        }
    }

    fn get(&mut self, key: &ReferenceKey) -> Option<Tensor> {
        let index = self.entries.iter().position(|entry| entry.key == *key)?;
        let entry = self.entries.remove(index).unwrap();
        let tensor = unsafe { sd_tensor_retain(entry.tensor.0.as_ptr()) };
        self.entries.push_front(entry);
        NonNull::new(tensor).map(Tensor)
    }

    fn insert(&mut self, key: ReferenceKey, tensor: *const sd_tensor_t) {
        if tensor.is_null() {
            return;
        }
        let bytes = unsafe { sd_tensor_byte_size(tensor) };
        if bytes == 0 || bytes > Self::MAX_BYTES {
            return;
        }
        while self.entries.len() >= Self::MAX_ENTRIES || self.bytes + bytes > Self::MAX_BYTES {
            self.bytes -= self.entries.pop_back().unwrap().bytes;
        }
        let tensor = unsafe { NonNull::new(sd_tensor_retain(tensor)).unwrap() };
        self.entries.push_front(CachedReference {
            key,
            tensor: Tensor(tensor),
            bytes,
        });
        self.bytes += bytes;
    }
}

#[derive(Default)]
struct References {
    tensors: Vec<(CString, Tensor)>,
    code: String,
    visuals: Vec<String>,
    sounds: Vec<String>,
    blocks: Vec<String>,
    keyframes: Vec<String>,
    media: Vec<String>,
    stills: Vec<(ReferenceKey, String)>,
    pending: Vec<(ReferenceKey, String)>,
}

fn grid(value: f64) -> i64 {
    ((value / 32.).round() as i64).max(1) * 32
}

fn image_dimensions(max: bool, width: f64, height: f64, target_area: f64) -> (i64, i64) {
    if max {
        let scale = (2048.0 / width.min(height)).min(1.0);
        let edge = |length: f64| ((length * scale / 32.0).round_ties_even() as i64).max(1) * 32;
        return (edge(width), edge(height));
    }
    let scale = (target_area / (width * height)).sqrt().min(1.0);
    (grid(width * scale), grid(height * scale))
}

impl References {
    fn bind(&mut self, tensor: Tensor) -> String {
        let name = format!("input_{}", self.tensors.len());
        self.tensors
            .push((CString::new(name.as_str()).unwrap(), tensor));
        name
    }

    fn guide_pixels(&mut self, path: &str, width: f64, height: f64) -> Result<String, Error> {
        let tensor = frame_tensor(&[path])?;
        let (sw, sh) = dimensions(&tensor);
        let scale = (width / sw).max(height / sh);
        let crop_w = (width / scale).round().clamp(1.0, sw) as i64;
        let crop_h = (height / scale).round().clamp(1.0, sh) as i64;
        let input = self.bind(tensor);
        let pixels = format!("{input}_pixels");
        writeln!(
            self.code,
            "{pixels} = guide_pixels({input}, width, height, [{}, {}], [{crop_w}, {crop_h}])",
            (sw as i64 - crop_w) / 2,
            (sh as i64 - crop_h) / 2
        )
        .unwrap();
        Ok(pixels)
    }

    fn visual(&mut self, latent: &str) {
        let name = format!("visual_{}", self.visuals.len());
        writeln!(self.code, "{name} = h3_reference_noise({latent}, seed)").unwrap();
        self.visuals.push(name);
    }

    fn still_latent(
        &mut self,
        cache: &mut ReferenceCache,
        key: ReferenceKey,
        pixels: &str,
    ) -> String {
        if let Some((_, name)) = self.stills.iter().find(|(previous, _)| *previous == key) {
            return name.clone();
        }
        let name = if let Some(tensor) = cache.get(&key) {
            self.bind(tensor)
        } else {
            let name = format!("reference_{}", self.pending.len());
            writeln!(self.code, "{name} = visual_latent(vae, {pixels}, rng)").unwrap();
            self.pending.push((key, name.clone()));
            name
        };
        self.stills.push((key, name.clone()));
        name
    }

    fn sound(&mut self, path: &str, limit: i64) -> Result<(), Error> {
        let (tensor, rate) = wav_tensor(path)?;
        let input = self.bind(tensor);
        let name = format!("sound_{}", self.sounds.len());
        let slice = if limit == 0 {
            self.media.push(format!(
                "{{audio = {{samples = {input}, sample_rate = {rate}}}}}"
            ));
            String::new()
        } else {
            format!("[:{limit}]")
        };
        writeln!(
            self.code,
            "{name} = audio_vae_encode(audio_vae, {input}, sample_rate = {rate}){slice}"
        )
        .unwrap();
        self.sounds.push(name);
        Ok(())
    }

    fn prepare(request: &Value, frames: i64, cache: &mut ReferenceCache) -> Result<Self, Error> {
        let inputs = &request["inputs"];
        let items = |key: &str| inputs[key].as_array().into_iter().flatten();
        let w = inputs["width"].as_f64().unwrap();
        let h = inputs["height"].as_f64().unwrap();
        let mut refs = Self::default();
        for guide in items("guideImages") {
            if request["params"]["fps"].as_i64().unwrap_or(24) != 24 {
                return Err(Error::internal("MiniMax-H3 visual guides require 24 fps"));
            }
            let pixels = refs.guide_pixels(guide["file"].as_str().unwrap(), w, h)?;
            let index = guide["frame"].as_i64().unwrap();
            refs.blocks.push(format!(
                "{{kind = \"video\", video = {}, frame_index = {index}}}",
                refs.visuals.len()
            ));
            refs.visual(&format!("visual_latent(vae, {pixels}, rng)"));
        }
        for guide in items("guideAudios") {
            let index = guide["frame"].as_i64().unwrap();
            refs.blocks.push(format!(
                "{{kind = \"audio\", audio = {}, frame_index = {index}}}",
                refs.sounds.len()
            ));
            refs.sound(
                guide["file"].as_str().unwrap(),
                (frames * 5 + 1) / 3 - (5 * index + 2) / 3,
            )?;
        }
        let keyframes = request["family"] == "minimax_h3_fl2va";
        for (index, image) in items("images").filter(|_| keyframes).enumerate() {
            let pixels = refs.guide_pixels(image.as_str().unwrap(), w, h)?;
            refs.visual(&format!("visual_latent(vae, {pixels}, rng)"));
            refs.keyframes
                .push(if index == 0 { "0" } else { "frames - 1" }.into());
            refs.media.push(format!("{pixels}[:, :, 0]"));
        }
        for image in items("images").filter(|_| !keyframes) {
            let tensor = frame_tensor(&[image.as_str().unwrap()])?;
            let (sw, sh) = dimensions(&tensor);
            let (width, height) =
                image_dimensions(request["params"]["refImageSize"] == "max", sw, sh, w * h);
            let key = ReferenceKey::new(&tensor, width, height);
            let input = refs.bind(tensor);
            let pixels = format!("{input}_pixels");
            writeln!(refs.code, "{pixels} = image::to_f32(tensor::interpolate({input}[:, :, :, 0], size = [{width}, {height}], axes = [1, 2]), channels = 3)").unwrap();
            refs.blocks.push(format!(
                "{{kind = \"image\", video = {}}}",
                refs.visuals.len()
            ));
            let latent = refs.still_latent(cache, key, &pixels);
            refs.visual(&latent);
            refs.media.push(format!("{{image = {pixels}}}"));
        }
        for video in items("videos") {
            let paths: Vec<_> = video["frames"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| p.as_str().unwrap())
                .collect();
            let tensor = frame_tensor(&paths)?;
            let (sw, sh) = dimensions(&tensor);
            let fps = video["fps"].as_f64().unwrap_or(24.);
            let count = frames.min(rules::h3_reference_frames(paths.len(), fps));
            if count < rules::H3_MIN_REFERENCE_FRAMES {
                return Err(Error::internal(
                    "reference video needs at least 5 frames at 24 fps",
                ));
            }
            let count = (count - 5) / 17 * 17 + 5;
            let indices: Vec<_> = (0..count)
                .map(|i| ((i as f64 * fps / 24.) as usize).min(paths.len() - 1))
                .collect();
            let scale = (768. / sw.min(sh)).min((768. * 1344. / (sw * sh)).sqrt());
            let (mut width, mut height) = (grid(sw * scale), grid(sh * scale));
            if sw * sh < (width * height) as f64 {
                (width, height) = (grid(sw), grid(sh));
            }
            let input = refs.bind(tensor);
            let pixels = format!("{input}_pixels");
            writeln!(refs.code, "{pixels} = image::to_f32(tensor::interpolate(tensor::index_select({input}, axis = 3, indices = {indices:?}), size = [{width}, {height}], axes = [1, 2]), channels = 3)").unwrap();
            let kind = if let Some(path) = video["audio"].as_str() {
                let index = refs.sounds.len();
                refs.sound(path, 0)?;
                format!("kind = \"video_audio\", audio = {index}")
            } else {
                "kind = \"video\"".into()
            };
            refs.blocks
                .push(format!("{{{kind}, video = {}}}", refs.visuals.len()));
            refs.visual(&format!("visual_latent(vae, {pixels}, rng)"));
            refs.media.push(format!(
                "{{video = {{frames = {pixels}, fps_num = 24, fps_den = 1}}, stride = 12}}"
            ));
        }
        for audio in items("audios") {
            refs.blocks.push(format!(
                "{{kind = \"audio\", audio = {}}}",
                refs.sounds.len()
            ));
            refs.sound(audio.as_str().unwrap(), 0)?;
        }
        Ok(refs)
    }
}

fn dimensions(tensor: &Tensor) -> (f64, f64) {
    unsafe {
        (
            sd_tensor_dim(tensor.0.as_ptr(), 1) as f64,
            sd_tensor_dim(tensor.0.as_ptr(), 2) as f64,
        )
    }
}

fn fill(template: &str, values: &[(&str, &str)]) -> Result<String, Error> {
    let mut filled = String::new();
    let mut used = vec![false; values.len()];
    let mut parts = template.split('@');
    filled.push_str(parts.next().unwrap_or(""));
    for part in parts {
        let end = part
            .find(|c: char| !(c.is_ascii_lowercase() || c == '_'))
            .unwrap_or(part.len());
        let (name, rest) = part.split_at(end);
        let index = values
            .iter()
            .position(|(key, _)| *key == name)
            .ok_or_else(|| Error::internal(format!("unknown DGL placeholder @{name}")))?;
        used[index] = true;
        filled.push_str(values[index].1);
        filled.push_str(rest);
    }
    match used.iter().position(|used| !used) {
        Some(index) => Err(Error::internal(format!(
            "DGL placeholder @{} is missing from the template",
            values[index].0
        ))),
        None => Ok(filled),
    }
}

pub(super) fn generate(
    ctx: *mut sd_dgl_ctx_t,
    loaders: &Loaders,
    cache: &mut ReferenceCache,
    request: &Value,
    notify: &mut Progress,
) -> Result<Vec<Artifact>, Error> {
    let inputs = &request["inputs"];
    let params = &request["params"];
    let length = params["length"].as_i64().unwrap().max(5);
    let frames = 5 + (length - 5 + 16) / 17 * 17;
    cache.refresh(loaders.vae.as_str().unwrap());
    let refs = References::prepare(request, frames, cache)?;
    let bindings: Vec<_> = refs
        .tensors
        .iter()
        .map(|(name, tensor)| tensor.dgl_input(name))
        .collect();
    let names = refs
        .tensors
        .iter()
        .map(|(n, _)| n.to_str().unwrap())
        .collect::<Vec<_>>()
        .join(", ");
    let mut conditioning = String::new();
    for (name, values) in [
        ("ref_latents", &refs.visuals),
        ("ref_audios", &refs.sounds),
        ("reference_blocks", &refs.blocks),
        ("keyframe_indices", &refs.keyframes),
    ] {
        if !values.is_empty() || (name == "ref_latents" && !refs.blocks.is_empty()) {
            write!(conditioning, ", {name} = [{}]", values.join(", ")).unwrap();
        }
    }
    let media = if refs.media.is_empty() {
        String::new()
    } else {
        format!(", media = [{}]", refs.media.join(", "))
    };
    let negative = if params["cfgScale"].as_f64() == Some(1.) {
        "negative = positive".to_owned()
    } else {
        format!(
            "negative = encode_prompt(text, negative_prompt, width = width, height = height, clip_skip = 0{media})"
        )
    };
    let mut reference_outputs = String::new();
    for (_, name) in &refs.pending {
        write!(reference_outputs, ", {name} = {name}").unwrap();
    }
    let graph = fill(
        include_str!("h3.dgl"),
        &[
            ("inputs", &names),
            ("loaders", &loaders.source()),
            ("references", &refs.code),
            ("media", &media),
            ("negative", &negative),
            ("conditioning", &conditioning),
            ("reference_outputs", &reference_outputs),
        ],
    )?;
    let requested_seed = params["seed"].as_i64().unwrap();
    let seed = if requested_seed < 0 {
        use std::hash::BuildHasher;
        (std::hash::RandomState::new().hash_one(()) >> 1) as i64
    } else {
        requested_seed
    };
    let mut source = format!("var {{\nframes = {frames}\n");
    for (name, value) in [
        ("width", &inputs["width"]),
        ("height", &inputs["height"]),
        ("prompt", &inputs["prompt"]),
        (
            "negative_prompt",
            &Value::from(inputs["negativePrompt"].as_str().unwrap_or("")),
        ),
        ("cfg_scale", &params["cfgScale"]),
        ("seed", &Value::from(seed)),
        ("steps", &params["steps"]),
        ("method", &params["sampler"]),
        ("scheduler", &params["scheduler"]),
    ] {
        writeln!(source, "{name} = {value}").unwrap();
    }
    source.push_str("}\n");
    source.push_str(include_str!(
        "../../../engines/stable-diffusion.cpp/src/api/templates/video_helpers.dgl"
    ));
    source.push_str(&graph);
    crate::joblog::write(
        crate::joblog::Level::Debug,
        &format!("Executing DGL program:\n{source}\n"),
    );
    let source = CString::new(source).map_err(|_| Error::internal("invalid DGL string"))?;
    let mut events = Events {
        cancel: CancelContext::Dgl(ctx),
        progress: notify,
        last_progress: ("load", 0, 0),
    };
    let mut result = DglOutput(ptr::null_mut());
    unsafe {
        check(sd_dgl_ctx_set_progress_callback(
            ctx,
            Some(progress),
            ptr::from_mut(&mut events).cast(),
        ))?;
        let outcome = check(sd_dgl_run(
            ctx,
            source.as_ptr(),
            bindings.as_ptr(),
            bindings.len(),
            &mut result.0,
        ));
        sd_dgl_ctx_set_progress_callback(ctx, None, ptr::null_mut());
        outcome?;
        let root = sd_dgl_result_root(result.0);
        let field = |key: &CStr| sd_dgl_value_field(root, key.as_ptr());
        for (key, name) in refs.pending {
            cache.insert(
                key,
                sd_dgl_value_tensor(field(&CString::new(name).unwrap())),
            );
        }
        let mut rate = 0;
        check(sd_dgl_value_get_int(field(c"rate"), &mut rate))?;
        let audio = sd_audio_t {
            data: sd_dgl_value_tensor(field(c"samples")),
            sample_rate: rate as u32,
        };
        artifacts(
            request,
            sd_dgl_value_tensor(field(c"frames")),
            Some(&audio),
            true,
        )
    }
}

#[test]
fn loras_apply_in_order_to_their_target_models() {
    let lora = |path: &str, strength: f32| (path.to_owned(), strength);
    let source = loaders(
        "dit",
        "llm",
        "vae",
        "audio",
        &Loras {
            dit: vec![lora("turbo", 1.0), lora("style", 0.5)],
            text: vec![lora("style", -0.25)],
        },
        "cpu",
    )
    .source();
    assert_eq!(source.matches("load_lora(").count(), 2);
    assert!(source.contains("\nlora_0 = load_lora(\"turbo\")\nlora_1 = load_lora(\"style\")"));
    assert!(source.contains("\nmodel = apply_lora(apply_lora(base_model, lora_0, weight = 1, mode = \"immediately\"), lora_1, weight = 0.5, mode = \"immediately\")\n"));
    assert!(
        source.ends_with("\ntext = apply_lora(base_text, lora_1, weight = -0.25, mode = \"auto\")")
    );
    let source = loaders("dit", "llm", "vae", "audio", &Loras::default(), "cpu").source();
    assert!(!source.contains("lora"));
    assert!(source.ends_with("\nmodel = base_model\ntext = base_text"));
}

#[test]
fn still_reference_dimensions() {
    assert_eq!(image_dimensions(true, 80., 144., 512. * 512.), (64, 128));
    assert_eq!(
        image_dimensions(true, 2496., 1408., 1248. * 704.),
        (2496, 1408)
    );
    assert_eq!(
        image_dimensions(false, 2496., 1408., 1248. * 704.),
        (1248, 704)
    );
    assert_eq!(
        image_dimensions(true, 3072., 4608., 512. * 512.),
        (2048, 3072)
    );
    assert_eq!(image_dimensions(false, 11., 50., 512. * 512.), (32, 64));
}

#[test]
fn still_reference_cache_reuses_the_latent_before_noise() {
    let ctx = NonNull::new(unsafe { sd_dgl_ctx_create() }).unwrap();
    let vae = tempfile::NamedTempFile::new().unwrap();
    let key = ReferenceKey {
        pixels: [1; 32],
        source_size: [32, 32],
        resized: [32, 32],
    };
    let mut cache = ReferenceCache::default();
    let mut run = |seed, key| {
        cache.refresh(vae.path().to_str().unwrap());
        let mut refs = References::default();
        let latent = refs.still_latent(&mut cache, key, "pixels");
        assert_eq!(refs.still_latent(&mut cache, key, "pixels"), latent);
        refs.visual(&latent);
        let inputs = refs
            .tensors
            .first()
            .map_or("", |(name, _)| name.to_str().unwrap());
        let source = CString::new(format!(
            r#"
{}
fn visual_latent(vae, pixels, rng) {{ return pixels }}
fn main({inputs}) {{
    seed = {seed}
    rng = make_rng("cuda", seed = seed)
    vae = 0
    pixels = tensor::full([4], 1.0)
    {}
    return {{raw = {latent}, noised = visual_0}}
}}
"#,
            include_str!(
                "../../../engines/stable-diffusion.cpp/src/api/templates/video_helpers.dgl"
            ),
            refs.code,
        ))
        .unwrap();
        let bindings: Vec<_> = refs
            .tensors
            .iter()
            .map(|(name, tensor)| tensor.dgl_input(name))
            .collect();
        let mut result = DglOutput(ptr::null_mut());
        unsafe {
            check(sd_dgl_run(
                ctx.as_ptr(),
                source.as_ptr(),
                bindings.as_ptr(),
                bindings.len(),
                &mut result.0,
            ))
            .unwrap();
            let root = sd_dgl_result_root(result.0);
            let tensor = |name: &CStr| sd_dgl_value_tensor(sd_dgl_value_field(root, name.as_ptr()));
            let miss = !refs.pending.is_empty();
            assert_eq!(refs.pending.len(), usize::from(miss));
            if miss {
                cache.insert(key, tensor(c"raw"));
            }
            let data = tensor(c"noised");
            assert!(!data.is_null());
            assert_eq!(sd_tensor_byte_size(data), 4 * size_of::<f32>());
            let bytes = std::slice::from_raw_parts(
                sd_tensor_data(data).cast::<u8>(),
                sd_tensor_byte_size(data),
            );
            (miss, bytes.to_vec())
        }
    };
    let (miss, first) = run(42, key);
    assert!(miss);
    assert_eq!(run(42, key), (false, first.clone()));
    let (miss, second) = run(43, key);
    assert!(!miss);
    assert_ne!(first, second);
    let resized = ReferenceKey {
        resized: [64, 32],
        ..key
    };
    assert_eq!(run(43, resized), (true, second.clone()));
    std::fs::write(vae.path(), b"updated").unwrap();
    assert_eq!(run(43, resized), (true, second));
    unsafe { sd_dgl_ctx_free(ctx.as_ptr()) };
}

#[test]
fn audio_guide_graph_compiles_without_loading_weights() {
    let mut refs = References::default();
    refs.sound("tests/models/media/voice-reference.wav", 8)
        .unwrap();
    let source = CString::new(format!(
        "fn main(input_0) {{\naudio_vae = load_audio_vae(\"unused\")\n{}return sound_0\n}}",
        refs.code
    ))
    .unwrap();
    check(unsafe { sd_dgl_check(source.as_ptr(), true) }).unwrap();
}

#[test]
fn keyframes_are_cropped_to_the_output_size() {
    let image = "tests/models/media/reference.png";
    let request = serde_json::json!({
        "family": "minimax_h3_fl2va",
        "inputs": {"width": 32, "height": 1024, "images": [image, image]},
        "params": {},
    });
    let refs = References::prepare(&request, 22, &mut ReferenceCache::default()).unwrap();
    assert_eq!(refs.keyframes, ["0", "frames - 1"]);
    assert!(refs.blocks.is_empty());
    let source = CString::new(format!(
        "{}{}\nfn visual_latent(vae, pixels, rng) {{ return pixels }}\nfn main(input_0, input_1) {{\nseed = 1\nwidth = 32\nheight = 1024\nrng = make_rng(\"cuda\", seed = seed)\nvae = 0\n{}return {{visual = visual_1, media = {}}}\n}}",
        include_str!("../../../engines/stable-diffusion.cpp/src/api/templates/video_helpers.dgl"),
        include_str!("h3.dgl").split("fn visual_latent").next().unwrap(),
        refs.code,
        refs.media[1],
    ))
    .unwrap();
    let bindings: Vec<_> = refs
        .tensors
        .iter()
        .map(|(name, tensor)| tensor.dgl_input(name))
        .collect();
    let ctx = NonNull::new(unsafe { sd_dgl_ctx_create() }).unwrap();
    let mut result = DglOutput(ptr::null_mut());
    unsafe {
        check(sd_dgl_run(
            ctx.as_ptr(),
            source.as_ptr(),
            bindings.as_ptr(),
            bindings.len(),
            &mut result.0,
        ))
        .unwrap();
        let root = sd_dgl_result_root(result.0);
        let shape = |name: &CStr| {
            let tensor = sd_dgl_value_tensor(sd_dgl_value_field(root, name.as_ptr()));
            (0..sd_tensor_rank(tensor))
                .map(|axis| sd_tensor_dim(tensor, axis))
                .collect::<Vec<_>>()
        };
        assert_eq!(shape(c"visual"), [32, 1024, 1, 3, 1]);
        assert_eq!(shape(c"media"), [32, 1024, 3, 1]);
    }
    drop(result);
    unsafe { sd_dgl_ctx_free(ctx.as_ptr()) };
}

#[test]
fn graph_template_takes_every_placeholder_once_declared() {
    let values = [
        ("inputs", "a"),
        ("loaders", "b = @media"),
        ("references", "c"),
        ("media", "d"),
        ("negative", "e"),
        ("conditioning", "f"),
        ("reference_outputs", "g"),
    ];
    let graph = fill(include_str!("h3.dgl"), &values).unwrap();
    assert!(graph.contains("fn main(a) {\n    b = @media\n"));
    assert_eq!(graph.matches('@').count(), 1);
    assert!(fill("@inputs @unknown", &values[..1]).is_err());
    assert!(fill("@inputs", &values[..2]).is_err());
}

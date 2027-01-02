use super::{definition, input::InputType};
use crate::error::{Code, Error};
use definition::Operation;
use serde_json::{Map, Value, json};
use std::{
    collections::BTreeMap,
    path::{Component, Path, PathBuf},
    sync::LazyLock,
};

const SOURCES: [&str; 87] = [
    include_str!("krea2.json"),
    include_str!("minimax_h3.json"),
    include_str!("minimax_h3_base.json"),
    include_str!("minimax_h3_ref2va.json"),
    include_str!("minimax_h3_ref2va_base.json"),
    include_str!("minimax_h3_image.json"),
    include_str!("qwen_image2_1_generate.json"),
    include_str!("qwen_image2_1.json"),
    include_str!("moss_image.json"),
    include_str!("flux3.json"),
    include_str!("flux3_edit.json"),
    include_str!("z_image.json"),
    include_str!("ideogram4.json"),
    include_str!("fibo2.json"),
    include_str!("fibo2_edit.json"),
    include_str!("anima.json"),
    include_str!("ltx2.json"),
    include_str!("ltx2_base.json"),
    include_str!("seedvr2.json"),
    include_str!("relay_vsr.json"),
    include_str!("rife.json"),
    include_str!("fgt.json"),
    include_str!("video_depth_anything.json"),
    include_str!("video_depth_anything_metric.json"),
    include_str!("transnet2.json"),
    include_str!("kandinsky_imagesr.json"),
    include_str!("moge3.json"),
    include_str!("moge2.json"),
    include_str!("depth_anything3.json"),
    include_str!("depth_anything3_video.json"),
    include_str!("ben2.json"),
    include_str!("birefnet.json"),
    include_str!("birefnet_matting.json"),
    include_str!("vitmatte.json"),
    include_str!("sam2_1.json"),
    include_str!("sam2_1_video.json"),
    include_str!("sam.json"),
    include_str!("sam3.json"),
    include_str!("sam3_1.json"),
    include_str!("sam3_1_video.json"),
    include_str!("rf_detr.json"),
    include_str!("yunet.json"),
    include_str!("git.json"),
    include_str!("git_vatex.json"),
    include_str!("videomae.json"),
    include_str!("cotracker3.json"),
    include_str!("rf_detr_track.json"),
    include_str!("anyline.json"),
    include_str!("lama.json"),
    include_str!("realesrgan.json"),
    include_str!("realesrgan_animevideov3.json"),
    include_str!("real_cugan.json"),
    include_str!("nafnet.json"),
    include_str!("nafnet_deblur.json"),
    include_str!("ddcolor.json"),
    include_str!("rtmw.json"),
    include_str!("dwpose.json"),
    include_str!("siglip2.json"),
    include_str!("siglip2_text.json"),
    include_str!("dinov2.json"),
    include_str!("videoprism.json"),
    include_str!("videoprism_text.json"),
    include_str!("stable_audio.json"),
    include_str!("zonos2.json"),
    include_str!("fish_drama3.json"),
    include_str!("qwen3_tts.json"),
    include_str!("qwen3_tts_voicedesign.json"),
    include_str!("zonos3.json"),
    include_str!("voxcpm2.json"),
    include_str!("irodori_tts.json"),
    include_str!("chatterbox.json"),
    include_str!("cosyvoice3.json"),
    include_str!("chatterbox_revoice.json"),
    include_str!("cosyvoice3_revoice.json"),
    include_str!("meanvc2.json"),
    include_str!("ace_step.json"),
    include_str!("yue2.json"),
    include_str!("minimax_music3.json"),
    include_str!("moss_soundeffect.json"),
    include_str!("qwen3_asr.json"),
    include_str!("cohere_asr2.json"),
    include_str!("moss_transcribe_diarize.json"),
    include_str!("bs_roformer.json"),
    include_str!("htdemucs.json"),
    include_str!("voice_isolator.json"),
    include_str!("sidon.json"),
    include_str!("beat_this.json"),
];

/// Definitions that an input names with `shared`, giving only what differs.
const SHARED: &str = include_str!("shared.json");

struct Registry {
    /// What `GET /v1/operations` returns.
    published: Value,
    operations: Vec<Operation>,
}

static REGISTRY: LazyLock<Registry> = LazyLock::new(|| {
    let sources: Vec<Value> = SOURCES
        .iter()
        .map(|source| serde_json::from_str(source).unwrap())
        .collect();
    let shared = serde_json::from_str(SHARED).unwrap();
    let operations: Vec<Value> = sources
        .iter()
        .map(|source| expand(source, &sources, &shared))
        .collect();
    Registry {
        operations: operations
            .iter()
            .map(|operation| {
                serde_json::from_value(operation.clone())
                    .unwrap_or_else(|e| panic!("{}: {e}", operation["kind"]))
            })
            .collect(),
        published: json!({"operations": operations}),
    }
});

fn kind(source: &Value) -> String {
    let text = |key: &str| source[key].as_str().unwrap();
    let model = model(text("family"), source["variant"].as_str());
    format!("{model}/{}", text("operation"))
}

/// The operation of a source, with what it shares with others in place.
fn expand(source: &Value, sources: &[Value], shared: &Value) -> Value {
    let mut operation = source.clone();
    let kind = kind(source);
    if let Some(other) = source["components"].as_str() {
        operation["components"] = sources
            .iter()
            .find(|source| self::kind(source) == other)
            .unwrap_or_else(|| panic!("{kind}: components of {other}"))["components"]
            .clone();
    }
    for (key, input) in operation["inputs"].as_object_mut().unwrap() {
        let input = input.as_object_mut().unwrap();
        let Some(name) = input.remove("shared") else {
            continue;
        };
        let definition = name
            .as_str()
            .and_then(|name| shared[name].as_object())
            .unwrap_or_else(|| panic!("{kind}: inputs.{key}: no shared {name}"));
        for (key, value) in definition {
            input.entry(key).or_insert_with(|| value.clone());
        }
    }
    operation["requestSchema"] = json!(crate::openapi::request_name(&kind));
    operation["kind"] = json!(kind);
    operation
}

/// `<family>[:<variant>]`, the kind without its operation.
pub fn model(family: &str, variant: Option<&str>) -> String {
    match variant {
        Some(variant) => format!("{family}:{variant}"),
        None => family.to_owned(),
    }
}

/// The body of `GET /v1/operations`.
pub fn published() -> &'static Value {
    &REGISTRY.published
}

pub fn operations() -> &'static [Operation] {
    &REGISTRY.operations
}

pub fn kinds() -> impl Iterator<Item = &'static str> {
    operations().iter().map(|operation| operation.kind.as_str())
}

pub fn lookup(kind: &str) -> Option<&'static Operation> {
    operations().iter().find(|operation| operation.kind == kind)
}

pub(super) fn error(code: Code, field: &str, reason: &str) -> Error {
    Error::new(code, format!("{field}: {reason}")).at(field)
}

pub(super) fn invalid(field: &str) -> Error {
    error(Code::InputInvalid, field, "invalid or missing value")
}

fn valid_relative(file: &str) -> bool {
    !file.contains([':', '\\', '\0'])
        && !file.is_empty()
        && file
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
        && Path::new(file)
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
}

/// `verify` skips the check against the file's record, which the job computes again.
fn model_file(
    value: &Value,
    field: &str,
    dirs: &[PathBuf],
    hosts: Option<&[String]>,
    verify: bool,
) -> Result<(), Error> {
    let file = value["file"]
        .as_str()
        .filter(|f| valid_relative(f) && !crate::models::reserved(f))
        .ok_or_else(|| invalid(&format!("{field}.file")))?;
    if let Some(hash) = value.get("sha256")
        && !hash
            .as_str()
            .is_some_and(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
    {
        return Err(invalid(&format!("{field}.sha256")));
    }
    if let Some(source) = value.get("url") {
        let url = source.as_str().and_then(|s| url::Url::parse(s).ok());
        let allowed = url.is_some_and(|u| {
            matches!(u.scheme(), "http" | "https")
                && u.host_str().is_some_and(|host| {
                    let hosts = hosts.unwrap_or_default();
                    hosts.is_empty() || hosts.iter().any(|h| h.eq_ignore_ascii_case(host))
                })
        });
        if !allowed {
            return Err(invalid(&format!("{field}.url")));
        }
    }
    let local = crate::models::find_model(dirs, file).map_err(|e| match e.kind() {
        std::io::ErrorKind::InvalidInput => invalid(&format!("{field}.file")),
        _ => error(Code::ModelUnavailable, field, &e.to_string()),
    })?;
    if local.is_none() && (value.get("url").is_none() || hosts.is_none()) {
        return Err(error(Code::ModelUnavailable, field, "model file not found"));
    }
    if let (false, Some(path), Some(expected)) = (verify, &local, value["sha256"].as_str())
        && let Ok(crate::models::Record::Current(digest)) = crate::models::read_record(path)
        && !digest.eq_ignore_ascii_case(expected)
    {
        return Err(error(Code::ModelUnavailable, field, "SHA-256 mismatch"));
    }
    Ok(())
}

fn known_keys(value: &Value, field: &str, known: &[&str]) -> Result<(), Error> {
    let fields = value.as_object().ok_or_else(|| invalid(field))?;
    match fields.keys().find(|key| !known.contains(&key.as_str())) {
        Some(key) => Err(error(
            Code::InputInvalid,
            &format!("{field}.{key}"),
            &format!("unknown key; takes {}", known.join(", ")),
        )),
        None => Ok(()),
    }
}

fn component_keys(
    value: &Value,
    definition: &definition::Component,
    field: &str,
) -> Result<(), Error> {
    let known: &[&str] = if definition.loras {
        &["file", "url", "sha256", "loras"]
    } else {
        &["file", "url", "sha256"]
    };
    known_keys(value, field, known)
}

fn component(
    value: &Value,
    definition: &definition::Component,
    field: &str,
    dirs: &[PathBuf],
    hosts: Option<&[String]>,
    verify: bool,
) -> Result<Value, Error> {
    let fields = value.as_object().ok_or_else(|| invalid(field))?;
    component_keys(value, definition, field)?;
    let mut normalized = if fields.contains_key("file") {
        let mut model = value.clone();
        model.as_object_mut().unwrap().remove("loras");
        model
    } else if let Some(key) = ["url", "sha256"]
        .into_iter()
        .find(|k| fields.contains_key(*k))
    {
        return Err(invalid(&format!("{field}.{key}")));
    } else {
        definition
            .default
            .as_ref()
            .map(|default| json!(default))
            .ok_or_else(|| invalid(&format!("{field}.file")))?
    };
    model_file(&normalized, field, dirs, hosts, verify)?;
    let default_loras = normalized.as_object_mut().unwrap().remove("loras");
    let Some(loras) = fields.get("loras").or(default_loras.as_ref()) else {
        return Ok(normalized);
    };
    let loras = loras
        .as_array()
        .ok_or_else(|| invalid(&format!("{field}.loras")))?;
    let mut adapters = Vec::new();
    for (i, lora) in loras.iter().enumerate() {
        let field = format!("{field}.loras[{i}]");
        known_keys(lora, &field, &["file", "url", "sha256", "strength"])?;
        model_file(lora, &field, dirs, hosts, verify)?;
        let strength = lora.get("strength").unwrap_or(&json!(1.0)).clone();
        if !strength.as_f64().is_some_and(|n| (n as f32).is_finite()) {
            return Err(invalid(&format!("{field}.strength")));
        }
        let mut lora = lora.clone();
        lora["strength"] = strength;
        adapters.push(lora);
    }
    if !adapters.is_empty() {
        normalized["loras"] = adapters.into();
    }
    Ok(normalized)
}

pub const FETCH: &str = "fetch";

fn output_formats(
    operation: &Operation,
    given: Option<Value>,
) -> Result<serde_json::Map<String, Value>, Error> {
    let mut given = match given {
        None => serde_json::Map::new(),
        Some(Value::Object(given)) => given,
        Some(_) => return Err(invalid("formats")),
    };
    let choices = operation.format_choices();
    let frame = given.remove("frame");
    let frames = given.remove("frames");
    if let Some(key) = given
        .keys()
        .find(|key| !choices.iter().any(|(name, _)| name == key))
    {
        return Err(invalid(&format!("formats.{key}")));
    }
    if given.len() > 1 {
        return Err(error(
            Code::InputInvalid,
            "formats",
            "takes one of its keys",
        ));
    }
    let (key, values) = given
        .keys()
        .next()
        .and_then(|key| choices.iter().find(|(name, _)| name == key))
        .or(choices.first())
        .unwrap();
    let value = match given.get(*key) {
        None => values[0],
        Some(value) => value
            .as_str()
            .filter(|value| values.contains(value))
            .ok_or_else(|| invalid(&format!("formats.{key}")))?,
    };
    let mut formats = serde_json::Map::new();
    formats.insert((*key).into(), json!(value));
    let takes_frame = *key == "image" && operation.takes_frame();
    match frame {
        Some(frame) if takes_frame && frame.is_i64() => {
            formats.insert("frame".into(), frame);
        }
        None if !takes_frame => {}
        _ => return Err(invalid("formats.frame")),
    }
    if let Some(frames) = frames {
        let valid = *key == "video"
            && frames
                .as_array()
                .is_some_and(|frames| !frames.is_empty() && frames.iter().all(Value::is_i64));
        if !valid {
            return Err(invalid("formats.frames"));
        }
        formats.insert("frames".into(), frames);
    }
    Ok(formats)
}

fn validate_fetch(
    body: &Value,
    model_dirs: &[PathBuf],
    hosts: Option<&[String]>,
) -> Result<Value, Error> {
    let fields = body.as_object().ok_or_else(|| invalid("body"))?;
    if let Some(key) = fields
        .keys()
        .find(|key| !matches!(key.as_str(), "kind" | "model" | "verify"))
    {
        return Err(invalid(key));
    }
    let verify = match body.get("verify") {
        None => false,
        Some(verify) => verify.as_bool().ok_or_else(|| invalid("verify"))?,
    };
    let model = body["model"].as_object().ok_or_else(|| invalid("model"))?;
    if let Some(key) = model
        .keys()
        .find(|key| !matches!(key.as_str(), "kind" | "components"))
    {
        return Err(invalid(&format!("model.{key}")));
    }
    let kind = model
        .get("kind")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("model.kind"))?;
    let operation =
        lookup(kind).ok_or_else(|| error(Code::Unsupported, "model.kind", "unregistered value"))?;
    let given = match model.get("components") {
        None => &serde_json::Map::new(),
        Some(components) => components
            .as_object()
            .ok_or_else(|| invalid("model.components"))?,
    };
    let definitions = &operation.components;
    if let Some(key) = given.keys().find(|key| !definitions.contains_key(*key)) {
        return Err(invalid(&format!("model.components.{key}")));
    }
    let mut components = serde_json::Map::new();
    for (key, definition) in definitions {
        let default = definition.default.as_ref().map(|default| json!(default));
        let Some(value) = given.get(key).or(default.as_ref()) else {
            continue;
        };
        let field = format!("model.components.{key}");
        components.insert(
            key.clone(),
            component(value, definition, &field, model_dirs, hosts, verify)?,
        );
    }
    Ok(json!({"kind": FETCH, "model": {"kind": kind, "components": components}, "verify": verify}))
}

pub fn validate(body: &Value, model_dirs: &[PathBuf]) -> Result<Value, Error> {
    validate_with_hosts(body, model_dirs, &[])
}

pub fn validate_with_hosts(
    body: &Value,
    model_dirs: &[PathBuf],
    download_hosts: &[String],
) -> Result<Value, Error> {
    validate_with(body, model_dirs, Some(download_hosts))
}

pub(crate) fn integral_numbers(value: Value) -> Value {
    match value {
        Value::Number(n) if n.is_f64() => n
            .as_f64()
            .filter(|f| f.fract() == 0.0 && (-(2f64.powi(63))..2f64.powi(63)).contains(f))
            .map_or(Value::Number(n), |f| json!(f as i64)),
        Value::Array(items) => Value::Array(items.into_iter().map(integral_numbers).collect()),
        Value::Object(fields) => Value::Object(
            fields
                .into_iter()
                .map(|(key, value)| (key, integral_numbers(value)))
                .collect(),
        ),
        value => value,
    }
}

/// `download_hosts` of `None` accepts only components already in `model_dirs`.
pub fn validate_with(
    body: &Value,
    model_dirs: &[PathBuf],
    download_hosts: Option<&[String]>,
) -> Result<Value, Error> {
    let kind = body["kind"].as_str().ok_or_else(|| invalid("kind"))?;
    if kind == FETCH {
        return validate_fetch(body, model_dirs, download_hosts);
    }
    let operation =
        lookup(kind).ok_or_else(|| error(Code::Unsupported, "kind", "unregistered value"))?;
    let mut body = integral_numbers(body.clone());
    let fields = body.as_object_mut().unwrap();
    if let Some(key) = fields
        .keys()
        .find(|key| !matches!(key.as_str(), "kind" | "components" | "inputs" | "formats"))
    {
        return Err(invalid(key));
    }
    fields.entry("components").or_insert_with(|| json!({}));
    let formats = output_formats(operation, fields.remove("formats"))?;
    let body = &body;
    let mut normalized = body.clone();
    normalized["components"] = components(operation, body, model_dirs, download_hosts)?.into();
    normalized["inputs"] = inputs(operation, body)?.into();
    let keys = &operation.require_one_of;
    if !keys.is_empty()
        && !keys
            .iter()
            .any(|key| normalized["inputs"].get(key).is_some())
    {
        return Err(error(
            Code::InputInvalid,
            &format!("inputs.{}", keys[0]),
            &format!("takes at least one of {}", keys.join(", ")),
        ));
    }
    super::rules::resolve_duration(operation, body, &mut normalized)?;
    super::rules::check(operation, &normalized)?;
    normalized["formats"] = formats.into();
    Ok(normalized)
}

/// The fields of `group`, all of them among the `known`.
fn given<'a, T>(
    body: &'a Value,
    group: &str,
    known: &BTreeMap<String, T>,
) -> Result<&'a Map<String, Value>, Error> {
    let fields = body[group].as_object().ok_or_else(|| invalid(group))?;
    match fields.keys().find(|key| !known.contains_key(*key)) {
        Some(key) => Err(invalid(&format!("{group}.{key}"))),
        None => Ok(fields),
    }
}

fn components(
    operation: &Operation,
    body: &Value,
    dirs: &[PathBuf],
    hosts: Option<&[String]>,
) -> Result<Map<String, Value>, Error> {
    let given = given(body, "components", &operation.components)?;
    let mut components = Map::new();
    for (key, definition) in &operation.components {
        let field = format!("components.{key}");
        let given = given.get(key);
        if super::rules::unused_component(&operation.family, key, body) {
            if let Some(value) = given {
                component_keys(value, definition, &field)?;
            }
            continue;
        }
        let default = definition.default.as_ref().map(|default| json!(default));
        if let Some(value) = given.or(default.as_ref()) {
            let component = component(value, definition, &field, dirs, hosts, false)?;
            components.insert(key.clone(), component);
        } else if definition.required {
            return Err(invalid(&field));
        }
    }
    Ok(components)
}

fn inputs(operation: &Operation, body: &Value) -> Result<Map<String, Value>, Error> {
    let given = given(body, "inputs", &operation.inputs)?;
    let mut inputs = Map::new();
    for (key, definition) in &operation.inputs {
        let value = match (given.get(key), &definition.default, &definition.kind) {
            (Some(value), ..) if definition.accepts(value) => value.clone(),
            (None, Some(default), _) => default.clone(),
            (None, None, InputType::Integer { min, max, .. }) if key == "seed" => {
                json!(fastrand::u64(*min as u64..=*max as u64))
            }
            (None, None, _) if !definition.required => continue,
            _ => return Err(invalid(&format!("inputs.{key}"))),
        };
        inputs.insert(key.clone(), value);
    }
    Ok(inputs)
}

/// The components of the package that audio.cpp opens for the request.
#[cfg(feature = "native")]
pub fn package_files(request: &Value) -> Option<&'static BTreeMap<String, definition::Component>> {
    operations()
        .iter()
        .filter(|o| {
            request["family"] == *o.family && request["variant"].as_str() == o.variant.as_deref()
        })
        .map(|operation| &operation.components)
        .find(|components| {
            components
                .get("model")
                .is_some_and(|model| model.package_file.is_some())
        })
}

#[test]
fn every_definition_is_registered_once() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/operations");
    let mut files: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .filter(|path| !path.ends_with("shared.json"))
        .map(|path| std::fs::read_to_string(path).unwrap())
        .collect();
    let mut sources = SOURCES.map(str::to_owned).to_vec();
    files.sort();
    sources.sort();
    assert!(
        files == sources,
        "a file of src/operations is not in SOURCES"
    );
    let kinds: std::collections::HashSet<_> = kinds().collect();
    assert_eq!(kinds.len(), SOURCES.len());
}

#[test]
fn every_shared_input_is_used() {
    let shared: Map<String, Value> = serde_json::from_str(SHARED).unwrap();
    for name in shared.keys() {
        let user = format!("\"shared\": \"{name}\"");
        assert!(
            SOURCES.iter().any(|source| source.contains(&user)),
            "{name}"
        );
    }
}

#[test]
fn an_input_equal_to_a_shared_one_names_it() {
    let shared: Map<String, Value> = serde_json::from_str(SHARED).unwrap();
    for source in SOURCES {
        let source: Value = serde_json::from_str(source).unwrap();
        for (key, input) in source["inputs"].as_object().unwrap() {
            for (name, definition) in &shared {
                let mut fields = definition.as_object().unwrap().iter();
                assert!(
                    !fields.all(|(field, value)| input.get(field) == Some(value)),
                    "{}: inputs.{key} repeats shared.json; use \"shared\": \"{name}\"",
                    kind(&source)
                );
            }
        }
    }
}

#[test]
fn operations_with_the_same_components_name_one_of_them() {
    let mut seen: Vec<(Value, String)> = Vec::new();
    for source in SOURCES {
        let mut source: Value = serde_json::from_str(source).unwrap();
        let kind = kind(&source);
        let components = source["components"].take();
        if components.is_string() {
            continue;
        }
        if let Some((_, other)) = seen.iter().find(|(seen, _)| *seen == components) {
            panic!("{kind}: the components of {other}; use \"components\": \"{other}\"");
        }
        seen.push((components, kind));
    }
}

#[test]
fn a_number_without_bounds_is_known_to_be_safe() {
    let safe = |operation: &Operation, key: &str| match key {
        // The engines take any finite scale.
        "cfgScale" => true,
        // `rules.rs` bounds the frames it gives.
        "duration" => operation.operation.starts_with("video."),
        // It only cuts the song.
        "maxDuration" => operation.family == "yue2",
        _ => false,
    };
    for operation in &REGISTRY.operations {
        for (key, input) in &operation.inputs {
            if let InputType::Number { min, max } = &input.kind {
                assert!(
                    (min.is_some() && max.is_some()) || safe(operation, key),
                    "{}: inputs.{key} needs a min and a max",
                    operation.kind
                );
            }
        }
    }
}

#[test]
fn a_required_text_of_speech_is_not_blank() {
    for operation in &REGISTRY.operations {
        for (key, input) in &operation.inputs {
            if let InputType::String {
                choices: None,
                non_blank,
            } = &input.kind
            {
                assert!(
                    operation.operation != "audio.speech" || !input.mandatory() || *non_blank,
                    "{}: inputs.{key} needs nonBlank",
                    operation.kind
                );
            }
        }
    }
}

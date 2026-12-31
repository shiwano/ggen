use crate::error::{Code, Error};
use serde_json::{Value, json};
use std::{
    ops::RangeInclusive,
    path::{Component, Path, PathBuf},
    sync::LazyLock,
};

static REGISTRY: LazyLock<Vec<Value>> = LazyLock::new(|| {
    [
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
    ]
    .iter()
    .map(|source| {
        let mut operation: Value = serde_json::from_str(source).unwrap();
        operation["kind"] = json!(format!(
            "{}/{}",
            model(&operation),
            operation["operation"].as_str().unwrap()
        ));
        operation["requestSchema"] = json!(crate::openapi::request_name(&operation));
        operation
    })
    .collect()
});

/// `<family>[:<variant>]`, the kind without its operation.
pub fn model(operation: &Value) -> String {
    let family = operation["family"].as_str().unwrap();
    match operation["variant"].as_str() {
        Some(variant) => format!("{family}:{variant}"),
        None => family.to_owned(),
    }
}

pub fn operations() -> Value {
    json!({"operations": &*REGISTRY})
}

pub fn kinds() -> impl Iterator<Item = &'static str> {
    REGISTRY
        .iter()
        .map(|operation| operation["kind"].as_str().unwrap())
}

pub fn lookup(kind: &str) -> Option<&'static Value> {
    REGISTRY.iter().find(|operation| operation["kind"] == kind)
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

fn component_keys(value: &Value, definition: &Value, field: &str) -> Result<(), Error> {
    let known: &[&str] = if definition["loras"] == true {
        &["file", "url", "sha256", "loras"]
    } else {
        &["file", "url", "sha256"]
    };
    known_keys(value, field, known)
}

fn component(
    value: &Value,
    definition: &Value,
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
            .get("default")
            .cloned()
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

pub const VIDEO_ITEMS: RangeInclusive<u64> = 0..=3;
pub const VIDEO_FPS: RangeInclusive<f64> = 1.0..=240.0;

pub fn format_choices(operation: &Value) -> Vec<(&'static str, &'static [&'static str])> {
    let video = takes_frame(operation);
    let outputs = |kind: &str| {
        operation["outputs"]
            .as_object()
            .unwrap()
            .values()
            .any(|output| output["type"] == kind)
    };
    let mut choices: Vec<(&str, &[&str])> = Vec::new();
    if video {
        choices.push(("video", &["webm"]));
        choices.push(("images", &["png"]));
    }
    if video || (outputs("image") && !outputs("raster") && !outputs("poses")) {
        choices.push(("image", &["png"]));
    }
    if outputs("raster") {
        choices.push(("raster", &["f32"]));
    }
    if outputs("audio") {
        choices.push(("audio", &["wav", "ogg"]));
    }
    if outputs("transcript") {
        choices.push(("transcript", &["json"]));
    }
    if outputs("beats") {
        choices.push(("beats", &["json"]));
    }
    if outputs("embedding") {
        choices.push(("embedding", &["json"]));
    }
    if outputs("detections") {
        choices.push(("detections", &["json"]));
    }
    if outputs("shots") {
        choices.push(("shots", &["json"]));
    }
    if outputs("tracks") && !video {
        choices.push(("tracks", &["json"]));
    }
    if outputs("poses") {
        choices.push(("poses", &["json"]));
    }
    if outputs("faces") {
        choices.push(("faces", &["json"]));
    }
    if outputs("caption") {
        choices.push(("caption", &["json"]));
    }
    if outputs("classes") {
        choices.push(("classes", &["json"]));
    }
    if outputs("trajectories") {
        choices.push(("trajectories", &["json"]));
    }
    choices
}

fn is_box(value: &Value) -> bool {
    value.as_object().is_some_and(|region| {
        region.len() == 4
            && ["x0", "y0", "x1", "y1"]
                .iter()
                .all(|key| region.get(*key).is_some_and(Value::is_u64))
    })
}

pub fn takes_frame(operation: &Value) -> bool {
    operation["operation"]
        .as_str()
        .unwrap()
        .starts_with("video.")
        && operation["outputs"]
            .as_object()
            .unwrap()
            .values()
            .any(|output| output["type"] == "image[]")
}

fn output_formats(
    operation: &Value,
    given: Option<Value>,
) -> Result<serde_json::Map<String, Value>, Error> {
    let mut given = match given {
        None => serde_json::Map::new(),
        Some(Value::Object(given)) => given,
        Some(_) => return Err(invalid("formats")),
    };
    let choices = format_choices(operation);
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
    let takes_frame = *key == "image" && takes_frame(operation);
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
    let definitions = operation["components"].as_object().unwrap();
    if let Some(key) = given.keys().find(|key| !definitions.contains_key(*key)) {
        return Err(invalid(&format!("model.components.{key}")));
    }
    let mut components = serde_json::Map::new();
    for (key, definition) in definitions {
        let Some(value) = given.get(key).or_else(|| definition.get("default")) else {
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
    let family = operation["family"].as_str().unwrap();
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
    for group in ["components", "inputs"] {
        let fields = body[group].as_object().ok_or_else(|| invalid(group))?;
        let schema = operation[group].as_object().unwrap();
        for key in fields.keys() {
            if !schema.contains_key(key) {
                return Err(invalid(&format!("{group}.{key}")));
            }
        }
        for (key, definition) in schema {
            let field = format!("{group}.{key}");
            if group == "components" && super::rules::unused_component(family, key, body) {
                if let Some(value) = fields.get(key) {
                    component_keys(value, definition, &field)?;
                }
                normalized[group].as_object_mut().unwrap().remove(key);
                continue;
            }
            let Some(value) = fields.get(key) else {
                if let Some(default) = definition.get("default") {
                    normalized[group][key] = if group == "components" {
                        component(
                            default,
                            definition,
                            &field,
                            model_dirs,
                            download_hosts,
                            false,
                        )?
                    } else {
                        default.clone()
                    };
                    continue;
                }
                if group == "inputs" && key == "seed" {
                    let range =
                        definition["min"].as_u64().unwrap()..=definition["max"].as_u64().unwrap();
                    normalized[group][key] = json!(fastrand::u64(range));
                    continue;
                }
                if definition["required"] == false {
                    continue;
                }
                return Err(invalid(&field));
            };
            if group == "components" {
                normalized[group][key] =
                    component(value, definition, &field, model_dirs, download_hosts, false)?;
                continue;
            }
            let valid = match definition["type"].as_str() {
                Some("image[]" | "audio[]") => value.as_array().is_some_and(|items| {
                    items.len() >= definition["minItems"].as_u64().unwrap() as usize
                        && items.len() <= definition["maxItems"].as_u64().unwrap() as usize
                        && items.iter().all(|item| item["upload"].as_str().is_some())
                }),
                Some("video[]") => value.as_array().is_some_and(|videos| {
                    videos.len()
                        >= definition["minItems"]
                            .as_u64()
                            .unwrap_or(*VIDEO_ITEMS.start()) as usize
                        && videos.len()
                            <= definition["maxItems"]
                                .as_u64()
                                .unwrap_or(*VIDEO_ITEMS.end())
                                as usize
                        && videos.iter().all(|v| {
                            (v["upload"].is_string() && v.as_object().is_some_and(|v| v.len() == 1))
                                || v["fps"]
                                    .as_f64()
                                    .is_some_and(|fps| VIDEO_FPS.contains(&fps))
                                    && v["frames"].as_array().is_some_and(|frames| {
                                        !frames.is_empty()
                                            && frames
                                                .iter()
                                                .all(|frame| frame["upload"].is_string())
                                    })
                                    && v.get("audio").is_none_or(|a| a["upload"].is_string())
                                    && v.as_object().is_some_and(|v| {
                                        v.keys().all(|key| {
                                            matches!(key.as_str(), "fps" | "frames" | "audio")
                                        })
                                    })
                        })
                }),
                Some("guideImage[]" | "guideAudio[]") => value.as_array().is_some_and(|guides| {
                    guides.iter().all(|v| {
                        v["frame"].as_i64().is_some_and(|i| i >= 0) && v["upload"].is_string()
                    })
                }),
                Some(kind @ ("take[]" | "reference[]")) => {
                    let text_required = kind == "take[]";
                    value.as_array().is_some_and(|items| {
                        definition["minItems"]
                            .as_u64()
                            .is_none_or(|min| items.len() >= min as usize)
                            && definition["maxItems"]
                                .as_u64()
                                .is_none_or(|max| items.len() <= max as usize)
                            && items.iter().all(|item| {
                                if definition["text"] == false && item.get("text").is_some() {
                                    return false;
                                }
                                let text = item.get("text").map_or(!text_required, |text| {
                                    text.as_str()
                                        .is_some_and(|s| !s.contains('\0') && !s.trim().is_empty())
                                });
                                text && item["audio"]["upload"].is_string()
                                    && item.as_object().is_some_and(|item| {
                                        item.keys()
                                            .all(|key| matches!(key.as_str(), "text" | "audio"))
                                    })
                            })
                    })
                }
                Some("integer[]") => value.as_array().is_some_and(|items| {
                    items.iter().all(|item| {
                        item.as_i64()
                            .is_some_and(|n| definition["min"].as_i64().is_none_or(|min| n >= min))
                    })
                }),
                Some("point[]") => value.as_array().is_some_and(|points| {
                    definition["minItems"]
                        .as_u64()
                        .is_none_or(|min| points.len() >= min as usize)
                        && definition["maxItems"]
                            .as_u64()
                            .is_none_or(|max| points.len() <= max as usize)
                        && points.iter().all(|point| {
                            point["x"].is_u64()
                                && point["y"].is_u64()
                                && point.get("foreground").is_none_or(|foreground| {
                                    definition["foreground"] != false && foreground.is_boolean()
                                })
                                && point.as_object().is_some_and(|point| {
                                    point
                                        .keys()
                                        .all(|key| matches!(key.as_str(), "x" | "y" | "foreground"))
                                })
                        })
                }),
                Some("box") => is_box(value),
                Some("box[]") => value.as_array().is_some_and(|boxes| {
                    definition["minItems"]
                        .as_u64()
                        .is_none_or(|min| boxes.len() >= min as usize)
                        && definition["maxItems"]
                            .as_u64()
                            .is_none_or(|max| boxes.len() <= max as usize)
                        && boxes.iter().all(is_box)
                }),
                Some("integer") => value.as_i64().is_some_and(|n| {
                    definition["min"].as_i64().is_none_or(|min| n >= min)
                        && definition["max"].as_i64().is_none_or(|max| n <= max)
                        && definition["multipleOf"].as_i64().is_none_or(|m| n % m == 0)
                }),
                Some("boolean") => value.is_boolean(),
                Some("number") => value.as_f64().is_some_and(|n| {
                    (n as f32).is_finite()
                        && definition["min"].as_f64().is_none_or(|min| n >= min)
                        && definition["max"].as_f64().is_none_or(|max| n <= max)
                }),
                Some("string") => {
                    value.as_str().is_some_and(|s| {
                        !s.contains('\0')
                            && (definition["nonBlank"] != true || !s.trim().is_empty())
                    }) && definition["enum"]
                        .as_array()
                        .is_none_or(|choices| choices.contains(value))
                }
                _ => false,
            };
            if !valid {
                return Err(invalid(&field));
            }
        }
    }
    if let Some(keys) = operation["requireOneOf"].as_array() {
        let keys: Vec<&str> = keys.iter().filter_map(Value::as_str).collect();
        if !keys
            .iter()
            .any(|key| normalized["inputs"].get(*key).is_some())
        {
            return Err(error(
                Code::InputInvalid,
                &format!("inputs.{}", keys[0]),
                &format!("takes at least one of {}", keys.join(", ")),
            ));
        }
    }
    super::rules::resolve_duration(operation, body, &mut normalized)?;
    super::rules::check(family, operation["variant"].as_str(), &normalized)?;
    normalized["formats"] = formats.into();
    Ok(normalized)
}

#[cfg(feature = "native")]
pub fn package_files(request: &Value) -> Option<&'static serde_json::Map<String, Value>> {
    REGISTRY.iter().find(|s| {
        s["family"] == request["family"]
            && s["variant"] == request["variant"]
            && s["components"]["model"]["packageFile"].is_string()
    })?["components"]
        .as_object()
}

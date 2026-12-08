use crate::error::{Code, Error};
use serde_json::{Value, json};
use std::{
    path::{Component, Path, PathBuf},
    sync::LazyLock,
};

static REGISTRY: LazyLock<Vec<Value>> = LazyLock::new(|| {
    [
        include_str!("krea2.json"),
        include_str!("minimax_h3.json"),
        include_str!("minimax_h3_ref2va.json"),
        include_str!("minimax_h3_image.json"),
        include_str!("qwen_image_2_1_generate.json"),
        include_str!("qwen_image_2_1.json"),
        include_str!("moss_image.json"),
        include_str!("flux3.json"),
        include_str!("flux3_edit.json"),
        include_str!("z_image.json"),
        include_str!("ideogram4.json"),
        include_str!("fibo2.json"),
        include_str!("fibo2_edit.json"),
        include_str!("anima.json"),
        include_str!("ltx2.json"),
        include_str!("seedvr2.json"),
        include_str!("relay_vsr.json"),
        include_str!("kandinsky_imagesr.json"),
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

fn model_file(
    value: &Value,
    field: &str,
    dirs: &[PathBuf],
    hosts: Option<&[String]>,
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
    let local =
        crate::models::find_model(dirs, file).map_err(|_| invalid(&format!("{field}.file")))?;
    if local.is_none() && (value.get("url").is_none() || hosts.is_none()) {
        return Err(error(Code::ModelUnavailable, field, "model file not found"));
    }
    if let (Some(path), Some(expected)) = (&local, value["sha256"].as_str())
        && let Ok(crate::models::Record::Current(digest)) = crate::models::read_record(path)
        && !digest.eq_ignore_ascii_case(expected)
    {
        return Err(error(Code::ModelUnavailable, field, "SHA-256 mismatch"));
    }
    Ok(())
}

fn component(
    value: &Value,
    definition: &Value,
    field: &str,
    dirs: &[PathBuf],
    hosts: Option<&[String]>,
) -> Result<Value, Error> {
    let fields = value.as_object().ok_or_else(|| invalid(field))?;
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
    model_file(&normalized, field, dirs, hosts)?;
    let Some(loras) = fields.get("loras") else {
        return Ok(normalized);
    };
    let loras = loras
        .as_array()
        .filter(|_| definition["loras"] == true)
        .ok_or_else(|| invalid(&format!("{field}.loras")))?;
    let mut adapters = Vec::new();
    for (i, lora) in loras.iter().enumerate() {
        let field = format!("{field}.loras[{i}]");
        if !lora.is_object() {
            return Err(invalid(&field));
        }
        model_file(lora, &field, dirs, hosts)?;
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

pub fn format_choices(operation: &Value) -> Vec<(&'static str, &'static [&'static str])> {
    let video = operation["operation"]
        .as_str()
        .unwrap()
        .starts_with("video.");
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
    if video || outputs("image") {
        choices.push(("image", &["png"]));
    }
    if outputs("audio") {
        choices.push(("audio", &["wav", "ogg"]));
    }
    choices
}

pub fn takes_frame(operation: &Value) -> bool {
    operation["operation"]
        .as_str()
        .unwrap()
        .starts_with("video.")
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
        Some(frame) if takes_frame && frame.as_i64().is_some_and(|n| n >= 0) => {
            formats.insert("frame".into(), frame);
        }
        None if !takes_frame => {}
        _ => return Err(invalid("formats.frame")),
    }
    Ok(formats)
}

pub fn families() -> Vec<&'static str> {
    let mut families = Vec::new();
    for operation in REGISTRY.iter() {
        let family = operation["family"].as_str().unwrap();
        if !families.contains(&family) {
            families.push(family);
        }
    }
    families
}

/// A component whose default differs from the default variant's is keyed `<variant>:<key>`.
pub fn fetch_components(family: &str) -> serde_json::Map<String, Value> {
    let mut operations: Vec<_> = REGISTRY
        .iter()
        .filter(|operation| operation["family"] == family)
        .collect();
    operations.sort_by_key(|operation| operation["variant"].is_string());
    let mut components = serde_json::Map::new();
    for operation in operations {
        for (key, definition) in operation["components"].as_object().unwrap() {
            let Some(default) = definition.get("default") else {
                continue;
            };
            let key = match (components.get(key), operation["variant"].as_str()) {
                (None, _) => key.clone(),
                (Some(first), Some(variant)) if first["default"] != *default => {
                    format!("{variant}:{key}")
                }
                _ => continue,
            };
            components.entry(key).or_insert_with(|| definition.clone());
        }
    }
    components
}

fn validate_fetch(
    body: &Value,
    model_dirs: &[PathBuf],
    hosts: Option<&[String]>,
) -> Result<Value, Error> {
    let fields = body.as_object().ok_or_else(|| invalid("body"))?;
    if let Some(key) = fields
        .keys()
        .find(|key| !matches!(key.as_str(), "kind" | "family" | "components"))
    {
        return Err(invalid(key));
    }
    let family = body["family"].as_str().ok_or_else(|| invalid("family"))?;
    if !families().contains(&family) {
        return Err(error(Code::Unsupported, "family", "unregistered value"));
    }
    let given = match body.get("components") {
        None => &serde_json::Map::new(),
        Some(components) => components
            .as_object()
            .ok_or_else(|| invalid("components"))?,
    };
    let definitions = fetch_components(family);
    if let Some(key) = given.keys().find(|key| !definitions.contains_key(*key)) {
        return Err(invalid(&format!("components.{key}")));
    }
    let mut components = serde_json::Map::new();
    for (key, definition) in &definitions {
        let field = format!("components.{key}");
        let value = given.get(key).unwrap_or(&definition["default"]);
        components.insert(
            key.clone(),
            component(value, definition, &field, model_dirs, hosts)?,
        );
    }
    Ok(json!({"kind": FETCH, "family": family, "components": components}))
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
    let mut body = body.clone();
    let fields = body.as_object_mut().unwrap();
    if let Some(key) = fields.keys().find(|key| {
        !matches!(
            key.as_str(),
            "kind" | "components" | "inputs" | "params" | "formats"
        )
    }) {
        return Err(invalid(key));
    }
    fields.entry("components").or_insert_with(|| json!({}));
    let formats = output_formats(operation, fields.remove("formats"))?;
    let body = &body;
    let mut normalized = body.clone();
    for group in ["components", "inputs", "params"] {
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
                normalized[group].as_object_mut().unwrap().remove(key);
                continue;
            }
            let Some(value) = fields.get(key) else {
                if let Some(default) = definition.get("default") {
                    if group == "components" {
                        model_file(default, &field, model_dirs, download_hosts)?;
                    }
                    normalized[group][key] = default.clone();
                    continue;
                }
                if group == "params" && key == "seed" {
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
                    component(value, definition, &field, model_dirs, download_hosts)?;
                continue;
            }
            let valid = match definition["type"].as_str() {
                Some("image[]" | "audio[]") => value.as_array().is_some_and(|items| {
                    items.len() >= definition["minItems"].as_u64().unwrap() as usize
                        && items.len() <= definition["maxItems"].as_u64().unwrap() as usize
                        && items.iter().all(|item| item["upload"].as_str().is_some())
                }),
                Some("video[]") => value.as_array().is_some_and(|videos| {
                    videos.len() >= definition["minItems"].as_u64().unwrap_or(0) as usize
                        && videos.len() <= definition["maxItems"].as_u64().unwrap_or(3) as usize
                        && videos.iter().all(|v| {
                            (v["upload"].is_string() && v.as_object().is_some_and(|v| v.len() == 1))
                                || (if definition["fps"] == "number" {
                                    v["fps"]
                                        .as_f64()
                                        .is_some_and(|fps| (1.0..=240.0).contains(&fps))
                                } else {
                                    v["fps"]
                                        .as_i64()
                                        .is_some_and(|fps| (1..=240).contains(&fps))
                                }) && v["frames"].as_array().is_some_and(|frames| {
                                    !frames.is_empty()
                                        && frames.iter().all(|frame| frame["upload"].is_string())
                                }) && v.get("audio").is_none_or(|a| a["upload"].is_string())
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

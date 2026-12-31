use ggen::error::Code;
use ggen::operations::{published, validate};
use serde_json::{Value, json};
use std::{fs, path::Path};

mod audio;
mod components;
mod image;
#[path = "../support/mod.rs"]
mod support;
mod video;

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
    for operation in published()["operations"].as_array().unwrap() {
        let body = sample(&operation["kind"]);
        assert!(body.get("components").is_none());
        assert_eq!(validate(&body, &[]).unwrap()["kind"], operation["kind"]);
    }
}

#[test]
fn request_schemas_agree_with_validation() {
    let dir = tempfile::tempdir().unwrap();
    let dirs = [dir.path().to_owned()];
    let schema = support::validator("JobRequest", false);
    let registry = published();
    let definitions = registry["operations"].as_array().unwrap();
    let validators: Vec<_> = definitions
        .iter()
        .map(|op| support::validator(op["requestSchema"].as_str().unwrap(), false))
        .collect();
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
        let matches = validators.iter().filter(|v| v.is_valid(&example)).count();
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
fn kind_selects_the_operation_and_rejects_unknown_keys() {
    let example = support::request("krea2-image-generate");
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
fn sampling_params_outside_the_engine_range_are_rejected() {
    let registry = published();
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
fn operations_of_a_variant_share_component_defaults() {
    let registry = published();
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

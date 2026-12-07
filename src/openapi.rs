use crate::error::Code;
use serde_json::{Map, Value, json};
use std::sync::LazyLock;

static DOCUMENT: LazyLock<Value> = LazyLock::new(|| {
    let mut document: Value = serde_json::from_str(include_str!("openapi_base.json")).unwrap();
    let schemas = document["components"]["schemas"].as_object_mut().unwrap();
    let mut requests = Vec::new();
    let mut mapping = Map::new();
    for operation in crate::operations::operations()["operations"]
        .as_array()
        .unwrap()
    {
        let name = request_name(operation);
        let reference = json!({"$ref": format!("#/components/schemas/{name}")});
        mapping.insert(
            operation["kind"].as_str().unwrap().into(),
            reference["$ref"].clone(),
        );
        requests.push(reference);
        schemas.insert(name, request(operation));
    }
    let fetch = json!({"$ref": "#/components/schemas/FetchRequest"});
    mapping.insert(crate::operations::FETCH.into(), fetch["$ref"].clone());
    requests.push(fetch);
    schemas.insert(
        "FetchRequest".into(),
        json!({
            "type": "object",
            "description": "Downloads the default components of a family, with any given here in their place, without generating.",
            "additionalProperties": false,
            "required": ["kind", "family"],
            "properties": {
                "kind": {"type": "string", "enum": [crate::operations::FETCH]},
                "family": {"type": "string", "enum": crate::operations::families()},
                "components": {
                    "type": "object",
                    "additionalProperties": {"$ref": "#/components/schemas/ComponentWithLoras"},
                },
            },
        }),
    );
    schemas.insert(
        "JobRequest".into(),
        json!({
            "oneOf": requests,
            "discriminator": {"propertyName": "kind", "mapping": mapping},
        }),
    );
    let session_output = session_output(schemas);
    schemas.extend(session_output);
    let codes: Vec<_> = Code::ALL.iter().map(|code| code.as_str()).collect();
    schemas.insert(
        "ErrorCode".into(),
        json!({"type": "string", "enum": codes, "description": Code::table()}),
    );
    document
});

fn session_output(schemas: &Map<String, Value>) -> Map<String, Value> {
    let file = json!({"type": "string", "description": "Absolute path of the output file."});
    let with_file = |schema: &mut Value| {
        let fields = schema["properties"].as_object_mut().unwrap();
        fields.remove("path");
        fields.insert("file".into(), file.clone());
        let required = schema["required"].as_array_mut().unwrap();
        required.retain(|name| name != "path");
        required.push(json!("file"));
    };
    let mut generated = Map::new();
    let mut variants = Vec::new();
    let mut mapping = Map::new();
    for (kind, reference) in schemas["JobOutput"]["discriminator"]["mapping"]
        .as_object()
        .unwrap()
    {
        let name = reference.as_str().unwrap().rsplit('/').next().unwrap();
        let mut schema = schemas[name].clone();
        if kind == "images" {
            let fields = schema["properties"].as_object_mut().unwrap();
            fields.remove("path");
            schema["required"]
                .as_array_mut()
                .unwrap()
                .retain(|name| name != "path");
            with_file(&mut schema["properties"]["items"]["items"]);
        } else {
            with_file(&mut schema);
        }
        let reference = format!("#/components/schemas/Session{name}");
        variants.push(json!({"$ref": reference}));
        mapping.insert(kind.clone(), json!(reference));
        generated.insert(format!("Session{name}"), schema);
    }
    generated.insert(
        "SessionOutput".into(),
        json!({
            "oneOf": variants,
            "discriminator": {"propertyName": "type", "mapping": mapping},
        }),
    );
    generated
}

pub fn openapi() -> &'static Value {
    &DOCUMENT
}

pub fn request_name(operation: &Value) -> String {
    let words = [&operation["family"], &operation["operation"]]
        .map(|s| s.as_str().unwrap().to_owned())
        .join("_");
    words
        .split(['_', '.'])
        .map(|word| {
            let mut chars = word.chars();
            chars
                .next()
                .unwrap()
                .to_uppercase()
                .chain(chars)
                .collect::<String>()
        })
        .collect::<String>()
        + "Request"
}

fn request(operation: &Value) -> Value {
    let mut properties = json!({
        "kind": {"type": "string", "enum": [&operation["kind"]]},
    });
    for group in ["components", "inputs", "params"] {
        let mut fields = Map::new();
        let mut required = Vec::new();
        for (key, definition) in operation[group].as_object().unwrap() {
            let mut schema = if group == "components" {
                let name = if definition["loras"] == true {
                    "ComponentWithLoras"
                } else {
                    "Component"
                };
                json!({"$ref": format!("#/components/schemas/{name}")})
            } else {
                field(definition)
            };
            if let Some(default) = definition.get("default") {
                schema["default"] = default.clone();
            } else if definition["required"] != false {
                required.push(key.clone());
            }
            fields.insert(key.clone(), schema);
        }
        properties[group] = json!({
            "type": "object",
            "additionalProperties": false,
            "required": required,
            "properties": fields,
        });
    }
    let mut formats = Map::new();
    for (key, values) in crate::operations::format_choices(operation) {
        formats.insert(
            key.into(),
            json!({"type": "string", "enum": values, "default": values[0]}),
        );
    }
    if formats.contains_key("video") && formats.contains_key("audio") {
        let video = formats["video"].clone();
        let audio = formats["audio"].clone();
        properties["formats"] = json!({
            "description": "Output formats. `audio` requires `video` set to `png`.",
            "oneOf": [
                {
                    "type": "object",
                    "additionalProperties": false,
                    "properties": {"video": video},
                },
                {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["video", "audio"],
                    "properties": {"video": {"type": "string", "const": "png"}, "audio": audio},
                },
            ],
        });
    } else if !formats.is_empty() {
        properties["formats"] = json!({
            "type": "object",
            "description": "Output formats.",
            "additionalProperties": false,
            "properties": formats,
        });
    }
    let outputs: Map<String, Value> = operation["outputs"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(name, output)| {
            let kind = match output["type"].as_str().unwrap() {
                "image[]" => "images",
                kind => kind,
            };
            let required = output["required"] != false;
            (name.clone(), json!({"type": kind, "required": required}))
        })
        .collect();
    let media_inputs: Vec<&String> = operation["inputs"]
        .as_object()
        .unwrap()
        .iter()
        .filter(|(_, definition)| {
            matches!(
                definition["type"].as_str().unwrap(),
                "image[]" | "audio[]" | "guideImage[]" | "guideAudio[]" | "video[]"
            )
        })
        .map(|(key, _)| key)
        .collect();
    let mut schema = json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["kind", "inputs", "params"],
        "properties": properties,
        "x-outputs": outputs,
        "x-media-inputs": media_inputs,
    });
    if formats.contains_key("video") {
        schema["x-frame-outputs"] = schema["x-outputs"].take();
        schema["x-outputs"] = json!({"video": {"type": "video", "required": true}});
    }
    schema
}

fn field(definition: &Value) -> Value {
    let media = json!({"$ref": "#/components/schemas/MediaRef"});
    let guide = json!({"$ref": "#/components/schemas/GuideMedia"});
    let mut schema = match definition["type"].as_str().unwrap() {
        "image[]" | "audio[]" => json!({"type": "array", "items": media}),
        "guideImage[]" | "guideAudio[]" => json!({"type": "array", "items": guide}),
        "video[]" => {
            let fps = definition["fps"].as_str().unwrap_or("integer");
            json!({
                "type": "array",
                "minItems": 0,
                "maxItems": 3,
                "items": {"oneOf": [
                    {
                        "$ref": "#/components/schemas/MediaRef",
                        "maxProperties": 1,
                        "description": "WebM file: VP8 or VP9 video, Vorbis audio or none.",
                    },
                    {
                        "type": "object",
                        "additionalProperties": false,
                        "required": ["fps", "frames"],
                        "properties": {
                            "fps": {"type": fps, "minimum": 1, "maximum": 240},
                            "frames": {"type": "array", "minItems": 1, "items": media},
                            "audio": media,
                        },
                    },
                ]},
            })
        }
        kind @ ("integer" | "number" | "boolean" | "string") => json!({"type": kind}),
        kind => panic!("unsupported type {kind}"),
    };
    for (from, to) in [
        ("min", "minimum"),
        ("max", "maximum"),
        ("multipleOf", "multipleOf"),
        ("minItems", "minItems"),
        ("maxItems", "maxItems"),
        ("enum", "enum"),
        ("description", "description"),
    ] {
        if let Some(value) = definition.get(from) {
            schema[to] = value.clone();
        }
    }
    if definition["nonBlank"] == true {
        schema["pattern"] = json!("\\S");
    }
    let fits_i32 = |bound: &str| {
        definition[bound]
            .as_i64()
            .is_some_and(|n| i32::try_from(n).is_ok())
    };
    if schema["type"] == "integer" && !(fits_i32("min") && fits_i32("max")) {
        schema["format"] = json!("int64");
    }
    schema
}

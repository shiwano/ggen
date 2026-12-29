use crate::error::Code;
use crate::operations::{VIDEO_FPS, VIDEO_ITEMS};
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
    let kinds: Vec<_> = mapping
        .keys()
        .filter(|k| *k != crate::operations::FETCH)
        .collect();
    schemas.insert(
        "FetchRequest".into(),
        json!({
            "type": "object",
            "description": "Downloads the components a kind loads, the defaults with any given in `model` in their place, without running the model.",
            "additionalProperties": false,
            "required": ["kind", "model"],
            "properties": {
                "kind": {"type": "string", "enum": [crate::operations::FETCH]},
                "model": {"$ref": "#/components/schemas/FetchModel"},
                "verify": {
                    "type": "boolean",
                    "default": false,
                    "description": "Computes the SHA-256 of each component with a `sha256` already in the model dirs instead of trusting its record.",
                },
            },
        }),
    );
    schemas.insert(
        "FetchModel".into(),
        json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["kind"],
            "properties": {
                "kind": {"type": "string", "enum": kinds},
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
    schemas.insert(
        "VideoInput".into(),
        json!({"oneOf": [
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
                    "fps": {"type": "number", "minimum": VIDEO_FPS.start(), "maximum": VIDEO_FPS.end()},
                    "frames": {"type": "array", "minItems": 1, "items": {"$ref": "#/components/schemas/MediaRef"}},
                    "audio": {"$ref": "#/components/schemas/MediaRef"},
                },
            },
        ]}),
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
    let words = [
        &operation["family"],
        &operation["variant"],
        &operation["operation"],
    ]
    .iter()
    .filter_map(|s| s.as_str())
    .collect::<Vec<_>>()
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
        if let Some(keys) = operation["requireOneOf"][group].as_array() {
            properties[group]["anyOf"] =
                keys.iter().map(|key| json!({"required": [key]})).collect();
        }
    }
    let choices = crate::operations::format_choices(operation);
    let takes_frame = crate::operations::takes_frame(operation);
    let variant = |(key, values): &(&str, &[&str]), required: bool| {
        let mut properties = json!({
            *key: {"type": "string", "enum": values, "default": values[0]},
        });
        let mut required: Vec<&str> = if required { vec![key] } else { Vec::new() };
        if *key == "image" && takes_frame {
            properties["frame"] = json!({
                "type": "integer",
                "description": "The 0-based frame to return. A negative one counts from the end: -1 is the last.",
            });
            required.push("frame");
        }
        if *key == "video" {
            properties["frames"] = json!({
                "type": "array",
                "minItems": 1,
                "uniqueItems": true,
                "items": {"type": "integer"},
                "description": "The 0-based frames to also return, as PNG and in this order. A negative one counts from the end: -1 is the last.",
            });
        }
        let mut schema = json!({
            "type": "object",
            "additionalProperties": false,
            "properties": properties,
        });
        if !required.is_empty() {
            schema["required"] = json!(required);
        }
        schema
    };
    properties["formats"] = if let [only] = &choices[..] {
        let mut schema = variant(only, false);
        schema["description"] = json!("Output formats.");
        schema
    } else {
        json!({
            "description": "Output formats: the key of one output, the first by default.",
            "oneOf": choices
                .iter()
                .enumerate()
                .map(|(i, choice)| variant(choice, i > 0))
                .collect::<Vec<_>>(),
        })
    };
    let output = |name: &str, output: &Value| {
        let kind = match output["type"].as_str().unwrap() {
            "image[]" => "images",
            kind => kind,
        };
        let required = output["required"] != false;
        (name.to_owned(), json!({"type": kind, "required": required}))
    };
    let raw = operation["outputs"].as_object().unwrap();
    let of_type = |kind: &str| -> Map<String, Value> {
        raw.iter()
            .filter(|(_, o)| o["type"] == kind)
            .map(|(name, o)| output(name, o))
            .collect()
    };
    // An operation with frames returns its tracks under every format.
    let with_tracks = |mut outputs: Map<String, Value>| {
        outputs.extend(of_type("tracks"));
        outputs
    };
    let (outputs, format_outputs): (Map<String, Value>, Vec<Value>) = if takes_frame {
        let mut with_frames = with_tracks(of_type("image[]"));
        with_frames.insert("video".into(), json!({"type": "video", "required": true}));
        let mut variants = vec![
            json!({"name": "VideoFrames", "key": "frames", "outputs": with_frames}),
            json!({"name": "Frames", "key": "images", "outputs": with_tracks(of_type("image[]"))}),
            json!({"name": "Frame", "key": "image",
                "outputs": with_tracks(Map::from_iter([("image".into(), json!({"type": "image", "required": true}))]))}),
        ];
        if choices.iter().any(|(key, _)| *key == "audio") {
            variants.push(json!({"name": "Audio", "key": "audio", "outputs": of_type("audio")}));
        }
        if choices.iter().any(|(key, _)| *key == "raster") {
            variants.push(json!({"name": "Raster", "key": "raster", "outputs": of_type("raster")}));
        }
        (
            with_tracks(Map::from_iter([(
                "video".into(),
                json!({"type": "video", "required": true}),
            )])),
            variants,
        )
    } else {
        (
            raw.iter().map(|(name, o)| output(name, o)).collect(),
            Vec::new(),
        )
    };
    let media_inputs: Vec<&String> = operation["inputs"]
        .as_object()
        .unwrap()
        .iter()
        .filter(|(_, definition)| {
            matches!(
                definition["type"].as_str().unwrap(),
                "image[]"
                    | "audio[]"
                    | "guideImage[]"
                    | "guideAudio[]"
                    | "video[]"
                    | "take[]"
                    | "reference[]"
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
    if !format_outputs.is_empty() {
        schema["x-format-outputs"] = json!(format_outputs);
    }
    schema
}

fn field(definition: &Value) -> Value {
    let media = json!({"$ref": "#/components/schemas/MediaRef"});
    let guide = json!({"$ref": "#/components/schemas/GuideMedia"});
    let mut schema = match definition["type"].as_str().unwrap() {
        "image[]" | "audio[]" => json!({"type": "array", "items": media}),
        "guideImage[]" | "guideAudio[]" => json!({"type": "array", "items": guide}),
        "take[]" => json!({"type": "array", "items": {"$ref": "#/components/schemas/Take"}}),
        "reference[]" => {
            let mut schema =
                json!({"type": "array", "items": {"$ref": "#/components/schemas/VoiceReference"}});
            if definition["text"] == false {
                schema["not"] = json!({"contains": {"required": ["text"]}});
            }
            schema
        }
        "integer[]" => {
            return json!({
                "type": "array",
                "items": {"type": "integer", "minimum": definition["min"]},
                "description": definition["description"],
            });
        }
        "point[]" => {
            let mut schema =
                json!({"type": "array", "items": {"$ref": "#/components/schemas/Point"}});
            if definition["foreground"] == false {
                schema["not"] = json!({"contains": {"required": ["foreground"]}});
            }
            schema
        }
        "box" => json!({"$ref": "#/components/schemas/Box"}),
        "box[]" => json!({"type": "array", "items": {"$ref": "#/components/schemas/Box"}}),
        "video[]" => json!({
            "type": "array",
            "minItems": VIDEO_ITEMS.start(),
            "maxItems": VIDEO_ITEMS.end(),
            "items": {"$ref": "#/components/schemas/VideoInput"},
        }),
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

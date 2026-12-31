use crate::error::Code;
use crate::operations::{Operation, OutputType, VIDEO_FPS};
use serde_json::{Map, Value, json};
use std::sync::LazyLock;

static DOCUMENT: LazyLock<Value> = LazyLock::new(|| {
    let mut document: Value = serde_json::from_str(include_str!("openapi_base.json")).unwrap();
    let schemas = document["components"]["schemas"].as_object_mut().unwrap();
    let mut requests = Vec::new();
    let mut fetch_models = Vec::new();
    let mut mapping = Map::new();
    for operation in crate::operations::operations() {
        let name = &operation.request_schema;
        let reference = json!({"$ref": format!("#/components/schemas/{name}")});
        mapping.insert(operation.kind.clone(), reference["$ref"].clone());
        requests.push(reference);
        let components = format!("#/components/schemas/{name}/properties/components");
        fetch_models.push(json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["kind"],
            "properties": {
                "kind": {"type": "string", "enum": [&operation.kind]},
                "components": {"$ref": components},
            },
        }));
        schemas.insert(name.clone(), request(operation));
    }
    let fetch = json!({"$ref": "#/components/schemas/FetchRequest"});
    mapping.insert(crate::operations::FETCH.into(), fetch["$ref"].clone());
    requests.push(fetch);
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
    schemas.insert("FetchModel".into(), json!({"oneOf": fetch_models}));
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

/// The name of the request schema of `kind`: its words in Pascal case, then `Request`.
pub(crate) fn request_name(kind: &str) -> String {
    kind.split(['_', '.', ':', '/'])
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

/// An object of `fields`: each a name, its schema, its default and whether it is mandatory.
fn group(fields: impl Iterator<Item = (String, Value, Option<Value>, bool)>) -> Value {
    let mut properties = Map::new();
    let mut required = Vec::new();
    for (key, mut schema, default, mandatory) in fields {
        if let Some(default) = default {
            schema["default"] = default;
        }
        if mandatory {
            required.push(key.clone());
        }
        properties.insert(key, schema);
    }
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": required,
        "properties": properties,
    })
}

fn request(operation: &Operation) -> Value {
    let components = operation.components.iter().map(|(key, component)| {
        let name = if component.loras {
            "ComponentWithLoras"
        } else {
            "Component"
        };
        let schema = json!({"$ref": format!("#/components/schemas/{name}")});
        let default = component.default.as_ref().map(|default| json!(default));
        (key.clone(), schema, default, component.mandatory())
    });
    let inputs = operation.inputs.iter().map(|(key, input)| {
        (
            key.clone(),
            input.schema(),
            input.default.clone(),
            input.mandatory(),
        )
    });
    let mut properties = json!({
        "kind": {"type": "string", "enum": [&operation.kind]},
        "components": group(components),
        "inputs": group(inputs),
    });
    let keys = &operation.require_one_of;
    if !keys.is_empty() {
        properties["inputs"]["anyOf"] = keys.iter().map(|key| json!({"required": [key]})).collect();
    }
    let choices = operation.format_choices();
    let takes_frame = operation.takes_frame();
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
    let describe = |name: &str, output: &crate::operations::Output| {
        let kind = match output.kind {
            OutputType::Images => "images",
            kind => kind.as_str(),
        };
        let described = json!({"type": kind, "required": output.required});
        (name.to_owned(), described)
    };
    let raw = &operation.outputs;
    let of_type = |kind: OutputType| -> Map<String, Value> {
        raw.iter()
            .filter(|(_, output)| output.kind == kind)
            .map(|(name, output)| describe(name, output))
            .collect()
    };
    // An operation with frames returns its tracks under every format.
    let with_tracks = |mut outputs: Map<String, Value>| {
        outputs.extend(of_type(OutputType::Tracks));
        outputs
    };
    let (outputs, format_outputs): (Map<String, Value>, Vec<Value>) = if takes_frame {
        let mut with_frames = with_tracks(of_type(OutputType::Images));
        with_frames.insert("video".into(), json!({"type": "video", "required": true}));
        let mut variants = vec![
            json!({"name": "VideoFrames", "key": "frames", "outputs": with_frames}),
            json!({"name": "Frames", "key": "images", "outputs": with_tracks(of_type(OutputType::Images))}),
            json!({"name": "Frame", "key": "image",
                "outputs": with_tracks(Map::from_iter([("image".into(), json!({"type": "image", "required": true}))]))}),
        ];
        if choices.iter().any(|(key, _)| *key == "audio") {
            variants.push(
                json!({"name": "Audio", "key": "audio", "outputs": of_type(OutputType::Audio)}),
            );
        }
        if choices.iter().any(|(key, _)| *key == "raster") {
            variants.push(
                json!({"name": "Raster", "key": "raster", "outputs": of_type(OutputType::Raster)}),
            );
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
            raw.iter()
                .map(|(name, output)| describe(name, output))
                .collect(),
            Vec::new(),
        )
    };
    let media_inputs: Vec<&String> = operation
        .inputs
        .iter()
        .filter(|(_, input)| input.is_media())
        .map(|(key, _)| key)
        .collect();
    let mut schema = json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["kind", "inputs"],
        "properties": properties,
        "x-outputs": outputs,
        "x-media-inputs": media_inputs,
    });
    if !format_outputs.is_empty() {
        schema["x-format-outputs"] = json!(format_outputs);
    }
    schema
}

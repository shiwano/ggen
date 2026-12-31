//! Generates `src/kinds.rs` from `openapi.json` with `UPDATE_KINDS=1`, and otherwise checks it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::Value;

/// The schemas generated as types besides the job requests and the outputs: the schema, its type, and
/// whether a request sends it.
const SCHEMA_TYPES: [(&str, &str, bool); 11] = [
    ("Health", "Health", false),
    ("HealthDevice", "HealthDevice", false),
    ("LoadedSession", "LoadedSession", false),
    ("LogRecord", "LogRecord", false),
    ("MediaRef", "Media", true),
    ("GuideMedia", "GuideMedia", true),
    ("VideoInput", "VideoInput", true),
    ("Take", "Take", true),
    ("VoiceReference", "VoiceReference", true),
    ("Point", "Point", true),
    ("Box", "BoundingBox", true),
];

/// The types of the objects inside an output's metadata.
const OBJECT_TYPES: [(&str, &str); 1] = [("Video.audio", "AudioTrack")];

const FIELD_NAMES: [(&str, &str); 1] = [("box", "bounding_box")];

/// Docs in place of the descriptions of the schemas.
const DOCS: [(&str, &str); 25] = [
    ("Health", "The state of the server."),
    (
        "Health.device",
        "The `index` of the device in `devices` that runs jobs.",
    ),
    ("Health.loaded", "The loaded model, if any."),
    (
        "HealthDevice",
        "A device of the session's backend. Memory is in bytes.",
    ),
    ("LoadedSession", "The model configuration a session holds."),
    (
        "LoadedSession.variant",
        "`None` for the family's default variant.",
    ),
    (
        "MediaRef",
        "An input file: `path` in a request. The request of a result has `upload`, the uploaded \
         content the session ran with, in its place.",
    ),
    ("GuideMedia", "An input file placed at a frame."),
    (
        "VideoInput",
        "A WebM file, or frames with their frame rate and an optional audio track.",
    ),
    ("Take", "An earlier take: its text and its audio."),
    (
        "VoiceReference",
        "A voice sample: its audio and what it says.",
    ),
    (
        "Transcript.language",
        "The language's code, `None` when no speech was heard.",
    ),
    (
        "TranscriptSpan",
        "A part of a transcript, timed in seconds from the start of the audio.",
    ),
    (
        "TranscriptSpan.speaker",
        "The speaker's label, `None` when the family does not tell speakers apart.",
    ),
    ("Point", "A pixel in the image."),
    (
        "Point.foreground",
        "Whether the pixel belongs to the subject; `None` is `true`.",
    ),
    ("Box", "The region [x0, x1) × [y0, y1) in the image."),
    ("Detection", "An object found in an image."),
    ("ObjectTrack.id", "The number of the object, from 1."),
    ("Image", "A PNG image."),
    ("Audio", "A WAV or Ogg Vorbis file."),
    ("Video", "A WebM file of `count` frames."),
    ("Video.audio", "The audio track, if any."),
    ("AudioTrack", "The audio track of a [`Video`]."),
    (
        "RasterFormat",
        "A raster output format: little-endian float32 values.",
    ),
];

const FIELD_TYPES: [(&str, &str); 7] = [
    ("Health.backend", "Backend"),
    ("Health.device", "u32"),
    ("HealthDevice.index", "u32"),
    ("HealthDevice.memoryFree", "u64"),
    ("HealthDevice.memoryTotal", "u64"),
    ("MediaRef.path", "PathBuf"),
    ("GuideMedia.path", "PathBuf"),
];

/// The enums that kinds share, each with an input that has its values. Another enum is named after
/// its kind and input.
const SHARED_ENUMS: [(&str, &str, &str, &str); 2] = [
    (
        "Sampler",
        "A sampling method.",
        "Krea2ImageGenerateRequest",
        "sampler",
    ),
    (
        "Scheduler",
        "A noise schedule.",
        "Krea2ImageGenerateRequest",
        "scheduler",
    ),
];

/// The variants of a `oneOf` generated as an enum, by schema and branch.
const VARIANTS: [(&str, usize, &str); 2] = [("VideoInput", 0, "File"), ("VideoInput", 1, "Frames")];

/// The properties of an output that `File` holds.
const FILE_FIELDS: [&str; 6] = ["name", "type", "mediaType", "size", "sha256", "file"];

struct Spec {
    schemas: Value,
    types: Vec<SchemaType>,
    outputs: BTreeMap<String, OutputType>,
}

struct SchemaType {
    schema: String,
    name: String,
    request: bool,
    /// The output that this is the contents of.
    output: Option<String>,
}

struct OutputType {
    name: String,
    schema: String,
    shape: Shape,
}

#[derive(PartialEq)]
enum Shape {
    Content,
    Metadata,
    Images,
}

impl Spec {
    fn new(schemas: Value) -> Self {
        let mut spec = Self {
            types: SCHEMA_TYPES
                .iter()
                .map(|(schema, name, request)| SchemaType {
                    schema: (*schema).into(),
                    name: (*name).into(),
                    request: *request,
                    output: None,
                })
                .collect(),
            outputs: BTreeMap::new(),
            schemas,
        };
        let mapping = spec.schemas["SessionOutput"]["discriminator"]["mapping"].clone();
        for (kind, r) in sorted(&mapping) {
            let schema = ref_name(r.as_str().unwrap());
            let name = schema
                .strip_prefix("Session")
                .and_then(|s| s.strip_suffix("Output"))
                .unwrap();
            let props = &spec.schemas[schema]["properties"];
            let shape = if props["items"].is_object() {
                Shape::Images
            } else if props["mediaType"]["enum"] == serde_json::json!(["application/json"]) {
                Shape::Content
            } else {
                Shape::Metadata
            };
            if shape == Shape::Content {
                spec.refer(&spec.schemas[name].clone());
                spec.types.push(SchemaType {
                    schema: name.into(),
                    name: format!("{name}Content"),
                    request: false,
                    output: Some(name.into()),
                });
            } else {
                spec.refer(&spec.schemas[schema].clone());
            }
            spec.outputs.insert(
                kind.clone(),
                OutputType {
                    name: name.into(),
                    schema: schema.into(),
                    shape,
                },
            );
        }
        spec
    }

    /// Adds the object schemas that `s` refers to, each after those it refers to itself.
    fn refer(&mut self, s: &Value) {
        match s {
            Value::Object(props) => {
                for (key, value) in props {
                    match value.as_str().map(ref_name) {
                        Some(schema) if key == "$ref" => {
                            if self.type_name(schema).is_some() {
                                continue;
                            }
                            let target = self.schemas[schema].clone();
                            self.refer(&target);
                            if target["properties"].is_object() {
                                self.types.push(SchemaType {
                                    schema: schema.into(),
                                    name: schema.into(),
                                    request: false,
                                    output: None,
                                });
                            }
                        }
                        _ => self.refer(value),
                    }
                }
            }
            Value::Array(items) => items.iter().for_each(|item| self.refer(item)),
            _ => {}
        }
    }

    fn type_name(&self, schema: &str) -> Option<&str> {
        let t = self.types.iter().find(|t| t.schema == schema)?;
        Some(&t.name)
    }
}

fn lookup<T: Copy>(table: &[(&str, T)], key: &str) -> Option<T> {
    table.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

#[test]
fn kinds_match_openapi() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = crate_dir.join("../..");
    let mut api: Value =
        serde_json::from_slice(&std::fs::read(root.join("openapi.json")).unwrap()).unwrap();
    let spec = Spec::new(api["components"]["schemas"].take());
    for (path, source) in [
        ("src/kinds.rs", generate(&spec)),
        ("tests/support/outputs.rs", generate_support(&spec)),
    ] {
        let source = format(&source, &root);
        let file = crate_dir.join(path);
        if std::env::var_os("UPDATE_KINDS").is_some() {
            std::fs::write(&file, &source).unwrap();
        }
        let committed = std::fs::read_to_string(&file).unwrap_or_default();
        assert!(committed == source, "{path} is stale; run `make openapi`");
    }
}

fn format(source: &str, root: &Path) -> String {
    let mut rustfmt = Command::new("rustfmt")
        .args(["--edition", "2024", "--emit", "stdout", "--config-path"])
        .arg(root.join("rustfmt.toml"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("rustfmt");
    rustfmt
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let output = rustfmt.wait_with_output().unwrap();
    assert!(output.status.success(), "rustfmt failed on:\n{source}");
    String::from_utf8(output.stdout).unwrap()
}

fn generate(spec: &Spec) -> String {
    let schemas = &spec.schemas;
    let mut b = String::from(
        "// Code generated from openapi.json by tests/kinds.rs. DO NOT EDIT.\n\n\
         use std::io;\nuse std::ops::Deref;\nuse std::path::PathBuf;\n\n\
         use serde::{Deserialize, Serialize};\nuse serde_json::Value;\n\n\
         use crate::binary::Backend;\n\
         use crate::error::Result;\n\
         use crate::outputs::{\n    File, FromOutput, Images, Metadata, RawResult, read_json, take, take_optional,\n};\n\
         use crate::request::{\n    Component, ComponentWithLoras, Request, VideoFormats, decode_request, encode, is_default, sealed,\n};\n\n",
    );

    let codes: Vec<&str> = schemas["ErrorCode"]["enum"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .chain(["BINARY_UNAVAILABLE", "PROCESS_EXITED"])
        .collect();
    b += "/// The kind of an [`Error`](crate::Error): one of the server's error codes, \
          [`Code::BinaryUnavailable`] or [`Code::ProcessExited`].\n\
          #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\n#[non_exhaustive]\npub enum Code {\n";
    for code in &codes {
        writeln!(b, "{},", pascal(&code.to_lowercase(), '_')).unwrap();
    }
    b += "}\n\nimpl Code {\npub fn as_str(self) -> &'static str {\nmatch self {\n";
    for code in &codes {
        writeln!(
            b,
            "Code::{} => {code:?},",
            pascal(&code.to_lowercase(), '_')
        )
        .unwrap();
    }
    b += "}\n}\n\n/// The code of `name`, [`Code::Internal`] for one this crate does not know.\n\
          pub(crate) fn parse(name: &str) -> Code {\nmatch name {\n";
    for code in &codes {
        writeln!(
            b,
            "{code:?} => Code::{},",
            pascal(&code.to_lowercase(), '_')
        )
        .unwrap();
    }
    b += "_ => Code::Internal,\n}\n}\n}\n";

    let mut not_eq = vec![];
    for t in &spec.types {
        write_schema_type(&mut b, spec, t, &mut not_eq);
    }
    write_outputs(&mut b, spec);

    let mapping = schemas["JobRequest"]["discriminator"]["mapping"]
        .as_object()
        .unwrap();
    let kinds: BTreeMap<&str, &str> = mapping
        .iter()
        .filter(|(kind, _)| *kind != "fetch")
        .map(|(kind, r)| (kind.as_str(), ref_name(r.as_str().unwrap())))
        .collect();

    write_formats(&mut b, schemas, &kinds);

    b += "\n/// The input keys of `kind` that hold files.\n\
          pub(crate) fn media_inputs(kind: &str) -> &'static [&'static str] {\nmatch kind {\n";
    for (kind, schema) in &kinds {
        let keys: Vec<String> = schemas[schema]["x-media-inputs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|k| format!("{k}"))
            .collect();
        if !keys.is_empty() {
            writeln!(b, "{kind:?} => &[{}],", keys.join(", ")).unwrap();
        }
    }
    b += "_ => &[],\n}\n}\n";
    write_nested_media(&mut b, schemas, &kinds);

    for (name, doc, schema, key) in SHARED_ENUMS {
        let values = &schemas[schema]["properties"]["inputs"]["properties"][key]["enum"];
        write_enum(&mut b, name, doc, values);
    }

    for (kind, schema) in &kinds {
        write_kind(
            &mut b,
            spec,
            kind,
            schema.strip_suffix("Request").unwrap(),
            &schemas[schema],
        );
    }
    b
}

fn write_kind(b: &mut String, spec: &Spec, kind: &str, name: &str, s: &Value) {
    let props = &s["properties"];
    let formats = match &props["formats"] {
        Value::Null => None,
        f if f["oneOf"].is_array() => Some(video_formats(kind, f)),
        f => {
            let (key, _) = single_format(kind, f);
            Some(format!("{}Formats", pascal(key, '_')))
        }
    };
    writeln!(
        b,
        "\n/// A request of `{kind}`.\n\
         #[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]\n\
         pub struct {name} {{\npub inputs: {name}Inputs,"
    )
    .unwrap();
    if let Some(formats) = formats {
        writeln!(
            b,
            "#[serde(default, skip_serializing_if = \"is_default\")]\npub formats: {formats},"
        )
        .unwrap();
    }
    writeln!(
        b,
        "#[serde(default, skip_serializing_if = \"is_default\")]\npub components: {name}Components,\n}}"
    )
    .unwrap();

    write_fields(
        b,
        spec,
        &format!("{name}Inputs"),
        &format!("The inputs of `{kind}`; `None` takes the default."),
        &props["inputs"],
    );
    for (key, input) in sorted(&props["inputs"]["properties"]) {
        if input["enum"].is_array() && shared_enum(spec, key, &input["enum"]).is_none() {
            write_enum(
                b,
                &format!("{name}{}", pascal(key, '_')),
                &format!("The `{key}` of [`{name}Inputs`]."),
                &input["enum"],
            );
        }
    }

    writeln!(
        b,
        "\n/// The components of `{kind}`; `None` takes the default.\n\
         #[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]\npub struct {name}Components {{"
    )
    .unwrap();
    for (key, component) in sorted(&props["components"]["properties"]) {
        let r = ref_name(component["$ref"].as_str().unwrap());
        assert!(
            r == "Component" || r == "ComponentWithLoras",
            "{kind}: components.{key}: unexpected {r}"
        );
        write_field(
            b,
            key,
            &format!("Option<{r}>"),
            "skip_serializing_if = \"Option::is_none\"",
            "pub ",
        );
    }
    b.push_str("}\n");

    let mut sources = vec![("Video", s["x-outputs"].as_object().unwrap())];
    for f in s["x-format-outputs"].as_array().into_iter().flatten() {
        let variant = f["name"].as_str().unwrap();
        let expected = match variant {
            "VideoFrames" => "frames",
            "Frames" => "images",
            "Frame" => "image",
            "Audio" => "audio",
            "Raster" => "raster",
            _ => panic!("{kind}: unknown format outputs {variant}"),
        };
        assert!(
            f["key"].as_str() == Some(expected),
            "{kind}: format outputs {variant}: unexpected key"
        );
        sources.push((variant, f["outputs"].as_object().unwrap()));
    }
    let results = sources.len();
    let by_format = results > 1;
    let mut outputs: BTreeMap<&str, (&str, bool, Vec<String>)> = BTreeMap::new();
    for (variant, source) in sources {
        for (key, o) in source {
            let t = &*spec.outputs[o["type"].as_str().unwrap()].name;
            let output = outputs.entry(key).or_insert((t, true, vec![]));
            assert!(output.0 == t, "{kind}: output {key} of two types");
            output.1 &= o["required"] == true;
            let when = if o["required"] == true { "" } else { " if any" };
            output.2.push(format!("[`VideoFormats::{variant}`]{when}"));
        }
    }
    for (_, required, variants) in outputs.values_mut() {
        if variants.len() == results {
            variants.clear();
        } else {
            *required = false;
        }
    }
    write!(b, "\n/// The result of `{kind}`.").unwrap();
    if by_format {
        b.push_str(" It has the outputs of its [`VideoFormats`].");
    }
    writeln!(b, "\n#[derive(Clone, Debug)]\npub struct {name}Result {{").unwrap();
    for (key, (t, required, variants)) in &outputs {
        if !variants.is_empty() {
            writeln!(b, "/// With {}.", variants.join(" or ")).unwrap();
        }
        let t = if *required {
            t.to_string()
        } else {
            format!("Option<{t}>")
        };
        writeln!(b, "pub {}: {t},", snake(key)).unwrap();
    }
    writeln!(
        b,
        "/// The request as run, with defaults and the seed filled in.\npub request: {name},\n}}\n\n\
         impl sealed::Sealed for {name} {{}}\n\n\
         impl Request for {name} {{\ntype Result = {name}Result;\n\n\
         fn encode(&self) -> Result<Value> {{\nencode({kind:?}, self)\n}}\n\n\
         fn decode(mut result: RawResult) -> Result<{name}Result> {{\nOk({name}Result {{"
    )
    .unwrap();
    for (key, (_, required, _)) in &outputs {
        let take = if *required { "take" } else { "take_optional" };
        writeln!(b, "{}: {take}(&mut result.outputs, {key:?})?,", snake(key)).unwrap();
    }
    b.push_str("request: decode_request(result.request)?,\n})\n}\n}\n");
}

/// `VideoFormats` after checking that the `oneOf` of `formats` is its JSON, `audio` and
/// `raster` only where the operation has them.
fn video_formats(kind: &str, f: &Value) -> String {
    let shapes: Vec<(Vec<&str>, Vec<&str>)> = f["oneOf"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            let props = v["properties"].as_object().unwrap();
            let required = v["required"]
                .as_array()
                .map(|r| r.iter().map(|k| k.as_str().unwrap()).collect())
                .unwrap_or_default();
            (props.keys().map(String::as_str).collect(), required)
        })
        .collect();
    let mut expected: Vec<(Vec<&str>, Vec<&str>)> = vec![
        (vec!["frames", "video"], vec![]),
        (vec!["images"], vec!["images"]),
        (vec!["frame", "image"], vec!["image", "frame"]),
    ];
    let mut values = vec![
        ("video", serde_json::json!(["webm"])),
        ("images", serde_json::json!(["png"])),
        ("image", serde_json::json!(["png"])),
    ];
    for (key, choices) in [
        ("audio", serde_json::json!(["wav", "ogg"])),
        ("raster", serde_json::json!(["f32"])),
    ] {
        if shapes.iter().any(|(keys, _)| keys == &[key]) {
            expected.push((vec![key], vec![key]));
            values.push((key, choices));
        }
    }
    assert!(
        shapes == expected,
        "{kind}: formats {shapes:?} differ from VideoFormats"
    );
    for (i, (key, choices)) in values.iter().enumerate() {
        assert!(
            f["oneOf"][i]["properties"][key]["enum"] == *choices,
            "{kind}: formats values differ from VideoFormats"
        );
    }
    "VideoFormats".into()
}

fn single_format<'a>(kind: &str, formats: &'a Value) -> (&'a str, &'a Value) {
    let props = formats["properties"].as_object().unwrap();
    assert!(props.len() == 1, "{kind}: unsupported formats");
    let (key, s) = props.iter().next().unwrap();
    (key, s)
}

/// The types of the formats with one key: `<Key>Formats`, and `<Key>Format` of its values.
fn write_formats(b: &mut String, schemas: &Value, kinds: &BTreeMap<&str, &str>) {
    let mut keys = BTreeMap::new();
    for (kind, schema) in kinds {
        let formats = &schemas[schema]["properties"]["formats"];
        if formats["properties"].is_object() {
            let (key, s) = single_format(kind, formats);
            let old = keys.insert(key, s);
            assert!(
                old.is_none_or(|o| o["enum"] == s["enum"] && o["default"] == s["default"]),
                "{kind}: two schemas of formats.{key}"
            );
        }
    }
    for (key, s) in keys {
        let (name, a) = (pascal(key, '_'), article(key));
        let doc = lookup(&DOCS, &format!("{name}Format")).map_or_else(
            || format!("{} {key} output format.", pascal(a, '_')),
            str::to_owned,
        );
        writeln!(
            b,
            "\n/// {doc}\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]\n\
             #[serde(rename_all = \"lowercase\")]\npub enum {name}Format {{"
        )
        .unwrap();
        for value in s["enum"].as_array().unwrap() {
            writeln!(b, "{},", pascal(value.as_str().unwrap(), '_')).unwrap();
        }
        let default = s["default"].as_str().unwrap();
        writeln!(
            b,
            "}}\n\n/// The formats of {a} {key} output. `None` is `{default}`.\n\
             #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n\
             pub struct {name}Formats {{\n\
             #[serde(default, skip_serializing_if = \"Option::is_none\")]\n\
             pub {}: Option<{name}Format>,\n}}",
            snake(key)
        )
        .unwrap();
    }
}

/// The keys inside a media input that hold files too.
fn write_nested_media(b: &mut String, schemas: &Value, kinds: &BTreeMap<&str, &str>) {
    fn collect<'a>(schemas: &'a Value, s: &'a Value, keys: &mut BTreeSet<&'a str>) {
        for (key, property) in sorted(&s["properties"]) {
            if [property, &property["items"]]
                .iter()
                .any(|p| p["$ref"].as_str().map(ref_name) == Some("MediaRef"))
            {
                keys.insert(key);
            }
        }
        let branches = s["oneOf"].as_array().into_iter().flatten();
        for s in branches.chain([&s["items"]]).filter(|s| s.is_object()) {
            collect(schemas, s, keys);
        }
        if let Some(r) = s["$ref"].as_str() {
            collect(schemas, &schemas[ref_name(r)], keys);
        }
    }
    let mut keys = BTreeSet::new();
    for schema in kinds.values() {
        for key in schemas[schema]["x-media-inputs"].as_array().unwrap() {
            let inputs = &schemas[schema]["properties"]["inputs"]["properties"];
            collect(schemas, &inputs[key.as_str().unwrap()], &mut keys);
        }
    }
    let keys = Vec::from_iter(keys);
    writeln!(
        b,
        "\n/// The keys inside a media input that hold files.\n\
         pub(crate) const NESTED_MEDIA: &[&str] = &{keys:?};"
    )
    .unwrap();
}

fn shared_enum(spec: &Spec, key: &str, values: &Value) -> Option<&'static str> {
    SHARED_ENUMS
        .iter()
        .find(|(_, _, schema, k)| {
            *k == key
                && spec.schemas[schema]["properties"]["inputs"]["properties"][k]["enum"] == *values
        })
        .map(|(name, ..)| *name)
}

fn write_enum(b: &mut String, name: &str, doc: &str, values: &Value) {
    writeln!(
        b,
        "\n/// {doc}\n\
         #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]\n\
         pub enum {name} {{"
    )
    .unwrap();
    for value in values.as_array().unwrap() {
        let value = value.as_str().unwrap();
        writeln!(
            b,
            "#[serde(rename = {value:?})]\n{},",
            pascal(&value.replace("++", "pp"), '_')
        )
        .unwrap();
    }
    b.push_str("}\n");
}

fn article(word: &str) -> &'static str {
    if word.starts_with(['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U']) {
        "an"
    } else {
        "a"
    }
}

/// `Output` and the type of each output but `Images`.
fn write_outputs(b: &mut String, spec: &Spec) {
    b.push_str("\n/// An output of a job.\n#[derive(Clone, Debug)]\npub enum Output {\n");
    for OutputType { name, .. } in spec.outputs.values() {
        writeln!(b, "{name}({name}),").unwrap();
    }
    b.push_str(
        "}\n\nimpl Output {\n/// The output of type `kind`, or `None` for an unknown one.\n\
         pub(crate) fn decode(kind: &str, file: File, metadata: &Metadata) -> Result<Option<Self>> {\n\
         Ok(Some(match kind {\n",
    );
    for (kind, output) in &spec.outputs {
        let name = &output.name;
        write!(b, "{kind:?} => Self::{name}(").unwrap();
        if output.shape == Shape::Images {
            b.push_str("Images::decode(file, metadata)?),\n");
            continue;
        }
        write!(b, "{name} {{ file, ").unwrap();
        for (key, _) in metadata(spec, output) {
            write!(b, "{}: metadata.get({key:?})?, ", snake(key)).unwrap();
        }
        b.push_str("}),\n");
    }
    b.push_str("_ => return Ok(None),\n}))\n}\n}\n");
    for output in spec.outputs.values() {
        let name = &output.name;
        if output.shape != Shape::Images {
            write_output(b, spec, output);
            writeln!(
                b,
                "\nimpl Deref for {name} {{\ntype Target = File;\n\n\
                 fn deref(&self) -> &File {{\n&self.file\n}}\n}}"
            )
            .unwrap();
        }
        writeln!(
            b,
            "\nimpl FromOutput for {name} {{\nfn from_output(output: Output) -> Option<Self> {{\n\
             match output {{\nOutput::{name}(o) => Some(o),\n_ => None,\n}}\n}}\n}}"
        )
        .unwrap();
    }
}

/// The properties of `output` that its type has besides `File`'s.
fn metadata<'a>(spec: &'a Spec, output: &OutputType) -> BTreeMap<&'a String, &'a Value> {
    let mut props = sorted(&spec.schemas[&output.schema]["properties"]);
    props.retain(|key, _| !FILE_FIELDS.contains(&key.as_str()) && *key != "items");
    props
}

fn write_output(b: &mut String, spec: &Spec, output: &OutputType) {
    let name = &output.name;
    if output.shape == Shape::Content {
        writeln!(
            b,
            "\n/// {} [`{name}Content`] as JSON.\n#[derive(Clone, Debug)]\n\
             pub struct {name} {{\npub file: File,\n}}\n\n\
             impl {name} {{\n/// Reads and parses the file.\n\
             pub async fn read(&self) -> io::Result<{name}Content> {{\nread_json(&self.file).await\n}}\n}}",
            pascal(article(name), '_')
        )
        .unwrap();
        return;
    }
    let s = &spec.schemas[&output.schema];
    b.push('\n');
    write_doc(b, lookup(&DOCS, name).or(s["description"].as_str()));
    writeln!(
        b,
        "#[derive(Clone, Debug)]\npub struct {name} {{\npub file: File,"
    )
    .unwrap();
    let mut objects = vec![];
    for (key, field) in metadata(spec, output) {
        let path = format!("{name}.{key}");
        write_doc(b, lookup(&DOCS, &path).or(field["description"].as_str()));
        let mut t = if field["properties"].is_object() {
            let t = lookup(&OBJECT_TYPES, &path)
                .map_or_else(|| format!("{name}{}", pascal(key, '_')), str::to_owned);
            objects.push((t.clone(), field));
            t
        } else {
            unsigned(field_type(spec, &path, field).0)
        };
        if !required(s).contains(&key.as_str()) {
            t = format!("Option<{t}>");
        }
        writeln!(b, "pub {}: {t},", snake(key)).unwrap();
    }
    b.push_str("}\n");
    for (t, s) in objects {
        write_object(b, spec, &t, s);
    }
}

fn write_object(b: &mut String, spec: &Spec, name: &str, s: &Value) {
    let mut body = String::new();
    for (key, field) in sorted(&s["properties"]) {
        let path = format!("{name}.{key}");
        write_doc(
            &mut body,
            lookup(&DOCS, &path).or(field["description"].as_str()),
        );
        let mut t = unsigned(field_type(spec, &path, field).0);
        if !required(s).contains(&key.as_str()) {
            t = format!("Option<{t}>");
        }
        write_field(&mut body, key, &t, "", "pub ");
    }
    b.push('\n');
    write_doc(b, lookup(&DOCS, name).or(s["description"].as_str()));
    let copy = if body.contains("String") || body.contains("Vec<") {
        ""
    } else {
        "Copy, "
    };
    let eq = if body.contains("f64") { "" } else { "Eq, " };
    writeln!(
        b,
        "#[derive(Clone, {copy}Debug, Default, PartialEq, {eq}Serialize, Deserialize)]\n\
         pub struct {name} {{\n{body}}}"
    )
    .unwrap();
}

/// The metadata of an output counts things, though its schema sets no minimum.
fn unsigned(t: String) -> String {
    t.replace("i32", "u32").replace("i64", "u64")
}

fn write_doc(b: &mut String, doc: Option<&str>) {
    if let Some(doc) = doc {
        writeln!(b, "/// {doc}").unwrap();
    }
}

/// What the conformance runners do for each type of output.
fn generate_support(spec: &Spec) -> String {
    let mut view = String::new();
    let mut files = String::new();
    let mut contents = String::new();
    for (kind, output) in &spec.outputs {
        let name = &output.name;
        write!(
            view,
            "Output::{name}(o) => json!({{ \"type\": {kind:?}, \"mediaType\": o.media_type"
        )
        .unwrap();
        for (key, _) in metadata(spec, output) {
            write!(view, ", {key:?}: o.{}", snake(key)).unwrap();
        }
        view.push_str(" }),\n");
        if output.shape == Shape::Images {
            writeln!(
                files,
                "Output::{name}(o) => o.items.iter().map(|i| &i.file).collect(),"
            )
        } else {
            writeln!(files, "Output::{name}(o) => vec![&o.file],")
        }
        .unwrap();
        if output.shape == Shape::Content {
            writeln!(contents, "Output::{name}(o) => json!(o.read().await?),").unwrap();
        }
    }
    format!(
        "// Code generated from openapi.json by tests/kinds.rs. DO NOT EDIT.\n\n\
         use ggen_rs::{{File, Output}};\nuse serde_json::{{Value, json}};\n\n\
         pub fn view(output: &Output) -> Value {{\nmatch output {{\n{view}}}\n}}\n\n\
         pub fn files(output: &Output) -> Vec<&File> {{\nmatch output {{\n{files}}}\n}}\n\n\
         /// What `read` of `output` gives, as JSON.\n\
         pub async fn contents(output: &Output) -> std::io::Result<Value> {{\n\
         Ok(match output {{\n{contents}other => panic!(\"{{other:?}} has no contents to read\"),\n}})\n}}\n"
    )
}

fn write_fields(b: &mut String, spec: &Spec, type_name: &str, doc: &str, s: &Value) {
    writeln!(
        b,
        "\n/// {doc}\n#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]\npub struct {type_name} {{"
    )
    .unwrap();
    let props = sorted(&s["properties"]);
    write_body(b, spec, type_name, &props, &required(s), "pub ", true);
    b.push_str("}\n");
}

/// The type of `schema`: a struct for an object, whose `oneOf` of objects adds their properties as
/// optional fields, or an untagged enum for a `oneOf` with a `$ref`, with its objects first.
fn write_schema_type(b: &mut String, spec: &Spec, t: &SchemaType, not_eq: &mut Vec<String>) {
    let (schema, name, request) = (&*t.schema, &*t.name, t.request);
    let s = &spec.schemas[schema];
    let branches: Vec<&Value> = s["oneOf"].as_array().into_iter().flatten().collect();
    let contents =
        (t.output.as_ref()).map(|o| format!("The contents of {} [`{o}`](crate::{o}).", article(o)));
    let doc = (contents.as_deref())
        .or(lookup(&DOCS, schema))
        .or(s["description"].as_str());
    let is_enum = branches.iter().any(|v| v["$ref"].is_string());

    let mut body = String::new();
    if is_enum {
        let variant = |i: usize| {
            VARIANTS
                .iter()
                .find(|(s, j, _)| *s == schema && *j == i)
                .unwrap_or_else(|| panic!("{schema}: no variant name for branch {i}"))
                .2
        };
        for (i, v) in branches.iter().enumerate() {
            if v["$ref"].is_null() {
                writeln!(body, "{} {{", variant(i)).unwrap();
                let props = sorted(&v["properties"]);
                write_body(&mut body, spec, schema, &props, &required(v), "", request);
                body.push_str("},\n");
            }
        }
        for (i, v) in branches.iter().enumerate() {
            if let Some(r) = v["$ref"].as_str() {
                let (t, _) = field_type(spec, &format!("{schema}/{i}"), &json_ref(r));
                writeln!(body, "{}({t}),", variant(i)).unwrap();
            }
        }
    } else {
        let mut props = sorted(&s["properties"]);
        let mut seen: Vec<&str> = vec![];
        for v in &branches {
            for k in required(v) {
                assert!(
                    !seen.contains(&k),
                    "{schema}: {k} is required by two branches"
                );
                seen.push(k);
            }
            for (k, p) in sorted(&v["properties"]) {
                let old = props.insert(k, p);
                assert!(old.is_none_or(|o| o == p), "{schema}: two schemas of {k}");
            }
        }
        write_body(
            &mut body,
            spec,
            schema,
            &props,
            &required(s),
            "pub ",
            request,
        );
    }

    let mut derives = vec!["Clone", "Debug"];
    if request && !is_enum {
        derives.push("Default");
    }
    derives.push("PartialEq");
    let mut words = body.split(|c: char| !c.is_alphanumeric());
    if words.any(|w| w == "f64" || not_eq.iter().any(|t| t == w)) {
        not_eq.push(name.into());
    } else {
        derives.push("Eq");
    }
    if request || !SCHEMA_TYPES.iter().any(|(s, ..)| *s == schema) {
        derives.push("Serialize");
    }
    derives.push("Deserialize");
    let (keyword, untagged) = if is_enum {
        ("enum", "#[serde(untagged)]\n")
    } else {
        ("struct", "")
    };
    b.push('\n');
    write_doc(b, doc);
    writeln!(
        b,
        "#[derive({})]\n{untagged}pub {keyword} {name} {{\n{body}}}",
        derives.join(", ")
    )
    .unwrap();
}

/// The fields of `props`. With `request`, an optional field or a list is left out when empty.
fn write_body(
    b: &mut String,
    spec: &Spec,
    base: &str,
    props: &BTreeMap<&String, &Value>,
    required: &[&str],
    vis: &str,
    request: bool,
) {
    for (key, field) in props {
        let path = format!("{base}.{key}");
        let description = field["description"].as_str().filter(|_| !request);
        write_doc(b, lookup(&DOCS, &path).or(description));
        let (t, list) = field_type(spec, &path, field);
        let (t, attrs) = if required.contains(&key.as_str()) {
            (t, if list && request { "default" } else { "" })
        } else if list {
            let attrs = if request {
                "default, skip_serializing_if = \"Vec::is_empty\""
            } else {
                "default"
            };
            (t, attrs)
        } else {
            let attrs = if request {
                "skip_serializing_if = \"Option::is_none\""
            } else {
                ""
            };
            (format!("Option<{t}>"), attrs)
        };
        write_field(b, key, &t, attrs, vis);
    }
}

fn required(s: &Value) -> Vec<&str> {
    s["required"]
        .as_array()
        .map(|r| r.iter().map(|k| k.as_str().unwrap()).collect())
        .unwrap_or_default()
}

fn write_field(b: &mut String, key: &str, t: &str, attrs: &str, vis: &str) {
    let name = snake(key);
    let mut attrs: Vec<String> = attrs
        .split(", ")
        .filter(|a| !a.is_empty())
        .map(str::to_owned)
        .collect();
    if name != key {
        attrs.insert(0, format!("rename = {key:?}"));
    }
    if !attrs.is_empty() {
        writeln!(b, "#[serde({})]", attrs.join(", ")).unwrap();
    }
    writeln!(b, "{vis}{name}: {t},").unwrap();
}

fn json_ref(r: &str) -> Value {
    serde_json::json!({ "$ref": r })
}

/// The type of `s` at `path`, and whether it is a list.
fn field_type(spec: &Spec, path: &str, s: &Value) -> (String, bool) {
    if let Some(t) = lookup(&FIELD_TYPES, path) {
        return (t.into(), false);
    }
    if s["enum"].is_array()
        && let Some((kind, key)) = path.split_once("Inputs.")
    {
        let name = shared_enum(spec, key, &s["enum"])
            .map_or_else(|| format!("{kind}{}", pascal(key, '_')), str::to_owned);
        return (name, false);
    }
    if let Some(r) = s["$ref"].as_str().map(ref_name) {
        return match spec.type_name(r) {
            Some(name) => (name.into(), false),
            None => field_type(spec, path, &spec.schemas[r]),
        };
    }
    if let Some([null, some]) = s["oneOf"].as_array().map(Vec::as_slice)
        && null["type"] == "null"
    {
        let (t, list) = field_type(spec, path, some);
        assert!(!list, "{path}: unsupported schema");
        return (format!("Option<{t}>"), false);
    }
    if let Some([t, null]) = s["type"].as_array().map(Vec::as_slice)
        && null == "null"
    {
        let (t, list) = field_type(spec, path, &serde_json::json!({ "type": t }));
        assert!(!list, "{path}: unsupported schema");
        return (format!("Option<{t}>"), false);
    }
    let non_negative = s["minimum"].as_f64().is_some_and(|m| m >= 0.0);
    let t = match s["type"].as_str() {
        Some("integer") if s["format"] == "int64" => {
            if non_negative {
                "u64"
            } else {
                "i64"
            }
        }
        Some("integer") => {
            if non_negative {
                "u32"
            } else {
                "i32"
            }
        }
        Some("number") => "f64",
        Some("string") => "String",
        Some("boolean") => "bool",
        Some("array") => {
            let (t, list) = field_type(spec, path, &s["items"]);
            assert!(!list, "{path}: unsupported schema");
            if s["items"]["$ref"].is_null()
                && let Some(len) = s["minItems"]
                    .as_u64()
                    .filter(|_| s["minItems"] == s["maxItems"])
            {
                return (format!("[{t}; {len}]"), false);
            }
            return (format!("Vec<{t}>"), true);
        }
        _ => panic!("{path}: unsupported schema"),
    };
    (t.into(), false)
}

/// The properties of `s` by key, whatever the order of serde_json's map.
fn sorted(s: &Value) -> BTreeMap<&String, &Value> {
    s.as_object().into_iter().flatten().collect()
}

fn ref_name(r: &str) -> &str {
    &r[r.rfind('/').map_or(0, |i| i + 1)..]
}

fn words(key: &str, sep: char) -> Vec<String> {
    if key.contains(sep) {
        return key.split(sep).map(str::to_lowercase).collect();
    }
    let mut words = vec![String::new()];
    for c in key.chars() {
        if c.is_ascii_uppercase() && !words.last().unwrap().is_empty() {
            words.push(String::new());
        }
        words.last_mut().unwrap().push(c.to_ascii_lowercase());
    }
    words
}

fn pascal(key: &str, sep: char) -> String {
    words(key, sep)
        .iter()
        .map(|w| w[..1].to_uppercase() + &w[1..])
        .collect()
}

fn snake(key: &str) -> String {
    if let Some(name) = lookup(&FIELD_NAMES, key) {
        return name.into();
    }
    words(key, '_').join("_")
}

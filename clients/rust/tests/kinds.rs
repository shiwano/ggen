//! Generates `src/kinds.rs` from `openapi.json` with `UPDATE_KINDS=1`, and otherwise checks it.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::Value;

const OUTPUT_TYPES: [(&str, &str); 18] = [
    ("image", "Image"),
    ("images", "Images"),
    ("audio", "Audio"),
    ("video", "Video"),
    ("transcript", "Transcript"),
    ("beats", "Beats"),
    ("raster", "Raster"),
    ("intrinsics", "Intrinsics"),
    ("embedding", "Embedding"),
    ("detections", "Detections"),
    ("shots", "Shots"),
    ("tracks", "Tracks"),
    ("poses", "Poses"),
    ("faces", "Faces"),
    ("caption", "Caption"),
    ("classes", "Classes"),
    ("trajectories", "Trajectories"),
    ("cameras", "Cameras"),
];

/// The schemas generated as types besides the job requests: the schema, its type, and whether a
/// request sends it.
const SCHEMA_TYPES: [(&str, &str, bool); 37] = [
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
    ("TranscriptSpan", "TranscriptSpan", false),
    ("Transcript", "TranscriptContent", false),
    ("Beats", "BeatsContent", false),
    ("Intrinsics", "IntrinsicsContent", false),
    ("Embedding", "EmbeddingContent", false),
    ("Detection", "Detection", false),
    ("Detections", "DetectionsContent", false),
    ("Shot", "Shot", false),
    ("Shots", "ShotsContent", false),
    ("TrackedBox", "TrackedBox", false),
    ("ObjectTrack", "ObjectTrack", false),
    ("Tracks", "TracksContent", false),
    ("Keypoint", "Keypoint", false),
    ("Pose", "Pose", false),
    ("Poses", "PosesContent", false),
    ("Landmark", "Landmark", false),
    ("Face", "Face", false),
    ("Faces", "FacesContent", false),
    ("Caption", "CaptionContent", false),
    ("ClassScore", "ClassScore", false),
    ("Classes", "ClassesContent", false),
    ("TrackedPoint", "TrackedPoint", false),
    ("Trajectory", "Trajectory", false),
    ("Trajectories", "TrajectoriesContent", false),
    ("Camera", "Camera", false),
    ("Cameras", "CamerasContent", false),
];

const DOCS: [(&str, &str); 81] = [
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
        "Transcript",
        "The contents of a [`Transcript`](crate::Transcript).",
    ),
    (
        "Transcript.language",
        "The language's code, `None` when no speech was heard.",
    ),
    (
        "Transcript.spans",
        "The parts in order, each a word, a character, a tokenizer piece or a speaker's turn by \
         the family and the language.",
    ),
    (
        "TranscriptSpan",
        "A part of a transcript, timed in seconds from the start of the audio.",
    ),
    (
        "TranscriptSpan.speaker",
        "The speaker's label, `None` when the family does not tell speakers apart.",
    ),
    ("Beats", "The contents of a [`Beats`](crate::Beats)."),
    ("Point", "A pixel in the image."),
    (
        "Point.foreground",
        "Whether the pixel belongs to the subject; `None` is `true`.",
    ),
    ("Box", "The region [x0, x1) × [y0, y1) in the image."),
    (
        "Intrinsics",
        "The contents of an [`Intrinsics`](crate::Intrinsics).",
    ),
    (
        "Intrinsics.matrix",
        "The 3×3 camera matrix in pixels, row by row, with the center of the top-left pixel at \
         (0.5, 0.5).",
    ),
    (
        "Embedding",
        "The contents of an [`Embedding`](crate::Embedding).",
    ),
    (
        "Embedding.vector",
        "Unit length: the dot product of two vectors is their cosine similarity.",
    ),
    (
        "Detections",
        "The contents of a [`Detections`](crate::Detections).",
    ),
    (
        "Detections.detections",
        "The objects found, by descending score.",
    ),
    ("Detection", "An object found in an image."),
    ("Detection.label", "The name of the object's class."),
    ("Shots", "The contents of a [`Shots`](crate::Shots)."),
    ("Shots.fps", "The frame rate of the video."),
    ("Shots.shots", "The shots, in order."),
    (
        "Shot",
        "The frames from `start` up to but not including `end`.",
    ),
    ("Tracks", "The contents of a [`Tracks`](crate::Tracks)."),
    ("Tracks.fps", "The frame rate of the video."),
    ("Tracks.tracks", "The objects, by `id`."),
    ("ObjectTrack", "An object followed through a video."),
    ("ObjectTrack.id", "The number of the object, from 1."),
    ("ObjectTrack.label", "The name of the object's class."),
    ("ObjectTrack.boxes", "Where the object is, by frame."),
    ("TrackedBox", "Where an object is in a frame of a video."),
    ("TrackedBox.frame", "The 0-based frame."),
    ("TrackedBox.score", "From 0 to 1."),
    ("Poses", "The contents of a [`Poses`](crate::Poses)."),
    (
        "Poses.poses",
        "The people, in the order of the boxes given.",
    ),
    ("Pose", "A person in an image."),
    (
        "Pose.keypoints",
        "The 133 keypoints of COCO-WholeBody in its order.",
    ),
    ("Keypoint", "A point of a body."),
    (
        "Keypoint.x",
        "The distance from the left edge of the image in pixels.",
    ),
    (
        "Keypoint.y",
        "The distance from the top edge of the image in pixels.",
    ),
    (
        "Keypoint.score",
        "The score; at 0 or below, the point has no meaning.",
    ),
    ("Faces", "The contents of a [`Faces`](crate::Faces)."),
    ("Faces.faces", "The faces found, by descending score."),
    ("Face", "A face found in an image."),
    ("Face.box", "Where the face is."),
    (
        "Face.landmarks",
        "In order, the subject's right eye, left eye, nose tip, right mouth corner and left mouth corner.",
    ),
    ("Face.score", "The score, from 0 to 1."),
    ("Landmark", "A point of a face."),
    (
        "Landmark.x",
        "The distance from the left edge of the image in pixels.",
    ),
    (
        "Landmark.y",
        "The distance from the top edge of the image in pixels.",
    ),
    ("Caption", "The contents of a [`Caption`](crate::Caption)."),
    ("Caption.text", "What the image or video shows, in English."),
    ("Classes", "The contents of a [`Classes`](crate::Classes)."),
    (
        "Classes.classes",
        "Every class of the model, by descending score.",
    ),
    ("ClassScore", "How likely a class is."),
    ("ClassScore.label", "The name of the class."),
    (
        "ClassScore.score",
        "The score, from 0 to 1; those of all classes add up to 1.",
    ),
    (
        "Trajectories",
        "The contents of a [`Trajectories`](crate::Trajectories).",
    ),
    ("Trajectories.fps", "The frame rate of the video."),
    (
        "Trajectories.trajectories",
        "One for each point given, in its order.",
    ),
    ("Trajectory", "Where a point goes through a video."),
    ("Trajectory.positions", "One for each frame."),
    ("TrackedPoint", "Where a point is in a frame of a video."),
    (
        "TrackedPoint.x",
        "The distance from the left edge of the frame in pixels.",
    ),
    (
        "TrackedPoint.y",
        "The distance from the top edge of the frame in pixels.",
    ),
    (
        "TrackedPoint.visible",
        "Whether the point is in sight; where it is not, its place is a guess.",
    ),
    ("Cameras", "The contents of a [`Cameras`](crate::Cameras)."),
    ("Cameras.fps", "The frame rate of the video."),
    ("Cameras.cameras", "One for each frame."),
    (
        "Camera",
        "The camera that a frame of a video was taken with.",
    ),
    (
        "Camera.intrinsics",
        "The 3×3 camera matrix in pixels, row by row, with the center of the top-left pixel at (0.5, 0.5).",
    ),
    (
        "Camera.extrinsics",
        "The 3×4 matrix [R | t], row by row: the point p of the world is at R p + t from the camera, X to the right, Y down and Z forward.",
    ),
];

const FIELD_TYPES: [(&str, &str); 10] = [
    ("Health.backend", "Backend"),
    ("Health.device", "u32"),
    ("HealthDevice.index", "u32"),
    ("HealthDevice.memoryFree", "u64"),
    ("HealthDevice.memoryTotal", "u64"),
    ("MediaRef.path", "PathBuf"),
    ("GuideMedia.path", "PathBuf"),
    ("Intrinsics.matrix", "[[f64; 3]; 3]"),
    ("Camera.intrinsics", "[[f64; 3]; 3]"),
    ("Camera.extrinsics", "[[f64; 4]; 3]"),
];

/// The variants of a `oneOf` generated as an enum, by schema and branch.
const VARIANTS: [(&str, usize, &str); 2] = [("VideoInput", 0, "File"), ("VideoInput", 1, "Frames")];

fn lookup<T: Copy>(table: &[(&str, T)], key: &str) -> Option<T> {
    table.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

#[test]
fn kinds_match_openapi() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = crate_dir.join("../..");
    let spec: Value =
        serde_json::from_slice(&std::fs::read(root.join("openapi.json")).unwrap()).unwrap();
    let source = format(&generate(&spec["components"]["schemas"]), &root);
    let path = crate_dir.join("src/kinds.rs");
    if std::env::var_os("UPDATE_KINDS").is_some() {
        std::fs::write(&path, &source).unwrap();
    }
    let committed = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        committed == source,
        "src/kinds.rs is stale; run `make openapi`"
    );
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

fn generate(schemas: &Value) -> String {
    let mut b = String::from(
        "// Code generated from openapi.json by tests/kinds.rs. DO NOT EDIT.\n\n\
         use std::path::PathBuf;\n\n\
         use serde::{Deserialize, Serialize};\nuse serde_json::Value;\n\n\
         use crate::binary::Backend;\n\
         use crate::error::Result;\n\
         use crate::outputs::{\n    Audio, Beats, Detections, Embedding, Image, Images, Intrinsics, Poses, Faces, Caption, Classes, Trajectories, Cameras, Raster, RawResult, Shots,\n    Tracks, Transcript, Video, take, take_optional,\n};\n\
         use crate::request::{\n    AudioFormats, BeatsFormats, Component, ComponentWithLoras, DetectionsFormats, EmbeddingFormats,\n    ImageFormats, PosesFormats, FacesFormats, CaptionFormats, ClassesFormats, TrajectoriesFormats, RasterFormats, Request, ShotsFormats, TracksFormats, TranscriptFormats,\n    VideoFormats, decode_request, encode, is_default, sealed,\n};\n\n",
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
    for (schema, name, request) in SCHEMA_TYPES {
        write_schema_type(&mut b, schemas, schema, name, request, &mut not_eq);
    }

    let mapping = schemas["JobRequest"]["discriminator"]["mapping"]
        .as_object()
        .unwrap();
    let kinds: BTreeMap<&str, &str> = mapping
        .iter()
        .filter(|(kind, _)| *kind != "fetch")
        .map(|(kind, r)| (kind.as_str(), ref_name(r.as_str().unwrap())))
        .collect();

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

    for (kind, schema) in &kinds {
        write_kind(
            &mut b,
            schemas,
            kind,
            schema.strip_suffix("Request").unwrap(),
            &schemas[schema],
        );
    }
    b
}

fn write_kind(b: &mut String, schemas: &Value, kind: &str, name: &str, s: &Value) {
    let props = &s["properties"];
    let formats = match &props["formats"] {
        Value::Null => None,
        f if f["oneOf"].is_array() => Some(video_formats(kind, f)),
        f => match f["properties"]
            .as_object()
            .map(|p| p.keys().collect::<Vec<_>>())
        {
            Some(keys) if keys == ["audio"] => Some("AudioFormats"),
            Some(keys) if keys == ["image"] => Some("ImageFormats"),
            Some(keys) if keys == ["transcript"] => Some("TranscriptFormats"),
            Some(keys) if keys == ["beats"] => Some("BeatsFormats"),
            Some(keys) if keys == ["raster"] => Some("RasterFormats"),
            Some(keys) if keys == ["embedding"] => Some("EmbeddingFormats"),
            Some(keys) if keys == ["detections"] => Some("DetectionsFormats"),
            Some(keys) if keys == ["shots"] => Some("ShotsFormats"),
            Some(keys) if keys == ["tracks"] => Some("TracksFormats"),
            Some(keys) if keys == ["poses"] => Some("PosesFormats"),
            Some(keys) if keys == ["faces"] => Some("FacesFormats"),
            Some(keys) if keys == ["caption"] => Some("CaptionFormats"),
            Some(keys) if keys == ["classes"] => Some("ClassesFormats"),
            Some(keys) if keys == ["trajectories"] => Some("TrajectoriesFormats"),
            _ => panic!("{kind}: unsupported formats"),
        },
    };
    writeln!(
        b,
        "\n/// A request of `{kind}`.\n\
         #[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]\n\
         pub struct {name} {{\npub inputs: {name}Inputs,\n#[serde(default)]\npub params: {name}Params,"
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
        schemas,
        &format!("{name}Inputs"),
        &format!("The inputs of `{kind}`."),
        &props["inputs"],
    );
    write_fields(
        b,
        schemas,
        &format!("{name}Params"),
        &format!("The params of `{kind}`; `None` takes the default."),
        &props["params"],
    );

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
            let t = OUTPUT_TYPES
                .iter()
                .find(|(t, _)| *t == o["type"])
                .unwrap_or_else(|| panic!("{kind}: output {key} of unknown type"))
                .1;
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
fn video_formats(kind: &str, f: &Value) -> &'static str {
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
    "VideoFormats"
}

fn write_fields(b: &mut String, schemas: &Value, type_name: &str, doc: &str, s: &Value) {
    writeln!(
        b,
        "\n/// {doc}\n#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]\npub struct {type_name} {{"
    )
    .unwrap();
    let props = sorted(&s["properties"]);
    write_body(b, schemas, type_name, &props, &required(s), "pub ", true);
    b.push_str("}\n");
}

/// The type of `schema`: a struct for an object, whose `oneOf` of objects adds their properties as
/// optional fields, or an untagged enum for a `oneOf` with a `$ref`, with its objects first.
fn write_schema_type(
    b: &mut String,
    schemas: &Value,
    schema: &str,
    name: &str,
    request: bool,
    not_eq: &mut Vec<String>,
) {
    let s = &schemas[schema];
    let branches: Vec<&Value> = s["oneOf"].as_array().into_iter().flatten().collect();
    let doc = lookup(&DOCS, schema)
        .or(s["description"].as_str())
        .unwrap_or_else(|| panic!("{schema}: no doc"));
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
                write_body(
                    &mut body,
                    schemas,
                    schema,
                    &props,
                    &required(v),
                    "",
                    request,
                );
                body.push_str("},\n");
            }
        }
        for (i, v) in branches.iter().enumerate() {
            if let Some(r) = v["$ref"].as_str() {
                let (t, _) = field_type(schemas, &format!("{schema}/{i}"), &json_ref(r));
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
            schemas,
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
    if body.contains("f64") || not_eq.iter().any(|t| body.contains(&format!("<{t}>"))) {
        not_eq.push(name.into());
    } else {
        derives.push("Eq");
    }
    if request {
        derives.push("Serialize");
    }
    derives.push("Deserialize");
    let (keyword, untagged) = if is_enum {
        ("enum", "#[serde(untagged)]\n")
    } else {
        ("struct", "")
    };
    writeln!(
        b,
        "\n/// {doc}\n#[derive({})]\n{untagged}pub {keyword} {name} {{\n{body}}}",
        derives.join(", ")
    )
    .unwrap();
}

/// The fields of `props`. With `request`, an optional field or a list is left out when empty.
fn write_body(
    b: &mut String,
    schemas: &Value,
    base: &str,
    props: &BTreeMap<&String, &Value>,
    required: &[&str],
    vis: &str,
    request: bool,
) {
    for (key, field) in props {
        let path = format!("{base}.{key}");
        if let Some(doc) = lookup(&DOCS, &path) {
            writeln!(b, "/// {doc}").unwrap();
        }
        let (t, list) = field_type(schemas, &path, field);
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
    let name = match key {
        "box" => "bounding_box".into(),
        _ => snake(key),
    };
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
fn field_type(schemas: &Value, path: &str, s: &Value) -> (String, bool) {
    if let Some(t) = lookup(&FIELD_TYPES, path) {
        return (t.into(), false);
    }
    if let Some(r) = s["$ref"].as_str().map(ref_name) {
        return match SCHEMA_TYPES.iter().find(|(schema, ..)| *schema == r) {
            Some((_, name, _)) => ((*name).into(), false),
            None => field_type(schemas, path, &schemas[r]),
        };
    }
    if let Some([null, some]) = s["oneOf"].as_array().map(Vec::as_slice)
        && null["type"] == "null"
    {
        let (t, list) = field_type(schemas, path, some);
        assert!(!list, "{path}: unsupported schema");
        return (format!("Option<{t}>"), false);
    }
    if let Some([t, null]) = s["type"].as_array().map(Vec::as_slice)
        && null == "null"
    {
        let (t, list) = field_type(schemas, path, &serde_json::json!({ "type": t }));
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
            let (t, list) = field_type(schemas, path, &s["items"]);
            assert!(!list, "{path}: unsupported schema");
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
    words(key, '_').join("_")
}

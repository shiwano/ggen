use super::{
    Operation,
    input::InputType,
    registry::{error, invalid},
};
use crate::error::{Code, Error};
use serde_json::Value;

#[cfg(test)]
mod tests;

pub(crate) const H3_MIN_REFERENCE_FRAMES: i64 = 5;

pub(crate) fn h3_reference_frames(frames: usize, fps: f64) -> i64 {
    (frames as f64 * 24. / fps).round() as i64
}

pub(crate) const QWEN3_ALIGNER_LANGUAGES: [&str; 11] = [
    "de", "en", "es", "fr", "it", "ja", "ko", "pt", "ru", "yue", "zh",
];

pub(super) fn unused_component(family: &str, key: &str, body: &Value) -> bool {
    if (family, key) == ("qwen3_asr", "aligner") {
        let inputs = &body["inputs"];
        return inputs["timestamps"] == false
            || inputs["language"]
                .as_str()
                .is_some_and(|code| !QWEN3_ALIGNER_LANGUAGES.contains(&code));
    }
    prepares_request(family, key) && !needs_transcript(&body["inputs"])
}

fn needs_transcript(inputs: &Value) -> bool {
    inputs["references"]
        .as_array()
        .is_some_and(|references| references.iter().any(|r| r.get("text").is_none()))
}

pub(crate) const IMAGING_MAX_EDGE: u32 = 16384;
const REALESRGAN_SCALE: u64 = 4;
const REALESRGAN_MAX_OUTPUT_EDGE: u64 = 16384;
/// The scale, 2 or 4, is known only once the model is loaded.
const REAL_CUGAN_MAX_EDGE: u32 = 4096;
/// The engine rejects this many padded pixels on CUDA and ROCm.
const NAFNET_PIXEL_LIMIT: u64 = 33_554_432;
/// Cells of 4 × 4 pixels that the engine can hold.
const YUNET_CELL_LIMIT: u64 = i32::MAX as u64 / 64;
const RIFE_PIXEL_LIMIT: u64 = 1 << 24;

/// The engine's memory grows with the square of the length: 12 GiB at a minute, 32 GiB at three.
const CHATTERBOX_MAX_SECONDS: f64 = 60.;

type Size = (u32, u32);

/// The values an input may take, `step` apart.
struct Steps {
    key: &'static str,
    form: &'static str,
    step: i64,
    round_up: fn(i64) -> i64,
}

const H3_LENGTH: Steps = Steps {
    key: "length",
    form: "17n + 5",
    step: 17,
    round_up: |length| 5 + (length.max(5) - 5 + 16) / 17 * 17,
};
const LTX2_LENGTH: Steps = Steps {
    key: "length",
    form: "8n + 1",
    step: 8,
    round_up: |length| 1 + (length.max(1) + 6) / 8 * 8,
};
const SEEDVR2_CHUNK: Steps = Steps {
    key: "temporalChunkSize",
    form: "4n + 1",
    step: 4,
    round_up: |size| 1 + (size + 2) / 4 * 4,
};

/// What only some families need.
struct Rules {
    /// The component that prepares a request before the engine runs.
    prepares: Option<&'static str>,
    min_audio_seconds: Option<f64>,
    max_audio_seconds: Option<f64>,
    /// The shortest voice of `references`.
    min_reference_seconds: Option<f64>,
    max_audio_channels: Option<u16>,
    rejects_silent_audio: bool,
    steps: Option<Steps>,
    inputs: fn(&Value) -> Result<(), Error>,
    /// Checks the first image against the output of an upscaler.
    upscaled: fn(&Value, Size) -> Result<(), Error>,
    /// Checks the first image against what imaging.cpp takes.
    image: fn(&Value, Size) -> Result<(), Error>,
    video: fn(&Value, Size) -> Result<(), Error>,
    /// The size of the video written, and the field that decides it.
    written: fn(&Value, Size) -> Option<(Size, &'static str)>,
}

const PLAIN: Rules = Rules {
    prepares: None,
    min_audio_seconds: None,
    max_audio_seconds: None,
    min_reference_seconds: None,
    max_audio_channels: None,
    rejects_silent_audio: false,
    steps: None,
    inputs: |_| Ok(()),
    upscaled: |_, _| Ok(()),
    image: |_, _| Ok(()),
    video: |_, _| Ok(()),
    written: |_, _| None,
};
/// A family that reads a video.
const VIDEO: Rules = Rules {
    video: read_video,
    ..PLAIN
};

/// The families with rules of their own.
static FAMILIES: [(&str, Rules); 41] = [
    (
        "minimax_h3",
        Rules {
            steps: Some(H3_LENGTH),
            ..PLAIN
        },
    ),
    (
        "ltx2",
        Rules {
            steps: Some(LTX2_LENGTH),
            ..PLAIN
        },
    ),
    (
        "seedvr2",
        Rules {
            steps: Some(SEEDVR2_CHUNK),
            written: seedvr2_written,
            ..PLAIN
        },
    ),
    (
        "relay_vsr",
        Rules {
            video: relay_vsr,
            written: relay_vsr_written,
            ..PLAIN
        },
    ),
    (
        "kandinsky_imagesr",
        Rules {
            upscaled: kandinsky_imagesr,
            ..PLAIN
        },
    ),
    (
        "fibo2",
        Rules {
            inputs: fibo2,
            ..PLAIN
        },
    ),
    (
        "ideogram4",
        Rules {
            inputs: ideogram4,
            ..PLAIN
        },
    ),
    (
        "stable_audio",
        Rules {
            inputs: stable_audio,
            ..PLAIN
        },
    ),
    (
        "irodori_tts",
        Rules {
            inputs: irodori_tts,
            ..PLAIN
        },
    ),
    (
        "chatterbox",
        Rules {
            min_audio_seconds: Some(0.1),
            max_audio_seconds: Some(CHATTERBOX_MAX_SECONDS),
            min_reference_seconds: Some(0.1),
            inputs: chatterbox,
            ..PLAIN
        },
    ),
    (
        "cosyvoice3",
        Rules {
            min_audio_seconds: Some(0.1),
            min_reference_seconds: Some(0.1),
            ..PLAIN
        },
    ),
    (
        "meanvc2",
        Rules {
            min_audio_seconds: Some(0.2),
            min_reference_seconds: Some(0.1),
            ..PLAIN
        },
    ),
    (
        "zonos3",
        Rules {
            inputs: zonos3,
            ..PLAIN
        },
    ),
    (
        "fish_drama3",
        Rules {
            prepares: Some("asr"),
            inputs: fish_drama3,
            ..PLAIN
        },
    ),
    (
        "qwen3_tts",
        Rules {
            prepares: Some("asr"),
            ..PLAIN
        },
    ),
    (
        "cohere_asr2",
        Rules {
            min_audio_seconds: Some(0.02),
            ..PLAIN
        },
    ),
    (
        "beat_this",
        Rules {
            min_audio_seconds: Some(0.024),
            ..PLAIN
        },
    ),
    (
        "bs_roformer",
        Rules {
            max_audio_channels: Some(2),
            ..PLAIN
        },
    ),
    (
        "htdemucs",
        Rules {
            max_audio_channels: Some(2),
            ..PLAIN
        },
    ),
    (
        "sidon",
        Rules {
            rejects_silent_audio: true,
            ..PLAIN
        },
    ),
    (
        "realesrgan",
        Rules {
            upscaled: realesrgan,
            ..PLAIN
        },
    ),
    (
        "real_cugan",
        Rules {
            upscaled: real_cugan,
            ..PLAIN
        },
    ),
    (
        "anyline",
        Rules {
            inputs: anyline,
            image: anyline_image,
            ..PLAIN
        },
    ),
    (
        "nafnet",
        Rules {
            image: nafnet,
            ..PLAIN
        },
    ),
    (
        "yunet",
        Rules {
            image: yunet,
            ..PLAIN
        },
    ),
    (
        "sam",
        Rules {
            inputs: check_boxes,
            ..PLAIN
        },
    ),
    (
        "sam2_1",
        Rules {
            inputs: check_boxes,
            written: as_read,
            ..VIDEO
        },
    ),
    (
        "sam3",
        Rules {
            inputs: sam3,
            ..PLAIN
        },
    ),
    (
        "sam3_1",
        Rules {
            inputs: sam3,
            video: sam3_1,
            written: as_read,
            ..PLAIN
        },
    ),
    (
        "rtmw",
        Rules {
            inputs: check_boxes,
            ..PLAIN
        },
    ),
    (
        "dwpose",
        Rules {
            inputs: check_boxes,
            ..PLAIN
        },
    ),
    ("transnet2", VIDEO),
    ("rf_detr", VIDEO),
    ("videoprism", VIDEO),
    ("git", VIDEO),
    ("videomae", VIDEO),
    (
        "depth_anything3",
        Rules {
            image: depth_anything3_input,
            video: depth_anything3,
            ..PLAIN
        },
    ),
    (
        "video_depth_anything",
        Rules {
            video: video_depth_anything,
            written: as_read,
            ..PLAIN
        },
    ),
    (
        "cotracker3",
        Rules {
            video: cotracker3,
            ..PLAIN
        },
    ),
    (
        "rife",
        Rules {
            inputs: |request| rife_fps(request, "inputs.videos[0].fps"),
            video: rife,
            written: as_read,
            ..PLAIN
        },
    ),
    (
        "fgt",
        Rules {
            inputs: track_ids,
            video: fgt,
            written: as_read,
            ..PLAIN
        },
    ),
];

fn rules(family: &str) -> &'static Rules {
    FAMILIES
        .iter()
        .find(|(name, _)| *name == family)
        .map_or(const { &PLAIN }, |(_, rules)| rules)
}

pub(crate) fn prepare_component(family: &str) -> Option<&'static str> {
    rules(family).prepares
}

pub(crate) fn prepares_request(family: &str, component: &str) -> bool {
    prepare_component(family) == Some(component)
}

pub(crate) fn min_audio_seconds(family: &str) -> Option<f64> {
    rules(family).min_audio_seconds
}

pub(crate) fn max_audio_seconds(family: &str) -> Option<f64> {
    rules(family).max_audio_seconds
}

pub(crate) fn min_reference_seconds(family: &str) -> Option<f64> {
    rules(family).min_reference_seconds
}

pub(crate) fn max_audio_channels(family: &str) -> Option<u16> {
    rules(family).max_audio_channels
}

pub(crate) fn rejects_silent_audio(family: &str) -> bool {
    rules(family).rejects_silent_audio
}

pub(super) fn check(operation: &Operation, request: &Value) -> Result<(), Error> {
    check_scheduler_steps(&request["inputs"])?;
    let rules = rules(&operation.family);
    if let Some(steps) = &rules.steps {
        steps.check(request)?;
    }
    if operation.family == "minimax_h3" && h3_takes_references(operation.variant.as_deref()) {
        minimax_h3_ref2va(request)?;
    }
    (rules.inputs)(request)
}

/// Checks the uploaded images of an imaging.cpp family against each other and the inputs.
pub(crate) fn check_images(
    family: &str,
    request: &Value,
    sizes: &[(String, Size)],
) -> Result<(), Error> {
    if !super::imaging::runs(family) {
        return Ok(());
    }
    for (field, size) in sizes {
        check_edges(field, *size)?;
    }
    let size = |field: &str| sizes.iter().find(|(f, _)| f == field).map(|(_, s)| *s);
    let Some((width, height)) = size("inputs.images[0]") else {
        return Ok(());
    };
    if let Some(mask) = size("inputs.masks[0]")
        && mask != (width, height)
    {
        return Err(refused(
            "inputs.masks[0]",
            &format!("must be {width}x{height}, the size of inputs.images[0]"),
        ));
    }
    (rules(family).image)(request, (width, height))?;
    check_subject(&request["inputs"], (width, height))
}

pub(crate) fn check_output_size(
    family: &str,
    request: &Value,
    image_size: Option<Size>,
    video_size: Option<Size>,
) -> Result<(), Error> {
    let rules = rules(family);
    if request["formats"]["video"] == "webm"
        && let Some(size) = video_size
        && let Some(((width, height), field)) = (rules.written)(request, size)
        && width.max(height) > WEBM_MAX_EDGE
    {
        return Err(refused(
            field,
            &format!(
                "the {width}x{height} output exceeds the WebM limit of {WEBM_MAX_EDGE} pixels per edge"
            ),
        ));
    }
    if let Some(size) = image_size {
        (rules.upscaled)(request, size)?;
    }
    if let Some(size) = video_size {
        (rules.video)(request, size)?;
    }
    Ok(())
}

fn refused(field: &str, reason: &str) -> Error {
    error(Code::InputInvalid, field, reason)
}

fn check_edges(field: &str, (width, height): Size) -> Result<(), Error> {
    if width.max(height) > IMAGING_MAX_EDGE {
        return Err(refused(
            field,
            &format!("must be at most {IMAGING_MAX_EDGE} pixels per edge"),
        ));
    }
    Ok(())
}

fn as_read(_: &Value, size: Size) -> Option<(Size, &'static str)> {
    Some((size, "inputs.videos[0]"))
}

fn read_video(request: &Value, size: Size) -> Result<(), Error> {
    check_cuts(request)?;
    check_subject(&request["inputs"], size)?;
    check_edges("inputs.videos[0]", size)
}

fn sam3_1(request: &Value, size: Size) -> Result<(), Error> {
    read_video(request, size)?;
    check_video_pixels(request, size, SAM3_1_PIXEL_LIMIT)
}

fn depth_anything3(request: &Value, size: Size) -> Result<(), Error> {
    check_edges("inputs.videos[0]", size)?;
    depth_anything3_input(request, size)?;
    check_video_pixels(request, size, DEPTH_ANYTHING3_PIXEL_LIMIT)
}

fn rife(request: &Value, (width, height): Size) -> Result<(), Error> {
    rife_fps(request, "inputs.videos[0]")?;
    check_cuts(request)?;
    let padded = |edge: u32| u64::from(edge).next_multiple_of(128);
    if width.max(height) > IMAGING_MAX_EDGE || padded(width) * padded(height) > RIFE_PIXEL_LIMIT {
        return Err(refused(
            "inputs.videos[0]",
            &format!(
                "must be at most {IMAGING_MAX_EDGE} pixels per edge and {RIFE_PIXEL_LIMIT} pixels, with both edges rounded up to a multiple of 128"
            ),
        ));
    }
    Ok(())
}

fn anyline_image(request: &Value, (width, height): Size) -> Result<(), Error> {
    let input_size = request["inputs"]["inputSize"].as_f64().unwrap();
    let scale = input_size / f64::from(width.min(height));
    let long = (f64::from(width.max(height)) * scale).round_ties_even();
    if long > f64::from(IMAGING_MAX_EDGE) {
        return Err(refused(
            "inputs.inputSize",
            &format!("must resize the longer edge to at most {IMAGING_MAX_EDGE} pixels"),
        ));
    }
    Ok(())
}

fn nafnet(_: &Value, (width, height): Size) -> Result<(), Error> {
    let padded = |edge: u32| u64::from(edge).next_multiple_of(16);
    if padded(width) * padded(height) >= NAFNET_PIXEL_LIMIT {
        return Err(refused(
            "inputs.images[0]",
            &format!(
                "must have fewer than {NAFNET_PIXEL_LIMIT} pixels with each edge rounded up to a multiple of 16"
            ),
        ));
    }
    Ok(())
}

fn yunet(_: &Value, (width, height): Size) -> Result<(), Error> {
    let cells = |edge: u32| u64::from(edge).next_multiple_of(32) / 4 + 2;
    if cells(width) * cells(height) > YUNET_CELL_LIMIT {
        return Err(refused(
            "inputs.images[0]",
            &format!("the {width}x{height} image exceeds the engine's tensor limit"),
        ));
    }
    Ok(())
}

fn realesrgan(_: &Value, (width, height): Size) -> Result<(), Error> {
    let (width, height) = (
        u64::from(width) * REALESRGAN_SCALE,
        u64::from(height) * REALESRGAN_SCALE,
    );
    if width.max(height) > REALESRGAN_MAX_OUTPUT_EDGE {
        return Err(refused(
            "inputs.images[0]",
            &format!(
                "the {width}x{height} output exceeds {REALESRGAN_MAX_OUTPUT_EDGE} pixels per edge"
            ),
        ));
    }
    Ok(())
}

fn real_cugan(_: &Value, (width, height): Size) -> Result<(), Error> {
    if width.max(height) > REAL_CUGAN_MAX_EDGE {
        return Err(refused(
            "inputs.images[0]",
            &format!("must be at most {REAL_CUGAN_MAX_EDGE} pixels per edge"),
        ));
    }
    Ok(())
}

fn kandinsky_imagesr(request: &Value, (width, height): Size) -> Result<(), Error> {
    let scale = request["inputs"]["scale"].as_u64().unwrap();
    if kandinsky_imagesr_canvas_bytes(width, height, scale) > KANDINSKY_IMAGESR_TENSOR_LIMIT {
        return Err(refused(
            "inputs.images[0]",
            "the upscaled image exceeds the engine's 1 GiB tensor limit",
        ));
    }
    Ok(())
}

fn seedvr2_written(request: &Value, (width, height): Size) -> Option<(Size, &'static str)> {
    let resolution = request["inputs"]["resolution"].as_u64()?;
    let size = seedvr2_output_size(width, height, resolution as u32)?;
    Some((size, "inputs.resolution"))
}

fn relay_vsr_written(request: &Value, (width, height): Size) -> Option<(Size, &'static str)> {
    let scale = request["inputs"]["scale"].as_u64().unwrap_or(2) as u32;
    Some(((width * scale, height * scale), "inputs.scale"))
}

fn relay_vsr(request: &Value, (width, height): Size) -> Result<(), Error> {
    let frames = frame_count(&request["inputs"]["videos"][0]);
    let window = request["inputs"]["windowSize"].as_u64().unwrap();
    let scale = request["inputs"]["scale"].as_u64().unwrap();
    let (window_bytes, video_bytes) = relay_vsr_output_bytes(width, height, scale, frames, window);
    if window_bytes > RELAY_VSR_WINDOW_LIMIT {
        return Err(refused(
            "inputs.windowSize",
            &format!("a {scale}x upscaled window exceeds the engine's 1 GiB tensor limit"),
        ));
    }
    if video_bytes > RELAY_VSR_VIDEO_LIMIT {
        return Err(refused(
            "inputs.videos[0].frames",
            &format!("the {scale}x upscaled video exceeds the engine's 4 GiB limit"),
        ));
    }
    Ok(())
}

impl Steps {
    fn check(&self, request: &Value) -> Result<(), Error> {
        let Some(value) = request["inputs"][self.key].as_i64() else {
            return Ok(());
        };
        let above = (self.round_up)(value);
        if above == value {
            return Ok(());
        }
        let below = above - self.step;
        let examples = if below > 0 {
            format!("{below} or {above}")
        } else {
            above.to_string()
        };
        Err(refused(
            &format!("inputs.{}", self.key),
            &format!("must be {}, such as {examples}", self.form),
        ))
    }
}

fn check_points(field: &str, points: &Value, (width, height): Size) -> Result<(), Error> {
    for (i, point) in points.as_array().into_iter().flatten().enumerate() {
        let inside = |key: &str, limit: u32| point[key].as_u64().is_some_and(|n| n < limit.into());
        if !(inside("x", width) && inside("y", height)) {
            return Err(refused(
                &format!("{field}[{i}]"),
                &format!("must lie inside the {width}x{height} image"),
            ));
        }
    }
    Ok(())
}

/// Checks the points and the boxes that select subjects against the size of the image.
fn check_subject(inputs: &Value, (width, height): Size) -> Result<(), Error> {
    check_points("inputs.points", &inputs["points"], (width, height))?;
    for (field, region) in boxes(inputs) {
        if !(region["x1"].as_u64().is_some_and(|n| n <= width.into())
            && region["y1"].as_u64().is_some_and(|n| n <= height.into()))
        {
            return Err(refused(
                &field,
                &format!("must lie inside the {width}x{height} image"),
            ));
        }
    }
    Ok(())
}

/// `inputs.box` and `inputs.boxes` with the names of their fields.
fn boxes(inputs: &Value) -> impl Iterator<Item = (String, &Value)> {
    let listed = inputs["boxes"].as_array().into_iter().flatten();
    let named = listed
        .enumerate()
        .map(|(i, region)| (format!("inputs.boxes[{i}]"), region));
    inputs
        .get("box")
        .map(|region| ("inputs.box".to_owned(), region))
        .into_iter()
        .chain(named)
}

fn check_boxes(request: &Value) -> Result<(), Error> {
    for (field, region) in boxes(&request["inputs"]) {
        if !(region["x0"].as_u64() < region["x1"].as_u64()
            && region["y0"].as_u64() < region["y1"].as_u64())
        {
            return Err(refused(&field, "must have x0 below x1 and y0 below y1"));
        }
    }
    Ok(())
}

/// Outside these steps the engine's sigmas are not finite or repeat.
fn check_scheduler_steps(inputs: &Value) -> Result<(), Error> {
    let Some(scheduler) = inputs["scheduler"].as_str() else {
        return Ok(());
    };
    let (min, max) = match scheduler {
        "karras" | "exponential" => (2., f64::INFINITY),
        "lcm" => (1., 50.),
        "smoothstep" => (1., 77.),
        "simple" => (1., 1000.),
        _ => return Ok(()),
    };
    let Some(steps) = inputs["steps"].as_f64() else {
        return Ok(());
    };
    let limit = if steps < min {
        format!("at least {min}")
    } else if steps > max {
        format!("at most {max}")
    } else {
        return Ok(());
    };
    Err(refused(
        "inputs.steps",
        &format!("must be {limit} with the {scheduler} scheduler"),
    ))
}

const RIFE_MAX_FPS: f64 = 120.;

fn rife_fps(request: &Value, field: &str) -> Result<(), Error> {
    if request["inputs"]["videos"][0]["fps"]
        .as_f64()
        .is_some_and(|fps| fps > RIFE_MAX_FPS)
    {
        return Err(refused(
            field,
            &format!("must be at most {RIFE_MAX_FPS} fps"),
        ));
    }
    Ok(())
}

fn sam3(request: &Value) -> Result<(), Error> {
    if request["inputs"]["prompt"].as_str().map_or(0, str::len) > 512 {
        return Err(refused("inputs.prompt", "must be at most 512 bytes"));
    }
    Ok(())
}

const DRAMA3_SPEAKER_TAG: &str = "<|speaker";

fn fish_drama3(request: &Value) -> Result<(), Error> {
    let inputs = &request["inputs"];
    let references = inputs["references"].as_array().map_or(0, Vec::len);
    for (i, reference) in inputs["references"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
    {
        if reference["text"]
            .as_str()
            .is_some_and(|text| text.contains(DRAMA3_SPEAKER_TAG))
        {
            return Err(refused(
                &format!("inputs.references[{i}].text"),
                "must not contain speaker tags",
            ));
        }
    }
    let takes = inputs["previousTakes"].as_array().into_iter().flatten();
    let texts = std::iter::once(("inputs.prompt".to_owned(), &inputs["prompt"])).chain(
        takes
            .enumerate()
            .map(|(i, take)| (format!("inputs.previousTakes[{i}].text"), &take["text"])),
    );
    for (field, text) in texts {
        let mut rest = text.as_str().unwrap_or("");
        while let Some(start) = rest.find(DRAMA3_SPEAKER_TAG) {
            rest = &rest[start + DRAMA3_SPEAKER_TAG.len()..];
            let speaker = rest
                .strip_prefix(':')
                .and_then(|tail| tail.split_once("|>"))
                .filter(|(n, _)| {
                    (1..=2).contains(&n.len())
                        && n.bytes().all(|b| b.is_ascii_digit())
                        && (n.len() == 1 || !n.starts_with('0'))
                });
            let Some((n, tail)) = speaker else {
                return Err(refused(
                    &field,
                    "speaker tags are <|speaker:N|> with N from 0 to 15",
                ));
            };
            let n: usize = n.parse().unwrap();
            if n >= references.max(1) {
                return Err(refused(
                    &field,
                    &format!("speaker {n} has no reference in inputs.references"),
                ));
            }
            rest = tail;
        }
    }
    Ok(())
}

/// Kanji, and the characters that NFKC turns into kanji, as the engine does.
fn is_kanji(c: char) -> bool {
    matches!(c,
        '\u{4e00}'..='\u{9fff}'
        | '\u{2e9f}' | '\u{2ef3}'
        | '\u{2f00}'..='\u{2fd5}'
        | '\u{3038}'..='\u{303a}'
        | '\u{3192}'..='\u{319f}'
        | '\u{3220}'..='\u{3247}'
        | '\u{3280}'..='\u{32b0}'
        | '\u{32c0}'..='\u{32cb}'
        | '\u{32ff}'
        | '\u{3358}'..='\u{3370}'
        | '\u{337b}'..='\u{337f}'
        | '\u{33e0}'..='\u{33fe}'
        | '\u{f900}'..='\u{faff}'
        | '\u{1f210}'..='\u{1f212}'
        | '\u{1f214}'..='\u{1f251}'
        | '\u{2f800}'..='\u{2fa1f}')
}

/// The engine reads kanji only with a dictionary that the weights do not hold, and a session
/// reuses a voice prepared for an `exaggeration` within 1e-6.
fn chatterbox(request: &Value) -> Result<(), Error> {
    let inputs = &request["inputs"];
    if inputs["language"] == "ja" && inputs["prompt"].as_str().unwrap_or("").contains(is_kanji) {
        return Err(refused(
            "inputs.prompt",
            "must be in kana, without kanji, with inputs.language ja",
        ));
    }
    if inputs["exaggeration"]
        .as_f64()
        .is_some_and(|n| (n * 1000.).round() / 1000. != n)
    {
        return Err(refused(
            "inputs.exaggeration",
            "must have at most 3 decimals",
        ));
    }
    Ok(())
}

fn zonos3(request: &Value) -> Result<(), Error> {
    if !request["inputs"]["references"][0].is_object()
        && request["inputs"]["cfgScale"]
            .as_f64()
            .is_some_and(|n| n != 1.)
    {
        return Err(refused(
            "inputs.cfgScale",
            "must be 1 without inputs.references",
        ));
    }
    Ok(())
}

fn anyline(request: &Value) -> Result<(), Error> {
    let inputs = &request["inputs"];
    if inputs["lowerBound"].as_f64() > inputs["upperBound"].as_f64() {
        return Err(refused(
            "inputs.lowerBound",
            "must be at most inputs.upperBound",
        ));
    }
    Ok(())
}

fn irodori_tts(request: &Value) -> Result<(), Error> {
    let inputs = &request["inputs"];
    if inputs["cfgMinT"].as_f64() > inputs["cfgMaxT"].as_f64() {
        return Err(refused("inputs.cfgMinT", "must be at most inputs.cfgMaxT"));
    }
    if inputs["cfgMode"] == "joint" {
        let scales = [
            (true, "textCfgScale"),
            (inputs["references"][0].is_object(), "speakerCfgScale"),
            (
                inputs["instruct"]
                    .as_str()
                    .is_some_and(|s| !s.trim().is_empty()),
                "captionCfgScale",
            ),
        ];
        let mut used = scales
            .iter()
            .filter(|(given, _)| *given)
            .filter_map(|(_, key)| Some((key, inputs[*key].as_f64()?)))
            .filter(|(_, scale)| *scale > 0.);
        if let Some((first, expected)) = used.next()
            && let Some((key, _)) = used.find(|(_, scale)| *scale != expected)
        {
            return Err(refused(
                &format!("inputs.{key}"),
                &format!("must equal inputs.{first} with the joint cfgMode"),
            ));
        }
    }
    Ok(())
}

fn check_cuts(request: &Value) -> Result<(), Error> {
    let frames = frame_count(&request["inputs"]["videos"][0]);
    let cuts = request["inputs"]["cuts"].as_array().into_iter().flatten();
    for (i, cut) in cuts.enumerate() {
        if cut.as_u64().is_none_or(|cut| cut >= frames) {
            return Err(refused(
                &format!("inputs.cuts[{i}]"),
                "must be less than the frame count",
            ));
        }
    }
    Ok(())
}

/// The engine holds the input, the output and the mask, 8 bytes a pixel, in 8 GiB.
const FGT_PIXEL_LIMIT: u64 = (8 << 30) / 8;
const FGT_WINDOW_TOKENS: u64 = 45_000;

/// The frames whose attention window, 11 neighbors and every tenth frame outside them, fits the
/// engine's token limit at its working size.
fn fgt_frame_limit((width, height): Size) -> u64 {
    let (w, h) = (f64::from(width), f64::from(height));
    let scale = [1., 432. / w, 432. / h, (432. * 240. / (w * h)).sqrt()]
        .into_iter()
        .fold(f64::INFINITY, f64::min);
    let patches = |edge: f64| ((edge * scale / 24. + 0.5) as u64).max(1) * 2;
    (FGT_WINDOW_TOKENS / (patches(w) * patches(h)) - 10) * 10
}

fn fgt(request: &Value, (width, height): Size) -> Result<(), Error> {
    check_edges("inputs.videos[0]", (width, height))?;
    check_video_pixels(request, (width, height), FGT_PIXEL_LIMIT)?;
    let limit = fgt_frame_limit((width, height));
    if frame_count(&request["inputs"]["videos"][0]) > limit {
        return Err(refused(
            "inputs.videos[0].frames",
            &format!("must have at most {limit} frames of {width}x{height}"),
        ));
    }
    Ok(())
}

fn frame_count(video: &Value) -> u64 {
    video["frames"].as_array().map_or(0, Vec::len) as u64
}

/// Checks a video of masks against the video it covers.
pub(crate) fn check_video_masks(
    request: &Value,
    video_size: Option<Size>,
    mask_size: Option<Size>,
) -> Result<(), Error> {
    let (Some((width, height)), Some(mask)) = (video_size, mask_size) else {
        return Ok(());
    };
    let (videos, masks) = (&request["inputs"]["videos"], &request["inputs"]["masks"]);
    if mask != (width, height) {
        return Err(refused(
            "inputs.masks[0]",
            &format!("must be {width}x{height}, the size of inputs.videos[0]"),
        ));
    }
    let frames = frame_count(&videos[0]);
    if frame_count(&masks[0]) != frames {
        return Err(refused(
            "inputs.masks[0].frames",
            &format!("must have {frames} frames, as inputs.videos[0]"),
        ));
    }
    let selects = request["inputs"]["trackIds"]
        .as_array()
        .is_some_and(|ids| !ids.is_empty());
    if selects && masks[0]["lossy"] == true {
        return Err(refused(
            "inputs.trackIds",
            "needs inputs.masks[0] as frames, since a WebM does not number the objects",
        ));
    }
    Ok(())
}

fn track_ids(request: &Value) -> Result<(), Error> {
    let ids = request["inputs"]["trackIds"]
        .as_array()
        .into_iter()
        .flatten();
    for (i, id) in ids.enumerate() {
        if id.as_u64().is_none_or(|id| id > u8::MAX.into()) {
            return Err(refused(
                &format!("inputs.trackIds[{i}]"),
                "must be at most 255",
            ));
        }
    }
    Ok(())
}

fn video_depth_anything(request: &Value, (width, height): Size) -> Result<(), Error> {
    let (long, short) = (width.max(height), width.min(height));
    check_edges("inputs.videos[0]", (width, height))?;
    let ratio = f64::from(long) / f64::from(short);
    let input_size = request["inputs"]["inputSize"].as_f64().unwrap();
    if ratio > 1.78 && ((input_size * 1.777 / ratio).floor() / 14.).round_ties_even() < 1. {
        return Err(refused(
            "inputs.inputSize",
            "leaves the shorter edge of so wide or tall a video below 14 pixels",
        ));
    }
    check_video_pixels(request, (width, height), VIDEO_DEPTH_ANYTHING_PIXEL_LIMIT)
}

fn depth_anything3_input(request: &Value, (width, height): Size) -> Result<(), Error> {
    let input_size = request["inputs"]["inputSize"].as_f64().unwrap();
    let scale = input_size / f64::from(width.max(height));
    let short = (f64::from(width.min(height)) * scale).round_ties_even();
    if short < 7.0 {
        return Err(refused(
            "inputs.inputSize",
            "must resize the shorter edge to at least 7 pixels",
        ));
    }
    Ok(())
}

fn cotracker3(request: &Value, (width, height): Size) -> Result<(), Error> {
    if width.min(height) < 2 || width.max(height) > IMAGING_MAX_EDGE {
        return Err(refused(
            "inputs.videos[0]",
            &format!("must be 2 to {IMAGING_MAX_EDGE} pixels per edge"),
        ));
    }
    let points = request["inputs"]["points"].as_array().map_or(0, Vec::len);
    let limit = cotracker3_frame_limit(points as u64);
    if frame_count(&request["inputs"]["videos"][0]) > limit {
        return Err(refused(
            "inputs.videos[0].frames",
            &format!("must be at most {limit} with so many points"),
        ));
    }
    check_points(
        "inputs.points",
        &request["inputs"]["points"],
        (width, height),
    )?;
    check_video_pixels(request, (width, height), COTRACKER3_PIXEL_LIMIT)
}

/// The most frames whose attention maps and correlations the engine can index.
fn cotracker3_frame_limit(points: u64) -> u64 {
    let limit = i32::MAX as u64;
    let points = points + COTRACKER3_SUPPORT_POINTS;
    (limit / (8 * (points + 64)))
        .isqrt()
        .min(limit / (49 * 128 * points) - 1)
        .min(1028)
}

fn check_video_pixels(request: &Value, (width, height): Size, limit: u64) -> Result<(), Error> {
    let frames = frame_count(&request["inputs"]["videos"][0]);
    let frame = u64::from(width) * u64::from(height);
    if frames * frame > limit {
        return Err(refused(
            "inputs.videos[0].frames",
            &format!(
                "must have at most {limit} pixels in all: {} frames of {width}x{height}",
                limit / frame
            ),
        ));
    }
    Ok(())
}

/// The engine holds the RGB8 input and the float32 depth of the whole video, 7 bytes a pixel, in 8 GiB.
const VIDEO_DEPTH_ANYTHING_PIXEL_LIMIT: u64 = (8 << 30) / 7;
/// The engine holds the RGB8 input and a mask for every frame, 4 bytes a pixel, in 8 GiB.
const SAM3_1_PIXEL_LIMIT: u64 = (8 << 30) / 4;
/// The engine holds the RGB8 input and the float32 depth and points of the whole video, 19 bytes a
/// pixel, in 8 GiB.
const DEPTH_ANYTHING3_PIXEL_LIMIT: u64 = (8 << 30) / 19;
/// The engine holds the RGB8 input, 3 bytes a pixel, in 8 GiB.
const COTRACKER3_PIXEL_LIMIT: u64 = (8 << 30) / 3;
/// The engine tracks a grid of 6 × 6 points besides the given ones.
const COTRACKER3_SUPPORT_POINTS: u64 = 36;
const WEBM_MAX_EDGE: u32 = 16383;
const RELAY_VSR_WINDOW_LIMIT: u64 = 1 << 30;
const RELAY_VSR_VIDEO_LIMIT: u64 = 4 << 30;

fn relay_vsr_output_bytes(
    width: u32,
    height: u32,
    scale: u64,
    frames: u64,
    window: u64,
) -> (u64, u64) {
    let frame = u64::from(width) * scale * u64::from(height) * scale * 3;
    (frame * window.min(frames), frame * frames)
}

const KANDINSKY_IMAGESR_TENSOR_LIMIT: u64 = 1 << 30;

fn kandinsky_imagesr_canvas_bytes(width: u32, height: u32, scale: u64) -> u64 {
    let tile = 1024 / scale;
    let edge = |n: u32| u64::from(n).max(tile) * scale;
    edge(width) * edge(height) * 3 * 4
}

pub(crate) fn upscale_factor(
    family: &str,
    request: &Value,
    video_size: Option<Size>,
) -> Result<i64, Error> {
    let (Some(resolution), Some((width, height)), "seedvr2") =
        (request["inputs"]["resolution"].as_u64(), video_size, family)
    else {
        return Ok(1);
    };
    seedvr2_output_size(width, height, resolution as u32)
        .ok_or_else(|| refused("inputs.resolution", "output dimensions overflow"))?;
    Ok(resolution.div_ceil(u64::from(width.min(height))) as i64)
}

pub(crate) fn h3_takes_references(variant: Option<&str>) -> bool {
    matches!(variant, Some("ref2va" | "ref2va_base"))
}

/// Replaces a video's `duration` with the `length` it stands for.
pub(super) fn resolve_duration(
    operation: &Operation,
    body: &Value,
    request: &mut Value,
) -> Result<(), Error> {
    let Some(length) = &rules(&operation.family).steps else {
        return Ok(());
    };
    let Some(InputType::Integer { max, .. }) = operation.inputs.get(length.key).map(|i| &i.kind)
    else {
        return Ok(());
    };
    let Some(duration) = request["inputs"]["duration"].as_f64() else {
        return Ok(());
    };
    if body["inputs"].get("length").is_some() {
        return Err(refused(
            "inputs.duration",
            "cannot be combined with inputs.length",
        ));
    }
    let frames = (duration * request["inputs"]["fps"].as_f64().unwrap()).round();
    if frames > *max as f64 || (length.round_up)(frames as i64) > *max {
        return Err(refused(
            "inputs.duration",
            &format!("must give at most {max} frames"),
        ));
    }
    let inputs = request["inputs"].as_object_mut().unwrap();
    inputs.remove("duration");
    inputs.insert("length".into(), (length.round_up)(frames as i64).into());
    Ok(())
}

/// Replaces the negative `frame` and `frames` of `formats`, which count from the end.
pub(crate) fn resolve_frames(request: &mut Value) -> Result<(), Error> {
    let formats = &request["formats"];
    if formats["frame"].is_null() && formats["frames"].is_null() {
        return Ok(());
    }
    let count = request["inputs"]["length"]
        .as_u64()
        .or_else(|| {
            request["inputs"]["videos"][0]["frames"]
                .as_array()
                .map(|frames| frames.len() as u64 * frame_multiplier(request))
        })
        .ok_or_else(|| Error::internal("video output without a frame count"))?
        as i64;
    let resolve = |frame: &mut Value, field: &str| {
        let index = frame
            .as_i64()
            .map(|n| if n < 0 { n.saturating_add(count) } else { n })
            .filter(|n| (0..count).contains(n))
            .ok_or_else(|| refused(field, &format!("must be from {} to {}", -count, count - 1)))?;
        *frame = index.into();
        Ok::<(), Error>(())
    };
    let formats = &mut request["formats"];
    if let Some(frame) = formats.get_mut("frame") {
        resolve(frame, "formats.frame")?;
    }
    if let Some(frames) = formats.get_mut("frames").and_then(Value::as_array_mut) {
        for (i, frame) in frames.iter_mut().enumerate() {
            resolve(frame, &format!("formats.frames[{i}]"))?;
        }
        let mut seen = std::collections::HashSet::new();
        if let Some(i) = frames.iter().position(|frame| !seen.insert(frame.as_i64())) {
            return Err(refused(
                &format!("formats.frames[{i}]"),
                "must not repeat a frame",
            ));
        }
    }
    Ok(())
}

/// The output frames for each frame of the input video.
pub(crate) fn frame_multiplier(request: &Value) -> u64 {
    if request["operation"] == "video.interpolate" {
        2
    } else {
        1
    }
}

pub(crate) fn output_fps(request: &Value) -> Option<Value> {
    let fps = [
        &request["inputs"]["fps"],
        &request["inputs"]["videos"][0]["fps"],
    ]
    .into_iter()
    .find(|fps| fps.is_number())?;
    let multiplier = frame_multiplier(request);
    Some(match fps.as_u64() {
        Some(fps) => (fps * multiplier).into(),
        None => (fps.as_f64()? * multiplier as f64).into(),
    })
}

fn stable_audio(request: &Value) -> Result<(), Error> {
    for key in ["prompt", "negativePrompt"] {
        if request["inputs"][key]
            .as_str()
            .is_some_and(|s| s.contains('|'))
        {
            return Err(refused(&format!("inputs.{key}"), "must not contain |"));
        }
    }
    Ok(())
}

fn ideogram4(request: &Value) -> Result<(), Error> {
    let caption = request["inputs"]["prompt"]
        .as_str()
        .and_then(|s| serde_json::from_str::<Value>(s).ok());
    if !caption.is_some_and(|c| c["compositional_deconstruction"].is_object()) {
        return Err(refused(
            "inputs.prompt",
            "must be a JSON caption with compositional_deconstruction",
        ));
    }
    Ok(())
}

fn minimax_h3_ref2va(request: &Value) -> Result<(), Error> {
    let inputs = &request["inputs"];
    let items = |key: &str| inputs[key].as_array().into_iter().flatten();
    let beyond = |frame: &Value| {
        inputs["length"]
            .as_i64()
            .is_some_and(|length| frame.as_i64().is_some_and(|frame| frame >= length))
    };
    for key in ["guideImages", "guideAudios"] {
        if items(key).any(|guide| beyond(&guide["frame"])) {
            return Err(invalid(&format!("inputs.{key}")));
        }
    }
    check_videos(request)
}

pub(crate) fn check_videos(request: &Value) -> Result<(), Error> {
    let videos = request["inputs"]["videos"].as_array().into_iter().flatten();
    for (i, video) in videos.enumerate() {
        let Some(frames) = video["frames"].as_array() else {
            continue;
        };
        let fps = video["fps"].as_f64().unwrap_or(24.);
        if h3_reference_frames(frames.len(), fps) < H3_MIN_REFERENCE_FRAMES {
            return Err(refused(
                &format!("inputs.videos[{i}].frames"),
                "needs at least 5 frames at 24 fps",
            ));
        }
    }
    Ok(())
}

fn fibo2(request: &Value) -> Result<(), Error> {
    let inputs = &request["inputs"];
    if inputs["images"].as_array().map_or(0, Vec::len) != 1 {
        return Ok(());
    }
    let tokens = |edge: &Value| edge.as_u64().unwrap_or(0).div_ceil(32);
    if tokens(&inputs["width"]) * tokens(&inputs["height"]) >= 4096 {
        return Err(refused(
            "inputs.images",
            "the reference at the output size exceeds the 4096-token context",
        ));
    }
    Ok(())
}

pub(crate) fn seedvr2_output_size(width: u32, height: u32, resolution: u32) -> Option<Size> {
    let short = width.min(height);
    if short == 0 || resolution == 0 {
        return None;
    }
    let scale = |edge: u32| {
        let scaled = u64::from(edge) * u64::from(resolution) + u64::from(short / 2);
        u32::try_from(scaled / u64::from(short)).ok()
    };
    Some((scale(width)?, scale(height)?))
}

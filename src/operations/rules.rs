use super::registry::{error, invalid};
use crate::error::{Code, Error};
use serde_json::Value;

pub(crate) const H3_MIN_REFERENCE_FRAMES: i64 = 5;

pub(crate) fn h3_reference_frames(frames: usize, fps: f64) -> i64 {
    (frames as f64 * 24. / fps).round() as i64
}

pub(crate) fn prepare_component(family: &str) -> Option<&'static str> {
    matches!(family, "fish_drama3" | "qwen3_tts").then_some("asr")
}

pub(crate) fn prepares_request(family: &str, component: &str) -> bool {
    prepare_component(family) == Some(component)
}

pub(crate) const QWEN3_ALIGNER_LANGUAGES: [&str; 11] = [
    "de", "en", "es", "fr", "it", "ja", "ko", "pt", "ru", "yue", "zh",
];

pub(crate) fn min_audio_seconds(family: &str) -> Option<f64> {
    match family {
        "cohere_asr2" => Some(0.02),
        "beat_this" => Some(0.024),
        _ => None,
    }
}

pub(crate) fn max_audio_channels(family: &str) -> Option<u16> {
    matches!(family, "bs_roformer" | "htdemucs").then_some(2)
}

pub(crate) fn rejects_silent_audio(family: &str) -> bool {
    family == "sidon"
}

pub(super) fn unused_component(family: &str, key: &str, body: &Value) -> bool {
    if (family, key) == ("qwen3_asr", "aligner") {
        let params = &body["params"];
        return params["timestamps"] == false
            || params["language"]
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

pub(crate) const IMAGING_FAMILIES: [&str; 30] = [
    "moge2",
    "moge3",
    "depth_anything3",
    "ben2",
    "birefnet",
    "vitmatte",
    "sam",
    "sam2_1",
    "sam3",
    "sam3_1",
    "rf_detr",
    "anyline",
    "lama",
    "realesrgan",
    "real_cugan",
    "nafnet",
    "siglip2",
    "dinov2",
    "rife",
    "fgt",
    "transnet2",
    "video_depth_anything",
    "videoprism",
    "ddcolor",
    "rtmw",
    "dwpose",
    "yunet",
    "git",
    "videomae",
    "cotracker3",
];

/// Whether imaging.cpp runs the family.
pub(crate) fn imaging(family: &str) -> bool {
    IMAGING_FAMILIES.contains(&family)
}

pub(crate) const IMAGING_MAX_EDGE: u32 = 16384;
const REALESRGAN_SCALE: u64 = 4;
const REALESRGAN_MAX_OUTPUT_EDGE: u32 = 16384;
/// The scale, 2 or 4, is known only once the model is loaded.
const REAL_CUGAN_MAX_EDGE: u32 = 4096;
/// The engine rejects this many padded pixels on CUDA and ROCm.
const NAFNET_PIXEL_LIMIT: u64 = 33_554_432;
/// Cells of 4 × 4 pixels that the engine can hold.
const YUNET_CELL_LIMIT: u64 = i32::MAX as u64 / 64;
const RIFE_PIXEL_LIMIT: u64 = 1 << 24;

/// Checks the uploaded images of an imaging.cpp family against each other and the params.
pub(crate) fn check_images(
    family: &str,
    request: &Value,
    sizes: &[(String, (u32, u32))],
) -> Result<(), Error> {
    if !imaging(family) {
        return Ok(());
    }
    for (field, (width, height)) in sizes {
        if (*width).max(*height) > IMAGING_MAX_EDGE {
            return Err(error(
                Code::InputInvalid,
                field,
                &format!("must be at most {IMAGING_MAX_EDGE} pixels per edge"),
            ));
        }
    }
    let size = |field: &str| sizes.iter().find(|(f, _)| f == field).map(|(_, s)| *s);
    let Some((width, height)) = size("inputs.images[0]") else {
        return Ok(());
    };
    if let Some(mask) = size("inputs.masks[0]")
        && mask != (width, height)
    {
        return Err(error(
            Code::InputInvalid,
            "inputs.masks[0]",
            &format!("must be {width}x{height}, the size of inputs.images[0]"),
        ));
    }
    let params = &request["params"];
    if family == "depth_anything3" {
        depth_anything3_input(params, (width, height))?;
    }
    if family == "anyline" {
        let scale = params["inputSize"].as_f64().unwrap() / f64::from(width.min(height));
        let long = (f64::from(width.max(height)) * scale).round_ties_even();
        if long > f64::from(IMAGING_MAX_EDGE) {
            return Err(error(
                Code::InputInvalid,
                "params.inputSize",
                &format!("must resize the longer edge to at most {IMAGING_MAX_EDGE} pixels"),
            ));
        }
    }
    if family == "nafnet"
        && u64::from(width).next_multiple_of(16) * u64::from(height).next_multiple_of(16)
            >= NAFNET_PIXEL_LIMIT
    {
        return Err(error(
            Code::InputInvalid,
            "inputs.images[0]",
            &format!(
                "must have fewer than {NAFNET_PIXEL_LIMIT} pixels with each edge rounded up to a multiple of 16"
            ),
        ));
    }
    if family == "yunet" {
        let cells = |edge: u32| u64::from(edge).next_multiple_of(32) / 4 + 2;
        if cells(width) * cells(height) > YUNET_CELL_LIMIT {
            return Err(error(
                Code::InputInvalid,
                "inputs.images[0]",
                &format!("the {width}x{height} image exceeds the engine's tensor limit"),
            ));
        }
    }
    check_subject(params, (width, height))
}

fn check_points(field: &str, points: &Value, (width, height): (u32, u32)) -> Result<(), Error> {
    for (i, point) in points.as_array().into_iter().flatten().enumerate() {
        let inside = |key: &str, limit: u32| point[key].as_u64().is_some_and(|n| n < limit.into());
        if !(inside("x", width) && inside("y", height)) {
            return Err(error(
                Code::InputInvalid,
                &format!("{field}[{i}]"),
                &format!("must lie inside the {width}x{height} image"),
            ));
        }
    }
    Ok(())
}

/// Checks the points and the boxes that select subjects against the size of the image.
fn check_subject(params: &Value, (width, height): (u32, u32)) -> Result<(), Error> {
    check_points("params.points", &params["points"], (width, height))?;
    for (field, region) in boxes(params) {
        if !(region["x1"].as_u64().is_some_and(|n| n <= width.into())
            && region["y1"].as_u64().is_some_and(|n| n <= height.into()))
        {
            return Err(error(
                Code::InputInvalid,
                &field,
                &format!("must lie inside the {width}x{height} image"),
            ));
        }
    }
    Ok(())
}

/// `params.box` and `params.boxes` with the names of their fields.
fn boxes(params: &Value) -> impl Iterator<Item = (String, &Value)> {
    let listed = params["boxes"].as_array().into_iter().flatten();
    let named = listed
        .enumerate()
        .map(|(i, region)| (format!("params.boxes[{i}]"), region));
    params
        .get("box")
        .map(|region| ("params.box".to_owned(), region))
        .into_iter()
        .chain(named)
}

fn check_boxes(request: &Value) -> Result<(), Error> {
    for (field, region) in boxes(&request["params"]) {
        if !(region["x0"].as_u64() < region["x1"].as_u64()
            && region["y0"].as_u64() < region["y1"].as_u64())
        {
            return Err(error(
                Code::InputInvalid,
                &field,
                "must have x0 below x1 and y0 below y1",
            ));
        }
    }
    Ok(())
}

/// Outside these steps the engine's sigmas are not finite or repeat.
fn check_scheduler_steps(params: &Value) -> Result<(), Error> {
    let Some(scheduler) = params["scheduler"].as_str() else {
        return Ok(());
    };
    let (min, max) = match scheduler {
        "karras" | "exponential" => (2., f64::INFINITY),
        "lcm" => (1., 50.),
        "smoothstep" => (1., 77.),
        "simple" => (1., 1000.),
        _ => return Ok(()),
    };
    let Some(steps) = params["steps"].as_f64() else {
        return Ok(());
    };
    let limit = if steps < min {
        format!("at least {min}")
    } else if steps > max {
        format!("at most {max}")
    } else {
        return Ok(());
    };
    Err(error(
        Code::InputInvalid,
        "params.steps",
        &format!("must be {limit} with the {scheduler} scheduler"),
    ))
}

pub(super) fn check(family: &str, variant: Option<&str>, request: &Value) -> Result<(), Error> {
    check_scheduler_steps(&request["params"])?;
    if family == "minimax_h3" {
        check_stepped(request, "length", "17n + 5", 17, h3_frame_count)?;
        if h3_takes_references(variant) {
            return minimax_h3_ref2va(request);
        }
    }
    match family {
        "seedvr2" => seedvr2(request),
        "stable_audio" => stable_audio(request),
        "fibo2" => fibo2(request),
        "ideogram4" => ideogram4(request),
        "ltx2" => check_stepped(request, "length", "8n + 1", 8, ltx2_frame_count),
        "anyline" => anyline(request),
        "irodori_tts" => irodori_tts(request),
        "zonos3" => zonos3(request),
        "fish_drama3" => fish_drama3(request),
        "sam" | "sam2_1" | "rtmw" | "dwpose" => check_boxes(request),
        "sam3" | "sam3_1" => sam3(request),
        "rife" => rife_fps(request, "inputs.videos[0].fps"),
        "fgt" => track_ids(request),
        _ => Ok(()),
    }
}

const RIFE_MAX_FPS: f64 = 120.;

fn rife_fps(request: &Value, field: &str) -> Result<(), Error> {
    if request["inputs"]["videos"][0]["fps"]
        .as_f64()
        .is_some_and(|fps| fps > RIFE_MAX_FPS)
    {
        return Err(error(
            Code::InputInvalid,
            field,
            &format!("must be at most {RIFE_MAX_FPS} fps"),
        ));
    }
    Ok(())
}

fn sam3(request: &Value) -> Result<(), Error> {
    if request["inputs"]["prompt"].as_str().map_or(0, str::len) > 512 {
        return Err(error(
            Code::InputInvalid,
            "inputs.prompt",
            "must be at most 512 bytes",
        ));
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
            return Err(error(
                Code::InputInvalid,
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
                return Err(error(
                    Code::InputInvalid,
                    &field,
                    "speaker tags are <|speaker:N|> with N from 0 to 15",
                ));
            };
            let n: usize = n.parse().unwrap();
            if n >= references.max(1) {
                return Err(error(
                    Code::InputInvalid,
                    &field,
                    &format!("speaker {n} has no reference in inputs.references"),
                ));
            }
            rest = tail;
        }
    }
    Ok(())
}

fn zonos3(request: &Value) -> Result<(), Error> {
    if !request["inputs"]["references"][0].is_object()
        && request["params"]["cfgScale"]
            .as_f64()
            .is_some_and(|n| n != 1.)
    {
        return Err(error(
            Code::InputInvalid,
            "params.cfgScale",
            "must be 1 without inputs.references",
        ));
    }
    Ok(())
}

fn anyline(request: &Value) -> Result<(), Error> {
    let params = &request["params"];
    if params["lowerBound"].as_f64() > params["upperBound"].as_f64() {
        return Err(error(
            Code::InputInvalid,
            "params.lowerBound",
            "must be at most params.upperBound",
        ));
    }
    Ok(())
}

fn irodori_tts(request: &Value) -> Result<(), Error> {
    let (inputs, params) = (&request["inputs"], &request["params"]);
    if params["cfgMinT"].as_f64() > params["cfgMaxT"].as_f64() {
        return Err(error(
            Code::InputInvalid,
            "params.cfgMinT",
            "must be at most params.cfgMaxT",
        ));
    }
    if params["cfgMode"] == "joint" {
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
            .filter_map(|(_, key)| Some((key, params[*key].as_f64()?)))
            .filter(|(_, scale)| *scale > 0.);
        if let Some((first, expected)) = used.next()
            && let Some((key, _)) = used.find(|(_, scale)| *scale != expected)
        {
            return Err(error(
                Code::InputInvalid,
                &format!("params.{key}"),
                &format!("must equal params.{first} with the joint cfgMode"),
            ));
        }
    }
    Ok(())
}

fn check_cuts(request: &Value) -> Result<(), Error> {
    let frames = request["inputs"]["videos"][0]["frames"]
        .as_array()
        .map_or(0, Vec::len) as u64;
    let cuts = request["params"]["cuts"].as_array().into_iter().flatten();
    for (i, cut) in cuts.enumerate() {
        if cut.as_u64().is_none_or(|cut| cut >= frames) {
            return Err(error(
                Code::InputInvalid,
                &format!("params.cuts[{i}]"),
                "must be less than the frame count",
            ));
        }
    }
    Ok(())
}

pub(crate) fn check_output_size(
    family: &str,
    request: &Value,
    image_size: Option<(u32, u32)>,
    video_size: Option<(u32, u32)>,
) -> Result<(), Error> {
    if request["formats"]["video"] == "webm" {
        let output = match (family, video_size) {
            ("seedvr2", Some((width, height))) => request["params"]["resolution"]
                .as_u64()
                .and_then(|resolution| seedvr2_output_size(width, height, resolution as u32))
                .map(|size| (size, "params.resolution")),
            ("relay_vsr", Some((width, height))) => {
                let scale = request["params"]["scale"].as_u64().unwrap_or(2) as u32;
                Some(((width * scale, height * scale), "params.scale"))
            }
            ("rife" | "fgt" | "sam2_1" | "sam3_1" | "video_depth_anything", Some(size)) => {
                Some((size, "inputs.videos[0]"))
            }
            _ => None,
        };
        if let Some(((width, height), field)) = output
            && width.max(height) > WEBM_MAX_EDGE
        {
            return Err(error(
                Code::InputInvalid,
                field,
                &format!(
                    "the {width}x{height} output exceeds the WebM limit of {WEBM_MAX_EDGE} pixels per edge"
                ),
            ));
        }
    }
    match (family, image_size, video_size) {
        ("realesrgan", Some((width, height)), _)
            if u64::from(width.max(height)) * REALESRGAN_SCALE
                > u64::from(REALESRGAN_MAX_OUTPUT_EDGE) =>
        {
            return Err(error(
                Code::InputInvalid,
                "inputs.images[0]",
                &format!(
                    "the {}x{} output exceeds {REALESRGAN_MAX_OUTPUT_EDGE} pixels per edge",
                    u64::from(width) * REALESRGAN_SCALE,
                    u64::from(height) * REALESRGAN_SCALE
                ),
            ));
        }
        ("real_cugan", Some((width, height)), _) if width.max(height) > REAL_CUGAN_MAX_EDGE => {
            return Err(error(
                Code::InputInvalid,
                "inputs.images[0]",
                &format!("must be at most {REAL_CUGAN_MAX_EDGE} pixels per edge"),
            ));
        }
        ("kandinsky_imagesr", Some((width, height)), _) => {
            let scale = request["params"]["scale"].as_u64().unwrap();
            if kandinsky_imagesr_canvas_bytes(width, height, scale) > KANDINSKY_IMAGESR_TENSOR_LIMIT
            {
                return Err(error(
                    Code::InputInvalid,
                    "inputs.images[0]",
                    "the upscaled image exceeds the engine's 1 GiB tensor limit",
                ));
            }
        }
        ("rife", _, Some((width, height))) => {
            rife_fps(request, "inputs.videos[0]")?;
            check_cuts(request)?;
            let padded = |edge: u32| u64::from(edge).next_multiple_of(128);
            if width.max(height) > IMAGING_MAX_EDGE
                || padded(width) * padded(height) > RIFE_PIXEL_LIMIT
            {
                return Err(error(
                    Code::InputInvalid,
                    "inputs.videos[0]",
                    &format!(
                        "must be at most {IMAGING_MAX_EDGE} pixels per edge and {RIFE_PIXEL_LIMIT} pixels, with both edges rounded up to a multiple of 128"
                    ),
                ));
            }
        }
        (
            "transnet2" | "rf_detr" | "sam2_1" | "sam3_1" | "videoprism" | "git" | "videomae",
            _,
            Some((width, height)),
        ) => {
            check_cuts(request)?;
            check_subject(&request["params"], (width, height))?;
            if width.max(height) > IMAGING_MAX_EDGE {
                return Err(error(
                    Code::InputInvalid,
                    "inputs.videos[0]",
                    &format!("must be at most {IMAGING_MAX_EDGE} pixels per edge"),
                ));
            }
            if family == "sam3_1" {
                check_video_pixels(request, (width, height), SAM3_1_PIXEL_LIMIT)?;
            }
        }
        ("depth_anything3", _, Some((width, height))) => {
            if width.max(height) > IMAGING_MAX_EDGE {
                return Err(error(
                    Code::InputInvalid,
                    "inputs.videos[0]",
                    &format!("must be at most {IMAGING_MAX_EDGE} pixels per edge"),
                ));
            }
            depth_anything3_input(&request["params"], (width, height))?;
            check_video_pixels(request, (width, height), DEPTH_ANYTHING3_PIXEL_LIMIT)?;
        }
        ("cotracker3", _, Some(size)) => {
            cotracker3(request, size)?;
        }
        ("fgt", _, Some(size)) => {
            fgt(request, size)?;
        }
        ("video_depth_anything", _, Some(size)) => {
            video_depth_anything(request, size)?;
        }
        ("relay_vsr", _, Some((width, height))) => {
            let frames = request["inputs"]["videos"][0]["frames"]
                .as_array()
                .map_or(0, Vec::len) as u64;
            let window = request["params"]["windowSize"].as_u64().unwrap();
            let scale = request["params"]["scale"].as_u64().unwrap();
            let (window_bytes, video_bytes) =
                relay_vsr_output_bytes(width, height, scale, frames, window);
            if window_bytes > RELAY_VSR_WINDOW_LIMIT {
                return Err(error(
                    Code::InputInvalid,
                    "params.windowSize",
                    &format!("a {scale}x upscaled window exceeds the engine's 1 GiB tensor limit"),
                ));
            }
            if video_bytes > RELAY_VSR_VIDEO_LIMIT {
                return Err(error(
                    Code::InputInvalid,
                    "inputs.videos[0].frames",
                    &format!("the {scale}x upscaled video exceeds the engine's 4 GiB limit"),
                ));
            }
        }
        _ => {}
    }
    Ok(())
}

/// The engine holds the input, the output and the mask, 8 bytes a pixel, in 8 GiB.
const FGT_PIXEL_LIMIT: u64 = (8 << 30) / 8;
const FGT_WINDOW_TOKENS: u64 = 45_000;

/// The frames whose attention window, 11 neighbors and every tenth frame outside them, fits the
/// engine's token limit at its working size.
fn fgt_frame_limit((width, height): (u32, u32)) -> u64 {
    let (w, h) = (f64::from(width), f64::from(height));
    let scale = [1., 432. / w, 432. / h, (432. * 240. / (w * h)).sqrt()]
        .into_iter()
        .fold(f64::INFINITY, f64::min);
    let patches = |edge: f64| ((edge * scale / 24. + 0.5) as u64).max(1) * 2;
    (FGT_WINDOW_TOKENS / (patches(w) * patches(h)) - 10) * 10
}

fn fgt(request: &Value, (width, height): (u32, u32)) -> Result<(), Error> {
    if width.max(height) > IMAGING_MAX_EDGE {
        return Err(error(
            Code::InputInvalid,
            "inputs.videos[0]",
            &format!("must be at most {IMAGING_MAX_EDGE} pixels per edge"),
        ));
    }
    check_video_pixels(request, (width, height), FGT_PIXEL_LIMIT)?;
    let limit = fgt_frame_limit((width, height));
    if frame_count(&request["inputs"]["videos"][0]) > limit {
        return Err(error(
            Code::InputInvalid,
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
    video_size: Option<(u32, u32)>,
    mask_size: Option<(u32, u32)>,
) -> Result<(), Error> {
    let (Some((width, height)), Some(mask)) = (video_size, mask_size) else {
        return Ok(());
    };
    let (videos, masks) = (&request["inputs"]["videos"], &request["inputs"]["masks"]);
    if mask != (width, height) {
        return Err(error(
            Code::InputInvalid,
            "inputs.masks[0]",
            &format!("must be {width}x{height}, the size of inputs.videos[0]"),
        ));
    }
    let frames = frame_count(&videos[0]);
    if frame_count(&masks[0]) != frames {
        return Err(error(
            Code::InputInvalid,
            "inputs.masks[0].frames",
            &format!("must have {frames} frames, as inputs.videos[0]"),
        ));
    }
    let selects = request["params"]["trackIds"]
        .as_array()
        .is_some_and(|ids| !ids.is_empty());
    if selects && masks[0]["lossy"] == true {
        return Err(error(
            Code::InputInvalid,
            "params.trackIds",
            "needs inputs.masks[0] as frames, since a WebM does not number the objects",
        ));
    }
    Ok(())
}

fn track_ids(request: &Value) -> Result<(), Error> {
    let ids = request["params"]["trackIds"]
        .as_array()
        .into_iter()
        .flatten();
    for (i, id) in ids.enumerate() {
        if id.as_u64().is_none_or(|id| id > u8::MAX.into()) {
            return Err(error(
                Code::InputInvalid,
                &format!("params.trackIds[{i}]"),
                "must be at most 255",
            ));
        }
    }
    Ok(())
}

fn video_depth_anything(request: &Value, (width, height): (u32, u32)) -> Result<(), Error> {
    let (long, short) = (width.max(height), width.min(height));
    if long > IMAGING_MAX_EDGE {
        return Err(error(
            Code::InputInvalid,
            "inputs.videos[0]",
            &format!("must be at most {IMAGING_MAX_EDGE} pixels per edge"),
        ));
    }
    let ratio = f64::from(long) / f64::from(short);
    let input_size = request["params"]["inputSize"].as_f64().unwrap();
    if ratio > 1.78 && ((input_size * 1.777 / ratio).floor() / 14.).round_ties_even() < 1. {
        return Err(error(
            Code::InputInvalid,
            "params.inputSize",
            "leaves the shorter edge of so wide or tall a video below 14 pixels",
        ));
    }
    check_video_pixels(request, (width, height), VIDEO_DEPTH_ANYTHING_PIXEL_LIMIT)
}

fn depth_anything3_input(params: &Value, (width, height): (u32, u32)) -> Result<(), Error> {
    let scale = params["inputSize"].as_f64().unwrap() / f64::from(width.max(height));
    let short = (f64::from(width.min(height)) * scale).round_ties_even();
    if short < 7.0 {
        return Err(error(
            Code::InputInvalid,
            "params.inputSize",
            "must resize the shorter edge to at least 7 pixels",
        ));
    }
    Ok(())
}

fn cotracker3(request: &Value, (width, height): (u32, u32)) -> Result<(), Error> {
    if width.min(height) < 2 || width.max(height) > IMAGING_MAX_EDGE {
        return Err(error(
            Code::InputInvalid,
            "inputs.videos[0]",
            &format!("must be 2 to {IMAGING_MAX_EDGE} pixels per edge"),
        ));
    }
    let count = |items: &Value| items.as_array().map_or(0, Vec::len) as u64;
    let limit = cotracker3_frame_limit(count(&request["inputs"]["points"]));
    if count(&request["inputs"]["videos"][0]["frames"]) > limit {
        return Err(error(
            Code::InputInvalid,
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

fn check_video_pixels(
    request: &Value,
    (width, height): (u32, u32),
    limit: u64,
) -> Result<(), Error> {
    let frames = request["inputs"]["videos"][0]["frames"]
        .as_array()
        .map_or(0, Vec::len) as u64;
    let frame = u64::from(width) * u64::from(height);
    if frames * frame > limit {
        return Err(error(
            Code::InputInvalid,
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
    video_size: Option<(u32, u32)>,
) -> Result<i64, Error> {
    let (Some(resolution), Some((width, height)), "seedvr2") =
        (request["params"]["resolution"].as_u64(), video_size, family)
    else {
        return Ok(1);
    };
    seedvr2_output_size(width, height, resolution as u32).ok_or_else(|| {
        error(
            Code::InputInvalid,
            "params.resolution",
            "output dimensions overflow",
        )
    })?;
    Ok(resolution.div_ceil(u64::from(width.min(height))) as i64)
}

pub(crate) fn h3_takes_references(variant: Option<&str>) -> bool {
    matches!(variant, Some("ref2va" | "ref2va_base"))
}

fn h3_frame_count(length: i64) -> i64 {
    let length = length.max(5);
    5 + (length - 5 + 16) / 17 * 17
}

fn ltx2_frame_count(length: i64) -> i64 {
    1 + (length.max(1) + 6) / 8 * 8
}

/// Replaces a video's `duration` with the `length` it stands for.
pub(super) fn resolve_duration(
    operation: &Value,
    body: &Value,
    request: &mut Value,
) -> Result<(), Error> {
    let frame_count = match operation["family"].as_str() {
        Some("minimax_h3") => h3_frame_count,
        Some("ltx2") => ltx2_frame_count,
        _ => return Ok(()),
    };
    let Some(duration) = request["params"]["duration"].as_f64() else {
        return Ok(());
    };
    if body["params"].get("length").is_some() {
        return Err(error(
            Code::InputInvalid,
            "params.duration",
            "cannot be combined with params.length",
        ));
    }
    let max = operation["params"]["length"]["max"].as_i64().unwrap();
    let frames = (duration * request["params"]["fps"].as_f64().unwrap()).round();
    if frames > max as f64 || frame_count(frames as i64) > max {
        return Err(error(
            Code::InputInvalid,
            "params.duration",
            &format!("must give at most {max} frames"),
        ));
    }
    let params = request["params"].as_object_mut().unwrap();
    params.remove("duration");
    params.insert("length".into(), frame_count(frames as i64).into());
    Ok(())
}

/// Replaces the negative `frame` and `frames` of `formats`, which count from the end.
pub(crate) fn resolve_frames(request: &mut Value) -> Result<(), Error> {
    let formats = &request["formats"];
    if formats["frame"].is_null() && formats["frames"].is_null() {
        return Ok(());
    }
    let count = request["params"]["length"]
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
            .ok_or_else(|| {
                error(
                    Code::InputInvalid,
                    field,
                    &format!("must be from {} to {}", -count, count - 1),
                )
            })?;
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
            return Err(error(
                Code::InputInvalid,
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
        &request["params"]["fps"],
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

fn seedvr2(request: &Value) -> Result<(), Error> {
    check_stepped(request, "temporalChunkSize", "4n + 1", 4, |size| {
        1 + (size + 2) / 4 * 4
    })
}

fn stable_audio(request: &Value) -> Result<(), Error> {
    for key in ["prompt", "negativePrompt"] {
        if request["inputs"][key]
            .as_str()
            .is_some_and(|s| s.contains('|'))
        {
            return Err(error(
                Code::InputInvalid,
                &format!("inputs.{key}"),
                "must not contain |",
            ));
        }
    }
    Ok(())
}

fn ideogram4(request: &Value) -> Result<(), Error> {
    let caption = request["inputs"]["prompt"]
        .as_str()
        .and_then(|s| serde_json::from_str::<Value>(s).ok());
    if !caption.is_some_and(|c| c["compositional_deconstruction"].is_object()) {
        return Err(error(
            Code::InputInvalid,
            "inputs.prompt",
            "must be a JSON caption with compositional_deconstruction",
        ));
    }
    Ok(())
}

fn check_stepped(
    request: &Value,
    key: &str,
    form: &str,
    step: i64,
    round_up: fn(i64) -> i64,
) -> Result<(), Error> {
    let Some(value) = request["params"][key].as_i64() else {
        return Ok(());
    };
    let above = round_up(value);
    if above == value {
        return Ok(());
    }
    let below = above - step;
    let examples = if below > 0 {
        format!("{below} or {above}")
    } else {
        above.to_string()
    };
    Err(error(
        Code::InputInvalid,
        &format!("params.{key}"),
        &format!("must be {form}, such as {examples}"),
    ))
}

fn minimax_h3_ref2va(request: &Value) -> Result<(), Error> {
    let inputs = &request["inputs"];
    let params = &request["params"];
    let items = |key: &str| inputs[key].as_array().into_iter().flatten();
    let beyond = |frame: &Value| {
        params["length"]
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
            return Err(error(
                Code::InputInvalid,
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
        return Err(error(
            Code::InputInvalid,
            "inputs.images",
            "the reference at the output size exceeds the 4096-token context",
        ));
    }
    Ok(())
}

pub(crate) fn seedvr2_output_size(width: u32, height: u32, resolution: u32) -> Option<(u32, u32)> {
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

#[test]
fn scales_from_original_frames() {
    assert_eq!(seedvr2_output_size(1280, 720, 1080), Some((1920, 1080)));
    assert_eq!(seedvr2_output_size(720, 1280, 1440), Some((1440, 2560)));
    assert_eq!(seedvr2_output_size(1920, 1080, 720), Some((1280, 720)));
    assert_eq!(seedvr2_output_size(20_000_000, 1, 8192), None);
    assert_eq!(seedvr2_output_size(0, 0, 1080), None);
}

#[test]
fn kandinsky_imagesr_canvas_pads_to_one_tile() {
    assert_eq!(
        kandinsky_imagesr_canvas_bytes(100, 100, 2),
        1024 * 1024 * 12
    );
    assert_eq!(
        kandinsky_imagesr_canvas_bytes(100, 100, 4),
        1024 * 1024 * 12
    );
    assert_eq!(
        kandinsky_imagesr_canvas_bytes(4096, 2048, 2),
        8192 * 4096 * 12
    );
    assert!(kandinsky_imagesr_canvas_bytes(4729, 4729, 2) <= KANDINSKY_IMAGESR_TENSOR_LIMIT);
    assert!(kandinsky_imagesr_canvas_bytes(4730, 4730, 2) > KANDINSKY_IMAGESR_TENSOR_LIMIT);
}

#[test]
fn relay_vsr_output_is_bounded_at_the_scale() {
    assert_eq!(
        relay_vsr_output_bytes(320, 192, 2, 3, 16),
        (737_280 * 3, 737_280 * 3)
    );
    assert_eq!(
        relay_vsr_output_bytes(320, 192, 4, 3, 16),
        (737_280 * 4 * 3, 737_280 * 4 * 3)
    );
    let (window, video) = relay_vsr_output_bytes(3840, 2160, 2, 100, 16);
    assert!(window > RELAY_VSR_WINDOW_LIMIT && video > RELAY_VSR_VIDEO_LIMIT);
    let (window, video) = relay_vsr_output_bytes(1920, 1080, 2, 100, 16);
    assert!(window <= RELAY_VSR_WINDOW_LIMIT && video <= RELAY_VSR_VIDEO_LIMIT);
    let (window, video) = relay_vsr_output_bytes(1920, 1080, 4, 100, 16);
    assert!(window > RELAY_VSR_WINDOW_LIMIT && video > RELAY_VSR_VIDEO_LIMIT);
}

#[test]
fn webm_output_limit_uses_the_relay_vsr_scale() {
    let request = |scale: u64| {
        serde_json::json!({"params": {"scale": scale, "windowSize": 2},
            "inputs": {"videos": [{"frames": [1]}]}, "formats": {"video": "webm"}})
    };
    let size = Some((4096, 64));
    assert!(check_output_size("relay_vsr", &request(2), None, size).is_ok());
    let error = check_output_size("relay_vsr", &request(4), None, size).unwrap_err();
    assert_eq!(error.field.as_deref(), Some("params.scale"));
}

#[test]
fn depth_anything3_needs_at_least_one_patch_on_the_short_side() {
    let request = serde_json::json!({"params": {"inputSize": 14}});
    for (w, h) in [(300, 100), (13, 28), (28, 13)] {
        let image = [("inputs.images[0]".to_owned(), (w, h))];
        let error = check_images("depth_anything3", &request, &image).unwrap_err();
        assert_eq!(error.field.as_deref(), Some("params.inputSize"));
    }
    let image = [("inputs.images[0]".to_owned(), (28, 14))];
    assert!(check_images("depth_anything3", &request, &image).is_ok());
}

#[test]
fn anyline_output_is_at_most_16384_on_the_longer_edge() {
    let check = |size: u32, width, height| {
        let request = serde_json::json!({"params": {"inputSize": size}});
        let image = [("inputs.images[0]".to_owned(), (width, height))];
        check_images("anyline", &request, &image)
    };
    assert!(check(1280, 100, 1280).is_ok());
    assert!(check(640, 1281, 100).is_ok());
    let error = check(1280, 1281, 100).unwrap_err();
    assert_eq!(error.field.as_deref(), Some("params.inputSize"));
}

#[test]
fn imaging_inputs_must_fit_the_image() {
    let sizes = |mask: (u32, u32)| {
        vec![
            ("inputs.images[0]".to_owned(), (320, 192)),
            ("inputs.masks[0]".to_owned(), mask),
        ]
    };
    let request = serde_json::json!({"params": {}});
    assert!(check_images("lama", &request, &sizes((320, 192))).is_ok());
    let error = check_images("lama", &request, &sizes((192, 320))).unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.masks[0]"));
    let large = [("inputs.images[0]".to_owned(), (16385, 1))];
    assert!(check_images("krea2", &request, &large).is_ok());
    let error = check_images("siglip2", &request, &large).unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.images[0]"));
    let image = [("inputs.images[0]".to_owned(), (320, 192))];
    for (params, field) in [
        (serde_json::json!({"points": [{"x": 319, "y": 191}]}), None),
        (
            serde_json::json!({"points": [{"x": 0, "y": 0}, {"x": 320, "y": 0}]}),
            Some("params.points[1]"),
        ),
        (
            serde_json::json!({"box": {"x0": 0, "y0": 0, "x1": 320, "y1": 192}}),
            None,
        ),
        (
            serde_json::json!({"box": {"x0": 0, "y0": 0, "x1": 320, "y1": 193}}),
            Some("params.box"),
        ),
        (
            serde_json::json!({"boxes": [
                {"x0": 0, "y0": 0, "x1": 320, "y1": 192},
                {"x0": 0, "y0": 0, "x1": 321, "y1": 192},
            ]}),
            Some("params.boxes[1]"),
        ),
    ] {
        let result = check_images("sam", &serde_json::json!({"params": params}), &image);
        assert_eq!(result.err().and_then(|e| e.field), field.map(str::to_owned));
    }
}

#[test]
fn nafnet_input_has_fewer_than_33554432_padded_pixels() {
    let check = |width, height| {
        let sizes = [("inputs.images[0]".to_owned(), (width, height))];
        check_images("nafnet", &serde_json::json!({}), &sizes)
    };
    assert!(check(4096, 8176).is_ok());
    let error = check(4096, 8177).unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.images[0]"));
}

#[test]
fn yunet_input_fits_the_tensors_of_the_engine() {
    let check = |width, height| {
        let sizes = [("inputs.images[0]".to_owned(), (width, height))];
        check_images("yunet", &serde_json::json!({}), &sizes)
    };
    assert!(check(16384, 32736).is_err());
    assert!(check(16384, 16384).is_ok());
    let error = check(16384, 16384 + 1).unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.images[0]"));
}

#[test]
fn rife_input_is_at_most_120_fps_and_16777216_padded_pixels() {
    let check = |fps: f64, video, size| {
        let request = serde_json::json!({"operation": "video.interpolate",
            "inputs": {"videos": [{"fps": fps, "frames": [1]}]}, "formats": {"video": video}});
        check_output_size("rife", &request, None, Some(size))
            .err()
            .and_then(|e| e.field)
    };
    let field = Some("inputs.videos[0]".to_owned());
    assert_eq!(check(120., "webm", (4096, 4096)), None);
    assert_eq!(check(120.5, "webm", (64, 64)), field);
    assert_eq!(check(24., "webm", (4097, 4096)), field);
    assert_eq!(check(24., "none", (16384, 1024)), None);
    assert_eq!(check(24., "webm", (16384, 1024)), field);
}

#[test]
fn rife_cuts_are_less_than_the_frame_count() {
    let check = |cuts: Value| {
        let request = serde_json::json!({"params": {"cuts": cuts},
            "inputs": {"videos": [{"fps": 24, "frames": [1, 2, 3]}]}});
        check_output_size("rife", &request, None, Some((64, 64)))
            .err()
            .and_then(|e| e.field)
    };
    assert_eq!(check(serde_json::json!([1, 2])), None);
    assert_eq!(
        check(serde_json::json!([1, 3])).as_deref(),
        Some("params.cuts[1]")
    );
}

#[test]
fn a_video_only_read_is_at_most_16384_per_edge() {
    let request = serde_json::json!({});
    for family in [
        "transnet2",
        "rf_detr",
        "sam2_1",
        "sam3_1",
        "videoprism",
        "git",
        "videomae",
    ] {
        assert!(check_output_size(family, &request, None, Some((16384, 1))).is_ok());
        let error = check_output_size(family, &request, None, Some((1, 16385))).unwrap_err();
        assert_eq!(error.field.as_deref(), Some("inputs.videos[0]"));
    }
}

#[test]
fn a_tracked_subject_lies_inside_the_video() {
    let field = |params: Value, size| {
        let request = serde_json::json!({"params": params, "formats": {"video": "webm"}});
        check_output_size("sam2_1", &request, None, Some(size))
            .err()
            .and_then(|e| e.field)
    };
    let point = |x| serde_json::json!({"points": [{"x": x, "y": 0}]});
    assert_eq!(field(point(63), (64, 32)), None);
    assert_eq!(
        field(point(64), (64, 32)).as_deref(),
        Some("params.points[0]")
    );
    let region = |y1| serde_json::json!({"box": {"x0": 0, "y0": 0, "x1": 64, "y1": y1}});
    assert_eq!(field(region(32), (64, 32)), None);
    assert_eq!(field(region(33), (64, 32)).as_deref(), Some("params.box"));
    assert_eq!(
        field(point(0), (16384, 1)).as_deref(),
        Some("inputs.videos[0]")
    );
}

#[test]
fn sam3_1_holds_the_masks_in_8_gib() {
    let field = |frames: usize| {
        let request =
            serde_json::json!({"inputs": {"videos": [{"fps": 24, "frames": vec![0; frames]}]}});
        check_output_size("sam3_1", &request, None, Some((1920, 1080)))
            .err()
            .and_then(|e| e.field)
    };
    assert_eq!(field(1035), None);
    assert_eq!(field(1036).as_deref(), Some("inputs.videos[0].frames"));
}

#[test]
fn fgt_frames_fit_the_attention_window_and_8_gib() {
    let field = |frames: usize, size| {
        let request = serde_json::json!({"inputs": {"videos": [{"frames": vec![0; frames]}]}});
        check_output_size("fgt", &request, None, Some(size))
            .err()
            .and_then(|e| e.field)
    };
    let frames = Some("inputs.videos[0].frames".to_owned());
    for (size, limit) in [
        ((960, 540), 520),
        ((720, 1280), 520),
        ((1080, 1080), 560),
        ((720, 480), 530),
        ((1920, 1080), 517),
    ] {
        assert_eq!(field(limit, size), None);
        assert_eq!(field(limit + 1, size), frames);
    }
    assert_eq!(field(1, (1, 1)), None);
    assert_eq!(field(1, (16385, 9)).as_deref(), Some("inputs.videos[0]"));
}

#[test]
fn masks_cover_every_frame_of_the_video() {
    let check = |masks: Value, ids: Value, mask_size| {
        let request = serde_json::json!({"params": {"trackIds": ids},
            "inputs": {"videos": [{"frames": [1, 2]}], "masks": [masks]}});
        check_video_masks(&request, Some((64, 32)), mask_size)
            .err()
            .and_then(|e| e.field)
    };
    let png = serde_json::json!({"frames": [1, 2]});
    let webm = serde_json::json!({"frames": [1, 2], "lossy": true});
    let (none, two) = (serde_json::json!([]), serde_json::json!([2]));
    let size = Some((64, 32));
    assert_eq!(check(png.clone(), two.clone(), size), None);
    assert_eq!(check(webm.clone(), none.clone(), size), None);
    assert_eq!(check(webm, two, size).as_deref(), Some("params.trackIds"));
    assert_eq!(
        check(png, none.clone(), Some((32, 64))).as_deref(),
        Some("inputs.masks[0]")
    );
    assert_eq!(
        check(serde_json::json!({"frames": [1]}), none, size).as_deref(),
        Some("inputs.masks[0].frames")
    );
}

#[test]
fn video_depth_anything_holds_the_video_in_8_gib() {
    let field = |frames: usize, input_size, size| {
        let request = serde_json::json!({
            "inputs": {"videos": [{"fps": 24, "frames": vec![0; frames]}]},
            "params": {"inputSize": input_size},
        });
        check_output_size("video_depth_anything", &request, None, Some(size))
            .err()
            .and_then(|e| e.field)
    };
    assert_eq!(field(591, 518, (1920, 1080)), None);
    assert_eq!(
        field(592, 518, (1920, 1080)).as_deref(),
        Some("inputs.videos[0].frames")
    );
    assert_eq!(field(1, 14, (178, 100)), None);
    assert_eq!(
        field(1, 14, (400, 100)).as_deref(),
        Some("params.inputSize")
    );
    assert_eq!(field(1, 28, (400, 100)), None);
    assert_eq!(
        field(1, 518, (16385, 9000)).as_deref(),
        Some("inputs.videos[0]")
    );
}

#[test]
fn cuts_lie_inside_the_video() {
    let check = |cut: u64| {
        let request = serde_json::json!({
            "inputs": {"videos": [{"fps": 24, "frames": ["0.png", "1.png"]}]},
            "params": {"cuts": [1, cut]},
        });
        check_output_size("rf_detr", &request, None, Some((64, 64)))
    };
    assert!(check(1).is_ok());
    assert_eq!(
        check(2).unwrap_err().field.as_deref(),
        Some("params.cuts[1]")
    );
}

#[test]
fn interpolation_doubles_the_frame_rate_and_count() {
    let request = |operation: &str, fps: Value, frame: i64| {
        serde_json::json!({"operation": operation, "formats": {"frame": frame},
            "inputs": {"videos": [{"fps": fps, "frames": [1, 2]}]}})
    };
    for (fps, doubled) in [(24.into(), 48.into()), (29.97.into(), 59.94.into())] {
        let fps: Value = fps;
        assert_eq!(
            output_fps(&request("video.interpolate", fps.clone(), 0)),
            Some(doubled)
        );
        assert_eq!(
            output_fps(&request("video.upscale", fps.clone(), 0)),
            Some(fps)
        );
    }
    let resolved = |operation: &str, frame: i64| {
        let mut request = request(operation, 24.into(), frame);
        resolve_frames(&mut request).ok()?;
        request["formats"]["frame"].as_i64()
    };
    assert_eq!(resolved("video.interpolate", 3), Some(3));
    assert_eq!(resolved("video.interpolate", 4), None);
    assert_eq!(resolved("video.interpolate", -1), Some(3));
    assert_eq!(resolved("video.interpolate", -5), None);
    assert_eq!(resolved("video.upscale", 2), None);
}

#[test]
fn real_cugan_input_is_at_most_4096_per_edge() {
    let request = serde_json::json!({"formats": {"image": "png"}});
    assert!(check_output_size("real_cugan", &request, Some((4096, 1)), None).is_ok());
    let error = check_output_size("real_cugan", &request, Some((1, 4097)), None).unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.images[0]"));
}

#[test]
fn realesrgan_output_is_at_most_16384_per_edge() {
    let request = serde_json::json!({"formats": {"image": "png"}});
    assert!(check_output_size("realesrgan", &request, Some((4096, 1)), None).is_ok());
    let error = check_output_size("realesrgan", &request, Some((1, 4097)), None).unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.images[0]"));
}

#[test]
fn cotracker3_takes_fewer_frames_with_more_points() {
    let field = |frames: usize, points: usize, size| {
        let request = serde_json::json!({
            "inputs": {
                "videos": [{"fps": 24, "frames": vec![0; frames]}],
                "points": vec![serde_json::json!({"x": 1, "y": 1}); points],
            },
        });
        check_output_size("cotracker3", &request, None, Some(size))
            .err()
            .and_then(|e| e.field)
    };
    let frames = Some("inputs.videos[0].frames");
    assert_eq!(field(1028, 1, (64, 64)), None);
    assert_eq!(field(1029, 1, (64, 64)).as_deref(), frames);
    assert_eq!(field(868, 256, (64, 64)), None);
    assert_eq!(field(869, 256, (64, 64)).as_deref(), frames);
    assert_eq!(field(400, 1, (4096, 4096)).as_deref(), frames);
    assert_eq!(field(2, 1, (64, 1)).as_deref(), Some("inputs.videos[0]"));
    assert_eq!(
        field(2, 1, (16385, 64)).as_deref(),
        Some("inputs.videos[0]")
    );
}

#[test]
fn depth_anything3_holds_the_video_in_8_gib() {
    let field = |frames: usize, input_size, size| {
        let request = serde_json::json!({
            "inputs": {"videos": [{"fps": 24, "frames": vec![0; frames]}]},
            "params": {"inputSize": input_size, "window": 4},
        });
        check_output_size("depth_anything3", &request, None, Some(size))
            .err()
            .and_then(|e| e.field)
    };
    assert_eq!(field(218, 504, (1920, 1080)), None);
    assert_eq!(
        field(219, 504, (1920, 1080)).as_deref(),
        Some("inputs.videos[0].frames")
    );
    assert_eq!(field(1, 14, (200, 100)), None);
    assert_eq!(
        field(1, 14, (400, 100)).as_deref(),
        Some("params.inputSize")
    );
    assert_eq!(
        field(1, 504, (16385, 9000)).as_deref(),
        Some("inputs.videos[0]")
    );
}

pub mod sys {
    include!(concat!(env!("OUT_DIR"), "/imaging.rs"));
}

use crate::{
    codec::{write_gray_png, write_png, write_rgba_png, write_temporary_png},
    error::{Code, Error},
    output::{Artifact, OutputWriter},
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashMap, hash_map::Entry},
    ffi::{CStr, CString, c_char, c_void},
    mem::MaybeUninit,
    path::Path,
    ptr::{self, NonNull},
    sync::Mutex,
};
use sys::*;

pub(super) use sys::imaging_log_set as log_set;

fn last_error() -> String {
    let message = unsafe { imaging_last_error() };
    if message.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(message) }
        .to_string_lossy()
        .into_owned()
}

/// `field` is the request field an `IMAGING_ERR_INVALID_ARGUMENT` refers to.
fn check(status: imaging_status, field: Option<&str>) -> Result<(), Error> {
    if status == imaging_status_IMAGING_OK {
        return Ok(());
    }
    let message = last_error();
    let error = match status {
        imaging_status_IMAGING_ERR_OUT_OF_MEMORY => Error::new(Code::OutOfMemory, message),
        imaging_status_IMAGING_ERR_CANCELLED => Error::cancelled(),
        imaging_status_IMAGING_ERR_INVALID_ARGUMENT => {
            let error = Error::rejected_after_load(message);
            match field {
                Some(field) => error.at(field),
                None => error,
            }
        }
        _ => Error::internal(message),
    };
    Err(error)
}

struct Model(NonNull<imaging_model>);
impl Model {
    fn load(path: &str) -> Result<Self, Error> {
        let file = CString::new(path).map_err(|_| Error::internal("embedded NUL"))?;
        let mut model = ptr::null_mut();
        check(
            unsafe { imaging_model_load(file.as_ptr(), &mut model) },
            None,
        )?;
        NonNull::new(model)
            .map(Self)
            .ok_or_else(|| Error::internal("empty model"))
    }
}
impl Model {
    fn architecture(&self) -> String {
        let architecture = unsafe { imaging_model_architecture(self.0.as_ptr()) };
        if architecture.is_null() {
            return String::new();
        }
        unsafe { CStr::from_ptr(architecture) }
            .to_string_lossy()
            .into_owned()
    }

    /// A session loaded for one operation of a family may run another with the same file.
    fn check(&self, request: &Value) -> Result<(), Error> {
        let variant = request["variant"].as_str();
        let task = request_task(request)?;
        let architecture = self.architecture();
        let same_depth = request["family"] != "video_depth_anything"
            || architecture.starts_with("metric-") == (variant == Some("metric"));
        if same_depth && unsafe { imaging_model_supports(self.0.as_ptr(), task.as_ptr()) } != 0 {
            return Ok(());
        }
        Err(wrong_model(&architecture, request))
    }
}

fn wrong_model(architecture: &str, request: &Value) -> Error {
    Error::rejected_after_load(format!(
        "{architecture} is not a model for {}/{}",
        crate::operations::model(request),
        request["operation"].as_str().unwrap_or("")
    ))
    .at("components.model")
}

impl Drop for Model {
    fn drop(&mut self) {
        unsafe { imaging_model_free(self.0.as_ptr()) }
    }
}

/// The pixels a request borrows.
type Buffers = Vec<Vec<u8>>;
/// A width and a height.
type Size = (u32, u32);

struct Options(NonNull<imaging_options>);
impl Options {
    fn set(&self, key: &CStr, value: &str) -> Result<(), Error> {
        let value = CString::new(value).map_err(|_| Error::internal("embedded NUL"))?;
        check(
            unsafe { imaging_options_set(self.0.as_ptr(), key.as_ptr(), value.as_ptr()) },
            None,
        )
    }
}
impl Drop for Options {
    fn drop(&mut self) {
        unsafe { imaging_options_free(self.0.as_ptr()) }
    }
}

struct Request(NonNull<imaging_request>);
impl Drop for Request {
    fn drop(&mut self) {
        unsafe { imaging_request_free(self.0.as_ptr()) }
    }
}

struct Output(NonNull<imaging_result>);
impl Drop for Output {
    fn drop(&mut self) {
        unsafe { imaging_result_free(self.0.as_ptr()) }
    }
}

pub struct ImagingSession {
    session: NonNull<imaging_session>,
    model: Model,
    _flow_model: Option<Model>,
}

impl Drop for ImagingSession {
    fn drop(&mut self) {
        unsafe {
            imaging_trim_pools(self.session.as_ptr());
            imaging_session_free(self.session.as_ptr());
        }
    }
}

const TASKS: [(&str, &CStr); 21] = [
    ("image.geometry", c"image.estimate"),
    ("image.matte", c"image.matte"),
    ("image.segment", c"image.segment"),
    ("image.detect", c"image.detect"),
    ("image.lineart", c"image.lineart"),
    ("image.inpaint", c"image.inpaint"),
    ("image.upscale", c"image.upscale"),
    ("image.embed", c"image.embed"),
    ("text.embed", c"text.embed"),
    ("video.interpolate", c"video.interpolate"),
    ("video.inpaint", c"video.inpaint"),
    ("video.shots", c"video.detect_shots"),
    ("video.track", c"image.detect"),
    ("video.segment", c"video.segment"),
    ("video.geometry", c"video.estimate"),
    ("video.embed", c"video.embed"),
    ("image.colorize", c"image.colorize"),
    ("image.pose", c"image.pose"),
    ("image.caption", c"image.caption"),
    ("video.caption", c"video.caption"),
    ("video.classify", c"video.classify"),
];

/// The GGUF architectures of each family.
const ARCHITECTURES: [(&str, &[&str]); 30] = [
    ("moge2", &["moge-2-vitl-normal"]),
    ("moge3", &["moge-3-vitl"]),
    (
        "depth_anything3",
        &[
            "depth-anything-3-small",
            "depth-anything-3-base",
            "depth-anything-3-small-video",
        ],
    ),
    ("ben2", &["ben2-base"]),
    (
        "birefnet",
        &["birefnet", "birefnet-lite", "birefnet-matting"],
    ),
    ("vitmatte", &["vitmatte-small-composition-1k"]),
    ("sam", &["sam-vit-base"]),
    ("sam2_1", &["sam2.1-hiera-tiny-video", "sam2.1-hiera-tiny"]),
    ("sam3", &["sam3"]),
    ("sam3_1", &["sam3.1-video", "sam3"]),
    ("rf_detr", &["rf-detr-nano"]),
    ("anyline", &["anyline"]),
    ("lama", &["big-lama"]),
    (
        "realesrgan",
        &["realesr-general-x4v3", "realesr-animevideov3"],
    ),
    (
        "real_cugan",
        &["real-cugan-x2-conservative", "real-cugan-x4-conservative"],
    ),
    // The width64 checkpoints diverge on large images, in PyTorch too.
    ("nafnet", &["nafnet-sidd-width32", "nafnet-gopro-width32"]),
    ("siglip2", &["siglip2"]),
    ("dinov2", &["dinov2-small"]),
    ("rife", &["rife-4.26"]),
    ("fgt", &["fgt-lafc"]),
    ("transnet2", &["transnetv2"]),
    (
        "video_depth_anything",
        &[
            "video-depth-anything-small",
            "metric-video-depth-anything-small",
        ],
    ),
    ("videoprism", &["videoprism-lvt-base"]),
    ("ddcolor", &["ddcolor-tiny"]),
    ("rtmw", &["rtmw-l-384"]),
    ("dwpose", &["dwpose-l-384"]),
    ("yunet", &["yunet"]),
    ("git", &["git-base-coco", "git-base-vatex"]),
    ("videomae", &["videomae-base-kinetics"]),
    ("cotracker3", &["cotracker3-offline"]),
];

/// The `id2label` of RF-DETR's `config.json`, by class ID.
const RF_DETR_LABELS: [&str; 91] = [
    "N/A",
    "person",
    "bicycle",
    "car",
    "motorcycle",
    "airplane",
    "bus",
    "train",
    "truck",
    "boat",
    "traffic light",
    "fire hydrant",
    "N/A",
    "stop sign",
    "parking meter",
    "bench",
    "bird",
    "cat",
    "dog",
    "horse",
    "sheep",
    "cow",
    "elephant",
    "bear",
    "zebra",
    "giraffe",
    "N/A",
    "backpack",
    "umbrella",
    "N/A",
    "N/A",
    "handbag",
    "tie",
    "suitcase",
    "frisbee",
    "skis",
    "snowboard",
    "sports ball",
    "kite",
    "baseball bat",
    "baseball glove",
    "skateboard",
    "surfboard",
    "tennis racket",
    "bottle",
    "N/A",
    "wine glass",
    "cup",
    "fork",
    "knife",
    "spoon",
    "bowl",
    "banana",
    "apple",
    "sandwich",
    "orange",
    "broccoli",
    "carrot",
    "hot dog",
    "pizza",
    "donut",
    "cake",
    "chair",
    "couch",
    "potted plant",
    "bed",
    "N/A",
    "dining table",
    "N/A",
    "N/A",
    "toilet",
    "N/A",
    "tv",
    "laptop",
    "mouse",
    "remote",
    "keyboard",
    "cell phone",
    "microwave",
    "oven",
    "toaster",
    "sink",
    "refrigerator",
    "N/A",
    "book",
    "clock",
    "vase",
    "scissors",
    "teddy bear",
    "hair drier",
    "toothbrush",
];

fn rf_detr_label(class: i32) -> Result<&'static str, Error> {
    usize::try_from(class)
        .ok()
        .and_then(|class| RF_DETR_LABELS.get(class))
        .copied()
        .ok_or_else(|| Error::internal("unknown class"))
}

fn request_task(request: &Value) -> Result<&'static CStr, Error> {
    let operation = request["operation"].as_str().unwrap_or("");
    match (request["family"].as_str(), operation) {
        (Some("yunet"), "image.detect") => Ok(c"image.detect_face"),
        (Some("cotracker3"), "video.track") => Ok(c"video.track_points"),
        (Some("depth_anything3"), "video.geometry") => Ok(c"video.reconstruct"),
        _ => task(operation, request["variant"].as_str()),
    }
}

fn task(operation: &str, variant: Option<&str>) -> Result<&'static CStr, Error> {
    if operation == "image.enhance" {
        return Ok(match variant {
            Some("deblur") => c"image.deblur",
            _ => c"image.denoise",
        });
    }
    TASKS
        .iter()
        .find(|(name, _)| *name == operation)
        .map(|(_, task)| *task)
        .ok_or_else(|| Error::internal("unknown imaging task"))
}

impl ImagingSession {
    pub fn load(
        path: &str,
        flow_path: Option<&str>,
        request: &Value,
        backend: &str,
    ) -> Result<Self, Error> {
        let family = request["family"].as_str().unwrap_or("");
        let model = Model::load(path)?;
        let architecture = model.architecture();
        if !ARCHITECTURES
            .iter()
            .any(|(name, architectures)| *name == family && architectures.contains(&&*architecture))
        {
            return Err(wrong_model(&architecture, request));
        }
        model.check(request)?;
        let options = Options(
            NonNull::new(unsafe { imaging_options_create() })
                .ok_or_else(|| Error::out_of_memory("options allocation failed"))?,
        );
        let device = backend
            .trim_start_matches(|c: char| !c.is_ascii_digit())
            .parse::<u32>()
            .unwrap_or(0);
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(16));
        options.set(c"backend", crate::backend_kind(backend))?;
        options.set(c"device", &device.to_string())?;
        options.set(c"threads", &threads.to_string())?;
        let mut session = ptr::null_mut();
        check(
            unsafe { imaging_session_create(model.0.as_ptr(), options.0.as_ptr(), &mut session) },
            None,
        )?;
        let mut loaded = Self {
            session: NonNull::new(session).ok_or_else(|| Error::internal("empty session"))?,
            model,
            _flow_model: None,
        };
        if let Some(path) = flow_path {
            let model = Model::load(path)?;
            check(
                unsafe { imaging_session_set_flow_model(session, model.0.as_ptr()) },
                Some("components.flowModel"),
            )?;
            loaded._flow_model = Some(model);
        }
        Ok(loaded)
    }

    fn request(&self, body: &Value) -> Result<(Request, Buffers, Size), Error> {
        let inputs = &body["inputs"];
        let params = &body["params"];
        let operation = body["operation"].as_str().unwrap_or("");
        let task = request_task(body)?;
        let mut request = ptr::null_mut();
        if operation == "text.embed" {
            let text = inputs["prompt"]
                .as_str()
                .ok_or_else(|| Error::internal("missing prompt"))?;
            check(
                unsafe {
                    imaging_request_create_for_text(
                        task.as_ptr(),
                        text.as_ptr().cast(),
                        text.len(),
                        &mut request,
                    )
                },
                Some("inputs.prompt"),
            )?;
            let request =
                Request(NonNull::new(request).ok_or_else(|| Error::internal("empty request"))?);
            return Ok((request, Vec::new(), (0, 0)));
        }
        let source = inputs["images"][0]
            .as_str()
            .ok_or_else(|| Error::internal("missing image"))?;
        let (width, height, pixels) = crate::codec::read_png(Path::new(source))?;
        let image = imaging_image {
            data: pixels.as_ptr(),
            size: pixels.len(),
            stride: width as usize * 3,
            width: width as i32,
            height: height as i32,
            format: imaging_format_IMAGING_RGB8,
        };
        check(
            unsafe { imaging_request_create_for_task(task.as_ptr(), &image, &mut request) },
            Some("inputs.images[0]"),
        )?;
        let request =
            Request(NonNull::new(request).ok_or_else(|| Error::internal("empty request"))?);
        let mut buffers = vec![pixels];
        for (key, name) in [
            ("tokens", c"tokens"),
            ("refineSteps", c"refine_steps"),
            ("inputSize", c"input_size"),
            ("refineForeground", c"refine_foreground"),
            ("trimapRadius", c"trimap_radius"),
            ("cropPadding", c"crop_padding"),
            ("lowerBound", c"lower_bound"),
            ("upperBound", c"upper_bound"),
            ("minSize", c"min_size"),
        ] {
            let value = match &params[key] {
                Value::Bool(b) => i32::from(*b),
                value => match value.as_i64() {
                    Some(n) => i32::try_from(n).map_err(|_| Error::internal("integer overflow"))?,
                    None => continue,
                },
            };
            check(
                unsafe { imaging_request_set_int(request.0.as_ptr(), name.as_ptr(), value) },
                Some(&format!("params.{key}")),
            )?;
        }
        if operation == "image.pose" {
            let parts = [("drawBody", 1), ("drawHands", 2), ("drawFace", 4)]
                .into_iter()
                .filter(|(key, _)| params[*key] == true)
                .fold(0, |parts, (_, bit)| parts | bit);
            check(
                unsafe {
                    imaging_request_set_int(request.0.as_ptr(), c"pose_parts".as_ptr(), parts)
                },
                None,
            )?;
        }
        if let Some(text) = inputs["prompt"].as_str() {
            check(
                unsafe {
                    imaging_request_set_text(request.0.as_ptr(), text.as_ptr().cast(), text.len())
                },
                Some("inputs.prompt"),
            )?;
        }
        if let Some(threshold) = params["scoreThreshold"].as_f64() {
            check(
                unsafe {
                    imaging_request_set_score_threshold(request.0.as_ptr(), threshold as f32)
                },
                Some("params.scoreThreshold"),
            )?;
        }
        set_subject(&request, params)?;
        if let Some(path) = inputs["masks"][0].as_str() {
            let (width, height, mask) = crate::codec::read_png_gray(Path::new(path))?;
            let image = imaging_image {
                data: mask.as_ptr(),
                size: mask.len(),
                stride: width as usize,
                width: width as i32,
                height: height as i32,
                format: imaging_format_IMAGING_GRAY8,
            };
            check(
                unsafe { imaging_request_set_mask(request.0.as_ptr(), &image) },
                Some("inputs.masks[0]"),
            )?;
            buffers.push(mask);
        }
        Ok((request, buffers, (width, height)))
    }

    fn run(
        &mut self,
        request: &Request,
        field: Option<&str>,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Output, Error> {
        struct Watch<'a> {
            request: *mut imaging_request,
            notify: Mutex<&'a mut Progress<'a>>,
        }
        unsafe extern "C" fn progress(fraction: f32, data: *mut c_void) {
            let Some(watch) = (unsafe { data.cast::<Watch>().as_ref() }) else {
                return;
            };
            let mut notify = watch.notify.lock().unwrap_or_else(|e| e.into_inner());
            let done = (fraction.clamp(0., 1.) * PROGRESS_STEPS as f32).round() as i64;
            if !notify("run", done, PROGRESS_STEPS) {
                unsafe { imaging_request_cancel(watch.request) }
            }
        }
        if !notify("run", 0, PROGRESS_STEPS) {
            return Err(Error::cancelled());
        }
        let watch = Watch {
            request: request.0.as_ptr(),
            notify: Mutex::new(notify),
        };
        let mut result = ptr::null_mut();
        let status = unsafe {
            imaging_request_set_progress_callback(
                request.0.as_ptr(),
                Some(progress),
                (&raw const watch).cast_mut().cast(),
            );
            let status =
                imaging_session_run(self.session.as_ptr(), request.0.as_ptr(), &mut result);
            imaging_request_set_progress_callback(request.0.as_ptr(), None, ptr::null_mut());
            status
        };
        check(status, field)?;
        Ok(Output(
            NonNull::new(result).ok_or_else(|| Error::internal("empty result"))?,
        ))
    }

    fn shots(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        let video = &body["inputs"]["videos"][0];
        let paths = video["frames"]
            .as_array()
            .ok_or_else(|| Error::internal("missing frames"))?;
        let (width, height, frames) = read_frames(paths, notify, |path| {
            let (width, height, pixels) = crate::codec::read_png(path)?;
            let small = (SHOTS_WIDTH, SHOTS_HEIGHT);
            let pixels = crate::codec::resize::bicubic(&pixels, (width, height), small);
            Ok((small.0, small.1, pixels))
        })?;
        let slices: Vec<_> = frames.iter().map(Vec::as_slice).collect();
        let request = frames_request(task("video.shots", None)?, width, height, &slices)?;
        let result = self.run(&request, Some("inputs.videos[0]"), notify)?;
        let (mut data, mut count) = (ptr::null(), 0);
        check(
            unsafe {
                imaging_result_get_vector(
                    result.0.as_ptr(),
                    c"probabilities".as_ptr(),
                    &mut data,
                    &mut count,
                )
            },
            None,
        )?;
        let probabilities = unsafe { floats(data, count) }?;
        if count != paths.len() {
            return Err(Error::internal("unexpected number of probabilities"));
        }
        let threshold = body["params"]["scoreThreshold"]
            .as_f64()
            .ok_or_else(|| Error::internal("missing scoreThreshold"))?;
        let shots: Vec<_> = shots(probabilities, threshold)
            .into_iter()
            .map(|(start, end)| json!({"start": start, "end": end}))
            .collect();
        let mut out = OutputWriter::new()?;
        Ok(vec![out.shots(
            "shots",
            &json!({"fps": video["fps"], "shots": shots}),
        )?])
    }

    /// Follows objects with ByteTrack, whose IDs restart at every cut and skip the objects it drops
    /// unconfirmed; the output numbers its objects in the order they appear.
    fn track(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        let video = &body["inputs"]["videos"][0];
        let params = &body["params"];
        let paths = video["frames"]
            .as_array()
            .ok_or_else(|| Error::internal("missing frames"))?;
        let threshold = params["scoreThreshold"]
            .as_f64()
            .ok_or_else(|| Error::internal("missing scoreThreshold"))?;
        let lost = params["maxLostFrames"]
            .as_i64()
            .and_then(|n| i32::try_from(n).ok())
            .ok_or_else(|| Error::internal("missing maxLostFrames"))?;
        let session = self.session.as_ptr();
        check(
            unsafe { imaging_session_set_track_params(session, threshold as f32, lost) },
            None,
        )?;
        let cuts = cuts(body);
        let task = task("video.track", None)?;
        let total = paths.len() as i64 * PROGRESS_STEPS;
        let mut found = Vec::<Value>::new();
        let mut indices = HashMap::new();
        read_ahead(paths, |index, width, height, pixels| {
            if cuts.contains(&(index as u64)) {
                check(unsafe { imaging_session_reset_tracks(session) }, None)?;
                indices.clear();
            }
            let request = image_request(task, width, height, &pixels)?;
            check(
                unsafe {
                    imaging_request_set_score_threshold(request.0.as_ptr(), TRACKED_DETECTION_SCORE)
                },
                None,
            )?;
            let result = self.run(&request, Some("inputs.videos[0]"), &mut |stage, done, _| {
                notify(stage, index as i64 * PROGRESS_STEPS + done, total)
            })?;
            for track in update_tracks(session, &result)? {
                let Some(region) = inside([track.x0, track.y0, track.x1, track.y1], width, height)
                else {
                    continue;
                };
                let at = match indices.entry(track.track_id) {
                    Entry::Occupied(entry) => *entry.get(),
                    Entry::Vacant(entry) => {
                        found.push(json!({
                            "id": found.len() + 1,
                            "label": rf_detr_label(track.class_id)?,
                            "boxes": [],
                        }));
                        *entry.insert(found.len() - 1)
                    }
                };
                if let Some(boxes) = found[at]["boxes"].as_array_mut() {
                    boxes.push(json!({"frame": index, "score": track.score, "box": region}));
                }
            }
            Ok(())
        })?;
        let mut content = json!({"fps": video["fps"]});
        content["tracks"] = Value::Array(found);
        let mut out = OutputWriter::new()?;
        Ok(vec![out.tracks("tracks", &content)?])
    }

    /// Follows every object the prompt names, numbered from 1 in the order they appear: the value
    /// of their pixels, which no two objects share.
    fn segment_named(
        &mut self,
        prompt: &str,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        let task = task("video.segment", None)?;
        let video = &body["inputs"]["videos"][0];
        let paths = video["frames"]
            .as_array()
            .ok_or_else(|| Error::internal("missing frames"))?;
        let (width, height, frames) =
            read_frames(paths, notify, |path| Ok(crate::codec::read_png(path)?))?;
        let slices: Vec<_> = frames.iter().map(Vec::as_slice).collect();
        let request = frames_request(task, width, height, &slices)?;
        check(
            unsafe {
                imaging_request_set_text(request.0.as_ptr(), prompt.as_ptr().cast(), prompt.len())
            },
            Some("inputs.prompt"),
        )?;
        check(
            unsafe { imaging_request_set_int(request.0.as_ptr(), c"indexed_masks".as_ptr(), 1) },
            None,
        )?;
        let threshold = body["params"]["scoreThreshold"]
            .as_f64()
            .ok_or_else(|| Error::internal("missing scoreThreshold"))?;
        check(
            unsafe { imaging_request_set_score_threshold(request.0.as_ptr(), threshold as f32) },
            Some("params.scoreThreshold"),
        )?;
        for (key, name, value) in [
            (
                "memoryHistory",
                c"memory_history",
                &body["params"]["memoryHistory"],
            ),
            (
                "pointerHistory",
                c"pointer_history",
                &body["params"]["pointerHistory"],
            ),
        ] {
            let value = value
                .as_i64()
                .and_then(|value| i32::try_from(value).ok())
                .ok_or_else(|| Error::internal("expected integer"))?;
            check(
                unsafe { imaging_request_set_int(request.0.as_ptr(), name.as_ptr(), value) },
                Some(&format!("params.{key}")),
            )?;
        }
        let result = self.run(&request, Some("inputs.prompt"), notify)?;
        drop(request);
        drop(frames);
        let mut masks = indexed_masks(&result, width as usize * height as usize)?;
        let mut found = Vec::<Value>::new();
        let mut ids = HashMap::new();
        for mask in &mut masks {
            let regions = mask_regions(mask.data, width as usize, mask.objects.len())?;
            for ((id, score), region) in mask.objects.iter_mut().zip(regions) {
                *id = *ids.entry(*id).or_insert_with(|| {
                    found.push(json!({"id": found.len() + 1, "label": prompt, "boxes": []}));
                    found.len()
                });
                if let Some(boxes) = found[*id - 1]["boxes"].as_array_mut() {
                    boxes.push(json!({"frame": mask.frame, "score": score, "box": region}));
                }
            }
        }
        let mut frames = vec![&[][..]; paths.len()];
        for mask in &masks {
            *frames
                .get_mut(mask.frame)
                .ok_or_else(|| Error::internal("unexpected frame"))? = std::slice::from_ref(mask);
        }
        let formats = &body["formats"];
        let webm = formats["video"] == "webm";
        let numbered = !webm || formats["frames"].is_array();
        if numbered && found.len() > usize::from(u8::MAX) {
            return Err(Error::rejected_after_load(
                "has more than the 255 objects a PNG can number",
            )
            .at("inputs.videos[0]"));
        }
        let only = formats["frame"].as_u64().map(|n| n as usize);
        let shown = match only {
            Some(frame) => frames.get(frame..=frame).unwrap_or(&[]),
            None => &frames[..],
        };
        let mut out = OutputWriter::new()?;
        let mut files = Vec::with_capacity(shown.len() + 1);
        for (i, batch) in shown.chunks(FRAME_BATCH).enumerate() {
            files.extend(super::image::encode_frames(
                &mut out,
                formats,
                only.unwrap_or(i * FRAME_BATCH),
                batch,
                FRAME_BATCH,
                |file, masks, temporary| {
                    let mut values = [0; 256];
                    let Some(mask) = masks.first() else {
                        let blank = std::iter::repeat_n(0, width as usize * height as usize);
                        return write_gray_frame(file, width, height, blank, temporary);
                    };
                    for (value, (id, _)) in values[1..].iter_mut().zip(&mask.objects) {
                        *value = if temporary { 255 } else { *id as u8 };
                    }
                    let gray = mask.data.iter().map(|v| values[usize::from(*v)]);
                    write_gray_frame(file, width, height, gray, temporary)
                },
            )?);
        }
        let mut content = json!({"fps": video["fps"]});
        content["tracks"] = Value::Array(found);
        files.push(out.tracks("tracks", &content)?);
        Ok(files)
    }

    /// Follows the subject selected in the first frame. A prompt also clears what the session
    /// remembers of the last video.
    fn segment(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        let task = task("video.segment", None)?;
        let paths = body["inputs"]["videos"][0]["frames"]
            .as_array()
            .ok_or_else(|| Error::internal("missing frames"))?;
        let only = body["formats"]["frame"].as_u64().map(|n| n as usize);
        let paths = only.and_then(|frame| paths.get(..=frame)).unwrap_or(paths);
        let total = paths.len() as i64 * PROGRESS_STEPS;
        let mut out = OutputWriter::new()?;
        let mut files = Vec::with_capacity(paths.len());
        let mut pending = Vec::with_capacity(FRAME_BATCH);
        read_ahead(paths, |index, width, height, frame| {
            let request = image_request(task, width, height, &frame)?;
            if index == 0 {
                set_subject(&request, &body["params"])?;
            }
            let result = self.run(&request, Some("inputs.videos[0]"), &mut |stage, done, _| {
                notify(stage, index as i64 * PROGRESS_STEPS + done, total)
            })?;
            if only.is_some_and(|frame| frame != index) {
                return Ok(());
            }
            let (_, _, _, mask) = pixels(result.0.as_ptr(), c"mask".as_ptr())?;
            pending.push(mask);
            if pending.len() >= FRAME_BATCH || index + 1 == paths.len() {
                let masks: Vec<_> = pending.iter().map(Vec::as_slice).collect();
                files.extend(super::image::encode_frames(
                    &mut out,
                    &body["formats"],
                    only.unwrap_or(index + 1 - masks.len()),
                    &masks,
                    FRAME_BATCH,
                    |file, mask, temporary| {
                        write_gray_frame(file, width, height, mask.iter().copied(), temporary)
                    },
                )?);
                pending.clear();
            }
            Ok(())
        })?;
        Ok(files)
    }

    fn geometry(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        let video = &body["inputs"]["videos"][0];
        let paths = video["frames"]
            .as_array()
            .ok_or_else(|| Error::internal("missing frames"))?;
        let input_size = body["params"]["inputSize"]
            .as_i64()
            .and_then(|n| i32::try_from(n).ok())
            .ok_or_else(|| Error::internal("missing inputSize"))?;
        let (width, height, frames) =
            read_frames(paths, notify, |path| Ok(crate::codec::read_png(path)?))?;
        let slices: Vec<_> = frames.iter().map(Vec::as_slice).collect();
        let request = frames_request(task("video.geometry", None)?, width, height, &slices)?;
        check(
            unsafe {
                imaging_request_set_int(request.0.as_ptr(), c"input_size".as_ptr(), input_size)
            },
            Some("params.inputSize"),
        )?;
        let result = self.run(&request, Some("inputs.videos[0]"), notify)?;
        drop(request);
        drop(frames);
        let depth = depth_maps(&result, width as usize * height as usize)?;
        if depth.len() != paths.len() {
            return Err(Error::internal("unexpected number of depth maps"));
        }
        let formats = &body["formats"];
        let mut out = OutputWriter::new()?;
        if formats["raster"].is_string() {
            let size = (width, height, 1);
            let maps = depth.iter().copied();
            return Ok(vec![out.raster_frames(
                "depth",
                size,
                &video["fps"],
                maps,
            )?]);
        }
        let (low, high) = range(&depth);
        let scale = if high > low { 255. / (high - low) } else { 0. };
        let only = formats["frame"].as_u64().map(|n| n as usize);
        let shown = match only {
            Some(frame) => depth.get(frame..=frame).unwrap_or(&[]),
            None => &depth[..],
        };
        let mut files = Vec::with_capacity(shown.len());
        for (i, batch) in shown.chunks(FRAME_BATCH).enumerate() {
            files.extend(super::image::encode_frames(
                &mut out,
                formats,
                only.unwrap_or(i * FRAME_BATCH),
                batch,
                FRAME_BATCH,
                |file, map, temporary| {
                    let gray = map.iter().map(|v| ((v - low) * scale).round() as u8);
                    write_gray_frame(file, width, height, gray, temporary)
                },
            )?);
        }
        Ok(files)
    }

    fn reconstruct(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        let video = &body["inputs"]["videos"][0];
        let paths = video_frames(body)?;
        let (width, height, frames) =
            read_frames(paths, notify, |path| Ok(crate::codec::read_png(path)?))?;
        let slices: Vec<_> = frames.iter().map(Vec::as_slice).collect();
        let request = frames_request(request_task(body)?, width, height, &slices)?;
        for (key, name) in [("inputSize", c"input_size"), ("window", c"window")] {
            let value = body["params"][key]
                .as_i64()
                .and_then(|n| i32::try_from(n).ok())
                .ok_or_else(|| Error::internal(format!("missing {key}")))?;
            check(
                unsafe { imaging_request_set_int(request.0.as_ptr(), name.as_ptr(), value) },
                Some(&format!("params.{key}")),
            )?;
        }
        let result = self.run(&request, Some("inputs.videos[0]"), notify)?;
        drop(request);
        drop(frames);
        let pixels = width as usize * height as usize;
        let named =
            |output: &str, frame: usize| CString::new(format!("{output}_{frame}")).expect("no NUL");
        let maps = |output: &str, channels: usize| {
            (0..paths.len())
                .map(|i| map_values(&result, named(output, i).as_ptr(), pixels * channels))
                .collect::<Result<Vec<_>, Error>>()
        };
        let (depth, points) = (maps("depth", 1)?, maps("points", 3)?);
        let cameras = (0..paths.len())
            .map(|i| {
                Ok(json!({
                    "intrinsics": matrix_rows(&result, &named("intrinsics", i))?,
                    "extrinsics": matrix_rows(&result, &named("extrinsics", i))?,
                }))
            })
            .collect::<Result<Vec<_>, Error>>()?;
        let fps = &video["fps"];
        let mut out = OutputWriter::new()?;
        Ok(vec![
            out.raster_frames("depth", (width, height, 1), fps, depth.into_iter())?,
            out.raster_frames("points", (width, height, 3), fps, points.into_iter())?,
            out.cameras("cameras", &json!({"fps": fps, "cameras": cameras}))?,
        ])
    }

    /// Runs a task that reads the whole of a video, each frame of `paths` standing for `repeat`
    /// of it, and returns no frames.
    fn read_video(
        &mut self,
        body: &Value,
        paths: &[Value],
        repeat: usize,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Output, Error> {
        let task = request_task(body)?;
        let (width, height, frames) =
            read_frames(paths, notify, |path| Ok(crate::codec::read_png(path)?))?;
        let slices: Vec<_> = frames
            .iter()
            .flat_map(|frame| std::iter::repeat_n(frame.as_slice(), repeat))
            .collect();
        let request = frames_request(task, width, height, &slices)?;
        add_points(&request, "inputs.points", &body["inputs"]["points"])?;
        self.run(&request, Some("inputs.videos[0]"), notify)
    }

    fn track_points(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        let paths = video_frames(body)?;
        let points = body["inputs"]["points"].as_array().map_or(0, Vec::len);
        let result = self.read_video(body, paths, 1, notify)?;
        let mut map = imaging_map {
            data: ptr::null(),
            width: 0,
            height: 0,
            channels: 0,
        };
        check(
            unsafe {
                imaging_result_get_map(result.0.as_ptr(), c"point_tracks".as_ptr(), &mut map)
            },
            None,
        )?;
        let shape = (map.width as usize, map.height as usize, map.channels);
        if shape != (points, paths.len(), 3) {
            return Err(Error::internal("unexpected size of the point tracks"));
        }
        let values = unsafe { floats(map.data, points * paths.len() * 3) }?;
        let trajectories: Vec<_> = (0..points)
            .map(|point| {
                let positions: Vec<_> = values
                    .chunks(points * 3)
                    .map(|frame| {
                        let at = &frame[point * 3..][..3];
                        json!({"x": at[0], "y": at[1], "visible": at[2] > 0.5})
                    })
                    .collect();
                json!({"positions": positions})
            })
            .collect();
        let mut out = OutputWriter::new()?;
        Ok(vec![out.trajectories(
            "trajectories",
            &json!({"fps": body["inputs"]["videos"][0]["fps"], "trajectories": trajectories}),
        )?])
    }

    fn classify(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        let paths: Vec<_> = video_frames(body)?
            .iter()
            .step_by(CLASSIFIED_STEP)
            .take(CLASSIFIED_FRAMES)
            .cloned()
            .collect();
        let result = self.read_video(body, &paths, CLASSIFIED_STEP, notify)?;
        let (mut data, mut count) = (ptr::null(), 0);
        check(
            unsafe {
                imaging_result_get_vector(
                    result.0.as_ptr(),
                    c"class_probabilities".as_ptr(),
                    &mut data,
                    &mut count,
                )
            },
            None,
        )?;
        let scores = unsafe { floats(data, count) }?;
        let mut order: Vec<usize> = (0..count).collect();
        order.sort_by(|a, b| scores[*b].total_cmp(&scores[*a]));
        let classes = order
            .into_iter()
            .map(|class| {
                let label = unsafe { imaging_model_class_label(self.model.0.as_ptr(), class) };
                if label.is_null() {
                    return Err(Error::internal("unnamed class"));
                }
                let label = unsafe { CStr::from_ptr(label) }.to_string_lossy();
                Ok(json!({"label": label, "score": scores[class]}))
            })
            .collect::<Result<Vec<_>, Error>>()?;
        let mut out = OutputWriter::new()?;
        Ok(vec![out.classes("classes", &json!({"classes": classes}))?])
    }

    /// Writes every frame followed by its midpoint with the next, and the last frame of each shot
    /// twice.
    fn interpolate(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        let video = &body["inputs"]["videos"][0];
        let paths = video["frames"]
            .as_array()
            .ok_or_else(|| Error::internal("missing frames"))?;
        let read = |index: usize| {
            let path = paths[index].as_str().unwrap_or("");
            crate::codec::read_png(Path::new(path)).map_err(Error::from)
        };
        let task = task("video.interpolate", None)?;
        let cuts = cuts(body);
        let pairs = paths.len() as i64 - 1;
        let mut out = OutputWriter::new()?;
        let mut files = Vec::with_capacity(paths.len() * 2 + 1);
        let mut pending = Vec::with_capacity(FRAME_BATCH);
        let mut written = 0;
        let (width, height, mut frame) = read(0)?;
        for index in 0..paths.len() {
            if index + 1 < paths.len() {
                let (_, _, next) = read(index + 1)?;
                if cuts.contains(&(index as u64 + 1)) {
                    let done = (index as i64 + 1) * PROGRESS_STEPS;
                    if !notify("run", done, pairs * PROGRESS_STEPS) {
                        return Err(Error::cancelled());
                    }
                    pending.extend([frame.clone(), std::mem::replace(&mut frame, next)]);
                } else {
                    let request = frames_request(task, width, height, &[&frame, &next])?;
                    let result =
                        self.run(&request, Some("inputs.videos[0]"), &mut |stage, done, _| {
                            let done = index as i64 * PROGRESS_STEPS + done;
                            notify(stage, done, pairs * PROGRESS_STEPS)
                        })?;
                    drop(request);
                    let (_, _, _, middle) = pixels(result.0.as_ptr(), c"image".as_ptr())?;
                    pending.extend([std::mem::replace(&mut frame, next), middle]);
                }
            } else {
                pending.extend([frame.clone(), std::mem::take(&mut frame)]);
            }
            if pending.len() >= FRAME_BATCH || index + 1 == paths.len() {
                let frames: Vec<_> = pending.iter().map(Vec::as_slice).collect();
                files.extend(super::image::encode_frames(
                    &mut out,
                    &body["formats"],
                    written,
                    &frames,
                    FRAME_BATCH,
                    |file, frame, temporary| {
                        super::image::write_frame(file, width, height, frame, temporary)
                    },
                )?);
                written += frames.len();
                pending.clear();
            }
        }
        if let Some(path) = video["audio"].as_str() {
            files.push(super::image::copy_audio(&mut out, path)?);
        }
        Ok(files)
    }
}

impl ImagingSession {
    fn inpaint(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        let video = &body["inputs"]["videos"][0];
        let masks = &body["inputs"]["masks"][0];
        let (Some(paths), Some(mask_paths)) =
            (video["frames"].as_array(), masks["frames"].as_array())
        else {
            return Err(Error::internal("missing frames"));
        };
        let grow = body["params"]["maskGrow"]
            .as_u64()
            .ok_or_else(|| Error::internal("missing maskGrow"))? as usize;
        let least = if masks["lossy"] == true { 128 } else { 1 };
        let holes = hole_values(&body["params"]["trackIds"], least);
        let count = paths.len() as i64;
        let (width, height, frames) = read_frames(
            paths,
            &mut |stage, done, _| notify(stage, done, count * 2),
            |path| Ok(crate::codec::read_png(path)?),
        )?;
        let (_, _, masks) = read_frames(
            mask_paths,
            &mut |stage, done, _| notify(stage, count + done, count * 2),
            |path| {
                let (width, height, mut mask) = crate::codec::read_png_gray(path)?;
                for value in &mut mask {
                    *value = holes[usize::from(*value)].into();
                }
                grow_mask(&mut mask, width as usize, grow);
                Ok((width, height, mask))
            },
        )?;
        let slices: Vec<_> = frames.iter().map(Vec::as_slice).collect();
        let request = frames_request(task("video.inpaint", None)?, width, height, &slices)?;
        let chunks: Vec<_> = masks
            .iter()
            .map(|mask| imaging_frames {
                data: mask.as_ptr(),
                size: mask.len(),
                row_stride: width as usize,
                frame_stride: mask.len(),
                width: width as i32,
                height: height as i32,
                count: 1,
                format: imaging_format_IMAGING_FRAMES_GRAY8,
            })
            .collect();
        check(
            unsafe { imaging_request_set_masks(request.0.as_ptr(), chunks.as_ptr(), chunks.len()) },
            Some("inputs.masks[0]"),
        )?;
        let result = self.run(&request, Some("inputs.videos[0]"), notify)?;
        drop(request);
        drop(frames);
        drop(masks);
        let mut filled = MaybeUninit::uninit();
        check(
            unsafe {
                imaging_result_get_frames(
                    result.0.as_ptr(),
                    c"frames".as_ptr(),
                    filled.as_mut_ptr(),
                )
            },
            None,
        )?;
        let filled: imaging_frames = unsafe { filled.assume_init() };
        let frame = width as usize * height as usize * 3;
        if filled.data.is_null()
            || filled.count as usize != paths.len()
            || filled.size != frame * paths.len()
        {
            return Err(Error::internal("unexpected frames"));
        }
        let filled = unsafe { crate::raw::slice(filled.data, filled.size) };
        let frames: Vec<_> = filled.chunks_exact(frame).collect();
        let mut out = OutputWriter::new()?;
        let mut files = Vec::with_capacity(frames.len() + 1);
        for (i, batch) in frames.chunks(FRAME_BATCH).enumerate() {
            files.extend(super::image::encode_frames(
                &mut out,
                &body["formats"],
                i * FRAME_BATCH,
                batch,
                FRAME_BATCH,
                |file, frame, temporary| {
                    super::image::write_frame(file, width, height, frame, temporary)
                },
            )?);
        }
        if let Some(path) = video["audio"].as_str() {
            files.push(super::image::copy_audio(&mut out, path)?);
        }
        Ok(files)
    }
}

/// Whether each mask value is to fill: the ones in `ids`, or without any, those from `least` on.
fn hole_values(ids: &Value, least: usize) -> [bool; 256] {
    let ids = ids.as_array().map_or(&[][..], Vec::as_slice);
    let mut holes = std::array::from_fn(|value| ids.is_empty() && value >= least);
    for id in ids.iter().filter_map(Value::as_u64) {
        if let Some(hole) = holes.get_mut(id as usize) {
            *hole = true;
        }
    }
    holes
}

/// Extends the pixels of 1 by a square of `radius` pixels on each side.
fn grow_mask(mask: &mut [u8], width: usize, radius: usize) {
    let height = mask.len() / width;
    let mut line = Vec::with_capacity(width.max(height));
    let mut spread = |start: usize, step: usize, length: usize| {
        line.clear();
        line.extend((0..length).map(|i| mask[start + i * step]));
        let mut last = None;
        for i in 0..length {
            if line[i] == 1 {
                last = Some(i);
            }
            if last.is_some_and(|last| i - last <= radius) {
                mask[start + i * step] = 1;
            }
        }
        let mut next = None;
        for i in (0..length).rev() {
            if line[i] == 1 {
                next = Some(i);
            }
            if next.is_some_and(|next| next - i <= radius) {
                mask[start + i * step] = 1;
            }
        }
    };
    (0..height).for_each(|y| spread(y * width, 1, width));
    (0..width).for_each(|x| spread(x, width, height));
}

/// ByteTrack also takes the detections too weak to start a track.
const TRACKED_DETECTION_SCORE: f32 = 0.1;

fn cuts(body: &Value) -> Vec<u64> {
    body["params"]["cuts"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_u64)
        .collect()
}

/// `write_frame` for a gray frame.
fn write_gray_frame(
    file: &mut Vec<u8>,
    width: u32,
    height: u32,
    gray: impl Iterator<Item = u8>,
    temporary: bool,
) -> Result<(), Error> {
    if temporary {
        let rgb: Vec<_> = gray.flat_map(|v| [v; 3]).collect();
        write_temporary_png(file, width, height, &rgb)
    } else {
        write_gray_png(file, width, height, &gray.collect::<Vec<_>>())
    }
}

/// The IDs and scores of the objects in a frame. A pixel of `data` holds the 1-based position of
/// its object, or 0.
struct IndexedMask<'a> {
    frame: usize,
    objects: Vec<(usize, f32)>,
    data: &'a [u8],
}

/// The mask of every frame with an object.
fn indexed_masks(result: &Output, pixels: usize) -> Result<Vec<IndexedMask<'_>>, Error> {
    let (mut data, mut count) = (ptr::null(), 0);
    check(
        unsafe {
            imaging_result_get_tracks(result.0.as_ptr(), c"tracks".as_ptr(), &mut data, &mut count)
        },
        None,
    )?;
    if count == 0 {
        return Ok(Vec::new());
    }
    if data.is_null() {
        return Err(Error::internal("missing tracks"));
    }
    unsafe { crate::raw::slice(data, count) }
        .chunk_by(|a, b| a.frame_index == b.frame_index)
        .map(|tracks| {
            let mask = &tracks[0].mask;
            if mask.data.is_null()
                || mask.size != pixels
                || mask.stride != mask.width as usize
                || tracks.iter().any(|track| track.mask.data != mask.data)
            {
                return Err(Error::internal("invalid mask"));
            }
            Ok(IndexedMask {
                frame: tracks[0].frame_index as usize,
                objects: tracks
                    .iter()
                    .map(|track| (track.track_id as usize, track.score))
                    .collect(),
                data: unsafe { crate::raw::slice(mask.data, mask.size) },
            })
        })
        .collect()
}

/// The box around the pixels of each value from 1 to `count`.
fn mask_regions(mask: &[u8], width: usize, count: usize) -> Result<Vec<Value>, Error> {
    let mut edges = vec![(width, 0, 0, 0); count + 1];
    for (y, row) in mask.chunks(width).enumerate() {
        for (x, value) in row.iter().enumerate().filter(|(_, v)| **v != 0) {
            let (x0, y0, x1, y1) = edges
                .get_mut(usize::from(*value))
                .ok_or_else(|| Error::internal("unexpected mask value"))?;
            if *x1 == 0 {
                *y0 = y;
            }
            *x0 = x.min(*x0);
            *x1 = (x + 1).max(*x1);
            *y1 = y + 1;
        }
    }
    Ok(edges[1..]
        .iter()
        .map(|(x0, y0, x1, y1)| json!({"x0": x0, "y0": y0, "x1": x1, "y1": y1}))
        .collect())
}

/// The depth of every frame, `pixels` values each.
fn depth_maps(result: &Output, pixels: usize) -> Result<Vec<&[f32]>, Error> {
    (0..unsafe { imaging_result_count(result.0.as_ptr()) })
        .map(|i| {
            let name = unsafe { imaging_result_name(result.0.as_ptr(), i) };
            map_values(result, name, pixels)
        })
        .collect()
}

/// The `count` values of the map `name`.
fn map_values(result: &Output, name: *const c_char, count: usize) -> Result<&[f32], Error> {
    let mut map = imaging_map {
        data: ptr::null(),
        width: 0,
        height: 0,
        channels: 0,
    };
    check(
        unsafe { imaging_result_get_map(result.0.as_ptr(), name, &mut map) },
        None,
    )?;
    if map.width as usize * map.height as usize * map.channels as usize != count {
        return Err(Error::internal("unexpected map size"));
    }
    unsafe { floats(map.data, count) }
}

/// The matrix `name`, row by row.
fn matrix_rows<'a>(result: &'a Output, name: &CStr) -> Result<Vec<&'a [f32]>, Error> {
    let mut matrix = imaging_matrix {
        data: ptr::null(),
        rows: 0,
        cols: 0,
    };
    check(
        unsafe { imaging_result_get_matrix(result.0.as_ptr(), name.as_ptr(), &mut matrix) },
        None,
    )?;
    let (rows, cols) = (matrix.rows as usize, matrix.cols as usize);
    let values = unsafe { floats(matrix.data, rows * cols) }?;
    Ok(values.chunks(cols.max(1)).collect())
}

/// The smallest and the largest value of all maps.
fn range(maps: &[&[f32]]) -> (f32, f32) {
    maps.iter()
        .flat_map(|map| map.iter())
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), v| {
            (low.min(*v), high.max(*v))
        })
}

fn add_points(request: &Request, field: &str, points: &Value) -> Result<(), Error> {
    for (i, point) in points.as_array().into_iter().flatten().enumerate() {
        let coordinate = |key: &str| point[key].as_i64().and_then(|n| i32::try_from(n).ok());
        let (Some(x), Some(y)) = (coordinate("x"), coordinate("y")) else {
            return Err(Error::internal("invalid point"));
        };
        let foreground = point["foreground"] != false;
        check(
            unsafe { imaging_request_add_point(request.0.as_ptr(), x, y, foreground.into()) },
            Some(&format!("{field}[{i}]")),
        )?;
    }
    Ok(())
}

/// Points and boxes that select the subjects.
fn set_subject(request: &Request, params: &Value) -> Result<(), Error> {
    add_points(request, "params.points", &params["points"])?;
    let edges = |region: &Value| {
        let edge = |key: &str| {
            region[key]
                .as_i64()
                .and_then(|n| i32::try_from(n).ok())
                .ok_or_else(|| Error::internal("invalid box"))
        };
        Ok::<_, Error>((edge("x0")?, edge("y0")?, edge("x1")?, edge("y1")?))
    };
    if params["box"].is_object() {
        let (x0, y0, x1, y1) = edges(&params["box"])?;
        check(
            unsafe { imaging_request_set_box(request.0.as_ptr(), x0, y0, x1, y1) },
            Some("params.box"),
        )?;
    }
    for (i, region) in params["boxes"].as_array().into_iter().flatten().enumerate() {
        let (x0, y0, x1, y1) = edges(region)?;
        check(
            unsafe { imaging_request_add_pose_box(request.0.as_ptr(), x0, y0, x1, y1) },
            Some(&format!("params.boxes[{i}]")),
        )?;
    }
    Ok(())
}

/// Reads the next frame while `each` runs on the one before it.
fn read_ahead(
    paths: &[Value],
    mut each: impl FnMut(usize, u32, u32, Vec<u8>) -> Result<(), Error>,
) -> Result<(), Error> {
    std::thread::scope(|scope| {
        let (sender, frames) = std::sync::mpsc::sync_channel(1);
        scope.spawn(move || {
            for path in paths {
                let frame = crate::codec::read_png(Path::new(path.as_str().unwrap_or("")));
                if sender.send(frame).is_err() {
                    break;
                }
            }
        });
        for (index, frame) in frames.into_iter().enumerate() {
            let (width, height, pixels) = frame?;
            each(index, width, height, pixels)?;
        }
        Ok(())
    })
}

/// The request borrows `pixels`, which must outlive it.
fn image_request(task: &CStr, width: u32, height: u32, pixels: &[u8]) -> Result<Request, Error> {
    let image = imaging_image {
        data: pixels.as_ptr(),
        size: pixels.len(),
        stride: width as usize * 3,
        width: width as i32,
        height: height as i32,
        format: imaging_format_IMAGING_RGB8,
    };
    let mut request = ptr::null_mut();
    check(
        unsafe { imaging_request_create_for_task(task.as_ptr(), &image, &mut request) },
        Some("inputs.videos[0]"),
    )?;
    Ok(Request(
        NonNull::new(request).ok_or_else(|| Error::internal("empty request"))?,
    ))
}

/// Advances the tracker of `session` by the detections of a frame.
fn update_tracks(
    session: *mut imaging_session,
    result: &Output,
) -> Result<Vec<imaging_track>, Error> {
    let (mut data, mut count) = (ptr::null(), 0);
    check(
        unsafe {
            imaging_result_get_detections(
                result.0.as_ptr(),
                c"detections".as_ptr(),
                &mut data,
                &mut count,
            )
        },
        None,
    )?;
    let (mut tracks, mut found) = (ptr::null(), 0);
    check(
        unsafe { imaging_session_update_tracks(session, data, count, &mut tracks, &mut found) },
        None,
    )?;
    if found == 0 {
        return Ok(Vec::new());
    }
    if tracks.is_null() {
        return Err(Error::internal("missing tracks"));
    }
    Ok(unsafe { crate::raw::slice(tracks, found) }.to_vec())
}

/// The part of the box inside the frame, in whole pixels.
fn inside([x0, y0, x1, y1]: [f32; 4], width: u32, height: u32) -> Option<Value> {
    let clamp = |edge: f32, limit: u32| (edge.round() as u32).min(limit);
    let (x0, x1) = (clamp(x0, width), clamp(x1, width));
    let (y0, y1) = (clamp(y0, height), clamp(y1, height));
    (x0 < x1 && y0 < y1).then(|| json!({"x0": x0, "y0": y0, "x1": x1, "y1": y1}))
}

/// The frames the engine would pick from the whole video: the middle one of each of `count` parts.
fn middle_frames(paths: &[Value], count: usize) -> Vec<Value> {
    if paths.len() <= count {
        return paths.to_vec();
    }
    (0..count)
        .map(|i| paths[(2 * i + 1) * paths.len() / (2 * count)].clone())
        .collect()
}

fn video_frames(body: &Value) -> Result<&[Value], Error> {
    body["inputs"]["videos"][0]["frames"]
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| Error::internal("missing frames"))
}

/// The frames VideoPrism reads.
const EMBEDDED_FRAMES: usize = 16;

/// The frames GIT reads.
const CAPTIONED_FRAMES: usize = 6;

/// VideoMAE reads this many frames, each this many after the one before.
const CLASSIFIED_FRAMES: usize = 16;
const CLASSIFIED_STEP: usize = 4;

const SHOTS_WIDTH: u32 = 48;
const SHOTS_HEIGHT: u32 = 27;

/// Reads every frame of a video on several threads.
fn read_frames(
    paths: &[Value],
    notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    read: impl Fn(&Path) -> Result<(u32, u32, Vec<u8>), Error> + Sync,
) -> Result<(u32, u32, Vec<Vec<u8>>), Error> {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(16));
    let read = &read;
    let mut size = (0, 0);
    let mut frames = Vec::with_capacity(paths.len());
    for batch in paths.chunks(threads) {
        if !notify("decode", frames.len() as i64, paths.len() as i64) {
            return Err(Error::cancelled());
        }
        let batch = std::thread::scope(|scope| {
            let workers: Vec<_> = batch
                .iter()
                .map(|path| scope.spawn(move || read(Path::new(path.as_str().unwrap_or("")))))
                .collect();
            workers
                .into_iter()
                .map(|worker| worker.join().unwrap())
                .collect::<Result<Vec<_>, _>>()
        })?;
        for (width, height, pixels) in batch {
            size = (width, height);
            frames.push(pixels);
        }
    }
    Ok((size.0, size.1, frames))
}

/// The shots `[start, end)` between the frames whose probability of a transition exceeds the
/// threshold. The first frame of a transition ends the shot before it.
fn shots(probabilities: &[f32], threshold: f64) -> Vec<(usize, usize)> {
    let count = probabilities.len();
    let mut shots = Vec::new();
    let mut start = None;
    for (i, p) in probabilities.iter().enumerate() {
        if f64::from(*p) <= threshold {
            start.get_or_insert(i);
        } else if let Some(start) = start.take() {
            shots.push((start, i + 1));
        }
    }
    if let Some(start) = start {
        shots.push((start, count));
    }
    if shots.is_empty() {
        shots.push((0, count));
    }
    shots
}

/// The request borrows `frames`, which must outlive it.
fn frames_request(
    task: &CStr,
    width: u32,
    height: u32,
    frames: &[&[u8]],
) -> Result<Request, Error> {
    let chunks: Vec<_> = frames
        .iter()
        .map(|frame| imaging_frames {
            data: frame.as_ptr(),
            size: frame.len(),
            row_stride: width as usize * 3,
            frame_stride: frame.len(),
            width: width as i32,
            height: height as i32,
            count: 1,
            format: imaging_format_IMAGING_FRAMES_RGB8,
        })
        .collect();
    let mut request = ptr::null_mut();
    check(
        unsafe {
            imaging_request_create_for_frames(
                task.as_ptr(),
                chunks.as_ptr(),
                chunks.len(),
                &mut request,
            )
        },
        Some("inputs.videos[0]"),
    )?;
    Ok(Request(
        NonNull::new(request).ok_or_else(|| Error::internal("empty request"))?,
    ))
}

const PROGRESS_STEPS: i64 = 1000;
/// The frames held in memory to be encoded in parallel.
const FRAME_BATCH: usize = 8;

type Progress<'a> = dyn FnMut(&str, i64, i64) -> bool + 'a;

fn pixels(
    result: *const imaging_result,
    name: *const c_char,
) -> Result<(u32, u32, usize, Vec<u8>), Error> {
    let mut image = imaging_image {
        data: ptr::null(),
        size: 0,
        stride: 0,
        width: 0,
        height: 0,
        format: 0,
    };
    check(
        unsafe { imaging_result_get_image(result, name, &mut image) },
        None,
    )?;
    let channels = match image.format {
        imaging_format_IMAGING_RGB8 => 3,
        imaging_format_IMAGING_RGBA8 => 4,
        _ => 1,
    };
    let (width, height) = (image.width as usize, image.height as usize);
    if image.data.is_null() || image.size < image.stride * (height - 1) + width * channels {
        return Err(Error::internal("invalid image"));
    }
    let bytes = unsafe { crate::raw::slice(image.data, image.size) };
    let pixels = (0..height)
        .flat_map(|row| &bytes[row * image.stride..][..width * channels])
        .copied()
        .collect();
    Ok((width as u32, height as u32, channels, pixels))
}

/// `label` names the class of every detection of a model that takes a prompt.
fn artifacts(
    result: &Output,
    label: Option<&str>,
    size: (u32, u32),
) -> Result<Vec<Artifact>, Error> {
    let result = result.0.as_ptr();
    let mut out = OutputWriter::new()?;
    let mut files = Vec::new();
    for i in 0..unsafe { imaging_result_count(result) } {
        let name = unsafe { imaging_result_name(result, i) };
        if name.is_null() {
            return Err(Error::internal("missing output name"));
        }
        let key = unsafe { CStr::from_ptr(name) }
            .to_string_lossy()
            .into_owned();
        let mut info = imaging_output_info {
            format: 0,
            width: 0,
            height: 0,
            channels: 0,
        };
        check(
            unsafe { imaging_result_info(result, name, &mut info) },
            None,
        )?;
        let file = match info.format {
            imaging_format_IMAGING_RGB8
            | imaging_format_IMAGING_RGBA8
            | imaging_format_IMAGING_GRAY8 => {
                let (width, height, channels, pixels) = pixels(result, name)?;
                let write = |file: &mut _| match channels {
                    3 => write_png(file, width, height, &pixels),
                    4 => write_rgba_png(file, width, height, &pixels),
                    _ => write_gray_png(file, width, height, &pixels),
                };
                match key.strip_prefix("mask_").and_then(|n| n.parse().ok()) {
                    Some(index) => out.image_item("masks", index, write)?,
                    None => out.image(key, write)?,
                }
            }
            imaging_format_IMAGING_F32_MAP => {
                let mut map = imaging_map {
                    data: ptr::null(),
                    width: 0,
                    height: 0,
                    channels: 0,
                };
                check(
                    unsafe { imaging_result_get_map(result, name, &mut map) },
                    None,
                )?;
                let values = unsafe {
                    floats(
                        map.data,
                        map.width as usize * map.height as usize * map.channels as usize,
                    )
                }?;
                if values.len() != map.width as usize * map.height as usize * map.channels as usize
                {
                    return Err(Error::internal(format!("{key}: invalid map")));
                }
                if key == "poses" {
                    out.poses(&key, &poses(values))?
                } else {
                    out.raster(
                        &key,
                        map.width as u32,
                        map.height as u32,
                        map.channels as u32,
                        values,
                    )?
                }
            }
            imaging_format_IMAGING_F32_MATRIX => {
                let mut matrix = imaging_matrix {
                    data: ptr::null(),
                    rows: 0,
                    cols: 0,
                };
                check(
                    unsafe { imaging_result_get_matrix(result, name, &mut matrix) },
                    None,
                )?;
                let (rows, cols) = (matrix.rows as usize, matrix.cols as usize);
                let values = unsafe { floats(matrix.data, rows * cols) }?;
                let rows: Vec<_> = values.chunks(cols.max(1)).collect();
                out.intrinsics(&key, &BTreeMap::from([("matrix", rows)]))?
            }
            imaging_format_IMAGING_F32_VECTOR => {
                let (mut data, mut count) = (ptr::null(), 0);
                check(
                    unsafe { imaging_result_get_vector(result, name, &mut data, &mut count) },
                    None,
                )?;
                let values = unsafe { floats(data, count) }?;
                out.embedding(&key, &BTreeMap::from([("vector", values)]))?
            }
            imaging_format_IMAGING_DETECTIONS => {
                let (mut data, mut count) = (ptr::null(), 0);
                check(
                    unsafe { imaging_result_get_detections(result, name, &mut data, &mut count) },
                    None,
                )?;
                let found = if count == 0 {
                    &[]
                } else if data.is_null() {
                    return Err(Error::internal(format!("{key}: missing detections")));
                } else {
                    unsafe { crate::raw::slice(data, count) }
                };
                let detections = found
                    .iter()
                    .map(|d| {
                        let label = match label {
                            Some(label) => label,
                            None => rf_detr_label(d.class_id)?,
                        };
                        Ok(json!({
                            "box": {"x0": d.x0, "y0": d.y0, "x1": d.x1, "y1": d.y1},
                            "label": label,
                            "score": d.score,
                        }))
                    })
                    .collect::<Result<Vec<_>, Error>>()?;
                out.detections(&key, &json!({"detections": detections}))?
            }
            imaging_format_IMAGING_FACES => {
                let (mut data, mut count) = (ptr::null(), 0);
                check(
                    unsafe { imaging_result_get_faces(result, name, &mut data, &mut count) },
                    None,
                )?;
                let found = if count == 0 {
                    &[]
                } else if data.is_null() {
                    return Err(Error::internal(format!("{key}: missing faces")));
                } else {
                    unsafe { crate::raw::slice(data, count) }
                };
                out.faces(&key, &faces(found, size))?
            }
            imaging_format_IMAGING_UTF8 => {
                let (mut data, mut size) = (ptr::null(), 0);
                check(
                    unsafe { imaging_result_get_text(result, name, &mut data, &mut size) },
                    None,
                )?;
                let text = if size == 0 {
                    &[]
                } else if data.is_null() {
                    return Err(Error::internal(format!("{key}: missing text")));
                } else {
                    unsafe { crate::raw::slice(data.cast::<u8>(), size) }
                };
                out.caption(&key, &json!({"text": String::from_utf8_lossy(text)}))?
            }
            _ => return Err(Error::internal(format!("{key}: unknown output format"))),
        };
        files.push(file);
    }
    Ok(files)
}

/// The faces with a part inside the image, whose size is `width` × `height`.
fn faces(found: &[imaging_face], (width, height): (u32, u32)) -> Value {
    let faces: Vec<_> = found
        .iter()
        .filter_map(|face| {
            let region = inside([face.x0, face.y0, face.x1, face.y1], width, height)?;
            let landmarks = face.landmarks.map(|[x, y]| json!({"x": x, "y": y}));
            Some(json!({"box": region, "landmarks": landmarks, "score": face.score}))
        })
        .collect();
    json!({"faces": faces})
}

const POSE_KEYPOINTS: usize = 133;

/// The people of a map of the x, y and score of each keypoint.
fn poses(values: &[f32]) -> Value {
    let people: Vec<_> = values
        .chunks(POSE_KEYPOINTS * 3)
        .map(|person| {
            let keypoints: Vec<_> = person
                .chunks(3)
                .map(|k| json!({"x": k[0], "y": k[1], "score": k[2]}))
                .collect();
            json!({"keypoints": keypoints})
        })
        .collect();
    json!({"poses": people})
}

/// # Safety
/// `data` must point to `count` floats that outlive the returned slice.
unsafe fn floats<'a>(data: *const f32, count: usize) -> Result<&'a [f32], Error> {
    if data.is_null() {
        return Err(Error::internal("missing output data"));
    }
    Ok(unsafe { crate::raw::slice(data, count) })
}

impl crate::session::Session for ImagingSession {
    fn run(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        self.model.check(body)?;
        if body["operation"] == "video.interpolate" {
            return self.interpolate(body, notify);
        }
        if body["operation"] == "video.inpaint" {
            return self.inpaint(body, notify);
        }
        if body["operation"] == "video.track" {
            return if body["family"] == "cotracker3" {
                self.track_points(body, notify)
            } else {
                self.track(body, notify)
            };
        }
        if body["operation"] == "video.segment" {
            return match body["inputs"]["prompt"].as_str() {
                Some(prompt) => self.segment_named(prompt, body, notify),
                None => self.segment(body, notify),
            };
        }
        if body["operation"] == "video.geometry" {
            return if body["family"] == "depth_anything3" {
                self.reconstruct(body, notify)
            } else {
                self.geometry(body, notify)
            };
        }
        if body["operation"] == "video.shots" {
            return self.shots(body, notify);
        }
        if body["operation"] == "video.embed" {
            let paths = middle_frames(video_frames(body)?, EMBEDDED_FRAMES);
            let result = self.read_video(body, &paths, 1, notify)?;
            return artifacts(&result, None, (0, 0));
        }
        if body["operation"] == "video.caption" {
            let paths = middle_frames(video_frames(body)?, CAPTIONED_FRAMES);
            let result = self.read_video(body, &paths, 1, notify)?;
            return artifacts(&result, None, (0, 0));
        }
        if body["operation"] == "video.classify" {
            return self.classify(body, notify);
        }
        let (request, _buffers, size) = self.request(body)?;
        let prompt = body["inputs"]["prompt"].as_str();
        let result = self.run(&request, prompt.map(|_| "inputs.prompt"), notify)?;
        artifacts(&result, prompt, size)
    }
}

#[test]
fn every_imaging_family_has_architectures() {
    let families: Vec<_> = ARCHITECTURES.iter().map(|(family, _)| *family).collect();
    assert_eq!(families, crate::operations::rules::IMAGING_FAMILIES);
}

#[test]
fn shots_end_with_the_first_frame_of_a_transition() {
    assert_eq!(shots(&[0., 0.9, 0., 0.], 0.5), [(0, 2), (2, 4)]);
    assert_eq!(shots(&[0.9, 0., 0.9, 0.9, 0., 0.9], 0.5), [(1, 3), (4, 6)]);
    assert_eq!(shots(&[0.5, 0.5], 0.5), [(0, 2)]);
    assert_eq!(shots(&[0.9, 0.9], 0.5), [(0, 2)]);
}

#[test]
fn middle_frames_are_those_of_equal_parts() {
    let picked = |frames: u64, count| {
        let paths: Vec<_> = (0..frames).map(Value::from).collect();
        middle_frames(&paths, count)
    };
    assert_eq!(picked(12, 6), [1, 3, 5, 7, 9, 11]);
    assert_eq!(picked(7, 6), [0, 1, 2, 4, 5, 6]);
    assert_eq!(picked(6, 6), [0, 1, 2, 3, 4, 5]);
    assert_eq!(picked(2, 6), [0, 1]);
}

#[test]
fn mask_regions_enclose_the_pixels_of_each_object() {
    let mask = [0, 0, 0, 2, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0];
    assert_eq!(
        mask_regions(&mask, 4, 2).unwrap(),
        [
            json!({"x0": 1, "y0": 1, "x1": 3, "y1": 3}),
            json!({"x0": 3, "y0": 0, "x1": 4, "y1": 1})
        ]
    );
    assert!(mask_regions(&mask, 4, 1).is_err());
}

#[test]
fn mask_values_to_fill_are_the_track_ids_or_all_from_the_least_on() {
    let filled = |ids: Value, least| {
        let holes = hole_values(&ids, least);
        (0..256).filter(|&value| holes[value]).collect::<Vec<_>>()
    };
    assert_eq!(filled(json!([]), 1), (1..256).collect::<Vec<_>>());
    assert_eq!(filled(json!([]), 128), (128..256).collect::<Vec<_>>());
    assert_eq!(filled(json!([255, 2, 2]), 1), [2, 255]);
}

#[test]
fn a_mask_grows_by_a_square_cut_at_the_edges() {
    let mut mask = vec![0; 6 * 4];
    mask[6 + 4] = 1;
    let before = mask.clone();
    grow_mask(&mut mask, 6, 0);
    assert_eq!(mask, before);
    grow_mask(&mut mask, 6, 1);
    let row = [0, 0, 0, 1, 1, 1];
    assert_eq!(mask, [row, row, row, [0; 6]].concat());
    grow_mask(&mut mask, 6, 9);
    assert_eq!(mask, [1; 6 * 4]);
}

#[test]
fn a_tracked_region_is_the_part_inside_the_frame() {
    let region = |x0, y0, x1, y1| {
        let track = imaging_track {
            track_id: 1,
            class_id: 1,
            x0,
            y0,
            x1,
            y1,
            score: 1.,
        };
        inside([track.x0, track.y0, track.x1, track.y1], 64, 48)
    };
    let expected = json!({"x0": 0, "y0": 2, "x1": 64, "y1": 48});
    assert_eq!(region(-3.2, 1.6, 70.1, 48.4), Some(expected));
    assert_eq!(region(-9., 1., -0.6, 9.), None);
    assert_eq!(region(64.2, 1., 80., 9.), None);
}

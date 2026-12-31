pub mod sys {
    include!(concat!(env!("OUT_DIR"), "/imaging.rs"));
}

use super::{fields::Fields, frames::*};
use crate::{
    codec::{write_gray_png, write_png, write_rgba_png},
    error::{Code, Error},
    output::{Artifact, OutputWriter},
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashMap, hash_map::Entry},
    ffi::{CStr, CString, c_char, c_void},
    marker::PhantomData,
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

struct Image {
    width: u32,
    height: u32,
    channels: usize,
    pixels: Vec<u8>,
}
impl Image {
    fn read(path: &str) -> Result<Self, Error> {
        let (width, height, pixels) = crate::codec::read_png(Path::new(path))?;
        Ok(Self {
            width,
            height,
            channels: 3,
            pixels,
        })
    }

    fn read_gray(path: &str) -> Result<Self, Error> {
        let (width, height, pixels) = crate::codec::read_png_gray(Path::new(path))?;
        Ok(Self {
            width,
            height,
            channels: 1,
            pixels,
        })
    }

    fn raw(&self) -> imaging_image {
        imaging_image {
            data: self.pixels.as_ptr(),
            size: self.pixels.len(),
            stride: self.width as usize * self.channels,
            width: self.width as i32,
            height: self.height as i32,
            format: match self.channels {
                3 => imaging_format_IMAGING_RGB8,
                4 => imaging_format_IMAGING_RGBA8,
                _ => imaging_format_IMAGING_GRAY8,
            },
        }
    }

    /// Copies the rows of `image` without their padding.
    ///
    /// # Safety
    /// `image.data` is null or points to `image.size` bytes.
    unsafe fn from_raw(image: &imaging_image) -> Result<Self, Error> {
        let channels = match image.format {
            imaging_format_IMAGING_RGB8 => 3,
            imaging_format_IMAGING_RGBA8 => 4,
            _ => 1,
        };
        let (width, height) = (image.width as usize, image.height as usize);
        if image.data.is_null()
            || height == 0
            || image.size < image.stride * (height - 1) + width * channels
        {
            return Err(Error::internal("invalid image"));
        }
        let bytes = unsafe { crate::raw::slice(image.data, image.size) };
        let pixels = (0..height)
            .flat_map(|row| &bytes[row * image.stride..][..width * channels])
            .copied()
            .collect();
        Ok(Self {
            width: width as u32,
            height: height as u32,
            channels,
            pixels,
        })
    }
}

/// Borrows its images, frames and masks for `'a`.
struct Request<'a>(NonNull<imaging_request>, PhantomData<&'a [u8]>);
impl<'a> Request<'a> {
    fn new(request: *mut imaging_request) -> Result<Self, Error> {
        NonNull::new(request)
            .map(|request| Self(request, PhantomData))
            .ok_or_else(|| Error::internal("empty request"))
    }

    fn of_text(task: &CStr, text: &str) -> Result<Self, Error> {
        let mut request = ptr::null_mut();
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
        Self::new(request)
    }

    fn of_image(task: &CStr, image: &'a Image, field: &str) -> Result<Self, Error> {
        let mut request = ptr::null_mut();
        check(
            unsafe { imaging_request_create_for_task(task.as_ptr(), &image.raw(), &mut request) },
            Some(field),
        )?;
        Self::new(request)
    }

    fn of_frames(
        task: &CStr,
        width: u32,
        height: u32,
        frames: impl IntoIterator<Item = &'a [u8]>,
    ) -> Result<Self, Error> {
        let chunks = frame_chunks(width, height, 3, frames);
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
        Self::new(request)
    }

    // Exclusive, because `&Request<'a>` would pass for one of a shorter `'a`.
    fn set_mask(&mut self, mask: &'a Image) -> Result<(), Error> {
        check(
            unsafe { imaging_request_set_mask(self.0.as_ptr(), &mask.raw()) },
            Some("inputs.masks[0]"),
        )
    }

    fn set_masks(&mut self, width: u32, height: u32, masks: &'a [Vec<u8>]) -> Result<(), Error> {
        let chunks = frame_chunks(width, height, 1, masks.iter().map(Vec::as_slice));
        check(
            unsafe { imaging_request_set_masks(self.0.as_ptr(), chunks.as_ptr(), chunks.len()) },
            Some("inputs.masks[0]"),
        )
    }

    fn set_text(&self, text: &str) -> Result<(), Error> {
        check(
            unsafe { imaging_request_set_text(self.0.as_ptr(), text.as_ptr().cast(), text.len()) },
            Some("inputs.prompt"),
        )
    }

    fn set_int(&self, name: &CStr, value: i32, field: Option<&str>) -> Result<(), Error> {
        check(
            unsafe { imaging_request_set_int(self.0.as_ptr(), name.as_ptr(), value) },
            field,
        )
    }

    fn set_score_threshold(&self, threshold: f32, field: Option<&str>) -> Result<(), Error> {
        check(
            unsafe { imaging_request_set_score_threshold(self.0.as_ptr(), threshold) },
            field,
        )
    }
}
impl Drop for Request<'_> {
    fn drop(&mut self) {
        unsafe { imaging_request_free(self.0.as_ptr()) }
    }
}

fn frame_chunks<'a>(
    width: u32,
    height: u32,
    channels: usize,
    frames: impl IntoIterator<Item = &'a [u8]>,
) -> Vec<imaging_frames> {
    frames
        .into_iter()
        .map(|frame| imaging_frames {
            data: frame.as_ptr(),
            size: frame.len(),
            row_stride: width as usize * channels,
            frame_stride: frame.len(),
            width: width as i32,
            height: height as i32,
            count: 1,
            format: if channels == 1 {
                imaging_format_IMAGING_FRAMES_GRAY8
            } else {
                imaging_format_IMAGING_FRAMES_RGB8
            },
        })
        .collect()
}

struct Output(NonNull<imaging_result>);

type GetList<T> = unsafe extern "C" fn(
    *const imaging_result,
    *const c_char,
    *mut *const T,
    *mut usize,
) -> imaging_status;

struct Map<'a> {
    width: usize,
    height: usize,
    channels: usize,
    values: &'a [f32],
}

impl Output {
    fn names(&self) -> impl Iterator<Item = Result<&CStr, Error>> {
        (0..unsafe { imaging_result_count(self.0.as_ptr()) }).map(|i| {
            let name = unsafe { imaging_result_name(self.0.as_ptr(), i) };
            if name.is_null() {
                return Err(Error::internal("missing output name"));
            }
            Ok(unsafe { CStr::from_ptr(name) })
        })
    }

    fn format(&self, name: &CStr) -> Result<imaging_format, Error> {
        let mut info = imaging_output_info {
            format: 0,
            width: 0,
            height: 0,
            channels: 0,
        };
        check(
            unsafe { imaging_result_info(self.0.as_ptr(), name.as_ptr(), &mut info) },
            None,
        )?;
        Ok(info.format)
    }

    /// What `get` gives as a pointer and a count.
    fn list<T>(&self, name: &CStr, get: GetList<T>) -> Result<&[T], Error> {
        let (mut data, mut count) = (ptr::null(), 0);
        check(
            unsafe { get(self.0.as_ptr(), name.as_ptr(), &mut data, &mut count) },
            None,
        )?;
        if data.is_null() && count > 0 {
            return Err(missing_data(name));
        }
        Ok(unsafe { crate::raw::slice(data, count) })
    }

    fn vector(&self, name: &CStr) -> Result<&[f32], Error> {
        self.list(name, imaging_result_get_vector)
    }

    fn image(&self, name: &CStr) -> Result<Image, Error> {
        let mut image = imaging_image {
            data: ptr::null(),
            size: 0,
            stride: 0,
            width: 0,
            height: 0,
            format: 0,
        };
        check(
            unsafe { imaging_result_get_image(self.0.as_ptr(), name.as_ptr(), &mut image) },
            None,
        )?;
        unsafe { Image::from_raw(&image) }
    }

    fn map(&self, name: &CStr) -> Result<Map<'_>, Error> {
        let mut map = imaging_map {
            data: ptr::null(),
            width: 0,
            height: 0,
            channels: 0,
        };
        check(
            unsafe { imaging_result_get_map(self.0.as_ptr(), name.as_ptr(), &mut map) },
            None,
        )?;
        if map.data.is_null() {
            return Err(missing_data(name));
        }
        let (width, height, channels) = (
            map.width as usize,
            map.height as usize,
            map.channels as usize,
        );
        Ok(Map {
            width,
            height,
            channels,
            values: unsafe { crate::raw::slice(map.data, width * height * channels) },
        })
    }

    /// The `count` values of the map `name`.
    fn map_values(&self, name: &CStr, count: usize) -> Result<&[f32], Error> {
        let values = self.map(name)?.values;
        if values.len() != count {
            return Err(Error::internal("unexpected map size"));
        }
        Ok(values)
    }

    /// The matrix `name`, row by row.
    fn matrix(&self, name: &CStr) -> Result<Vec<&[f32]>, Error> {
        let mut matrix = imaging_matrix {
            data: ptr::null(),
            rows: 0,
            cols: 0,
        };
        check(
            unsafe { imaging_result_get_matrix(self.0.as_ptr(), name.as_ptr(), &mut matrix) },
            None,
        )?;
        if matrix.data.is_null() {
            return Err(missing_data(name));
        }
        let (rows, cols) = (matrix.rows as usize, matrix.cols as usize);
        let values = unsafe { crate::raw::slice(matrix.data, rows * cols) };
        Ok(values.chunks(cols.max(1)).collect())
    }
}

fn missing_data(name: &CStr) -> Error {
    Error::internal(format!("{}: missing output data", name.to_string_lossy()))
}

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

    /// Runs a task that reads one image, or the prompt alone.
    fn read_image(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        let inputs = &body["inputs"];
        let task = request_task(body)?;
        if body["operation"] == "text.embed" {
            let request = Request::of_text(task, inputs.text("prompt")?)?;
            let result = self.run(&request, Some("inputs.prompt"), notify)?;
            return artifacts(&result, None, (0, 0));
        }
        let image = Image::read(inputs.first("images")?)?;
        let mask = inputs["masks"][0]
            .as_str()
            .map(Image::read_gray)
            .transpose()?;
        let mut request = Request::of_image(task, &image, "inputs.images[0]")?;
        set_options(&request, body)?;
        set_subject(&request, inputs)?;
        if let Some(mask) = &mask {
            request.set_mask(mask)?;
        }
        let prompt = inputs["prompt"].as_str();
        let result = self.run(&request, prompt.map(|_| "inputs.prompt"), notify)?;
        artifacts(&result, prompt, (image.width, image.height))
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
        let paths = video.texts("frames")?;
        let (width, height, frames) = read_frames(&paths, notify, |path| {
            let (width, height, pixels) = crate::codec::read_png(path)?;
            let small = (SHOTS_WIDTH, SHOTS_HEIGHT);
            let pixels = crate::codec::resize::bicubic(&pixels, (width, height), small);
            Ok((small.0, small.1, pixels))
        })?;
        let request = Request::of_frames(
            task("video.shots", None)?,
            width,
            height,
            frames.iter().map(Vec::as_slice),
        )?;
        let result = self.run(&request, Some("inputs.videos[0]"), notify)?;
        let probabilities = result.vector(c"probabilities")?;
        if probabilities.len() != paths.len() {
            return Err(Error::internal("unexpected number of probabilities"));
        }
        let threshold = body["inputs"].number("scoreThreshold")?;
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
        let inputs = &body["inputs"];
        let paths = video.texts("frames")?;
        let threshold = inputs.number("scoreThreshold")?;
        let lost: i32 = inputs.integer("maxLostFrames")?;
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
        read_ahead(&paths, |index, image| {
            if cuts.contains(&(index as u64)) {
                check(unsafe { imaging_session_reset_tracks(session) }, None)?;
                indices.clear();
            }
            let request = Request::of_image(task, &image, "inputs.videos[0]")?;
            request.set_score_threshold(TRACKED_DETECTION_SCORE, None)?;
            let result = self.run(&request, Some("inputs.videos[0]"), &mut |stage, done, _| {
                notify(stage, index as i64 * PROGRESS_STEPS + done, total)
            })?;
            for track in update_tracks(session, &result)? {
                let Some(region) = inside(
                    [track.x0, track.y0, track.x1, track.y1],
                    image.width,
                    image.height,
                ) else {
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
        let paths = video.texts("frames")?;
        let (width, height, frames) =
            read_frames(&paths, notify, |path| Ok(crate::codec::read_png(path)?))?;
        let request = Request::of_frames(task, width, height, frames.iter().map(Vec::as_slice))?;
        request.set_text(prompt)?;
        request.set_int(c"indexed_masks", 1, None)?;
        let threshold = body["inputs"].number("scoreThreshold")?;
        request.set_score_threshold(threshold as f32, Some("inputs.scoreThreshold"))?;
        for (key, name) in [
            ("memoryHistory", c"memory_history"),
            ("pointerHistory", c"pointer_history"),
        ] {
            let value = body["inputs"].integer(key)?;
            request.set_int(name, value, Some(&format!("inputs.{key}")))?;
        }
        let result = self.run(&request, Some("inputs.prompt"), notify)?;
        drop(request);
        drop(frames);
        let tracks = result.list(c"tracks", imaging_result_get_tracks)?;
        let mut masks = indexed_masks(tracks, width as usize * height as usize)?;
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
        let mut frames = vec![None; paths.len()];
        for mask in &masks {
            *frames
                .get_mut(mask.frame)
                .ok_or_else(|| Error::internal("unexpected frame"))? = Some(mask);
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
        let encode = |file: &mut Vec<u8>, mask: &Option<&IndexedMask>, temporary: bool| {
            let mut values = [0; 256];
            let Some(mask) = mask else {
                let blank = std::iter::repeat_n(0, width as usize * height as usize);
                return write_gray_frame(file, width, height, blank, temporary);
            };
            for (value, (id, _)) in values[1..].iter_mut().zip(&mask.objects) {
                *value = if temporary { 255 } else { *id as u8 };
            }
            let gray = mask.data.iter().map(|v| values[usize::from(*v)]);
            write_gray_frame(file, width, height, gray, temporary)
        };
        let mut sink = FrameSink::new(formats, only.unwrap_or(0), encode)?;
        for mask in shown {
            sink.push(*mask)?;
        }
        let (mut out, mut files) = sink.finish()?;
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
        let paths = video_frames(body)?;
        let only = body["formats"]["frame"].as_u64().map(|n| n as usize);
        let paths = only.and_then(|frame| paths.get(..=frame)).unwrap_or(&paths);
        let total = paths.len() as i64 * PROGRESS_STEPS;
        let encode = |file: &mut Vec<u8>, (size, mask): &((u32, u32), Vec<u8>), temporary: bool| {
            write_gray_frame(file, size.0, size.1, mask.iter().copied(), temporary)
        };
        let mut sink = FrameSink::new(&body["formats"], only.unwrap_or(0), encode)?;
        read_ahead(paths, |index, image| {
            let request = Request::of_image(task, &image, "inputs.videos[0]")?;
            if index == 0 {
                set_subject(&request, &body["inputs"])?;
            }
            let result = self.run(&request, Some("inputs.videos[0]"), &mut |stage, done, _| {
                notify(stage, index as i64 * PROGRESS_STEPS + done, total)
            })?;
            if only.is_some_and(|frame| frame != index) {
                return Ok(());
            }
            let mask = result.image(c"mask")?.pixels;
            sink.push(((image.width, image.height), mask))
        })?;
        Ok(sink.finish()?.1)
    }

    fn geometry(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        let video = &body["inputs"]["videos"][0];
        let paths = video.texts("frames")?;
        let input_size = body["inputs"].integer("inputSize")?;
        let (width, height, frames) =
            read_frames(&paths, notify, |path| Ok(crate::codec::read_png(path)?))?;
        let request = Request::of_frames(
            task("video.geometry", None)?,
            width,
            height,
            frames.iter().map(Vec::as_slice),
        )?;
        request.set_int(c"input_size", input_size, Some("inputs.inputSize"))?;
        let result = self.run(&request, Some("inputs.videos[0]"), notify)?;
        drop(request);
        drop(frames);
        let depth = depth_maps(&result, width as usize * height as usize)?;
        if depth.len() != paths.len() {
            return Err(Error::internal("unexpected number of depth maps"));
        }
        let formats = &body["formats"];
        if formats["raster"].is_string() {
            let mut out = OutputWriter::new()?;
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
        let encode = |file: &mut Vec<u8>, map: &&[f32], temporary: bool| {
            let gray = map.iter().map(|v| ((v - low) * scale).round() as u8);
            write_gray_frame(file, width, height, gray, temporary)
        };
        let mut sink = FrameSink::new(formats, only.unwrap_or(0), encode)?;
        for map in shown {
            sink.push(*map)?;
        }
        Ok(sink.finish()?.1)
    }

    fn reconstruct(
        &mut self,
        body: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        let video = &body["inputs"]["videos"][0];
        let paths = video_frames(body)?;
        let (width, height, frames) =
            read_frames(&paths, notify, |path| Ok(crate::codec::read_png(path)?))?;
        let request = Request::of_frames(
            request_task(body)?,
            width,
            height,
            frames.iter().map(Vec::as_slice),
        )?;
        for (key, name) in [("inputSize", c"input_size"), ("window", c"window")] {
            let value = body["inputs"].integer(key)?;
            request.set_int(name, value, Some(&format!("inputs.{key}")))?;
        }
        let result = self.run(&request, Some("inputs.videos[0]"), notify)?;
        drop(request);
        drop(frames);
        let pixels = width as usize * height as usize;
        let named =
            |output: &str, frame: usize| CString::new(format!("{output}_{frame}")).expect("no NUL");
        let maps = |output: &str, channels: usize| {
            (0..paths.len())
                .map(|i| result.map_values(&named(output, i), pixels * channels))
                .collect::<Result<Vec<_>, Error>>()
        };
        let (depth, points) = (maps("depth", 1)?, maps("points", 3)?);
        let cameras = (0..paths.len())
            .map(|i| {
                Ok(json!({
                    "intrinsics": result.matrix(&named("intrinsics", i))?,
                    "extrinsics": result.matrix(&named("extrinsics", i))?,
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
        paths: &[&str],
        repeat: usize,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Output, Error> {
        let task = request_task(body)?;
        let (width, height, frames) =
            read_frames(paths, notify, |path| Ok(crate::codec::read_png(path)?))?;
        let slices = frames
            .iter()
            .flat_map(|frame| std::iter::repeat_n(frame.as_slice(), repeat));
        let request = Request::of_frames(task, width, height, slices)?;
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
        let result = self.read_video(body, &paths, 1, notify)?;
        let map = result.map(c"point_tracks")?;
        if (map.width, map.height, map.channels) != (points, paths.len(), 3) {
            return Err(Error::internal("unexpected size of the point tracks"));
        }
        let trajectories: Vec<_> = (0..points)
            .map(|point| {
                let positions: Vec<_> = map
                    .values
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
            .into_iter()
            .step_by(CLASSIFIED_STEP)
            .take(CLASSIFIED_FRAMES)
            .collect();
        let result = self.read_video(body, &paths, CLASSIFIED_STEP, notify)?;
        let scores = result.vector(c"class_probabilities")?;
        let mut order: Vec<usize> = (0..scores.len()).collect();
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
        let paths = video.texts("frames")?;
        let read =
            |index: usize| crate::codec::read_png(Path::new(paths[index])).map_err(Error::from);
        let task = task("video.interpolate", None)?;
        let cuts = cuts(body);
        let pairs = paths.len() as i64 - 1;
        let (width, height, mut frame) = read(0)?;
        let encode = |file: &mut Vec<u8>, frame: &Vec<u8>, temporary: bool| {
            write_frame(file, width, height, frame, temporary)
        };
        let mut sink = FrameSink::new(&body["formats"], 0, encode)?;
        for index in 0..paths.len() {
            let pair = if index + 1 < paths.len() {
                let (_, _, next) = read(index + 1)?;
                if cuts.contains(&(index as u64 + 1)) {
                    let done = (index as i64 + 1) * PROGRESS_STEPS;
                    if !notify("run", done, pairs * PROGRESS_STEPS) {
                        return Err(Error::cancelled());
                    }
                    [frame.clone(), std::mem::replace(&mut frame, next)]
                } else {
                    let request = Request::of_frames(task, width, height, [&frame[..], &next])?;
                    let result =
                        self.run(&request, Some("inputs.videos[0]"), &mut |stage, done, _| {
                            let done = index as i64 * PROGRESS_STEPS + done;
                            notify(stage, done, pairs * PROGRESS_STEPS)
                        })?;
                    drop(request);
                    let middle = result.image(c"image")?.pixels;
                    [std::mem::replace(&mut frame, next), middle]
                }
            } else {
                [frame.clone(), std::mem::take(&mut frame)]
            };
            for frame in pair {
                sink.push(frame)?;
            }
        }
        let (mut out, mut files) = sink.finish()?;
        if let Some(path) = video["audio"].as_str() {
            files.push(copy_audio(&mut out, path)?);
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
        let (paths, mask_paths) = (video.texts("frames")?, masks.texts("frames")?);
        let grow = body["inputs"].integer("maskGrow")?;
        let least = if masks["lossy"] == true { 128 } else { 1 };
        let holes = hole_values(&body["inputs"]["trackIds"], least);
        let count = paths.len() as i64;
        let (width, height, frames) = read_frames(
            &paths,
            &mut |stage, done, _| notify(stage, done, count * 2),
            |path| Ok(crate::codec::read_png(path)?),
        )?;
        let (_, _, masks) = read_frames(
            &mask_paths,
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
        let mut request = Request::of_frames(
            task("video.inpaint", None)?,
            width,
            height,
            frames.iter().map(Vec::as_slice),
        )?;
        request.set_masks(width, height, &masks)?;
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
        let encode = |file: &mut Vec<u8>, frame: &&[u8], temporary: bool| {
            write_frame(file, width, height, frame, temporary)
        };
        let mut sink = FrameSink::new(&body["formats"], 0, encode)?;
        for frame in filled.chunks_exact(frame) {
            sink.push(frame)?;
        }
        let (mut out, mut files) = sink.finish()?;
        if let Some(path) = video["audio"].as_str() {
            files.push(copy_audio(&mut out, path)?);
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
    body["inputs"]["cuts"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_u64)
        .collect()
}

/// The IDs and scores of the objects in a frame. A pixel of `data` holds the 1-based position of
/// its object, or 0.
struct IndexedMask<'a> {
    frame: usize,
    objects: Vec<(usize, f32)>,
    data: &'a [u8],
}

/// The mask of every frame with an object.
fn indexed_masks(
    tracks: &[imaging_mask_track],
    pixels: usize,
) -> Result<Vec<IndexedMask<'_>>, Error> {
    tracks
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
    result
        .names()
        .map(|name| result.map_values(name?, pixels))
        .collect()
}

/// The smallest and the largest value of all maps.
fn range(maps: &[&[f32]]) -> (f32, f32) {
    maps.iter()
        .flat_map(|map| map.iter())
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), v| {
            (low.min(*v), high.max(*v))
        })
}

fn set_options(request: &Request, body: &Value) -> Result<(), Error> {
    let inputs = &body["inputs"];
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
        let value = match &inputs[key] {
            Value::Bool(b) => i32::from(*b),
            value => match value.as_i64() {
                Some(n) => i32::try_from(n).map_err(|_| Error::internal("integer overflow"))?,
                None => continue,
            },
        };
        request.set_int(name, value, Some(&format!("inputs.{key}")))?;
    }
    if body["operation"] == "image.pose" {
        let parts = [("drawBody", 1), ("drawHands", 2), ("drawFace", 4)]
            .into_iter()
            .filter(|(key, _)| inputs[*key] == true)
            .fold(0, |parts, (_, bit)| parts | bit);
        request.set_int(c"pose_parts", parts, None)?;
    }
    if let Some(text) = inputs["prompt"].as_str() {
        request.set_text(text)?;
    }
    if let Some(threshold) = inputs["scoreThreshold"].as_f64() {
        request.set_score_threshold(threshold as f32, Some("inputs.scoreThreshold"))?;
    }
    Ok(())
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
fn set_subject(request: &Request, inputs: &Value) -> Result<(), Error> {
    add_points(request, "inputs.points", &inputs["points"])?;
    let edges = |region: &Value| {
        let edge = |key: &str| {
            region[key]
                .as_i64()
                .and_then(|n| i32::try_from(n).ok())
                .ok_or_else(|| Error::internal("invalid box"))
        };
        Ok::<_, Error>((edge("x0")?, edge("y0")?, edge("x1")?, edge("y1")?))
    };
    if inputs["box"].is_object() {
        let (x0, y0, x1, y1) = edges(&inputs["box"])?;
        check(
            unsafe { imaging_request_set_box(request.0.as_ptr(), x0, y0, x1, y1) },
            Some("inputs.box"),
        )?;
    }
    for (i, region) in inputs["boxes"].as_array().into_iter().flatten().enumerate() {
        let (x0, y0, x1, y1) = edges(region)?;
        check(
            unsafe { imaging_request_add_pose_box(request.0.as_ptr(), x0, y0, x1, y1) },
            Some(&format!("inputs.boxes[{i}]")),
        )?;
    }
    Ok(())
}

/// Reads the next frame while `each` runs on the one before it.
fn read_ahead(
    paths: &[&str],
    mut each: impl FnMut(usize, Image) -> Result<(), Error>,
) -> Result<(), Error> {
    std::thread::scope(|scope| {
        let (sender, frames) = std::sync::mpsc::sync_channel(1);
        scope.spawn(move || {
            for path in paths {
                if sender.send(Image::read(path)).is_err() {
                    break;
                }
            }
        });
        for (index, frame) in frames.into_iter().enumerate() {
            each(index, frame?)?;
        }
        Ok(())
    })
}

/// Advances the tracker of `session` by the detections of a frame.
fn update_tracks(
    session: *mut imaging_session,
    result: &Output,
) -> Result<Vec<imaging_track>, Error> {
    let detections = result.list(c"detections", imaging_result_get_detections)?;
    let (mut tracks, mut found) = (ptr::null(), 0);
    check(
        unsafe {
            imaging_session_update_tracks(
                session,
                detections.as_ptr(),
                detections.len(),
                &mut tracks,
                &mut found,
            )
        },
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
fn middle_frames<T: Copy>(paths: &[T], count: usize) -> Vec<T> {
    if paths.len() <= count {
        return paths.to_vec();
    }
    (0..count)
        .map(|i| paths[(2 * i + 1) * paths.len() / (2 * count)])
        .collect()
}

fn video_frames(body: &Value) -> Result<Vec<&str>, Error> {
    body["inputs"]["videos"][0].texts("frames")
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

const PROGRESS_STEPS: i64 = 1000;

type Progress<'a> = dyn FnMut(&str, i64, i64) -> bool + 'a;

/// `label` names the class of every detection of a model that takes a prompt.
fn artifacts(
    result: &Output,
    label: Option<&str>,
    size: (u32, u32),
) -> Result<Vec<Artifact>, Error> {
    let mut out = OutputWriter::new()?;
    result
        .names()
        .map(|name| artifact(&mut out, result, name?, label, size))
        .collect()
}

fn artifact(
    out: &mut OutputWriter,
    result: &Output,
    name: &CStr,
    label: Option<&str>,
    size: (u32, u32),
) -> Result<Artifact, Error> {
    let key = name.to_string_lossy();
    match result.format(name)? {
        imaging_format_IMAGING_RGB8
        | imaging_format_IMAGING_RGBA8
        | imaging_format_IMAGING_GRAY8 => image_artifact(out, &key, &result.image(name)?),
        imaging_format_IMAGING_F32_MAP => map_artifact(out, &key, &result.map(name)?),
        imaging_format_IMAGING_F32_MATRIX => {
            let rows = result.matrix(name)?;
            out.intrinsics(&key, &BTreeMap::from([("matrix", rows)]))
        }
        imaging_format_IMAGING_F32_VECTOR => {
            let values = result.vector(name)?;
            out.embedding(&key, &BTreeMap::from([("vector", values)]))
        }
        imaging_format_IMAGING_DETECTIONS => {
            let found = result.list(name, imaging_result_get_detections)?;
            out.detections(&key, &detections(found, label)?)
        }
        imaging_format_IMAGING_FACES => {
            let found = result.list(name, imaging_result_get_faces)?;
            out.faces(&key, &faces(found, size))
        }
        imaging_format_IMAGING_UTF8 => {
            let text: Vec<_> = result
                .list(name, imaging_result_get_text)?
                .iter()
                .map(|byte| *byte as u8)
                .collect();
            out.caption(&key, &json!({"text": String::from_utf8_lossy(&text)}))
        }
        _ => Err(Error::internal(format!("{key}: unknown output format"))),
    }
}

fn image_artifact(out: &mut OutputWriter, key: &str, image: &Image) -> Result<Artifact, Error> {
    let (width, height) = (image.width, image.height);
    let write = |file: &mut _| match image.channels {
        3 => write_png(file, width, height, &image.pixels),
        4 => write_rgba_png(file, width, height, &image.pixels),
        _ => write_gray_png(file, width, height, &image.pixels),
    };
    match key.strip_prefix("mask_").and_then(|n| n.parse().ok()) {
        Some(index) => out.image_item("masks", index, write),
        None => out.image(key.to_owned(), write),
    }
}

fn map_artifact(out: &mut OutputWriter, key: &str, map: &Map) -> Result<Artifact, Error> {
    if key == "poses" {
        return out.poses(key, &poses(map.values));
    }
    out.raster(
        key,
        map.width as u32,
        map.height as u32,
        map.channels as u32,
        map.values,
    )
}

fn detections(found: &[imaging_detection], label: Option<&str>) -> Result<Value, Error> {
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
    Ok(json!({"detections": detections}))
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
            let paths = middle_frames(&video_frames(body)?, EMBEDDED_FRAMES);
            let result = self.read_video(body, &paths, 1, notify)?;
            return artifacts(&result, None, (0, 0));
        }
        if body["operation"] == "video.caption" {
            let paths = middle_frames(&video_frames(body)?, CAPTIONED_FRAMES);
            let result = self.read_video(body, &paths, 1, notify)?;
            return artifacts(&result, None, (0, 0));
        }
        if body["operation"] == "video.classify" {
            return self.classify(body, notify);
        }
        self.read_image(body, notify)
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
        let paths: Vec<_> = (0..frames).collect();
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

#[cfg(test)]
fn raw_image(bytes: &[u8], stride: usize, (width, height): (i32, i32)) -> imaging_image {
    imaging_image {
        data: bytes.as_ptr(),
        size: bytes.len(),
        stride,
        width,
        height,
        format: imaging_format_IMAGING_RGB8,
    }
}

#[test]
fn an_image_is_copied_without_the_padding_of_its_rows() {
    let bytes = [1, 2, 3, 4, 5, 6, 0, 0, 7, 8, 9, 10, 11, 12];
    let read = |image| unsafe { Image::from_raw(&image) };
    let image = read(raw_image(&bytes, 8, (2, 2))).unwrap();
    assert_eq!((image.width, image.height, image.channels), (2, 2, 3));
    assert_eq!(image.pixels, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
    let gray = imaging_image {
        format: imaging_format_IMAGING_GRAY8,
        ..raw_image(&bytes, 7, (2, 2))
    };
    assert_eq!(read(gray).unwrap().pixels, [1, 2, 0, 7]);
    for invalid in [
        raw_image(&bytes[..13], 8, (2, 2)),
        raw_image(&bytes, 8, (2, 0)),
        imaging_image {
            data: ptr::null(),
            ..raw_image(&bytes, 8, (2, 2))
        },
    ] {
        assert!(read(invalid).is_err());
    }
}

#[test]
fn the_objects_of_a_frame_share_its_mask() {
    let (first, second) = ([0, 1, 2, 2], [1, 1, 0, 0]);
    let track = |frame_index, track_id, score, mask: &[u8]| imaging_mask_track {
        frame_index,
        track_id,
        score,
        mask: imaging_image {
            format: imaging_format_IMAGING_GRAY8,
            ..raw_image(mask, 2, (2, 2))
        },
    };
    let tracks = [
        track(0, 7, 0.5, &first),
        track(0, 9, 0.25, &first),
        track(3, 9, 0.75, &second),
    ];
    let masks = indexed_masks(&tracks, 4).unwrap();
    let masks: Vec<_> = masks
        .iter()
        .map(|mask| (mask.frame, &mask.objects[..], mask.data))
        .collect();
    assert_eq!(
        masks,
        [
            (0, &[(7, 0.5), (9, 0.25)][..], &first[..]),
            (3, &[(9, 0.75)][..], &second[..])
        ]
    );
    assert!(indexed_masks(&[], 4).unwrap().is_empty());
    assert!(indexed_masks(&tracks, 5).is_err());
    let apart = [track(0, 7, 0.5, &first), track(0, 9, 0.5, &second)];
    assert!(indexed_masks(&apart, 4).is_err());
}

#[test]
fn a_range_spans_every_map() {
    assert_eq!(range(&[&[0.5, 2.], &[-1., 1.]]), (-1., 2.));
}

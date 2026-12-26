mod h3;
pub mod seedvr2;
pub mod upscale;

use super::sd::*;
use crate::codec::write_png;
use crate::error::{Code, Error};
use crate::output::{Artifact, OutputWriter, STILLS};
use serde_json::Value;
use std::{
    ffi::{CStr, CString},
    fs::File,
    io::{self, Write},
    ptr::{self, NonNull},
};

fn check(status: sd_status_t) -> Result<(), Error> {
    if status == sd_status_t_SD_STATUS_OK {
        return Ok(());
    }
    let message = unsafe {
        let ptr = sd_get_last_error();
        if ptr.is_null() {
            format!("engine status {status}")
        } else {
            CStr::from_ptr(ptr).to_string_lossy().into_owned()
        }
    };
    let code = if status == sd_status_t_SD_STATUS_OUT_OF_MEMORY {
        Code::OutOfMemory
    } else if status == sd_status_t_SD_STATUS_CANCELLED {
        Code::Cancelled
    } else {
        Code::Internal
    };
    Err(Error::new(code, message))
}

struct Options(NonNull<sd_opt_t>);

impl Options {
    fn new(ptr: *mut sd_opt_t) -> Result<Self, Error> {
        NonNull::new(ptr)
            .map(Self)
            .ok_or_else(|| Error::out_of_memory("option allocation failed"))
    }
    fn string(&self, key: &CStr, value: &str) -> Result<(), Error> {
        let value = CString::new(value).map_err(|_| Error::internal("embedded NUL"))?;
        check(unsafe { sd_opt_set_string(self.0.as_ptr(), key.as_ptr(), value.as_ptr()) })
    }
    fn integer(&self, key: &CStr, value: i64) -> Result<(), Error> {
        check(unsafe { sd_opt_set_int(self.0.as_ptr(), key.as_ptr(), value) })
    }
}
impl Drop for Options {
    fn drop(&mut self) {
        unsafe { sd_opt_free(self.0.as_ptr()) }
    }
}

#[derive(Clone, Default)]
pub struct Loras {
    pub dit: Vec<(String, f32)>,
    pub text: Vec<(String, f32)>,
}

struct Context(NonNull<sd_ctx_t>);
impl Drop for Context {
    fn drop(&mut self) {
        unsafe { sd_ctx_free(self.0.as_ptr()) }
    }
}

pub struct Session {
    ctx: Context,
    h3_loaders: Option<h3::Loaders>,
    h3_references: h3::ReferenceCache,
    loras: Vec<(CString, f32)>,
}

struct Tensor(NonNull<sd_tensor_t>);
impl Tensor {
    fn dgl_input<'a>(&'a self, name: &'a CStr) -> DglInput<'a> {
        DglInput(
            sd_dgl_input_t {
                name: name.as_ptr(),
                kind: sd_dgl_input_kind_t_SD_DGL_INPUT_TENSOR,
                value: sd_dgl_input_t__bindgen_ty_1 {
                    tensor: self.0.as_ptr(),
                },
            },
            std::marker::PhantomData,
        )
    }
}
impl Drop for Tensor {
    fn drop(&mut self) {
        unsafe { sd_tensor_free(self.0.as_ptr()) }
    }
}

struct Output(*mut sd_result_t);
impl Drop for Output {
    fn drop(&mut self) {
        unsafe { sd_result_free(self.0) }
    }
}

type Progress<'a> = dyn FnMut(&str, i64, i64) -> bool + 'a;
type EngineProgress<'a> = dyn FnMut(&sd_generation_progress_t) -> bool + 'a;

/// How engine events become work counters.
enum Counting {
    /// Each stage of each sample pass is its own counter.
    Stages,
    /// The frames of every window of a video, as one counter.
    Frames(Frames),
    /// The sample passes that finished, out of a known number, as one counter.
    Passes { total: i64, done: i64 },
}
struct Frames {
    total: i64,
    pass: i32,
    base: i64,
    window: i64,
    done: i64,
}
impl Frames {
    fn new(total: usize) -> Self {
        Self {
            total: total as i64,
            pass: 0,
            base: 0,
            window: 0,
            done: 0,
        }
    }
}

struct Events<'a> {
    progress: &'a mut Progress<'a>,
    counting: Counting,
    pass: i32,
}

fn c_str<'a>(ptr: *const std::ffi::c_char) -> &'a str {
    if ptr.is_null() {
        return "";
    }
    unsafe { CStr::from_ptr(ptr) }.to_str().unwrap_or("")
}

impl<'a> Events<'a> {
    fn new(progress: &'a mut Progress<'a>, counting: Counting) -> Self {
        Self {
            progress,
            counting,
            pass: 0,
        }
    }

    fn notify(&mut self, event: &sd_generation_progress_t) -> bool {
        let (stage, unit) = (c_str(event.stage), c_str(event.unit));
        if stage == "sampling"
            && let Some(sampling) =
                unsafe { event.stage_data.cast::<sd_sampling_progress_t>().as_ref() }
        {
            self.pass = sampling.sample_pass;
        }
        let pass = self.pass;
        let counts = unit != "tensors" && event.total > 0;
        match &mut self.counting {
            Counting::Stages if counts => {
                (self.progress)(&format!("{stage}#{pass}"), event.completed, event.total)
            }
            Counting::Stages => (self.progress)(stage, 0, 0),
            Counting::Frames(frames) => {
                if counts && unit == "frames" {
                    if pass != frames.pass {
                        if frames.window > 0 {
                            frames.base += frames.window - 1;
                        }
                        frames.pass = pass;
                    }
                    frames.window = event.total;
                    frames.done = frames
                        .done
                        .max(frames.base + event.completed)
                        .min(frames.total);
                }
                (self.progress)("upscale", frames.done, frames.total)
            }
            Counting::Passes { total, done } => {
                if counts && unit == "steps" && event.completed >= event.total {
                    *done = (*done).max(i64::from(pass)).min(*total);
                }
                (self.progress)("upscale", *done, *total)
            }
        }
    }
}

trait Cancel {
    unsafe fn cancel(ctx: *mut Self);
}
impl Cancel for sd_ctx_t {
    unsafe fn cancel(ctx: *mut Self) {
        unsafe { sd_cancel_generation(ctx, sd_cancel_mode_t_SD_CANCEL_ALL) }
    }
}
impl Cancel for sd_dgl_ctx_t {
    unsafe fn cancel(ctx: *mut Self) {
        unsafe { sd_dgl_ctx_cancel(ctx) };
    }
}

struct Watch<'a, C> {
    ctx: *mut C,
    notify: &'a mut EngineProgress<'a>,
}

unsafe extern "C" fn progress<C: Cancel>(
    event: *const sd_generation_progress_t,
    data: *mut std::ffi::c_void,
) {
    let (Some(event), Some(watch)) = (unsafe { event.as_ref() }, unsafe {
        data.cast::<Watch<C>>().as_mut()
    }) else {
        return;
    };
    if !(watch.notify)(event) {
        unsafe { C::cancel(watch.ctx) }
    }
}

#[repr(transparent)]
struct DglInput<'a>(sd_dgl_input_t, std::marker::PhantomData<&'a ()>);

/// A DGL context: one of its own, or the one an `sd_ctx_t` keeps.
struct Dgl<'a> {
    ctx: NonNull<sd_dgl_ctx_t>,
    owned: bool,
    _session: std::marker::PhantomData<&'a sd_ctx_t>,
}

impl Dgl<'static> {
    fn new() -> Result<Self, Error> {
        NonNull::new(unsafe { sd_dgl_ctx_create() })
            .map(|ctx| Self {
                ctx,
                owned: true,
                _session: std::marker::PhantomData,
            })
            .ok_or_else(|| Error::out_of_memory("context allocation failed"))
    }
}

impl<'a> Dgl<'a> {
    fn of(session: &'a Context) -> Result<Self, Error> {
        NonNull::new(unsafe { sd_ctx_get_dgl_ctx(session.0.as_ptr()) })
            .map(|ctx| Self {
                ctx,
                owned: false,
                _session: std::marker::PhantomData,
            })
            .ok_or_else(|| Error::internal("missing DGL context"))
    }

    fn run(
        &mut self,
        source: &CStr,
        inputs: &[DglInput],
        notify: Option<&mut EngineProgress>,
    ) -> Result<DglOutput, Error> {
        let ctx = self.ctx.as_ptr();
        let mut ignore = |_: &sd_generation_progress_t| true;
        let mut watch = Watch {
            ctx,
            notify: notify.unwrap_or(&mut ignore),
        };
        let mut result = DglOutput(ptr::null_mut());
        unsafe {
            check(sd_dgl_ctx_set_progress_callback(
                ctx,
                Some(progress::<sd_dgl_ctx_t>),
                ptr::from_mut(&mut watch).cast(),
                ptr::null(),
            ))?;
            let outcome = check(sd_dgl_run(
                ctx,
                source.as_ptr(),
                if inputs.is_empty() {
                    ptr::null()
                } else {
                    inputs.as_ptr().cast()
                },
                inputs.len(),
                &mut result.0,
            ));
            sd_dgl_ctx_set_progress_callback(ctx, None, ptr::null_mut(), ptr::null());
            outcome?;
        }
        Ok(result)
    }
}

impl Drop for Dgl<'_> {
    fn drop(&mut self) {
        if self.owned {
            unsafe { sd_dgl_ctx_free(self.ctx.as_ptr()) }
        }
    }
}

impl Session {
    pub fn load(
        diffusion: &str,
        llm: &str,
        vae: &str,
        audio_vae: Option<&str>,
        loras: &Loras,
        files: &[(&CStr, &str)],
        backend: &str,
    ) -> Result<Self, Error> {
        let opts = Options::new(unsafe { sd_ctx_opt_create() })?;
        for (key, value) in [
            (c"diffusion_model_path", diffusion),
            (c"llm_path", llm),
            (c"vae_path", vae),
            (c"backend", backend),
        ]
        .into_iter()
        .chain(files.iter().copied())
        {
            opts.string(key, value)?;
        }
        let h3_loaders = if let Some(audio) = audio_vae {
            opts.string(c"audio_vae_path", audio)?;
            Some(h3::loaders(diffusion, llm, vae, audio, loras, backend))
        } else {
            None
        };
        let dit_loras = loras
            .dit
            .iter()
            .map(|(path, strength)| {
                CString::new(path.as_str())
                    .map(|path| (path, *strength))
                    .map_err(|_| Error::internal("embedded NUL"))
            })
            .collect::<Result<_, _>>()?;
        let mut ctx = ptr::null_mut();
        check(unsafe { sd_ctx_create(opts.0.as_ptr(), &mut ctx) })?;
        NonNull::new(ctx)
            .map(|ctx| Self {
                ctx: Context(ctx),
                h3_loaders,
                h3_references: h3::ReferenceCache::default(),
                loras: dit_loras,
            })
            .ok_or_else(|| Error::internal("empty context"))
    }

    pub fn run(&mut self, request: &Value, notify: &mut Progress) -> Result<Vec<Artifact>, Error> {
        if request["family"] == "minimax_h3" {
            let loaders = self
                .h3_loaders
                .as_ref()
                .ok_or_else(|| Error::internal("MiniMax-H3 requires audio VAE weights"))?;
            return h3::run(
                &mut Dgl::of(&self.ctx)?,
                loaders,
                &mut self.h3_references,
                request,
                notify,
            );
        }
        let inputs = &request["inputs"];
        let params = &request["params"];
        let video = request["operation"] == "video.generate";
        let opts = Options::new(unsafe {
            if video {
                sd_vid_gen_opt_create()
            } else {
                sd_img_gen_opt_create()
            }
        })?;
        if let Some(images) = inputs["images"].as_array() {
            let tensors = images
                .iter()
                .map(|image| image_tensor(image.as_str().unwrap()))
                .collect::<Result<Vec<_>, _>>()?;
            if video {
                for (key, tensor) in [c"init_image", c"end_image"].into_iter().zip(&tensors) {
                    check(unsafe {
                        sd_opt_set_tensor(opts.0.as_ptr(), key.as_ptr(), tensor.0.as_ptr())
                    })?;
                }
            } else {
                let refs: Vec<_> = tensors.iter().map(|t| t.0.as_ptr().cast_const()).collect();
                check(unsafe {
                    sd_opt_set_tensors(
                        opts.0.as_ptr(),
                        c"ref_images".as_ptr(),
                        refs.as_ptr(),
                        refs.len(),
                    )
                })?;
            }
        }
        if video {
            opts.integer(c"video_frames", params["length"].as_i64().unwrap())?;
            opts.integer(c"fps", params["fps"].as_i64().unwrap())?;
            let strength = params["imageStrength"].as_f64().unwrap();
            check(unsafe { sd_opt_set_float(opts.0.as_ptr(), c"strength".as_ptr(), strength) })?;
        }
        for (key, value) in [
            (c"prompt", &inputs["prompt"]),
            (c"sample.method", &params["sampler"]),
            (c"sample.scheduler", &params["scheduler"]),
        ] {
            opts.string(
                key,
                value
                    .as_str()
                    .ok_or_else(|| Error::internal("expected string"))?,
            )?;
        }
        for (key, value) in [
            (c"width", &inputs["width"]),
            (c"height", &inputs["height"]),
            (c"seed", &params["seed"]),
            (c"sample.steps", &params["steps"]),
        ] {
            opts.integer(
                key,
                value
                    .as_i64()
                    .ok_or_else(|| Error::internal("expected integer"))?,
            )?;
        }
        if let Some(eta) = params["eta"].as_f64() {
            check(unsafe { sd_opt_set_float(opts.0.as_ptr(), c"sample.eta".as_ptr(), eta) })?;
        }
        if let Some(shift) = params["shift"].as_f64() {
            check(unsafe {
                sd_opt_set_float(opts.0.as_ptr(), c"sample.flow_shift".as_ptr(), shift)
            })?;
        }
        if let Some(negative) = inputs["negativePrompt"].as_str() {
            opts.string(c"negative_prompt", negative)?;
        }
        let sigmas: Option<&[f32]> = match (request["family"].as_str(), &request["variant"]) {
            (Some("minimax_h3_image"), _) => {
                Some(&[1., 0.9675237, 0.8875485, 0.75, 0.5327739, 0.23200887, 0.])
            }
            (Some("ltx2"), Value::Null) => Some(&[
                1., 0.99375, 0.9875, 0.98125, 0.975, 0.909375, 0.725, 0.421875, 0.,
            ]),
            _ => None,
        };
        if let Some(sigmas) = sigmas {
            check(unsafe {
                sd_opt_set_floats(
                    opts.0.as_ptr(),
                    c"sample.sigmas".as_ptr(),
                    sigmas.as_ptr(),
                    sigmas.len(),
                )
            })?;
        }
        let cfg = params["cfgScale"]
            .as_f64()
            .ok_or_else(|| Error::internal("expected cfgScale"))?;
        check(unsafe {
            sd_opt_set_float(opts.0.as_ptr(), c"sample.guidance.txt_cfg".as_ptr(), cfg)
        })?;
        if !self.loras.is_empty() {
            let loras: Vec<_> = self
                .loras
                .iter()
                .map(|(path, multiplier)| sd_lora_t {
                    is_high_noise: false,
                    multiplier: *multiplier,
                    path: path.as_ptr(),
                })
                .collect();
            check(unsafe {
                sd_opt_set_loras(
                    opts.0.as_ptr(),
                    c"loras".as_ptr(),
                    loras.as_ptr(),
                    loras.len(),
                )
            })?;
        }
        let mut result = Output(ptr::null_mut());
        let ctx = self.ctx.0.as_ptr();
        let mut events = Events::new(notify, Counting::Stages);
        let mut watch = Watch {
            ctx,
            notify: &mut |event| events.notify(event),
        };
        let status = unsafe {
            sd_cancel_generation(ctx, sd_cancel_mode_t_SD_CANCEL_RESET);
            check(sd_ctx_set_progress_callback(
                ctx,
                Some(progress::<sd_ctx_t>),
                ptr::from_mut(&mut watch).cast(),
                ptr::null(),
            ))?;
            let status = if video {
                sd_generate_video(ctx, opts.0.as_ptr(), &mut result.0)
            } else {
                sd_generate_image(ctx, opts.0.as_ptr(), &mut result.0)
            };
            let outcome = check(status);
            sd_ctx_set_progress_callback(ctx, None, ptr::null_mut(), ptr::null());
            outcome
        };
        status?;
        if video {
            let output = unsafe { sd_result_get_video(result.0).as_ref() }
                .ok_or_else(|| Error::internal("missing video result"))?;
            let audio = Some(&output.audio).filter(|audio| !audio.data.is_null());
            return artifacts(request, output.data, audio, true);
        }
        let tensor = unsafe { sd_result_get_image(result.0, 0) };
        artifacts(request, tensor, None, false)
    }
}

fn image_tensor(path: &str) -> Result<Tensor, Error> {
    let (w, h, channels, pixels) = crate::codec::read_png_with_alpha(std::path::Path::new(path))?;
    let shape = [i64::from(channels), i64::from(w), i64::from(h)];
    let ptr =
        unsafe { sd_tensor_create(1, 3, shape.as_ptr(), pixels.as_ptr().cast(), pixels.len()) };
    NonNull::new(ptr)
        .map(Tensor)
        .ok_or_else(|| Error::out_of_memory("reference allocation failed"))
}

fn artifacts(
    request: &Value,
    t: *const sd_tensor_t,
    audio: Option<&sd_audio_t>,
    video: bool,
) -> Result<Vec<Artifact>, Error> {
    let inputs = &request["inputs"];
    let mut out = OutputWriter::new()?;
    let width = inputs["width"]
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or(0);
    let height = inputs["height"]
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or(0);
    let (pixels, frame_size, channels) = unsafe {
        let channels = if t.is_null() { 0 } else { sd_tensor_dim(t, 0) };
        if t.is_null()
            || sd_tensor_type(t) != 1
            || sd_tensor_rank(t) != if video { 4 } else { 3 }
            || !(channels == 3 || (!video && channels == 4))
            || sd_tensor_dim(t, 1) != i64::from(width)
            || sd_tensor_dim(t, 2) != i64::from(height)
        {
            let shape: Vec<_> = if t.is_null() {
                Vec::new()
            } else {
                (0..sd_tensor_rank(t))
                    .map(|axis| sd_tensor_dim(t, axis))
                    .collect()
            };
            return Err(Error::internal(format!(
                "expected RGB {width}x{height}, got tensor {shape:?}"
            )));
        }
        let size = sd_tensor_byte_size(t);
        let data = sd_tensor_data(t);
        let frame_size = (width as usize)
            .checked_mul(height as usize)
            .and_then(|n| n.checked_mul(channels as usize))
            .ok_or_else(|| Error::internal("image dimensions overflow"))?;
        let frames = if video {
            usize::try_from(sd_tensor_dim(t, 3)).unwrap_or(0)
        } else {
            1
        };
        if data.is_null() || frames == 0 || frame_size.checked_mul(frames) != Some(size) {
            return Err(Error::internal("invalid image storage"));
        }
        (
            crate::raw::slice(data.cast::<u8>(), size),
            frame_size,
            channels,
        )
    };
    if request["operation"] == "video.generate" {
        let formats = &request["formats"];
        if formats["audio"].is_string() {
            let audio = audio.ok_or_else(|| Error::internal("engine returned no audio"))?;
            return Ok(vec![encode_wav(&mut out, audio)?]);
        }
        let frames: Vec<&[u8]> = pixels.chunks_exact(frame_size).collect();
        if let Some(index) = formats["frame"].as_u64() {
            let Some(frame) = frames.get(index as usize) else {
                return Err(
                    Error::rejected_after_load("must be less than the frame count")
                        .at("formats.frame"),
                );
            };
            let mut bytes = Vec::new();
            write_png(&mut bytes, width, height, frame)?;
            return Ok(vec![out.image_item("frames", index as usize, |file| {
                file.write_all(&bytes)
            })?]);
        }
        let mut files = encode_frames(
            &mut out,
            formats,
            0,
            &frames,
            usize::MAX,
            |file, frame, temporary| write_frame(file, width, height, frame, temporary),
        )?;
        if let (false, Some(audio)) = (formats["images"].is_string(), audio) {
            files.push(encode_wav(&mut out, audio)?);
        }
        return Ok(files);
    }
    let frame = &pixels[..frame_size];
    if request["params"]["alpha"] == true {
        if channels != 4 {
            return Err(Error::internal("engine returned no alpha channel"));
        }
        return Ok(vec![out.image("image".into(), |file| {
            crate::codec::write_rgba_png(file, width, height, frame)
        })?]);
    }
    let rgb: Vec<u8>;
    let frame = if channels == 4 {
        rgb = frame
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|pixel| pixel[..3].iter().copied())
            .collect();
        &rgb[..]
    } else {
        frame
    };
    Ok(vec![out.image("image".into(), |file| {
        write_png(file, width, height, frame)
    })?])
}

fn encode_wav(out: &mut OutputWriter, audio: &sd_audio_t) -> Result<Artifact, Error> {
    let error = || Error::internal("invalid audio tensor");
    let data = audio.data;
    unsafe {
        if data.is_null()
            || audio.sample_rate == 0
            || sd_tensor_type(data) != 4
            || sd_tensor_rank(data) != 2
        {
            return Err(error());
        }
        let channels = u16::try_from(sd_tensor_dim(data, 0)).map_err(|_| error())?;
        let frames = usize::try_from(sd_tensor_dim(data, 1)).map_err(|_| error())?;
        let count = frames
            .checked_mul(usize::from(channels))
            .ok_or_else(error)?;
        let ptr = sd_tensor_data(data);
        if ptr.is_null() || count == 0 || count.checked_mul(4) != Some(sd_tensor_byte_size(data)) {
            return Err(error());
        }
        let samples = crate::raw::slice(ptr.cast::<f32>(), count);
        crate::output::pcm_wav(out, "audio", channels, audio.sample_rate, samples)
            .map_err(|e| Error::internal(e.to_string()))
    }
}

pub(super) fn copy_audio(out: &mut OutputWriter, path: &str) -> Result<Artifact, Error> {
    let reader = hound::WavReader::open(path).map_err(|e| Error::internal(e.to_string()))?;
    let spec = reader.spec();
    if spec.bits_per_sample == 16 && spec.sample_format == hound::SampleFormat::Int {
        return Ok(out.audio("audio", |file| {
            io::copy(&mut File::open(path)?, file).map(drop)
        })?);
    }
    let (channels, rate, samples) = crate::codec::read_wav(std::path::Path::new(path))?;
    crate::output::pcm_wav(out, "audio", channels, rate, &samples)
        .map_err(|e| Error::internal(e.to_string()))
}

/// `temporary` writes faster, for a frame that is only the source of a WebM.
pub(super) fn write_frame(
    file: &mut Vec<u8>,
    width: u32,
    height: u32,
    frame: &[u8],
    temporary: bool,
) -> Result<(), Error> {
    if temporary {
        crate::codec::write_temporary_png(file, width, height, frame)?;
    } else {
        write_png(file, width, height, frame)?;
    }
    Ok(())
}

/// `first` is the index of the first of `frames` in the output. `encode` is told whether the
/// frame is only the source of a WebM; the frames of `formats.frames` are encoded again as
/// `STILLS`.
pub(super) fn encode_frames<T: Sync>(
    out: &mut OutputWriter,
    formats: &Value,
    first: usize,
    frames: &[&[T]],
    max_threads: usize,
    encode: impl Fn(&mut Vec<u8>, &[T], bool) -> Result<(), Error> + Sync,
) -> Result<Vec<Artifact>, Error> {
    let threads = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(max_threads)
        .max(1);
    let encode = &encode;
    let temporary = formats["video"] == "webm";
    let mut files = Vec::with_capacity(frames.len());
    for batch in frames.chunks(threads) {
        let encoded = std::thread::scope(|scope| {
            let workers: Vec<_> = batch
                .iter()
                .map(|frame| {
                    let work = move || {
                        let mut bytes = Vec::new();
                        encode(&mut bytes, frame, temporary).map(|()| bytes)
                    };
                    std::thread::Builder::new()
                        .spawn_scoped(scope, work)
                        .map_err(|_| work)
                })
                .collect();
            workers
                .into_iter()
                .map(|worker| match worker {
                    Ok(handle) => handle.join().unwrap(),
                    Err(work) => work(),
                })
                .collect::<Result<Vec<_>, _>>()
        })?;
        for bytes in encoded {
            let index = first + files.len();
            files.push(out.image_item("frames", index, |file| file.write_all(&bytes))?);
        }
    }
    let stills = formats["frames"].as_array().into_iter().flatten();
    for index in stills.filter_map(|index| usize::try_from(index.as_u64()?).ok()) {
        let Some(frame) = index.checked_sub(first).and_then(|i| frames.get(i)) else {
            continue;
        };
        let mut bytes = Vec::new();
        encode(&mut bytes, frame, false)?;
        files.push(out.image_item(STILLS, index, |file| file.write_all(&bytes))?);
    }
    Ok(files)
}

fn wav_tensor(path: &str) -> Result<(Tensor, u32), Error> {
    let (channels, rate, samples) = crate::codec::read_wav(std::path::Path::new(path))?;
    let shape = [
        i64::from(channels),
        (samples.len() / usize::from(channels)) as i64,
    ];
    let ptr = unsafe {
        sd_tensor_create(
            4,
            2,
            shape.as_ptr(),
            samples.as_ptr().cast(),
            std::mem::size_of_val(samples.as_slice()),
        )
    };
    Ok((
        Tensor(
            NonNull::new(ptr)
                .ok_or_else(|| Error::out_of_memory("audio reference allocation failed"))?,
        ),
        rate,
    ))
}

fn frame_tensor(frames: &[&str]) -> Result<Tensor, Error> {
    let mut pixels = Vec::new();
    let mut dimensions = None;
    for path in frames {
        let (width, height, frame) = crate::codec::read_png(std::path::Path::new(path))?;
        if dimensions
            .replace((width, height))
            .is_some_and(|old| old != (width, height))
        {
            return Err(Error::internal("inconsistent frame dimensions"));
        }
        pixels.extend(frame);
    }
    let (width, height) = dimensions.ok_or_else(|| Error::internal("empty video"))?;
    let shape = [3, i64::from(width), i64::from(height), frames.len() as i64];
    let data =
        unsafe { sd_tensor_create(1, 4, shape.as_ptr(), pixels.as_ptr().cast(), pixels.len()) };
    NonNull::new(data)
        .map(Tensor)
        .ok_or_else(|| Error::out_of_memory("video allocation failed"))
}

struct DglOutput(*mut sd_dgl_result_t);
impl DglOutput {
    /// The frames of a `[3, width, height, count]` u8 tensor at the result's root.
    fn rgb_frames(&self, count: usize) -> Result<(u32, u32, Vec<&[u8]>), Error> {
        let invalid = || Error::internal("invalid upscaled frames");
        unsafe {
            let tensor = sd_dgl_value_tensor(sd_dgl_result_root(self.0));
            if tensor.is_null()
                || sd_tensor_type(tensor) != 1
                || sd_tensor_rank(tensor) != 4
                || sd_tensor_dim(tensor, 0) != 3
                || sd_tensor_dim(tensor, 3) != count as i64
            {
                return Err(invalid());
            }
            let width = u32::try_from(sd_tensor_dim(tensor, 1)).map_err(|_| invalid())?;
            let height = u32::try_from(sd_tensor_dim(tensor, 2)).map_err(|_| invalid())?;
            let size = (width as usize)
                .checked_mul(height as usize)
                .and_then(|n| n.checked_mul(3))
                .filter(|n| *n > 0)
                .ok_or_else(invalid)?;
            let data = sd_tensor_data(tensor);
            let bytes = sd_tensor_byte_size(tensor);
            if data.is_null() || size.checked_mul(count) != Some(bytes) {
                return Err(invalid());
            }
            let pixels = crate::raw::slice(data.cast::<u8>(), bytes);
            Ok((width, height, pixels.chunks_exact(size).collect()))
        }
    }
}
impl Drop for DglOutput {
    fn drop(&mut self) {
        unsafe { sd_dgl_result_free(self.0) }
    }
}

#[cfg(test)]
fn notified(
    counting: Counting,
    events: &[(&CStr, &CStr, i32, i64, i64)],
) -> Vec<(String, i64, i64)> {
    let mut updates = Vec::new();
    let mut progress = |stage: &str, completed, total| {
        updates.push((stage.to_owned(), completed, total));
        true
    };
    let mut state = Events::new(&mut progress, counting);
    for &(stage, unit, sample_pass, completed, total) in events {
        let sampling = sd_sampling_progress_t {
            sample_pass,
            step_seconds: 0.0,
            denoised: sd_progress_frames_t {
                frame_count: 0,
                frames: ptr::null(),
            },
            noisy: sd_progress_frames_t {
                frame_count: 0,
                frames: ptr::null(),
            },
        };
        state.notify(&sd_generation_progress_t {
            stage: stage.as_ptr(),
            detail: ptr::null(),
            unit: unit.as_ptr(),
            completed,
            total,
            stage_data: if stage == c"sampling" {
                ptr::from_ref(&sampling).cast()
            } else {
                ptr::null()
            },
        });
    }
    updates
}

#[test]
fn each_sample_pass_and_stage_is_a_counter_and_tensors_are_not() {
    let updates = notified(
        Counting::Stages,
        &[
            (c"loading", c"tensors", 0, 3, 5),
            (c"sampling", c"steps", 1, 2, 4),
            (c"vae_decode", c"", 1, 0, 0),
            (c"sampling", c"steps", 2, 1, 4),
        ],
    );
    let updates: Vec<_> = updates
        .iter()
        .map(|(stage, completed, total)| (stage.as_str(), *completed, *total))
        .collect();
    assert_eq!(
        updates,
        [
            ("loading", 0, 0),
            ("sampling#1", 2, 4),
            ("vae_decode", 0, 0),
            ("sampling#2", 1, 4)
        ]
    );
}

#[test]
fn finished_sample_passes_count_out_of_the_total() {
    let done: Vec<_> = notified(
        Counting::Passes { total: 3, done: 0 },
        &[
            (c"sampling", c"steps", 1, 0, 1),
            (c"sampling", c"steps", 1, 1, 1),
            (c"vae_decode", c"", 1, 0, 0),
            (c"sampling", c"steps", 2, 1, 1),
            (c"sampling", c"steps", 3, 1, 1),
        ],
    )
    .into_iter()
    .map(|(_, completed, total)| (completed, total))
    .collect();
    assert_eq!(done, [(0, 3), (1, 3), (1, 3), (2, 3), (3, 3)]);
}

#[test]
fn video_frames_add_up_across_overlapping_windows() {
    let mut events = Vec::new();
    for pass in 1..=3 {
        events.push((c"sampling", c"steps", pass, 1, 1));
        for frame in 1..=4 {
            events.push((c"video_upscale", c"frames", pass, frame, 4));
        }
    }
    let done: Vec<_> = notified(Counting::Frames(Frames::new(10)), &events)
        .into_iter()
        .map(|(stage, completed, total)| {
            assert_eq!((stage.as_str(), total), ("upscale", 10));
            completed
        })
        .collect();
    assert_eq!(done, [0, 1, 2, 3, 4, 4, 4, 5, 6, 7, 7, 7, 8, 9, 10]);
}

#[test]
fn frames_keep_order_when_encoded_in_parallel() {
    let pixels: Vec<Vec<u8>> = (0..37u8).map(|i| vec![i; 4 * 3 * 3]).collect();
    let frames: Vec<&[u8]> = pixels.iter().map(Vec::as_slice).collect();
    let mut out = OutputWriter::new().unwrap();
    let formats = serde_json::json!({"images": "png"});
    let files = encode_frames(&mut out, &formats, 0, &frames, 8, |file, frame, _| {
        write_png(file, 4, 3, frame)
    })
    .unwrap();
    assert_eq!(files.len(), frames.len());
    for (i, file) in files.iter().enumerate() {
        let mut expected = Vec::new();
        write_png(&mut expected, 4, 3, frames[i]).unwrap();
        assert_eq!((file.name.as_str(), file.index), ("frames", Some(i)));
        let mut actual = Vec::new();
        io::Read::read_to_end(&mut file.reader().unwrap(), &mut actual).unwrap();
        assert_eq!(actual, expected);
    }
    assert!(
        encode_frames(&mut out, &formats, 0, &frames, usize::MAX, |_, frame, _| {
            if frame[0] == 20 {
                Err(Error::internal("failed"))
            } else {
                Ok(())
            }
        })
        .is_err()
    );
}

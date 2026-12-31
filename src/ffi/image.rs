mod h3;
pub mod seedvr2;
pub mod upscale;

use super::{fields::Fields, frames::*, sd::*};
use crate::codec::write_png;
use crate::error::{Code, Error};
use crate::output::{Artifact, OutputWriter};
use serde_json::Value;
use std::{
    ffi::{CStr, CString},
    io::Write,
    path::Path,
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

pub struct Weights<'a> {
    pub diffusion: &'a str,
    pub llm: &'a str,
    pub vae: &'a str,
    pub audio_vae: Option<&'a str>,
    pub loras: Loras,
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
    /// Copies `chunks`, which are as long as each other.
    fn new<T>(kind: sd_tensor_type_t, shape: &[i64], chunks: &[&[T]]) -> Result<Self, Error> {
        let size = chunks.first().map_or(0, |chunk| size_of_val(*chunk));
        if chunks.iter().any(|chunk| size_of_val(*chunk) != size) {
            return Err(Error::internal("tensor chunks of different sizes"));
        }
        let data: Vec<_> = chunks.iter().map(|chunk| chunk.as_ptr().cast()).collect();
        let tensor = unsafe {
            sd_tensor_create_from_chunks(
                kind,
                shape.len(),
                shape.as_ptr(),
                data.as_ptr(),
                data.len(),
                size,
            )
        };
        NonNull::new(tensor)
            .map(Self)
            .ok_or_else(|| Error::out_of_memory("tensor allocation failed"))
    }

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
        family: &str,
        weights: &Weights,
        files: &[(&CStr, &str)],
        backend: &str,
    ) -> Result<Self, Error> {
        let &Weights {
            diffusion,
            llm,
            vae,
            audio_vae,
            ref loras,
        } = weights;
        let opts = Options::new(unsafe { sd_ctx_opt_create() })?;
        for (key, value) in [
            (c"diffusion_model_path", diffusion),
            (c"llm_path", llm),
            (c"vae_path", vae),
            (c"backend", backend),
        ]
        .into_iter()
        .chain(audio_vae.map(|file| (c"audio_vae_path", file)))
        .chain(files.iter().copied())
        {
            opts.string(key, value)?;
        }
        let h3_loaders = audio_vae
            .filter(|_| family == "minimax_h3")
            .map(|audio| h3::loaders(diffusion, llm, vae, audio, loras, backend));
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
        let video = request["operation"] == "video.generate";
        let opts = Options::new(unsafe {
            if video {
                sd_vid_gen_opt_create()
            } else {
                sd_img_gen_opt_create()
            }
        })?;
        if inputs["images"].is_array() {
            let tensors = inputs
                .texts("images")?
                .into_iter()
                .map(image_tensor)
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
            opts.integer(c"video_frames", inputs.integer("length")?)?;
            opts.integer(c"fps", inputs.integer("fps")?)?;
            let strength = inputs.number("imageStrength")?;
            check(unsafe { sd_opt_set_float(opts.0.as_ptr(), c"strength".as_ptr(), strength) })?;
        }
        for (key, value) in [
            (c"prompt", inputs.text("prompt")?),
            (c"sample.method", inputs.text("sampler")?),
            (c"sample.scheduler", inputs.text("scheduler")?),
        ] {
            opts.string(key, value)?;
        }
        for (key, value) in [
            (c"width", inputs.integer("width")?),
            (c"height", inputs.integer("height")?),
            (c"seed", inputs.integer("seed")?),
            (c"sample.steps", inputs.integer("steps")?),
        ] {
            opts.integer(key, value)?;
        }
        if let Some(eta) = inputs["eta"].as_f64() {
            check(unsafe { sd_opt_set_float(opts.0.as_ptr(), c"sample.eta".as_ptr(), eta) })?;
        }
        if let Some(shift) = inputs["shift"].as_f64() {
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
        let cfg = inputs.number("cfgScale")?;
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
    let (w, h, channels, pixels) = crate::codec::read_png_with_alpha(Path::new(path))?;
    let shape = [i64::from(channels), i64::from(w), i64::from(h)];
    Tensor::new(SD_TENSOR_U8, &shape, &[&pixels])
}

fn artifacts(
    request: &Value,
    t: *const sd_tensor_t,
    audio: Option<&sd_audio_t>,
    video: bool,
) -> Result<Vec<Artifact>, Error> {
    let inputs = &request["inputs"];
    let mut out = OutputWriter::new()?;
    let width: u32 = inputs.integer("width")?;
    let height: u32 = inputs.integer("height")?;
    let (pixels, frame_size, channels) = unsafe {
        let channels = if t.is_null() { 0 } else { sd_tensor_dim(t, 0) };
        if t.is_null()
            || sd_tensor_type(t) != SD_TENSOR_U8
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
    if request["inputs"]["alpha"] == true {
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
            || sd_tensor_type(data) != SD_TENSOR_F32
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
    }
}

fn wav_tensor(path: &str) -> Result<(Tensor, u32), Error> {
    let (channels, rate, samples) = crate::codec::read_wav(Path::new(path))?;
    let shape = [
        i64::from(channels),
        (samples.len() / usize::from(channels)) as i64,
    ];
    Ok((Tensor::new(SD_TENSOR_F32, &shape, &[&samples])?, rate))
}

fn frame_tensor(paths: &[&str]) -> Result<Tensor, Error> {
    let (width, height, frames) = read_frames(paths, &mut |_, _, _| true, |path| {
        Ok(crate::codec::read_png(path)?)
    })?;
    let shape = [3, i64::from(width), i64::from(height), frames.len() as i64];
    let frames: Vec<_> = frames.iter().map(Vec::as_slice).collect();
    Tensor::new(SD_TENSOR_U8, &shape, &frames)
}

struct DglOutput(*mut sd_dgl_result_t);
impl DglOutput {
    /// The frames of a `[3, width, height, count]` u8 tensor at the result's root.
    fn rgb_frames(&self, count: usize) -> Result<(u32, u32, Vec<&[u8]>), Error> {
        let invalid = || Error::internal("invalid upscaled frames");
        unsafe {
            let tensor = sd_dgl_value_tensor(sd_dgl_result_root(self.0));
            if tensor.is_null()
                || sd_tensor_type(tensor) != SD_TENSOR_U8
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

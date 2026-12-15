use super::*;

pub struct Upscaler {
    ctx: NonNull<sd_dgl_ctx_t>,
    loaders: String,
    program: &'static str,
    video: bool,
    scale: Option<i64>,
}

impl Drop for Upscaler {
    fn drop(&mut self) {
        unsafe { sd_dgl_ctx_free(self.ctx.as_ptr()) }
    }
}

impl Upscaler {
    pub fn new(family: &str, model: &str, vae: &str, backend: &str) -> Result<Self, Error> {
        let (dit_options, vae_options, program, video) = match family {
            "relay_vsr" => ("", "", include_str!("relay_vsr.dgl"), true),
            _ => (
                ", flash_attn_mode = \"on\"",
                ", family = \"flux\"",
                include_str!("kandinsky_imagesr.dgl"),
                false,
            ),
        };
        let model = Value::from(model);
        let vae = Value::from(vae);
        let backend = Value::from(backend);
        let mut session = Self {
            ctx: NonNull::new(unsafe { sd_dgl_ctx_create() })
                .ok_or_else(|| Error::out_of_memory("context allocation failed"))?,
            loaders: format!(
                "fn dit_model() {{ return load_dit({model}, backend = {backend}{dit_options}) }}\n\
                 fn vae_model() {{ return load_vae({vae}, backend = {backend}{vae_options}) }}"
            ),
            program,
            video,
            scale: None,
        };
        let preload = preload(&session.loaders, video)?;
        let mut result = DglOutput(ptr::null_mut());
        check(unsafe {
            sd_dgl_run(
                session.ctx.as_ptr(),
                preload.as_ptr(),
                ptr::null(),
                0,
                &mut result.0,
            )
        })?;
        if video {
            let latent =
                unsafe { sd_dgl_value_field(sd_dgl_result_root(result.0), c"latent".as_ptr()) };
            let width = unsafe { first_i64(sd_dgl_value_tensor(latent)) }
                .ok_or_else(|| Error::internal("invalid RelayVSR latent shape"))?;
            session.scale = Some(width * 16 / SCALE_PROBE_EDGE);
        }
        Ok(session)
    }

    fn run(&mut self, request: &Value, notify: &mut Progress) -> Result<Vec<Artifact>, Error> {
        let inputs = &request["inputs"];
        let video = &inputs["videos"][0];
        let (input, name, count) = if self.video {
            let frames: Vec<_> = video["frames"]
                .as_array()
                .unwrap()
                .iter()
                .map(|f| f.as_str().unwrap())
                .collect();
            (frame_tensor(&frames)?, c"frames", frames.len())
        } else {
            let path = inputs["images"][0].as_str().unwrap();
            (image_tensor(path)?, c"source", 1)
        };
        let source = source(&self.loaders, self.program, self.video, &request["params"])?;
        let binding = input.dgl_input(name);
        let ctx = self.ctx.as_ptr();
        let mut events = Events {
            cancel: CancelContext::Dgl(ctx),
            progress: notify,
            counting: if self.video {
                Counting::Frames(Frames::new(count))
            } else {
                let (width, height) = unsafe {
                    (
                        sd_tensor_dim(input.0.as_ptr(), 1),
                        sd_tensor_dim(input.0.as_ptr(), 2),
                    )
                };
                let scale = request["params"]["scale"].as_i64().unwrap();
                Counting::Passes {
                    total: tiles(width, height, scale),
                    done: 0,
                }
            },
        };
        let mut result = DglOutput(ptr::null_mut());
        unsafe {
            check(sd_dgl_ctx_set_progress_callback(
                ctx,
                Some(progress),
                ptr::from_mut(&mut events).cast(),
            ))?;
            let outcome = check(sd_dgl_run(ctx, source.as_ptr(), &binding, 1, &mut result.0));
            sd_dgl_ctx_set_progress_callback(ctx, None, ptr::null_mut());
            outcome?;
        }
        let tensor = unsafe { sd_dgl_value_tensor(sd_dgl_result_root(result.0)) };
        let (width, height, frames) = unsafe { rgb_frames(tensor, count) }?;
        let mut out = OutputWriter::new()?;
        if !self.video {
            return Ok(vec![out.image("image".into(), |file| {
                write_png(file, width, height, frames[0])
            })?]);
        }
        let mut files = encode_frames(&mut out, &frames, usize::MAX, |file, frame| {
            write_png(file, width, height, frame)
        })?;
        if let Some(path) = video["audio"].as_str() {
            files.push(copy_audio(&mut out, path)?);
        }
        Ok(files)
    }
}

/// The edge of the frame whose RelayVSR latent width gives the diffusion model's scale.
const SCALE_PROBE_EDGE: i64 = 32;

fn preload(loaders: &str, video: bool) -> Result<CString, Error> {
    let main = if video {
        format!(
            "fn main() {{\n\
             dit = dit_model()\n\
             probe = tensor::zeros([3, {SCALE_PROBE_EDGE}, {SCALE_PROBE_EDGE}, 1], dtype = \"u8\")\n\
             return {{ dit = dit, vae = vae_model(), latent = relayvsr::latent_shape(dit, keyframes = probe) }}\n\
             }}"
        )
    } else {
        "fn main() { return { dit = dit_model(), vae = vae_model() } }".into()
    };
    CString::new(format!("{loaders}\n{main}")).map_err(|_| Error::internal("invalid model path"))
}

unsafe fn first_i64(tensor: *const sd_tensor_t) -> Option<i64> {
    unsafe {
        if tensor.is_null() || sd_tensor_type(tensor) != 3 || sd_tensor_byte_size(tensor) < 8 {
            return None;
        }
        Some(*sd_tensor_data(tensor).cast::<i64>())
    }
}

/// The tiles `kandinsky_imagesr.dgl` samples one by one.
fn tiles(width: i64, height: i64, scale: i64) -> i64 {
    let side = 1024 / scale;
    let stride = 3 * side / 4;
    let span = |length: i64| 1 + (length.max(side) - side + stride - 1) / stride;
    span(width) * span(height)
}

fn source(loaders: &str, program: &str, video: bool, params: &Value) -> Result<CString, Error> {
    let variables = if video {
        format!(
            "seed = {}\nwindow_size = {}",
            params["seed"], params["windowSize"]
        )
    } else {
        let scale = params["scale"].as_i64().unwrap();
        let timestep = if scale == 4 { 0.244 } else { 0.15 };
        format!("scale = {scale}\ntimestep = {timestep}")
    };
    CString::new(format!("var {{\n{variables}\n}}\n{loaders}\n{program}"))
        .map_err(|_| Error::internal("invalid model path"))
}

unsafe fn rgb_frames<'a>(
    tensor: *const sd_tensor_t,
    count: usize,
) -> Result<(u32, u32, Vec<&'a [u8]>), Error> {
    let invalid = || Error::internal("invalid upscaled frames");
    unsafe {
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
        let pixels = std::slice::from_raw_parts(data.cast::<u8>(), bytes);
        Ok((width, height, pixels.chunks_exact(size).collect()))
    }
}

impl crate::session::Session for Upscaler {
    fn generate(
        &mut self,
        request: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        if let Some(scale) = self.scale
            && request["params"]["scale"].as_i64() != Some(scale)
        {
            return Err(Error::rejected_after_load(format!(
                "must be {scale} to match the weights"
            ))
            .at("params.scale"));
        }
        if !notify("encode", 0, 0) {
            return Err(Error::cancelled());
        }
        self.run(request, notify)
    }
}

#[test]
fn tiles_cover_the_padded_image() {
    assert_eq!(tiles(256, 256, 2), 1);
    assert_eq!(tiles(512, 512, 2), 1);
    assert_eq!(tiles(513, 512, 2), 2);
    assert_eq!(tiles(1024, 768, 4), 5 * 4);
}

#[test]
fn programs_pass_the_engine_check() {
    let loaders = "fn dit_model() { return load_dit(\"dit.safetensors\") }\n\
                   fn vae_model() { return load_vae(\"vae.safetensors\") }";
    for (program, video, params) in [
        (
            include_str!("relay_vsr.dgl"),
            true,
            serde_json::json!({"seed": 1, "windowSize": 16}),
        ),
        (
            include_str!("kandinsky_imagesr.dgl"),
            false,
            serde_json::json!({"scale": 4}),
        ),
    ] {
        for source in [
            source(loaders, program, video, &params).unwrap(),
            preload(loaders, video).unwrap(),
        ] {
            let status = unsafe { sd_dgl_check(source.as_ptr(), true) };
            let error = unsafe { CStr::from_ptr(sd_dgl_error()) };
            assert_eq!(status, sd_status_t_SD_STATUS_OK, "{error:?}");
        }
    }
}

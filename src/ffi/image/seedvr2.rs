use super::*;

const RESIZE_THREADS: usize = 4;

struct UpscaleProgress<'a> {
    notify: &'a mut Progress<'a>,
    decoding: bool,
    completed: i64,
    chunk: i64,
    frames: i64,
}

impl UpscaleProgress<'_> {
    /// Counts a window's frames once its decode ends, when the next window
    /// starts encoding.
    fn notify(&mut self, stage: &str) -> bool {
        match stage {
            "vae_encode" => {
                if self.decoding {
                    self.completed = (self.completed + self.chunk).min(self.frames);
                }
                self.decoding = false;
            }
            "vae_decode" => self.decoding = true,
            _ => {}
        }
        (self.notify)("upscale", self.completed, self.frames)
    }
}

pub struct VideoUpscaler {
    dgl: Dgl<'static>,
    loaders: String,
    factor: i64,
}

const SEEDVR2_TILE_SIZE: i64 = 1024;
const SEEDVR2_MIN_TILE_SIZE: i64 = 256;

// A smaller VAE tile lowers the encode and decode compute buffers, which are
// what runs out when other processes hold device memory.
fn smaller_tile_size(tile_size: i64, error: &Error) -> Option<i64> {
    (error.code == Code::OutOfMemory && tile_size > SEEDVR2_MIN_TILE_SIZE).then_some(tile_size / 2)
}

impl VideoUpscaler {
    pub fn new(model: &str, vae: &str, backend: &str, factor: i64) -> Result<Self, Error> {
        let model = Value::from(model);
        let vae = Value::from(vae);
        let backend = Value::from(backend);
        let loaders = format!(
            "fn dit_model() {{ return load_dit({model}, backend = {backend}) }}\n\
             fn vae_model() {{ return load_vae({vae}, backend = {backend}) }}"
        );
        let mut session = Self {
            dgl: Dgl::new()?,
            loaders,
            factor,
        };
        let preload = CString::new(format!(
            "{}\nfn main() {{ return {{ dit = dit_model(), vae = vae_model() }} }}",
            session.loaders
        ))
        .map_err(|_| Error::internal("invalid model path"))?;
        session.dgl.run(&preload, &[], None)?;
        Ok(session)
    }

    fn run(&mut self, request: &Value, notify: &mut Progress) -> Result<Vec<Artifact>, Error> {
        let params = &request["params"];
        let video = &request["inputs"]["videos"][0];
        let frames: Vec<_> = video["frames"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f.as_str().unwrap())
            .collect();
        let input = frame_tensor(&frames)?;
        let source_width = unsafe { sd_tensor_dim(input.0.as_ptr(), 1) as u32 };
        let source_height = unsafe { sd_tensor_dim(input.0.as_ptr(), 2) as u32 };
        let (target_width, target_height) = crate::operations::rules::seedvr2_output_size(
            source_width,
            source_height,
            params["resolution"].as_u64().unwrap() as u32,
        )
        .ok_or_else(|| Error::internal("invalid upscale dimensions"))?;

        let chunk = params["temporalChunkSize"].as_i64().unwrap();
        let seed = params["seed"].as_i64().unwrap();
        let binding = input.dgl_input(c"frames");
        let mut tile_size = SEEDVR2_TILE_SIZE;
        let result = loop {
            let source = CString::new(format!(
                "var {{\nfactor = {}\nwindow_size = {chunk}\nseed = {seed}\ntile_size = {}\n}}\n{}\n{}",
                self.factor,
                tile_size,
                self.loaders,
                include_str!("seedvr2.dgl")
            ))
            .map_err(|_| Error::internal("invalid model path"))?;
            let mut events = UpscaleProgress {
                notify: &mut *notify,
                decoding: false,
                completed: 0,
                chunk,
                frames: frames.len() as i64,
            };
            let outcome = self.dgl.run(
                &source,
                std::slice::from_ref(&binding),
                Some(&mut |event| events.notify(c_str(event.stage))),
            );
            match outcome {
                Ok(result) => {
                    let total = frames.len() as i64;
                    if !notify("upscale", total, total) {
                        return Err(Error::cancelled());
                    }
                    break result;
                }
                Err(error) => tile_size = smaller_tile_size(tile_size, &error).ok_or(error)?,
            }
        };
        let invalid = || Error::internal("invalid upscaled frames");
        let (width, height, frames) = result.rgb_frames(frames.len())?;
        let mut out = OutputWriter::new()?;
        let max_threads = if (width, height) == (target_width, target_height) {
            usize::MAX
        } else {
            RESIZE_THREADS
        };
        let formats = &request["formats"];
        let mut files = encode_frames(
            &mut out,
            formats,
            0,
            &frames,
            max_threads,
            |file, frame, temporary| {
                if (width, height) == (target_width, target_height) {
                    return write_frame(file, width, height, frame, temporary);
                }
                let source =
                    image::ImageBuffer::<image::Rgb<u8>, &[u8]>::from_raw(width, height, frame)
                        .ok_or_else(invalid)?;
                let output = image::imageops::resize(
                    &source,
                    target_width,
                    target_height,
                    image::imageops::FilterType::Lanczos3,
                );
                write_frame(
                    file,
                    target_width,
                    target_height,
                    output.as_raw(),
                    temporary,
                )
            },
        )?;
        if let Some(path) = video["audio"].as_str() {
            files.push(copy_audio(&mut out, path)?);
        }
        Ok(files)
    }
}

impl crate::session::Session for VideoUpscaler {
    fn run(
        &mut self,
        request: &Value,
        notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        if !notify("upscale", 0, 0) {
            return Err(Error::cancelled());
        }
        self.run(request, notify)
    }
}

#[test]
fn frames_count_when_the_next_window_starts() {
    let mut updates = Vec::new();
    let mut notify = |_: &str, completed, total| {
        updates.push((completed, total));
        true
    };
    let mut progress = UpscaleProgress {
        notify: &mut notify,
        decoding: false,
        completed: 0,
        chunk: 5,
        frames: 12,
    };
    for stage in [
        "vae_encode",
        "sampling",
        "vae_decode",
        "loading",
        "vae_encode",
        "vae_decode",
        "vae_encode",
        "vae_decode",
    ] {
        progress.notify(stage);
    }
    assert_eq!(
        updates,
        [
            (0, 12),
            (0, 12),
            (0, 12),
            (0, 12),
            (5, 12),
            (5, 12),
            (10, 12),
            (10, 12)
        ]
    );
}

#[test]
fn halves_the_tile_only_when_memory_runs_out() {
    let oom = Error::out_of_memory(String::new());
    assert_eq!(smaller_tile_size(1024, &oom), Some(512));
    assert_eq!(smaller_tile_size(512, &oom), Some(256));
    assert_eq!(smaller_tile_size(256, &oom), None);
    assert_eq!(smaller_tile_size(1024, &Error::cancelled()), None);
    assert_eq!(
        smaller_tile_size(1024, &Error::internal(String::new())),
        None
    );
}

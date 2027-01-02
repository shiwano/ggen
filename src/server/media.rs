use super::uploads::{Upload, Uploads};
use crate::{
    codec::{webm, write_temporary_png},
    error::Error,
    operations::{Input, InputType, Item, VIDEO_FPS},
    temp::Dir,
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashMap, hash_map::Entry},
    io::BufWriter,
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Default)]
pub(super) struct Media {
    pub uploads: Vec<(Arc<Upload>, String)>,
    pub decoded: Option<Arc<Dir>>,
    pub video_size: Option<(u32, u32)>,
    pub mask_size: Option<(u32, u32)>,
    pub image_size: Option<(u32, u32)>,
    /// The size of each `image[]` item, by field.
    pub image_sizes: Vec<(String, (u32, u32))>,
}

#[derive(Clone, Default)]
pub(super) struct Retained {
    _uploads: Vec<Arc<Upload>>,
    _decoded: Option<Arc<Dir>>,
}

impl Media {
    pub fn retained(&self) -> Retained {
        Retained {
            _uploads: self.uploads.iter().map(|(u, _)| u.clone()).collect(),
            _decoded: self.decoded.clone(),
        }
    }
}

pub(super) fn missing(field: &str) -> Error {
    Error::invalid("media upload not found").at(field)
}

fn unreadable(error: std::io::Error, field: &str) -> Error {
    Error::invalid(error.to_string()).at(field)
}

struct Resolver<'a> {
    store: Option<&'a Uploads>,
    retained: HashMap<(String, &'static str), (Arc<Upload>, String)>,
    decoded: Option<Dir>,
    videos: HashMap<String, (Value, (u32, u32))>,
}

fn decode_webm(path: &Path, directory: &Path) -> Result<(Value, (u32, u32)), Error> {
    let file = std::fs::File::open(path)?;
    std::fs::create_dir(directory)?;
    let mut frames = Vec::new();
    let decoded = webm::decode(file, |width, height, rgb| {
        let path = directory.join(format!("{}.png", frames.len()));
        write_temporary_png(
            BufWriter::new(std::fs::File::create(&path)?),
            width,
            height,
            &rgb,
        )?;
        frames.push(json!(path));
        Ok(())
    })?;
    let fps = decoded.fps;
    if !VIDEO_FPS.contains(&fps) {
        return Err(Error::invalid(format!(
            "frame rate {} is out of range",
            decoded.fps
        )));
    }
    let mut video = json!({
        "frames": frames,
        "fps": fps,
        "lossy": true,
    });
    if let Some(audio) = decoded.audio {
        let representable = audio.channels <= u16::MAX / 4
            && audio
                .sample_rate
                .checked_mul(u32::from(audio.channels) * 4)
                .is_some();
        if !representable {
            return Err(Error::invalid(format!(
                "WebM audio with {} channels at {} Hz is not supported",
                audio.channels, audio.sample_rate
            )));
        }
        let path = directory.join("audio.wav");
        let spec = hound::WavSpec {
            channels: audio.channels,
            sample_rate: audio.sample_rate,
            bits_per_sample: 32,
            sample_format: hound::SampleFormat::Float,
        };
        let mut writer = hound::WavWriter::create(&path, spec)?;
        for sample in audio.samples {
            writer.write_sample(sample)?;
        }
        writer.finalize()?;
        video["audio"] = json!(path);
    }
    Ok((video, (decoded.width, decoded.height)))
}

impl Resolver<'_> {
    fn upload(&mut self, item: &Value, kind: &'static str, field: &str) -> Result<&Upload, Error> {
        let id = item["upload"].as_str().unwrap_or("");
        let (upload, _) = match self.retained.entry((id.to_owned(), kind)) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => entry.insert((
                self.store
                    .and_then(|store| store.get(id, kind))
                    .ok_or_else(|| missing(field))?,
                field.to_owned(),
            )),
        };
        Ok(upload)
    }

    fn image(&mut self, item: &Value, field: &str) -> Result<(PathBuf, (u32, u32)), Error> {
        let upload = self.upload(item, "image/png", field)?;
        let size = upload.image_size().map_err(|e| unreadable(e, field))?;
        Ok((upload.path().to_owned(), size))
    }

    fn audio(&mut self, item: &Value, field: &str) -> Result<PathBuf, Error> {
        let upload = self.upload(item, "audio/wav", field)?;
        upload.check_audio().map_err(|e| unreadable(e, field))?;
        Ok(upload.path().to_owned())
    }

    fn webm(&mut self, video: &mut Value, field: &str) -> Result<(u32, u32), Error> {
        let key = video["upload"].as_str().unwrap().to_owned();
        if let Some((resolved, size)) = self.videos.get(&key) {
            *video = resolved.clone();
            return Ok(*size);
        }
        let path = self.upload(video, "video/webm", field)?.path().to_owned();
        let directory = match &self.decoded {
            Some(directory) => directory,
            None => self.decoded.insert(Dir::new()?),
        }
        .path()
        .join(self.videos.len().to_string());
        let (resolved, size) = decode_webm(&path, &directory).map_err(|e| e.at(field))?;
        self.videos.insert(key, (resolved.clone(), size));
        *video = resolved;
        Ok(size)
    }

    fn video(&mut self, video: &mut Value, field: &str) -> Result<Option<(u32, u32)>, Error> {
        if video["upload"].is_string() {
            return self.webm(video, field).map(Some);
        }
        let mut size = None;
        let frames = video["frames"].as_array_mut().unwrap().iter_mut();
        for (j, frame) in frames.enumerate() {
            let field = format!("{field}.frames[{j}]");
            let (path, frame_size) = self.image(frame, &field)?;
            if size
                .replace(frame_size)
                .is_some_and(|previous| previous != frame_size)
            {
                return Err(Error::invalid("inconsistent frame dimensions").at(field));
            }
            *frame = json!(path);
        }
        if let Some(audio) = video.get_mut("audio") {
            *audio = json!(self.audio(audio, &format!("{field}.audio"))?);
        }
        Ok(size)
    }
}

pub(super) fn check_vorbis(request: &Value) -> Result<(), Error> {
    let formats = &request["formats"];
    if !matches!(
        request["operation"].as_str(),
        Some("video.upscale" | "video.interpolate" | "video.inpaint")
    ) || (formats["video"] != "webm" && formats["audio"] != "ogg")
    {
        return Ok(());
    }
    let videos = request["inputs"]["videos"].as_array().into_iter().flatten();
    for (i, video) in videos.enumerate() {
        let Some(path) = video["audio"].as_str() else {
            continue;
        };
        let spec = hound::WavReader::open(path)?.spec();
        if !crate::codec::vorbis::supports(spec.channels, spec.sample_rate) {
            return Err(Error::invalid(format!(
                "Vorbis cannot encode {} channels at {} Hz; set formats.images to png or formats.audio to wav",
                spec.channels, spec.sample_rate
            ))
            .at(format!("inputs.videos[{i}].audio")));
        }
    }
    Ok(())
}

fn check_length<R: std::io::Read>(
    reader: &hound::WavReader<R>,
    min: Option<f64>,
    max: Option<f64>,
    field: &str,
) -> Result<(), Error> {
    let frames = f64::from(reader.duration());
    let rate = f64::from(reader.spec().sample_rate);
    if let Some(min) = min
        && frames < min * rate
    {
        return Err(Error::invalid(format!("must be at least {} ms long", min * 1000.)).at(field));
    }
    if let Some(max) = max
        && frames > max * rate
    {
        return Err(Error::invalid(format!("must be at most {max} seconds long")).at(field));
    }
    Ok(())
}

fn check_references(family: &str, references: &Value) -> Result<(), Error> {
    let Some(min) = crate::operations::rules::min_reference_seconds(family) else {
        return Ok(());
    };
    for (i, reference) in references.as_array().into_iter().flatten().enumerate() {
        let Some(path) = reference["audio"].as_str() else {
            continue;
        };
        let reader = hound::WavReader::open(path).map_err(|e| Error::internal(e.to_string()))?;
        check_length(
            &reader,
            Some(min),
            None,
            &format!("inputs.references[{i}].audio"),
        )?;
    }
    Ok(())
}

pub(super) fn check_audio(request: &Value) -> Result<(), Error> {
    use crate::operations::rules::{
        max_audio_channels, max_audio_seconds, min_audio_seconds, rejects_silent_audio,
    };
    let family = request["family"].as_str().unwrap_or("");
    check_references(family, &request["inputs"]["references"])?;
    let (min, max) = (min_audio_seconds(family), max_audio_channels(family));
    let longest = max_audio_seconds(family);
    let silent = rejects_silent_audio(family);
    if min.is_none() && longest.is_none() && max.is_none() && !silent {
        return Ok(());
    }
    let Some(path) = request["inputs"]["audios"][0].as_str() else {
        return Ok(());
    };
    let reader = hound::WavReader::open(path).map_err(|e| Error::internal(e.to_string()))?;
    let spec = reader.spec();
    check_length(&reader, min, longest, "inputs.audios[0]")?;
    if let Some(max) = max
        && spec.channels > max
    {
        return Err(
            Error::invalid(format!("must have at most {max} channels")).at("inputs.audios[0]")
        );
    }
    if silent && silent_wav(reader)? {
        return Err(Error::invalid("must not be silent").at("inputs.audios[0]"));
    }
    Ok(())
}

fn silent_wav<R: std::io::Read>(mut reader: hound::WavReader<R>) -> Result<bool, Error> {
    let error = |e: hound::Error| Error::internal(e.to_string());
    if reader.spec().sample_format == hound::SampleFormat::Float {
        for sample in reader.samples::<f32>() {
            if sample.map_err(error)? != 0. {
                return Ok(false);
            }
        }
    } else {
        for sample in reader.samples::<i32>() {
            if sample.map_err(error)? != 0 {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

pub(super) fn resolve(
    request: &mut Value,
    definitions: &BTreeMap<String, Input>,
    store: Option<&Uploads>,
) -> Result<Media, Error> {
    let mut resolver = Resolver {
        store,
        retained: HashMap::new(),
        decoded: None,
        videos: HashMap::new(),
    };
    let mut video_size = None;
    let mut mask_size = None;
    let mut image_size = None;
    let mut image_sizes = Vec::new();
    for (key, definition) in definitions {
        let InputType::List { item: kind, .. } = &definition.kind else {
            continue;
        };
        let Some(items) = request["inputs"].get_mut(key).and_then(Value::as_array_mut) else {
            continue;
        };
        for (i, item) in items.iter_mut().enumerate() {
            let field = format!("inputs.{key}[{i}]");
            match kind {
                Item::Image {} => {
                    let (path, size) = resolver.image(item, &field)?;
                    image_size = image_size.or(Some(size));
                    image_sizes.push((field, size));
                    *item = json!(path);
                }
                Item::Audio {} => *item = json!(resolver.audio(item, &field)?),
                Item::GuideImage {} => item["file"] = json!(resolver.image(item, &field)?.0),
                Item::GuideAudio {} => item["file"] = json!(resolver.audio(item, &field)?),
                Item::Take {} | Item::Reference { .. } => {
                    item["audio"] =
                        json!(resolver.audio(&item["audio"], &format!("{field}.audio"))?)
                }
                Item::Video {} => {
                    let size = resolver.video(item, &field)?;
                    let first = if key == "masks" {
                        &mut mask_size
                    } else {
                        &mut video_size
                    };
                    *first = first.or(size);
                }
                Item::Integer { .. } | Item::Point { .. } | Item::Box {} => break,
            }
        }
    }
    Ok(Media {
        uploads: resolver.retained.into_values().collect(),
        decoded: resolver.decoded.map(Arc::new),
        video_size,
        mask_size,
        image_size,
        image_sizes,
    })
}

#[test]
fn voices_and_sources_of_a_length_the_model_cannot_take_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let wav = |ms: u32| {
        let path = dir.path().join(format!("{ms}.wav"));
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 16_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(&path, spec).unwrap();
        for _ in 0..ms * 16 {
            writer.write_sample(0i16).unwrap();
        }
        writer.finalize().unwrap();
        path
    };
    for (family, source, voice, field) in [
        ("meanvc2", 200, 100, None),
        ("meanvc2", 199, 100, Some("inputs.audios[0]")),
        ("meanvc2", 200, 99, Some("inputs.references[0].audio")),
        ("chatterbox", 60_000, 100, None),
        ("chatterbox", 60_001, 100, Some("inputs.audios[0]")),
    ] {
        let request = json!({"family": family,
            "inputs": {"audios": [wav(source)], "references": [{"audio": wav(voice)}]}});
        assert_eq!(
            check_audio(&request).err().and_then(|e| e.field).as_deref(),
            field
        );
    }
}

use crate::{error::Error, temp::Dir};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::File,
    io::{self, BufWriter, Read, Seek, SeekFrom, Write},
    iter::once,
    sync::{Arc, Mutex},
};
use tempfile::TempPath;

enum Directory {
    Unopened,
    Open(Dir),
    Removed,
}

static DIRECTORY: Mutex<Directory> = Mutex::new(Directory::Unopened);

pub fn remove_directory() {
    let directory = std::mem::replace(&mut *DIRECTORY.lock().unwrap(), Directory::Removed);
    drop(directory);
}

#[cfg(unix)]
fn read_at(file: &File, buf: &mut [u8], offset: u64) -> io::Result<usize> {
    std::os::unix::fs::FileExt::read_at(file, buf, offset)
}
#[cfg(windows)]
fn read_at(file: &File, buf: &mut [u8], offset: u64) -> io::Result<usize> {
    std::os::windows::fs::FileExt::seek_read(file, buf, offset)
}
#[cfg(unix)]
fn write_at(file: &File, buf: &[u8], offset: u64) -> io::Result<usize> {
    std::os::unix::fs::FileExt::write_at(file, buf, offset)
}
#[cfg(windows)]
fn write_at(file: &File, buf: &[u8], offset: u64) -> io::Result<usize> {
    std::os::windows::fs::FileExt::seek_write(file, buf, offset)
}

pub struct Artifact {
    pub name: String,
    pub index: Option<usize>,
    pub kind: &'static str,
    pub media_type: &'static str,
    pub size: u64,
    pub sha256: String,
    pub meta: Map<String, Value>,
    path: Arc<TempPath>,
    start: u64,
}
impl Artifact {
    pub fn reader(&self) -> io::Result<ArtifactReader> {
        let mut file = File::open(&**self.path)?;
        file.seek(SeekFrom::Start(self.start))?;
        Ok(ArtifactReader {
            file: file.take(self.size),
            _path: self.path.clone(),
        })
    }
}

pub struct ArtifactReader {
    file: io::Take<File>,
    _path: Arc<TempPath>,
}
impl Read for ArtifactReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.file.read(buf)
    }
}

struct Range<'a> {
    file: &'a File,
    offset: u64,
    end: u64,
}
impl Read for Range<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let len = buf.len().min((self.end - self.offset) as usize);
        let n = read_at(self.file, &mut buf[..len], self.offset)?;
        self.offset += n as u64;
        Ok(n)
    }
}

pub struct Segment {
    file: Arc<File>,
    start: u64,
    position: u64,
    size: u64,
}
impl Write for Segment {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = write_at(&self.file, buf, self.start + self.position)?;
        self.position += n as u64;
        self.size = self.size.max(self.position);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
impl Seek for Segment {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        let position = match pos {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::Current(n) => self.position.checked_add_signed(n),
            SeekFrom::End(n) => self.size.checked_add_signed(n),
        }
        .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
        self.position = position;
        Ok(position)
    }
}

pub struct OutputWriter {
    file: Arc<File>,
    path: Arc<TempPath>,
    len: u64,
}
impl OutputWriter {
    pub fn new() -> io::Result<Self> {
        let mut directory = DIRECTORY.lock().unwrap();
        if let Directory::Unopened = *directory {
            *directory = Directory::Open(Dir::new()?);
        }
        let Directory::Open(dir) = &*directory else {
            return Err(io::Error::other("output directory removed"));
        };
        let (file, path) = tempfile::NamedTempFile::new_in(dir.path())?.into_parts();
        Ok(Self {
            file: Arc::new(file),
            path: Arc::new(path),
            len: 0,
        })
    }
    fn create<E: From<io::Error>>(
        &mut self,
        name: String,
        index: Option<usize>,
        kind: &'static str,
        media_type: &'static str,
        write: impl FnOnce(&mut BufWriter<Segment>) -> Result<(), E>,
    ) -> Result<Artifact, E> {
        self.file(name, index, kind, media_type, Map::new(), write)
    }
    pub fn file<E: From<io::Error>>(
        &mut self,
        name: String,
        index: Option<usize>,
        kind: &'static str,
        media_type: &'static str,
        meta: Map<String, Value>,
        write: impl FnOnce(&mut BufWriter<Segment>) -> Result<(), E>,
    ) -> Result<Artifact, E> {
        let mut writer = BufWriter::new(Segment {
            file: self.file.clone(),
            start: self.len,
            position: 0,
            size: 0,
        });
        write(&mut writer)?;
        let size = writer.into_inner().map_err(|e| e.into_error())?.size;
        let mut hasher = Sha256::new();
        io::copy(
            &mut Range {
                file: &self.file,
                offset: self.len,
                end: self.len + size,
            },
            &mut hasher,
        )?;
        let artifact = Artifact {
            name,
            index,
            kind,
            media_type,
            size,
            sha256: format!("{:x}", hasher.finalize()),
            meta,
            path: self.path.clone(),
            start: self.len,
        };
        self.len += size;
        Ok(artifact)
    }
    pub fn image<E: From<io::Error>>(
        &mut self,
        name: String,
        write: impl FnOnce(&mut BufWriter<Segment>) -> Result<(), E>,
    ) -> Result<Artifact, E> {
        self.create(name, None, "image", "image/png", write)
    }
    pub fn image_item<E: From<io::Error>>(
        &mut self,
        name: &str,
        index: usize,
        write: impl FnOnce(&mut BufWriter<Segment>) -> Result<(), E>,
    ) -> Result<Artifact, E> {
        self.create(name.into(), Some(index), "image", "image/png", write)
    }
    pub fn audio<E: From<io::Error>>(
        &mut self,
        name: &str,
        write: impl FnOnce(&mut BufWriter<Segment>) -> Result<(), E>,
    ) -> Result<Artifact, E> {
        self.create(name.into(), None, "audio", "audio/wav", write)
    }
    pub fn transcript(&mut self, transcript: &Value) -> Result<Artifact, Error> {
        self.json("transcript", transcript)
    }
    pub fn beats(&mut self, beats: &Value) -> Result<Artifact, Error> {
        self.json("beats", beats)
    }
    /// Float32 values without a header, `channels` per pixel, row by row.
    pub fn raster(
        &mut self,
        name: &str,
        width: u32,
        height: u32,
        channels: u32,
        values: &[f32],
    ) -> Result<Artifact, Error> {
        let meta = json!({
            "width": width,
            "height": height,
            "channels": channels,
            "dtype": "float32",
            "byteOrder": "little",
            "layout": "hwc",
        });
        let meta = meta.as_object().unwrap().clone();
        self.raster_file(name, meta, [values])
    }
    /// A raster of every frame of a video, one after another.
    pub fn raster_frames<'a>(
        &mut self,
        name: &str,
        (width, height, channels): (u32, u32, u32),
        fps: &Value,
        frames: impl ExactSizeIterator<Item = &'a [f32]>,
    ) -> Result<Artifact, Error> {
        let meta = json!({
            "width": width,
            "height": height,
            "count": frames.len(),
            "fps": fps,
            "channels": channels,
            "dtype": "float32",
            "byteOrder": "little",
            "layout": "hwc",
        });
        let meta = meta.as_object().unwrap().clone();
        self.raster_file(name, meta, frames)
    }
    fn raster_file<'a>(
        &mut self,
        name: &str,
        meta: Map<String, Value>,
        frames: impl IntoIterator<Item = &'a [f32]>,
    ) -> Result<Artifact, Error> {
        self.file(
            name.into(),
            None,
            "raster",
            "application/octet-stream",
            meta,
            |file| {
                for values in frames {
                    for value in values {
                        file.write_all(&value.to_le_bytes())?;
                    }
                }
                Ok::<_, Error>(())
            },
        )
    }
    pub fn intrinsics(
        &mut self,
        name: &str,
        intrinsics: &impl serde::Serialize,
    ) -> Result<Artifact, Error> {
        self.named_json(name, "intrinsics", intrinsics)
    }
    pub fn embedding(
        &mut self,
        name: &str,
        embedding: &impl serde::Serialize,
    ) -> Result<Artifact, Error> {
        self.named_json(name, "embedding", embedding)
    }
    pub fn detections(
        &mut self,
        name: &str,
        detections: &impl serde::Serialize,
    ) -> Result<Artifact, Error> {
        self.named_json(name, "detections", detections)
    }
    pub fn shots(&mut self, name: &str, shots: &Value) -> Result<Artifact, Error> {
        self.named_json(name, "shots", shots)
    }
    pub fn tracks(&mut self, name: &str, tracks: &Value) -> Result<Artifact, Error> {
        self.named_json(name, "tracks", tracks)
    }
    pub fn poses(&mut self, name: &str, poses: &Value) -> Result<Artifact, Error> {
        self.named_json(name, "poses", poses)
    }
    pub fn faces(&mut self, name: &str, faces: &Value) -> Result<Artifact, Error> {
        self.named_json(name, "faces", faces)
    }
    pub fn caption(&mut self, name: &str, caption: &Value) -> Result<Artifact, Error> {
        self.named_json(name, "caption", caption)
    }
    pub fn classes(&mut self, name: &str, classes: &Value) -> Result<Artifact, Error> {
        self.named_json(name, "classes", classes)
    }
    pub fn trajectories(&mut self, name: &str, trajectories: &Value) -> Result<Artifact, Error> {
        self.named_json(name, "trajectories", trajectories)
    }
    pub fn cameras(&mut self, name: &str, cameras: &Value) -> Result<Artifact, Error> {
        self.named_json(name, "cameras", cameras)
    }
    fn json(&mut self, kind: &'static str, value: &Value) -> Result<Artifact, Error> {
        self.named_json(kind, kind, value)
    }
    fn named_json(
        &mut self,
        name: &str,
        kind: &'static str,
        value: &impl serde::Serialize,
    ) -> Result<Artifact, Error> {
        self.create(name.into(), None, kind, "application/json", |file| {
            serde_json::to_writer(file, value).map_err(|e| io::Error::from(e).into())
        })
    }
}

pub(crate) fn png_size(file: &Artifact) -> Result<(u32, u32), Error> {
    let mut header = [0; 24];
    file.reader()?.read_exact(&mut header)?;
    if header[..8] != *b"\x89PNG\r\n\x1a\n" || header[12..16] != *b"IHDR" {
        return Err(Error::internal(format!(
            "{}: invalid PNG output",
            file.name
        )));
    }
    let word = |at: usize| u32::from_be_bytes(header[at..at + 4].try_into().unwrap());
    Ok((word(16), word(20)))
}

pub fn describe(job_id: &str, files: &[Artifact], fps: Option<&Value>) -> Result<Value, Error> {
    let mut outputs: Vec<Value> = Vec::new();
    let fps = fps.filter(|_| files.iter().all(|file| file.kind != "video"));
    for file in files {
        let path = format!("/v1/jobs/{job_id}/outputs/{}", file.name);
        let item = json!({"size": file.size, "sha256": file.sha256});
        if file.index.is_some() {
            let size = png_size(file)?;
            if let Some(entry) = outputs.iter_mut().find(|o| o["name"] == file.name.as_str()) {
                if (entry["width"].as_u64(), entry["height"].as_u64())
                    != (Some(size.0.into()), Some(size.1.into()))
                {
                    return Err(Error::internal(format!(
                        "{}: inconsistent sizes",
                        file.name
                    )));
                }
                entry["items"].as_array_mut().unwrap().push(item);
                entry["count"] = json!(entry["items"].as_array().unwrap().len());
                continue;
            }
            let mut entry = json!({"name": file.name, "type": "images", "mediaType": file.media_type,
                "path": path, "count": 1, "items": [item], "width": size.0, "height": size.1});
            if let Some(fps) = fps {
                entry["fps"] = fps.clone();
            }
            outputs.push(entry);
            continue;
        }
        let mut entry = json!({"name": file.name, "type": file.kind, "mediaType": file.media_type,
            "path": path, "size": file.size, "sha256": file.sha256});
        if !file.meta.is_empty() {
            entry.as_object_mut().unwrap().extend(file.meta.clone());
        } else if file.kind == "audio" {
            let wav = hound::WavReader::new(io::BufReader::new(file.reader()?))?;
            entry["sampleRate"] = json!(wav.spec().sample_rate);
            entry["channels"] = json!(wav.spec().channels);
        } else if file.kind == "image" {
            let (width, height) = png_size(file)?;
            entry["width"] = json!(width);
            entry["height"] = json!(height);
        }
        outputs.push(entry);
    }
    Ok(json!(outputs))
}

pub(crate) fn read_wav(file: &Artifact) -> Result<(u16, u32, Vec<f32>), Error> {
    Ok(crate::codec::decode_wav(io::BufReader::new(
        file.reader()?,
    ))?)
}

fn ogg(out: &mut OutputWriter, file: &Artifact) -> Result<Artifact, Error> {
    let (channels, sample_rate, samples) = read_wav(file)?;
    let encoded = crate::codec::vorbis::encode(channels, sample_rate, &samples)?;
    let meta = json!({"sampleRate": sample_rate, "channels": channels});
    out.file(
        file.name.clone(),
        None,
        "audio",
        "audio/ogg",
        meta.as_object().unwrap().clone(),
        |writer| crate::codec::vorbis::write_ogg(&encoded, writer).map_err(Error::from),
    )
}

/// The frames `formats.frames` returns beside a WebM, by their index in the video.
pub(crate) const STILLS: &str = "stills";

pub fn apply_formats(
    request: &Value,
    files: Vec<Artifact>,
    progress: &mut dyn FnMut(&str, i64, i64) -> bool,
) -> Result<Vec<Artifact>, Error> {
    let formats = &request["formats"];
    let (tracks, files): (Vec<_>, Vec<_>) = files.into_iter().partition(|f| f.kind == "tracks");
    if formats["tracks"].is_string() {
        return Ok(tracks);
    }
    if formats["video"] == "webm" {
        let fps = crate::operations::rules::output_fps(request)
            .ok_or_else(|| Error::internal("video output without fps"))?;
        let (stills, files): (Vec<_>, Vec<_>) = files.into_iter().partition(|f| f.name == STILLS);
        let mut stills: HashMap<_, _> = stills.into_iter().map(|f| (f.index, f)).collect();
        let mut outputs = vec![crate::codec::webm::encode(files, &fps, progress)?];
        for (i, frame) in formats["frames"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            let index = frame.as_u64().map(|n| n as usize);
            let mut still = stills.remove(&index).ok_or_else(|| {
                Error::rejected_after_load("must be less than the frame count")
                    .at(format!("formats.frames[{i}]"))
            })?;
            still.name = "frames".into();
            still.index = Some(i);
            outputs.push(still);
        }
        outputs.extend(tracks);
        return Ok(outputs);
    }
    if formats["image"].is_string() || formats["images"].is_string() {
        let mut files: Vec<_> = files.into_iter().filter(|f| f.kind == "image").collect();
        let Some(frame) = formats["frame"].as_u64() else {
            files.extend(tracks);
            return Ok(files);
        };
        let index = files
            .iter()
            .position(|f| f.index == Some(frame as usize))
            .ok_or_else(|| {
                Error::rejected_after_load("must be less than the frame count").at("formats.frame")
            })?;
        let mut image = files.swap_remove(index);
        image.name = "image".into();
        image.index = None;
        return Ok(once(image).chain(tracks).collect());
    }
    if formats["raster"].is_string() && request["inputs"]["videos"].is_array() {
        return Ok(files
            .into_iter()
            .filter(|f| matches!(f.kind, "raster" | "cameras"))
            .collect());
    }
    if [
        "transcript",
        "beats",
        "raster",
        "embedding",
        "detections",
        "shots",
        "poses",
        "faces",
        "caption",
        "classes",
        "trajectories",
        "cameras",
    ]
    .iter()
    .any(|key| formats[key].is_string())
    {
        return Ok(files);
    }
    let files: Vec<_> = files.into_iter().filter(|f| f.kind == "audio").collect();
    if formats["audio"] != "ogg" {
        return Ok(files);
    }
    let mut out = OutputWriter::new()?;
    let mut converted = Vec::with_capacity(files.len());
    for file in files {
        if file.kind == "audio" && file.media_type == "audio/wav" {
            if !progress("encode", 0, 1) {
                return Err(Error::cancelled());
            }
            converted.push(ogg(&mut out, &file)?);
        } else {
            converted.push(file);
        }
    }
    Ok(converted)
}

pub fn pcm_wav(
    out: &mut OutputWriter,
    name: &str,
    channels: u16,
    sample_rate: u32,
    samples: &[f32],
) -> Result<Artifact, Error> {
    let spec = hound::WavSpec {
        channels,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    out.audio(name, |file| {
        let mut writer = hound::WavWriter::new(file, spec)?;
        for sample in samples {
            writer.write_sample((sample.clamp(-1.0, 1.0) * 32768.0).round() as i16)?;
        }
        Ok(writer.finalize()?)
    })
}

#[cfg(test)]
pub(crate) fn test_png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header().unwrap();
    writer
        .write_image_data(&vec![0; (width * height * 3) as usize])
        .unwrap();
    drop(writer);
    bytes
}

#[test]
fn video_has_indexed_frames_and_pcm_metadata() {
    let mut out = OutputWriter::new().unwrap();
    let png = test_png(4, 2);
    let first = out.image_item("frames", 0, |f| f.write_all(&png)).unwrap();
    let wav = pcm_wav(&mut out, "audio", 2, 32000, &[-1.0, 1.0]).unwrap();
    let second = out.image_item("frames", 1, |f| f.write_all(&png)).unwrap();
    let mut bytes = Vec::new();
    second.reader().unwrap().read_to_end(&mut bytes).unwrap();
    assert_eq!(bytes, png);
    let mut reader = hound::WavReader::new(wav.reader().unwrap()).unwrap();
    assert_eq!(reader.spec().bits_per_sample, 16);
    assert_eq!(
        reader
            .samples::<i16>()
            .collect::<Result<Vec<_>, _>>()
            .unwrap(),
        [i16::MIN, i16::MAX]
    );
    let outputs = describe("take", &[first, wav, second], Some(&json!(24))).unwrap();
    assert_eq!(outputs[0]["type"], "images");
    assert_eq!(outputs[0]["path"], "/v1/jobs/take/outputs/frames");
    assert_eq!(outputs[0]["count"], 2);
    assert_eq!(outputs[0]["items"][1]["size"], png.len());
    assert_eq!(
        (&outputs[0]["width"], &outputs[0]["height"]),
        (&json!(4), &json!(2))
    );
    assert_eq!(outputs[1]["sampleRate"], 32000);
    assert_eq!(outputs[1]["channels"], 2);
}

#[test]
fn file_remains_until_the_last_reader_finishes() {
    let mut out = OutputWriter::new().unwrap();
    let artifact = out.image("image".into(), |f| f.write_all(b"png")).unwrap();
    drop(out);
    let path = artifact.path.to_path_buf();
    let mut reader = artifact.reader().unwrap();
    drop(artifact);
    assert!(path.exists());
    let mut bytes = Vec::new();
    reader.read_to_end(&mut bytes).unwrap();
    assert_eq!(bytes, b"png");
    drop(reader);
    assert!(!path.exists());
}

#[cfg(test)]
fn formatted(request: Value, files: Vec<Artifact>) -> Result<Vec<(String, Option<usize>)>, Error> {
    let files = apply_formats(&request, files, &mut |_, _, _| true)?;
    Ok(files.into_iter().map(|f| (f.name, f.index)).collect())
}

#[cfg(test)]
fn video_files(stills: &[usize]) -> Vec<Artifact> {
    let mut out = OutputWriter::new().unwrap();
    let png = test_png(4, 2);
    let mut files: Vec<_> = (0..3)
        .map(|i| ("frames", i))
        .chain(stills.iter().map(|&i| (STILLS, i)))
        .map(|(name, i)| out.image_item(name, i, |f| f.write_all(&png)).unwrap())
        .collect();
    files.push(pcm_wav(&mut out, "audio", 1, 48000, &[0.; 4800]).unwrap());
    files.push(out.tracks("tracks", &json!({"tracks": []})).unwrap());
    files
}

#[test]
fn formats_choose_the_files_of_a_video() {
    let item = |name: &str, index| (name.to_owned(), index);
    let request = |formats: Value| json!({"inputs": {"fps": 24}, "formats": formats});
    let choose = |formats, stills: &[usize]| formatted(request(formats), video_files(stills));

    assert_eq!(
        choose(json!({"tracks": "json"}), &[]).unwrap(),
        [item("tracks", None)]
    );
    assert_eq!(
        choose(json!({"images": "png"}), &[]).unwrap(),
        [
            item("frames", Some(0)),
            item("frames", Some(1)),
            item("frames", Some(2)),
            item("tracks", None)
        ]
    );
    assert_eq!(
        choose(json!({"image": "png", "frame": 1}), &[]).unwrap(),
        [item("image", None), item("tracks", None)]
    );
    assert_eq!(
        choose(json!({"video": "webm", "frames": [2, 0]}), &[0, 2]).unwrap(),
        [
            item("video", None),
            item("frames", Some(0)),
            item("frames", Some(1)),
            item("tracks", None)
        ]
    );
    assert_eq!(
        choose(json!({"audio": "wav"}), &[]).unwrap(),
        [item("audio", None)]
    );

    let error = choose(json!({"image": "png", "frame": 3}), &[]).unwrap_err();
    assert_eq!(error.field.as_deref(), Some("formats.frame"));
    let error = choose(json!({"video": "webm", "frames": [0, 3]}), &[0]).unwrap_err();
    assert_eq!(error.field.as_deref(), Some("formats.frames[1]"));
}

#[test]
fn ogg_replaces_every_wav() {
    let request = json!({"formats": {"audio": "ogg"}});
    let files = apply_formats(&request, video_files(&[]), &mut |_, _, _| true).unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(
        (&*files[0].name, files[0].media_type),
        ("audio", "audio/ogg")
    );
    assert_eq!(
        Value::Object(files[0].meta.clone()),
        json!({"sampleRate": 48000, "channels": 1})
    );
    let error = apply_formats(&request, video_files(&[]), &mut |_, _, _| false);
    assert_eq!(error.err(), Some(Error::cancelled()));
}

#[test]
fn a_raster_of_a_video_comes_with_its_cameras_only() {
    let mut out = OutputWriter::new().unwrap();
    let mut files = video_files(&[]);
    files.push(out.raster("depth", 1, 1, 1, &[0.5]).unwrap());
    files.push(out.cameras("cameras", &json!({"cameras": []})).unwrap());
    let request = json!({"inputs": {"videos": [{}]}, "formats": {"raster": "f32"}});
    let names: Vec<_> = formatted(request, files).unwrap();
    assert_eq!(names, [("depth".into(), None), ("cameras".into(), None)]);
}

use crate::{
    codec::{self, write_gray_png, write_png, write_temporary_png},
    error::Error,
    output::{Artifact, OutputWriter, STILLS, pcm_wav},
};
use serde_json::Value;
use std::{
    fs::File,
    io::{self, Write},
    path::Path,
};

/// Runs `work` on each of `items` on a thread of its own, or on this one if none can start.
fn in_parallel<T: Sync, R: Send>(
    items: &[T],
    work: impl Fn(&T) -> Result<R, Error> + Sync,
) -> Result<Vec<R>, Error> {
    let work = &work;
    std::thread::scope(|scope| {
        let workers: Vec<_> = items
            .iter()
            .map(|item| {
                let work = move || work(item);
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
            .collect()
    })
}

/// Reads every frame of a video on several threads.
pub(super) fn read_frames(
    paths: &[&str],
    notify: &mut dyn FnMut(&str, i64, i64) -> bool,
    read: impl Fn(&Path) -> Result<(u32, u32, Vec<u8>), Error> + Sync,
) -> Result<(u32, u32, Vec<Vec<u8>>), Error> {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(16));
    let mut size = None;
    let mut frames = Vec::with_capacity(paths.len());
    for batch in paths.chunks(threads) {
        if !notify("decode", frames.len() as i64, paths.len() as i64) {
            return Err(Error::cancelled());
        }
        let batch = in_parallel(batch, |path| read(Path::new(path)))?;
        for (width, height, pixels) in batch {
            if *size.get_or_insert((width, height)) != (width, height) {
                return Err(Error::internal("inconsistent frame dimensions"));
            }
            frames.push(pixels);
        }
    }
    let (width, height) = size.ok_or_else(|| Error::internal("empty video"))?;
    Ok((width, height, frames))
}

pub(super) fn copy_audio(out: &mut OutputWriter, path: &str) -> Result<Artifact, Error> {
    let reader = hound::WavReader::open(path)?;
    let spec = reader.spec();
    if spec.bits_per_sample == 16 && spec.sample_format == hound::SampleFormat::Int {
        return Ok(out.audio("audio", |file| {
            io::copy(&mut File::open(path)?, file).map(drop)
        })?);
    }
    let (channels, rate, samples) = codec::read_wav(Path::new(path))?;
    pcm_wav(out, "audio", channels, rate, &samples)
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
        write_temporary_png(file, width, height, frame)
    } else {
        write_png(file, width, height, frame)
    }
}

/// `write_frame` for a gray frame.
pub(super) fn write_gray_frame(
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

/// `first` is the index of the first of `frames` in the output. `encode` is told whether the
/// frame is only the source of a WebM; the frames of `formats.frames` are encoded again as
/// `STILLS`.
pub(super) fn encode_frames<F: Sync>(
    out: &mut OutputWriter,
    formats: &Value,
    first: usize,
    frames: &[F],
    max_threads: usize,
    encode: impl Fn(&mut Vec<u8>, &F, bool) -> Result<(), Error> + Sync,
) -> Result<Vec<Artifact>, Error> {
    let threads = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(max_threads)
        .max(1);
    let temporary = formats["video"] == "webm";
    let mut files = Vec::with_capacity(frames.len());
    for batch in frames.chunks(threads) {
        let encoded = in_parallel(batch, |frame| {
            let mut bytes = Vec::new();
            encode(&mut bytes, frame, temporary).map(|()| bytes)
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

/// The frames held in memory to be encoded in parallel.
const FRAME_BATCH: usize = 8;

/// Encodes the frames of a video in order, a batch at a time.
pub(super) struct FrameSink<'a, F, E> {
    out: OutputWriter,
    formats: &'a Value,
    next: usize,
    pending: Vec<F>,
    files: Vec<Artifact>,
    encode: E,
}

impl<'a, F: Sync, E: Fn(&mut Vec<u8>, &F, bool) -> Result<(), Error> + Sync> FrameSink<'a, F, E> {
    /// `first` and `encode` are those of `encode_frames`.
    pub(super) fn new(formats: &'a Value, first: usize, encode: E) -> Result<Self, Error> {
        Ok(Self {
            out: OutputWriter::new()?,
            formats,
            next: first,
            pending: Vec::with_capacity(FRAME_BATCH),
            files: Vec::new(),
            encode,
        })
    }

    pub(super) fn push(&mut self, frame: F) -> Result<(), Error> {
        self.pending.push(frame);
        if self.pending.len() == FRAME_BATCH {
            self.flush()?;
        }
        Ok(())
    }

    fn flush(&mut self) -> Result<(), Error> {
        self.files.extend(encode_frames(
            &mut self.out,
            self.formats,
            self.next,
            &self.pending,
            FRAME_BATCH,
            &self.encode,
        )?);
        self.next += self.pending.len();
        self.pending.clear();
        Ok(())
    }

    pub(super) fn finish(mut self) -> Result<(OutputWriter, Vec<Artifact>), Error> {
        self.flush()?;
        Ok((self.out, self.files))
    }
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

#[test]
fn a_sink_numbers_frames_and_stills_across_batches() {
    let formats = serde_json::json!({"video": "webm", "frames": [12, 4]});
    let mut sink = FrameSink::new(&formats, 3, |file, frame: &u8, temporary| {
        file.extend([*frame, temporary.into()]);
        Ok(())
    })
    .unwrap();
    for frame in 3..14 {
        sink.push(frame).unwrap();
    }
    let (_, files) = sink.finish().unwrap();
    let mut written: Vec<_> = files
        .iter()
        .map(|file| {
            let mut bytes = Vec::new();
            io::Read::read_to_end(&mut file.reader().unwrap(), &mut bytes).unwrap();
            (file.name.as_str(), file.index.unwrap(), bytes)
        })
        .collect();
    written.sort();
    let mut expected: Vec<_> = (3..14).map(|i| ("frames", i, vec![i as u8, 1])).collect();
    expected.extend([(STILLS, 4, vec![4, 0]), (STILLS, 12, vec![12, 0])]);
    assert_eq!(written, expected);
}

#[test]
fn frames_are_read_in_order_and_of_one_size() {
    let dir = tempfile::tempdir().unwrap();
    let paths: Vec<_> = (0..40u8)
        .map(|i| {
            let path = dir.path().join(format!("{i}.png"));
            write_png(File::create(&path).unwrap(), 2, 1, &[i; 6]).unwrap();
            path.to_str().unwrap().to_owned()
        })
        .collect();
    let mut paths: Vec<_> = paths.iter().map(String::as_str).collect();
    let read = |paths: &[&str]| {
        read_frames(paths, &mut |_, _, _| true, |path| {
            Ok(codec::read_png(path)?)
        })
    };
    let expected: Vec<_> = (0..40u8).map(|i| vec![i; 6]).collect();
    assert_eq!(read(&paths).unwrap(), (2, 1, expected));
    assert!(read(&[]).is_err());
    let other = dir.path().join("other.png");
    write_png(File::create(&other).unwrap(), 1, 2, &[0; 6]).unwrap();
    paths.push(other.to_str().unwrap());
    assert!(read(&paths).is_err());
}

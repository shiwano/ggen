use super::vorbis;
use crate::{
    error::Error,
    output::{Artifact, OutputWriter},
};
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    io::{Cursor, Read, Seek, SeekFrom, Write},
    mem::MaybeUninit,
};

const TIMEBASE: i32 = 1_000_000;
const THREADS: u32 = 4;
const CQ_LEVEL: i32 = 10;
const CPU_USED: i32 = 1;

mod ffi {
    #[repr(C)]
    pub struct Encoder([u8; 0]);
    #[repr(C)]
    pub struct Decoder([u8; 0]);
    #[repr(C)]
    pub struct Muxer([u8; 0]);
    #[repr(C)]
    pub struct Demuxer([u8; 0]);

    #[repr(C)]
    pub struct Image {
        pub width: u32,
        pub height: u32,
        pub planes: [*const u8; 3],
        pub strides: [i32; 3],
        pub x_chroma_shift: u32,
        pub y_chroma_shift: u32,
        pub bt709: i32,
        pub full_range: i32,
        pub supported: i32,
    }

    #[repr(C)]
    pub struct Info {
        pub vp9: i32,
        pub width: u32,
        pub height: u32,
        pub default_duration_ns: u64,
        pub audio: i32,
        pub channels: u32,
        pub sample_rate: f64,
        pub audio_private: *const u8,
        pub audio_private_size: usize,
    }

    pub const NO_VIDEO: i32 = -2;
    pub const VIDEO_CODEC: i32 = -3;
    pub const AUDIO_CODEC: i32 = -4;
    pub const NO_MEMORY: i32 = -5;

    pub type WriteFn = unsafe extern "C" fn(*mut std::ffi::c_void, *const u8, usize) -> i32;
    pub type SeekFn = unsafe extern "C" fn(*mut std::ffi::c_void, u64) -> i32;
    pub type ReadFn = unsafe extern "C" fn(*mut std::ffi::c_void, u64, usize, *mut u8) -> i32;

    unsafe extern "C" {
        pub fn ggen_vp8_encoder_new(
            width: u32,
            height: u32,
            timebase_den: i32,
            threads: u32,
            cq_level: i32,
            cpu_used: i32,
            kf_max_dist: u32,
        ) -> *mut Encoder;
        pub fn ggen_vp8_encode(
            encoder: *mut Encoder,
            y: *mut u8,
            u: *mut u8,
            v: *mut u8,
            pts: i64,
            duration: std::ffi::c_ulong,
        ) -> i32;
        pub fn ggen_vp8_packet(
            encoder: *mut Encoder,
            data: *mut *const u8,
            size: *mut usize,
            pts: *mut i64,
            key: *mut i32,
        ) -> i32;
        pub fn ggen_vp8_encoder_free(encoder: *mut Encoder);

        pub fn ggen_vpx_decoder_new(vp9: i32, threads: u32) -> *mut Decoder;
        pub fn ggen_vpx_decode(decoder: *mut Decoder, data: *const u8, size: usize) -> i32;
        pub fn ggen_vpx_frame(decoder: *mut Decoder, image: *mut Image) -> i32;
        pub fn ggen_vpx_decoder_free(decoder: *mut Decoder);

        pub fn ggen_webm_muxer_new(
            write: WriteFn,
            seek: SeekFn,
            context: *mut std::ffi::c_void,
            width: i32,
            height: i32,
            frame_duration_ns: u64,
            channels: i32,
            sample_rate: i32,
            codec_private: *const u8,
            private_size: usize,
        ) -> *mut Muxer;
        pub fn ggen_webm_muxer_add(
            muxer: *mut Muxer,
            audio: i32,
            data: *const u8,
            size: usize,
            timestamp_ns: u64,
            key: i32,
            discard_padding_ns: i64,
        ) -> i32;
        pub fn ggen_webm_muxer_finish(muxer: *mut Muxer, duration_ms: f64) -> i32;
        pub fn ggen_webm_muxer_free(muxer: *mut Muxer);

        pub fn ggen_webm_demuxer_new(
            read: ReadFn,
            context: *mut std::ffi::c_void,
            size: u64,
            info: *mut Info,
            demuxer: *mut *mut Demuxer,
        ) -> i32;
        pub fn ggen_webm_demuxer_next(
            demuxer: *mut Demuxer,
            audio: *mut i32,
            data: *mut *const u8,
            size: *mut usize,
            timestamp_ns: *mut i64,
            key: *mut i32,
            discard_padding_ns: *mut i64,
        ) -> i32;
        pub fn ggen_webm_demuxer_free(demuxer: *mut Demuxer);
    }
}

struct Owned<T>(*mut T, unsafe extern "C" fn(*mut T));
impl<T> Drop for Owned<T> {
    fn drop(&mut self) {
        unsafe { (self.1)(self.0) }
    }
}

struct Packet {
    data: Vec<u8>,
    timestamp_ns: u64,
    key: bool,
    audio: bool,
    discard_padding_ns: i64,
}

fn rgb_to_i420(width: usize, height: usize, rgb: &[u8]) -> [Vec<u8>; 3] {
    let (cw, ch) = (width.div_ceil(2), height.div_ceil(2));
    let mut y = vec![0; width * height];
    let mut u = vec![0; cw * ch];
    let mut v = vec![0; cw * ch];
    let pixel = |x: usize, row: usize| {
        let i = (row * width + x) * 3;
        [rgb[i], rgb[i + 1], rgb[i + 2]].map(i32::from)
    };
    for row in 0..height {
        for x in 0..width {
            let [r, g, b] = pixel(x, row);
            y[row * width + x] = (((66 * r + 129 * g + 25 * b + 128) >> 8) + 16) as u8;
        }
    }
    for row in 0..ch {
        for x in 0..cw {
            let mut sum = [0; 3];
            let mut count = 0;
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let (px, py) = (x * 2 + dx, row * 2 + dy);
                if px < width && py < height {
                    let p = pixel(px, py);
                    (0..3).for_each(|c| sum[c] += p[c]);
                    count += 1;
                }
            }
            let [r, g, b] = sum.map(|s| (s + count / 2) / count);
            u[row * cw + x] = (((-38 * r - 74 * g + 112 * b + 128) >> 8) + 128) as u8;
            v[row * cw + x] = (((112 * r - 94 * g - 18 * b + 128) >> 8) + 128) as u8;
        }
    }
    [y, u, v]
}

fn image_to_rgb(image: &ffi::Image) -> Vec<u8> {
    let (width, height) = (image.width as usize, image.height as usize);
    let (offset, scale, rv, gu, gv, bu) = match (image.bt709 != 0, image.full_range != 0) {
        (false, false) => (16, 298, 409, 100, 208, 516),
        (true, false) => (16, 298, 459, 55, 136, 541),
        (false, true) => (0, 256, 359, 88, 183, 454),
        (true, true) => (0, 256, 403, 48, 120, 475),
    };
    let plane = |p: usize, x: usize, row: usize| unsafe {
        let stride = image.strides[p] as isize;
        i32::from(*image.planes[p].offset(row as isize * stride + x as isize))
    };
    let mut rgb = Vec::with_capacity(width * height * 3);
    for row in 0..height {
        let crow = row >> image.y_chroma_shift;
        for x in 0..width {
            let cx = x >> image.x_chroma_shift;
            let c = (plane(0, x, row) - offset) * scale;
            let d = plane(1, cx, crow) - 128;
            let e = plane(2, cx, crow) - 128;
            let clamp = |n: i32| ((n + 128) >> 8).clamp(0, 255) as u8;
            rgb.extend([
                clamp(c + rv * e),
                clamp(c - gu * d - gv * e),
                clamp(c + bu * d),
            ]);
        }
    }
    rgb
}

fn xiph_lace(headers: &[Vec<u8>; 3]) -> Vec<u8> {
    let mut out = vec![2];
    for header in &headers[..2] {
        out.extend(std::iter::repeat_n(255, header.len() / 255));
        out.push((header.len() % 255) as u8);
    }
    headers.iter().for_each(|h| out.extend_from_slice(h));
    out
}

fn xiph_unlace(data: &[u8]) -> Option<Vec<Vec<u8>>> {
    let (&count, mut rest) = data.split_first()?;
    let mut sizes = Vec::new();
    for _ in 0..count {
        let mut size = 0;
        loop {
            let (&byte, tail) = rest.split_first()?;
            rest = tail;
            size += usize::from(byte);
            if byte != 255 {
                break;
            }
        }
        sizes.push(size);
    }
    let mut headers = Vec::new();
    for size in sizes {
        let (head, tail) = rest.split_at_checked(size)?;
        headers.push(head.to_vec());
        rest = tail;
    }
    headers.push(rest.to_vec());
    Some(headers)
}

fn read_frame(file: &Artifact) -> Result<(u32, u32, Vec<u8>), Error> {
    let mut bytes = Vec::with_capacity(file.size as usize);
    file.reader()?.read_to_end(&mut bytes)?;
    Ok(super::decode_png(Cursor::new(bytes))?)
}

fn frame_size(file: &Artifact) -> Result<(u32, u32), Error> {
    let mut header = [0; 24];
    file.reader()?.read_exact(&mut header)?;
    let edge = |at: usize| u32::from_be_bytes(header[at..at + 4].try_into().unwrap());
    Ok((edge(16), edge(20)))
}

fn encode_video(
    frames: &[Artifact],
    fps: f64,
    progress: &mut dyn FnMut(&str, i64, i64) -> bool,
    sink: &mut dyn FnMut(Packet) -> Result<(), Error>,
) -> Result<(u32, u32), Error> {
    let total = frames.len() as i64;
    let pts = |i: usize| (i as f64 * f64::from(TIMEBASE) / fps).round() as i64;
    let mut encoder: Option<Owned<ffi::Encoder>> = None;
    let mut size = (0, 0);
    let mut drain = |encoder: &Owned<ffi::Encoder>| -> Result<usize, Error> {
        let (mut data, mut len, mut pts, mut key) = (std::ptr::null(), 0, 0, 0);
        let mut count = 0;
        while unsafe { ffi::ggen_vp8_packet(encoder.0, &mut data, &mut len, &mut pts, &mut key) }
            == 1
        {
            sink(Packet {
                data: unsafe { std::slice::from_raw_parts(data, len) }.to_vec(),
                timestamp_ns: pts as u64 * 1000,
                key: key != 0,
                audio: false,
                discard_padding_ns: 0,
            })?;
            count += 1;
        }
        Ok(count)
    };
    for (i, file) in frames.iter().enumerate() {
        if !progress("encode", i as i64, total) {
            return Err(Error::cancelled());
        }
        let (width, height, rgb) = read_frame(file)?;
        let encoder = match &encoder {
            Some(encoder) if size == (width, height) => encoder,
            Some(_) => {
                return Err(Error::internal(format!(
                    "{}: inconsistent sizes",
                    file.name
                )));
            }
            None => {
                size = (width, height);
                let keyframe_interval = (fps.floor() as u32).max(1);
                let raw = unsafe {
                    ffi::ggen_vp8_encoder_new(
                        width,
                        height,
                        TIMEBASE,
                        THREADS,
                        CQ_LEVEL,
                        CPU_USED,
                        keyframe_interval,
                    )
                };
                if raw.is_null() {
                    return Err(Error::internal(format!(
                        "VP8 cannot encode {width}x{height}"
                    )));
                }
                encoder.insert(Owned(raw, ffi::ggen_vp8_encoder_free))
            }
        };
        let [mut y, mut u, mut v] = rgb_to_i420(width as usize, height as usize, &rgb);
        let (start, end) = (pts(i), pts(i + 1));
        let status = unsafe {
            ffi::ggen_vp8_encode(
                encoder.0,
                y.as_mut_ptr(),
                u.as_mut_ptr(),
                v.as_mut_ptr(),
                start,
                (end - start) as _,
            )
        };
        if status != 0 {
            return Err(Error::internal("VP8 encoding failed"));
        }
        drain(encoder)?;
    }
    let encoder = encoder.ok_or_else(|| Error::internal("video output without frames"))?;
    loop {
        let null = std::ptr::null_mut();
        if unsafe { ffi::ggen_vp8_encode(encoder.0, null, null, null, pts(frames.len()), 1) } != 0 {
            return Err(Error::internal("VP8 encoding failed"));
        }
        if drain(&encoder)? == 0 {
            break;
        }
    }
    progress("encode", total, total);
    Ok(size)
}

pub fn encode(
    files: Vec<Artifact>,
    fps: &Value,
    progress: &mut dyn FnMut(&str, i64, i64) -> bool,
) -> Result<Artifact, Error> {
    let fps_value = fps;
    let fps = fps
        .as_f64()
        .filter(|fps| *fps > 0.)
        .ok_or_else(|| Error::internal("video output without fps"))?;
    let (mut frames, others): (Vec<_>, Vec<_>) = files.into_iter().partition(|f| f.index.is_some());
    frames.sort_by_key(|f| f.index);
    let audio = others.iter().find(|f| f.kind == "audio");
    let (width, height) = frames
        .first()
        .ok_or_else(|| Error::internal("video output without frames"))
        .and_then(frame_size)?;
    let mut meta =
        json!({"count": frames.len(), "width": width, "height": height, "fps": fps_value});
    let mut audio_packets = VecDeque::new();
    let mut private = Vec::new();
    let mut format = (0, 0);
    let mut duration_ms = frames.len() as f64 * 1000. / fps;
    if let Some(audio) = audio {
        let (channels, sample_rate, samples) = crate::output::read_wav(audio)?;
        let encoded = vorbis::encode(channels, sample_rate, &samples)?;
        private = xiph_lace(&encoded.headers);
        format = (i32::from(channels), sample_rate as i32);
        meta["audio"] = json!({"sampleRate": sample_rate, "channels": channels});
        let audio_ms =
            (samples.len() / usize::from(channels)) as f64 * 1000. / f64::from(sample_rate);
        duration_ms = duration_ms.max(audio_ms);
        let decoded = vorbis::decode(
            &encoded.headers,
            encoded.packets.iter().map(|p| p.data.as_slice()),
            None,
            usize::MAX,
        )?;
        let padding = (decoded.samples.len() / usize::from(channels))
            .saturating_sub(samples.len() / usize::from(channels));
        let last = encoded.packets.len().saturating_sub(1);
        let mut start = 0;
        for (i, packet) in encoded.packets.into_iter().enumerate() {
            audio_packets.push_back(Packet {
                data: packet.data,
                timestamp_ns: (start as f64 * 1e9 / f64::from(sample_rate)).round() as u64,
                key: true,
                audio: true,
                discard_padding_ns: if i == last {
                    (padding as f64 * 1e9 / f64::from(sample_rate)).round() as i64
                } else {
                    0
                },
            });
            start = packet.granule.max(start);
        }
    }
    OutputWriter::new()?.file(
        "video".into(),
        None,
        "video",
        "video/webm",
        meta.as_object().unwrap().clone(),
        |writer| {
            let mut muxer = Muxer::new(writer, (width, height, fps), format, &private)?;
            let size = encode_video(&frames, fps, progress, &mut |packet| {
                while audio_packets
                    .front()
                    .is_some_and(|audio| audio.timestamp_ns < packet.timestamp_ns)
                {
                    muxer.add(audio_packets.pop_front().unwrap())?;
                }
                muxer.add(packet)
            })?;
            if size != (width, height) {
                return Err(Error::internal("frame size differs from the PNG header"));
            }
            for packet in audio_packets {
                muxer.add(packet)?;
            }
            muxer.finish(duration_ms)
        },
    )
}

unsafe extern "C" fn write_to<W: Write + Seek>(
    context: *mut std::ffi::c_void,
    data: *const u8,
    size: usize,
) -> i32 {
    let writer = unsafe { &mut *(context as *mut W) };
    let data = unsafe { std::slice::from_raw_parts(data, size) };
    if writer.write_all(data).is_ok() {
        0
    } else {
        -1
    }
}

unsafe extern "C" fn seek_to<W: Write + Seek>(
    context: *mut std::ffi::c_void,
    position: u64,
) -> i32 {
    let writer = unsafe { &mut *(context as *mut W) };
    if writer.seek(SeekFrom::Start(position)).is_ok() {
        0
    } else {
        -1
    }
}

struct Muxer<'w, W: Write + Seek> {
    raw: Owned<ffi::Muxer>,
    writer: *mut W,
    _writer: std::marker::PhantomData<&'w mut W>,
}

impl<'w, W: Write + Seek> Muxer<'w, W> {
    fn new(
        writer: &'w mut W,
        (width, height, fps): (u32, u32, f64),
        (channels, sample_rate): (i32, i32),
        private: &[u8],
    ) -> Result<Self, Error> {
        let writer = writer as *mut W;
        let context = writer as *mut std::ffi::c_void;
        let raw = unsafe {
            ffi::ggen_webm_muxer_new(
                write_to::<W>,
                seek_to::<W>,
                context,
                width as i32,
                height as i32,
                (1e9 / fps).round() as u64,
                channels,
                sample_rate,
                private.as_ptr(),
                private.len(),
            )
        };
        if raw.is_null() {
            return Err(Error::internal("WebM muxer failed to start"));
        }
        Ok(Self {
            raw: Owned(raw, ffi::ggen_webm_muxer_free),
            writer,
            _writer: std::marker::PhantomData,
        })
    }

    fn add(&mut self, packet: Packet) -> Result<(), Error> {
        let added = unsafe {
            ffi::ggen_webm_muxer_add(
                self.raw.0,
                packet.audio.into(),
                packet.data.as_ptr(),
                packet.data.len(),
                packet.timestamp_ns,
                packet.key.into(),
                packet.discard_padding_ns,
            )
        };
        if added != 0 {
            return Err(Error::internal("WebM muxing failed"));
        }
        Ok(())
    }

    fn finish(self, duration_ms: f64) -> Result<(), Error> {
        if unsafe { ffi::ggen_webm_muxer_finish(self.raw.0, duration_ms) } != 0 {
            return Err(Error::internal("WebM muxing failed"));
        }
        drop(self.raw);
        unsafe { &mut *self.writer }.flush()?;
        Ok(())
    }
}

const DECODED_LIMIT: u64 = 4 << 30;

pub struct Decoded {
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub frames: usize,
    pub audio: Option<vorbis::Decoded>,
}

pub fn decode<R: Read + Seek>(
    reader: R,
    frame: impl FnMut(u32, u32, Vec<u8>) -> Result<(), Error>,
) -> Result<Decoded, Error> {
    decode_within(reader, DECODED_LIMIT, frame)
}

unsafe extern "C" fn read_at<R: Read + Seek>(
    context: *mut std::ffi::c_void,
    position: u64,
    size: usize,
    buffer: *mut u8,
) -> i32 {
    let reader = unsafe { &mut *(context as *mut R) };
    let buffer = unsafe { std::slice::from_raw_parts_mut(buffer, size) };
    match reader
        .seek(SeekFrom::Start(position))
        .and_then(|_| reader.read_exact(buffer))
    {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

fn decode_within<R: Read + Seek>(
    mut reader: R,
    limit: u64,
    mut frame: impl FnMut(u32, u32, Vec<u8>) -> Result<(), Error>,
) -> Result<Decoded, Error> {
    let invalid = || Error::invalid("invalid WebM file");
    let length = reader.seek(SeekFrom::End(0))?;
    let mut info = unsafe { MaybeUninit::<ffi::Info>::zeroed().assume_init() };
    let mut raw = std::ptr::null_mut();
    let context = &mut reader as *mut R as *mut std::ffi::c_void;
    match unsafe { ffi::ggen_webm_demuxer_new(read_at::<R>, context, length, &mut info, &mut raw) }
    {
        0 => {}
        ffi::NO_VIDEO => return Err(Error::invalid("WebM file has no video track")),
        ffi::VIDEO_CODEC => return Err(Error::invalid("WebM video must be VP8 or VP9")),
        ffi::AUDIO_CODEC => return Err(Error::invalid("WebM audio must be Vorbis")),
        _ => return Err(invalid()),
    }
    let demuxer = Owned(raw, ffi::ggen_webm_demuxer_free);
    let decoder = unsafe { ffi::ggen_vpx_decoder_new(info.vp9, THREADS) };
    if decoder.is_null() {
        return Err(Error::internal("VPX decoder failed to start"));
    }
    let decoder = Owned(decoder, ffi::ggen_vpx_decoder_free);
    let mut size = None;
    let mut count = 0;
    let mut times = (i64::MAX, i64::MIN);
    let mut audio = Vec::new();
    let mut audio_start = None;
    let mut audio_padding_ns = 0;
    let mut decoded_bytes = 0u64;
    let mut timestamps = Vec::new();
    loop {
        let (mut is_audio, mut data, mut len, mut timestamp, mut key, mut padding) =
            (0, std::ptr::null(), 0, 0, 0, 0);
        let status = unsafe {
            ffi::ggen_webm_demuxer_next(
                demuxer.0,
                &mut is_audio,
                &mut data,
                &mut len,
                &mut timestamp,
                &mut key,
                &mut padding,
            )
        };
        match status {
            0 => break,
            1 => {}
            ffi::NO_MEMORY => return Err(Error::internal("WebM frame does not fit in memory")),
            _ => return Err(invalid()),
        }
        let data = unsafe { frame_data(data, len) };
        if is_audio != 0 {
            audio.push(data.to_vec());
            audio_start.get_or_insert(timestamp);
            audio_padding_ns = padding.max(0);
            continue;
        }
        if unsafe { ffi::ggen_vpx_decode(decoder.0, data.as_ptr(), data.len()) } != 0 {
            return Err(Error::invalid("WebM video cannot be decoded"));
        }
        let mut image = unsafe { MaybeUninit::<ffi::Image>::zeroed().assume_init() };
        while unsafe { ffi::ggen_vpx_frame(decoder.0, &mut image) } == 1 {
            if image.supported == 0 {
                return Err(Error::invalid("WebM video must be 8-bit YUV"));
            }
            let dimensions = (image.width, image.height);
            if *size.get_or_insert(dimensions) != dimensions {
                return Err(Error::invalid("inconsistent frame dimensions"));
            }
            decoded_bytes += u64::from(image.width) * u64::from(image.height) * 3;
            if decoded_bytes > limit {
                return Err(Error::invalid("decoded video exceeds the 4 GiB limit"));
            }
            frame(image.width, image.height, image_to_rgb(&image))?;
            count += 1;
            times = (times.0.min(timestamp), times.1.max(timestamp));
            timestamps.push(timestamp);
        }
    }
    let (width, height) = size.ok_or_else(|| Error::invalid("WebM file has no frames"))?;
    let fps = if info.default_duration_ns > 0 {
        1e9 / info.default_duration_ns as f64
    } else if count > 1 && times.1 > times.0 {
        (count - 1) as f64 * 1e9 / (times.1 - times.0) as f64
    } else {
        return Err(Error::invalid("WebM file has no frame rate"));
    };
    let interval = 1e9 / fps;
    if timestamps.iter().enumerate().any(|(i, &timestamp)| {
        ((timestamp - times.0) as f64 - i as f64 * interval).abs() > interval / 4.
    }) {
        return Err(Error::invalid("WebM video must have a constant frame rate"));
    }
    let fps = (fps * 1000.).round() / 1000.;
    let audio = if info.audio != 0 {
        let private = if info.audio_private.is_null() {
            &[][..]
        } else {
            unsafe { std::slice::from_raw_parts(info.audio_private, info.audio_private_size) }
        };
        let headers = xiph_unlace(private)
            .filter(|h| h.len() == 3)
            .ok_or_else(invalid)?;
        let max_samples = ((limit - decoded_bytes) / 4) as usize;
        let mut decoded =
            vorbis::decode(&headers, audio.iter().map(Vec::as_slice), None, max_samples)?;
        let channels = usize::from(decoded.channels);
        let padding = (audio_padding_ns as f64 * f64::from(decoded.sample_rate) / 1e9).round()
            as usize
            * channels;
        decoded
            .samples
            .truncate(decoded.samples.len().saturating_sub(padding));
        let offset = audio_start.unwrap_or(times.0) - times.0;
        if offset as f64 > count as f64 * 1e9 / fps {
            return Err(Error::invalid("WebM audio starts after the video ends"));
        }
        let silence = (offset.max(0) as f64 * f64::from(decoded.sample_rate) / 1e9) as usize
            * usize::from(decoded.channels);
        if decoded.samples.len() + silence > max_samples {
            return Err(Error::invalid("decoded audio exceeds the 4 GiB limit"));
        }
        let shift = (offset.unsigned_abs() as f64 * f64::from(decoded.sample_rate) / 1e9).round()
            as usize
            * channels;
        if offset > 0 {
            decoded.samples.splice(0..0, std::iter::repeat_n(0., shift));
        } else {
            decoded.samples.drain(..shift.min(decoded.samples.len()));
        }
        (!decoded.samples.is_empty()).then_some(decoded)
    } else {
        None
    };
    Ok(Decoded {
        width,
        height,
        fps,
        frames: count,
        audio,
    })
}

/// # Safety
///
/// `data` points to `len` readable bytes that outlive `'a`, or `len` is 0.
unsafe fn frame_data<'a>(data: *const u8, len: usize) -> &'a [u8] {
    if len == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(data, len) }
    }
}

#[cfg(test)]
mod tests;

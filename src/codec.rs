pub mod vorbis;
pub mod webm;

use crate::error::Error;
use std::{io, path::Path};

fn unreadable(error: impl ToString) -> Error {
    Error::invalid(error.to_string())
}

pub fn read_png(path: &Path) -> Result<(u32, u32, Vec<u8>), Error> {
    let file = std::fs::File::open(path).map_err(unreadable)?;
    decode_png(io::BufReader::new(file))
}

pub fn decode_png(reader: impl io::BufRead + io::Seek) -> Result<(u32, u32, Vec<u8>), Error> {
    let mut decoder = png::Decoder::new(reader);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(unreadable)?;
    let size = reader
        .output_buffer_size()
        .ok_or_else(|| Error::invalid("image dimensions overflow"))?;
    if size > png::Limits::default().bytes {
        return Err(Error::invalid("PNG exceeds decoder memory limit"));
    }
    let mut bytes = vec![0; size];
    let info = reader.next_frame(&mut bytes).map_err(unreadable)?;
    bytes.truncate(info.buffer_size());
    if info.color_type == png::ColorType::Rgb {
        return Ok((info.width, info.height, bytes));
    }
    let channels = info.color_type.samples();
    let mut rgb = Vec::with_capacity(bytes.len() / channels * 3);
    for pixel in bytes.chunks_exact(channels) {
        match info.color_type {
            png::ColorType::Rgba => rgb.extend_from_slice(&pixel[..3]),
            png::ColorType::Grayscale | png::ColorType::GrayscaleAlpha => {
                rgb.extend_from_slice(&[pixel[0]; 3])
            }
            _ => return Err(Error::invalid("unsupported PNG color type")),
        }
    }
    Ok((info.width, info.height, rgb))
}

pub fn write_png(
    file: impl io::Write,
    width: u32,
    height: u32,
    pixels: &[u8],
) -> Result<(), Error> {
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    encoder
        .write_header()
        .and_then(|mut writer| {
            writer.write_image_data(pixels)?;
            writer.finish()
        })
        .map_err(|e| Error::internal(e.to_string()))
}

pub fn read_wav(path: &Path) -> Result<(u16, u32, Vec<f32>), Error> {
    let mut reader = hound::WavReader::open(path).map_err(unreadable)?;
    let spec = reader.spec();
    if spec.channels == 0 || spec.sample_rate == 0 || spec.bits_per_sample == 0 {
        return Err(Error::invalid("invalid WAV format"));
    }
    let samples: Result<Vec<f32>, _> = match spec.sample_format {
        hound::SampleFormat::Float => reader.samples::<f32>().collect(),
        hound::SampleFormat::Int => {
            let scale = 2_f32.powi(i32::from(spec.bits_per_sample) - 1);
            reader
                .samples::<i32>()
                .map(|v| v.map(|n| n as f32 / scale))
                .collect()
        }
    };
    let samples = samples.map_err(unreadable)?;
    if samples.is_empty()
        || samples.len() % usize::from(spec.channels) != 0
        || !samples.iter().all(|s| s.is_finite())
    {
        return Err(Error::invalid("invalid WAV sample data"));
    }
    Ok((spec.channels, spec.sample_rate, samples))
}

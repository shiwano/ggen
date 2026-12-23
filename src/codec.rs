pub mod resize;
pub mod vorbis;
pub mod webm;

use crate::error::Error;
use std::{io, path::Path};

fn unreadable(error: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error)
}

pub fn read_png(path: &Path) -> io::Result<(u32, u32, Vec<u8>)> {
    decode_png(io::BufReader::new(std::fs::File::open(path)?))
}

pub fn read_png_with_alpha(path: &Path) -> io::Result<(u32, u32, u8, Vec<u8>)> {
    decode(io::BufReader::new(std::fs::File::open(path)?), true)
}

pub fn decode_png(reader: impl io::BufRead + io::Seek) -> io::Result<(u32, u32, Vec<u8>)> {
    let (width, height, _, pixels) = decode(reader, false)?;
    Ok((width, height, pixels))
}

/// One 8-bit channel per pixel: gray, or the largest of the color channels.
pub fn read_png_gray(path: &Path) -> io::Result<(u32, u32, Vec<u8>)> {
    let (width, height, pixels) = read_png(path)?;
    let gray = pixels
        .as_chunks::<3>()
        .0
        .iter()
        .map(|&[r, g, b]| r.max(g).max(b))
        .collect();
    Ok((width, height, gray))
}

fn decode(reader: impl io::BufRead + io::Seek, alpha: bool) -> io::Result<(u32, u32, u8, Vec<u8>)> {
    let mut decoder = png::Decoder::new(reader);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(unreadable)?;
    let size = reader
        .output_buffer_size()
        .ok_or_else(|| unreadable("image dimensions overflow"))?;
    if size > png::Limits::default().bytes {
        return Err(unreadable("PNG exceeds decoder memory limit"));
    }
    let mut bytes = vec![0; size];
    let info = reader.next_frame(&mut bytes).map_err(unreadable)?;
    bytes.truncate(info.buffer_size());
    let channels = if alpha && info.color_type.samples() % 2 == 0 {
        4
    } else {
        3
    };
    if info.color_type.samples() == channels {
        return Ok((info.width, info.height, channels as u8, bytes));
    }
    let samples = info.color_type.samples();
    let mut pixels = Vec::with_capacity(bytes.len() / samples * channels);
    for pixel in bytes.chunks_exact(samples) {
        match info.color_type {
            png::ColorType::Rgba => pixels.extend_from_slice(&pixel[..3]),
            png::ColorType::Grayscale => pixels.extend_from_slice(&[pixel[0]; 3]),
            png::ColorType::GrayscaleAlpha => {
                pixels.extend_from_slice(&[pixel[0]; 3]);
                if channels == 4 {
                    pixels.push(pixel[1]);
                }
            }
            _ => return Err(unreadable("unsupported PNG color type")),
        }
    }
    Ok((info.width, info.height, channels as u8, pixels))
}

pub fn write_png(
    file: impl io::Write,
    width: u32,
    height: u32,
    pixels: &[u8],
) -> Result<(), Error> {
    encode_png(
        file,
        width,
        height,
        png::ColorType::Rgb,
        png::Compression::Balanced,
        pixels,
    )
}

/// `write_png` for a file only ggen reads: many times faster, and slightly larger.
pub fn write_temporary_png(
    file: impl io::Write,
    width: u32,
    height: u32,
    pixels: &[u8],
) -> Result<(), Error> {
    encode_png(
        file,
        width,
        height,
        png::ColorType::Rgb,
        png::Compression::Fast,
        pixels,
    )
}

pub fn write_gray_png(
    file: impl io::Write,
    width: u32,
    height: u32,
    pixels: &[u8],
) -> Result<(), Error> {
    encode_png(
        file,
        width,
        height,
        png::ColorType::Grayscale,
        png::Compression::Balanced,
        pixels,
    )
}

pub fn write_rgba_png(
    file: impl io::Write,
    width: u32,
    height: u32,
    pixels: &[u8],
) -> Result<(), Error> {
    encode_png(
        file,
        width,
        height,
        png::ColorType::Rgba,
        png::Compression::Balanced,
        pixels,
    )
}

fn encode_png(
    file: impl io::Write,
    width: u32,
    height: u32,
    color: png::ColorType,
    compression: png::Compression,
    pixels: &[u8],
) -> Result<(), Error> {
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(color);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(compression);
    encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    encoder
        .write_header()
        .and_then(|mut writer| {
            writer.write_image_data(pixels)?;
            writer.finish()
        })
        .map_err(|e| Error::internal(e.to_string()))
}

pub fn read_wav(path: &Path) -> io::Result<(u16, u32, Vec<f32>)> {
    let mut reader = hound::WavReader::open(path).map_err(unreadable)?;
    let spec = reader.spec();
    if spec.channels == 0 || spec.sample_rate == 0 || spec.bits_per_sample == 0 {
        return Err(unreadable("invalid WAV format"));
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
        return Err(unreadable("invalid WAV sample data"));
    }
    Ok((spec.channels, spec.sample_rate, samples))
}

pub fn resample(channels: u16, from: u32, to: u32, samples: Vec<f32>) -> Result<Vec<f32>, Error> {
    use rubato::{
        Async, FixedAsync, Resampler, SincInterpolationParameters, WindowFunction,
        audioadapter_buffers::direct::InterleavedSlice,
    };
    if from == to {
        return Ok(samples);
    }
    let channels = usize::from(channels);
    let frames = samples.len() / channels;
    let input = InterleavedSlice::new(&samples, channels, frames)
        .map_err(|e| Error::internal(e.to_string()))?;
    let parameters = SincInterpolationParameters::new(256, WindowFunction::BlackmanHarris2);
    let ratio = f64::from(to) / f64::from(from);
    Ok(
        Async::<f32>::new_sinc(ratio, 1., &parameters, 1024, channels, FixedAsync::Input)
            .map_err(|e| Error::internal(e.to_string()))?
            .process_all(&input, frames, None)
            .map_err(|e| Error::internal(e.to_string()))?
            .take_data(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alpha_is_kept_only_when_asked_and_present() {
        let dir = tempfile::tempdir().unwrap();
        let rgba = dir.path().join("rgba.png");
        let rgb = dir.path().join("rgb.png");
        write_rgba_png(
            std::fs::File::create(&rgba).unwrap(),
            2,
            1,
            &[1, 2, 3, 0, 4, 5, 6, 255],
        )
        .unwrap();
        write_png(
            std::fs::File::create(&rgb).unwrap(),
            2,
            1,
            &[1, 2, 3, 4, 5, 6],
        )
        .unwrap();
        assert_eq!(
            read_png_with_alpha(&rgba).unwrap(),
            (2, 1, 4, vec![1, 2, 3, 0, 4, 5, 6, 255])
        );
        assert_eq!(read_png(&rgba).unwrap(), (2, 1, vec![1, 2, 3, 4, 5, 6]));
        assert_eq!(
            read_png_with_alpha(&rgb).unwrap(),
            (2, 1, 3, vec![1, 2, 3, 4, 5, 6])
        );
    }
}

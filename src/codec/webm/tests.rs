use super::*;
use crate::output::{OutputWriter, pcm_wav};

fn frame_png(width: u32, height: u32, shade: u8) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header().unwrap();
    let rgb: Vec<u8> = (0..width * height)
        .flat_map(|i| {
            let x = (i % width) as u8;
            [shade, x.wrapping_mul(3), 200 - shade / 2]
        })
        .collect();
    writer.write_image_data(&rgb).unwrap();
    drop(writer);
    bytes
}

fn artifacts(count: usize, audio: bool) -> Vec<Artifact> {
    let mut out = OutputWriter::new().unwrap();
    let mut files: Vec<Artifact> = (0..count)
        .map(|i| {
            let png = frame_png(66, 34, (i * 20) as u8);
            out.image_item("frames", i, |f| f.write_all(&png)).unwrap()
        })
        .collect();
    if audio {
        let samples: Vec<f32> = (0..48000)
            .flat_map(|i| {
                let v = (i as f32 * 0.03).sin() * 0.4;
                [v, -v]
            })
            .collect();
        files.push(pcm_wav(&mut out, 2, 48000, &samples).unwrap());
    }
    files
}

fn bytes(artifact: &Artifact) -> Vec<u8> {
    let mut bytes = Vec::new();
    artifact.reader().unwrap().read_to_end(&mut bytes).unwrap();
    bytes
}

#[test]
fn encoded_video_is_deterministic_and_decodes_with_its_audio() {
    let mut stages = Vec::new();
    let video = encode(
        artifacts(12, true),
        &json!(12),
        &mut |stage, done, total| {
            stages.push((stage.to_owned(), done, total));
            true
        },
    )
    .unwrap();
    assert_eq!(stages.last().unwrap(), &("encode".to_owned(), 12, 12));
    assert_eq!((video.kind, video.media_type), ("video", "video/webm"));
    assert_eq!(
        serde_json::Value::Object(video.meta.clone()),
        json!({"count": 12, "width": 66, "height": 34, "fps": 12,
            "audio": {"sampleRate": 48000, "channels": 2}})
    );
    let again = encode(artifacts(12, true), &json!(12), &mut |_, _, _| true).unwrap();
    assert_eq!(video.sha256, again.sha256);
    let webm = bytes(&video);
    assert_eq!(webm[..4], [0x1a, 0x45, 0xdf, 0xa3]);

    let originals: Vec<_> = (0..12)
        .map(|i| {
            crate::codec::decode_png(Cursor::new(frame_png(66, 34, (i * 20) as u8)))
                .unwrap()
                .2
        })
        .collect();
    let mut frames = Vec::new();
    let decoded = decode(Cursor::new(&webm), |width, height, rgb| {
        assert_eq!((width, height), (66, 34));
        frames.push(rgb);
        Ok(())
    })
    .unwrap();
    assert_eq!(
        (decoded.width, decoded.height, decoded.frames),
        (66, 34, 12)
    );
    assert_eq!(decoded.fps, 12.0);
    for (frame, original) in frames.iter().zip(&originals) {
        let error: f64 = frame
            .iter()
            .zip(original)
            .map(|(a, b)| f64::from(a.abs_diff(*b)))
            .sum::<f64>()
            / frame.len() as f64;
        assert!(error < 6.0, "{error}");
    }
    let audio = decoded.audio.unwrap();
    assert_eq!((audio.channels, audio.sample_rate), (2, 48000));
    assert!(
        (48000..50000).contains(&(audio.samples.len() / 2)),
        "{}",
        audio.samples.len()
    );
}

#[test]
fn video_without_audio_and_with_fractional_fps() {
    let video = encode(artifacts(3, false), &json!(29.97), &mut |_, _, _| true).unwrap();
    assert!(video.meta.get("audio").is_none());
    let decoded = decode(Cursor::new(bytes(&video)), |_, _, _| Ok(())).unwrap();
    assert_eq!(decoded.frames, 3);
    assert_eq!(decoded.fps, 29.97);
    assert!(decoded.audio.is_none());
}

#[test]
fn keyframes_are_at_most_a_second_apart() {
    let (_, _, packets) = video_packets(&artifacts(40, false));
    let keys: Vec<usize> = (0..packets.len()).filter(|&i| packets[i].key).collect();
    assert_eq!(keys[0], 0);
    assert!(keys.windows(2).all(|w| w[1] - w[0] <= 12), "{keys:?}");
    assert!(packets.len() - keys.last().unwrap() <= 12, "{keys:?}");
}

#[test]
fn cancelled_encoding_stops() {
    let error = encode(artifacts(3, false), &json!(24), &mut |_, done, _| done < 1)
        .err()
        .unwrap();
    assert_eq!(error.code, crate::error::Code::Cancelled);
}

#[test]
fn rejects_what_it_cannot_decode() {
    let error = decode(Cursor::new(b"not a webm"), |_, _, _| Ok(()))
        .err()
        .unwrap();
    assert_eq!(error.code, crate::error::Code::InputInvalid);
    let video = encode(artifacts(2, false), &json!(24), &mut |_, _, _| true).unwrap();
    let mut webm = bytes(&video);
    let at = webm.windows(5).position(|w| w == b"V_VP8").unwrap();
    webm[at..at + 5].copy_from_slice(b"V_AV1");
    let error = decode(Cursor::new(&webm), |_, _, _| Ok(())).err().unwrap();
    assert_eq!(error.message, "WebM video must be VP8 or VP9");
}

#[test]
fn audio_keeps_its_offset_from_the_first_frame() {
    assert!(delayed_audio(250_000_000).is_ok());
    let error = delayed_audio(1_000_000_000_000).err().unwrap();
    assert_eq!(error.message, "WebM audio starts after the video ends");
}

fn delayed_audio(delay_ns: u64) -> Result<(), Error> {
    let frames = artifacts(6, false);
    let (width, height, mut packets) = video_packets(&frames);
    let samples: Vec<f32> = (0..24000)
        .map(|i| ((i as f32) * 0.05).sin() * 0.5)
        .collect();
    let encoded = vorbis::encode(1, 24000, &samples).unwrap();
    let mut start = 0;
    for packet in encoded.packets {
        packets.push(Packet {
            data: packet.data,
            timestamp_ns: start * 1_000_000_000 / 24000 + delay_ns,
            key: true,
            audio: true,
            discard_padding_ns: 0,
        });
        start = packet.granule.max(start as i64) as u64;
    }
    let mut webm = Cursor::new(Vec::new());
    mux(
        &mut webm,
        (width, height, 12.0, 500.),
        packets,
        (1, 24000),
        &xiph_lace(&encoded.headers),
    )
    .unwrap();
    webm.set_position(0);
    let audio = decode(webm, |_, _, _| Ok(()))?.audio.unwrap();
    let silence = audio.samples.iter().take_while(|s| **s == 0.).count();
    assert!((5990..=6000).contains(&silence), "{silence}");
    assert!(
        audio.samples.len() >= 24000 + 6000,
        "{}",
        audio.samples.len()
    );
    Ok(())
}

#[test]
fn decoding_stops_at_the_limit() {
    let webm = bytes(&encode(artifacts(6, true), &json!(12), &mut |_, _, _| true).unwrap());
    let decoded = decode(Cursor::new(&webm), |_, _, _| Ok(())).unwrap();
    let video = u64::from(decoded.width * decoded.height * 3) * decoded.frames as u64;
    let error = decode_within(Cursor::new(&webm), video - 1, |_, _, _| Ok(()))
        .err()
        .unwrap();
    assert_eq!(error.message, "decoded video exceeds the 4 GiB limit");
    let error = decode_within(Cursor::new(&webm), video + 4, |_, _, _| Ok(()))
        .err()
        .unwrap();
    assert_eq!(error.message, "decoded audio exceeds the 4 GiB limit");
}

#[test]
fn variable_frame_rates_are_rejected() {
    let frames = artifacts(4, false);
    let (width, height, mut packets) = video_packets(&frames);
    packets[2].timestamp_ns += 40_000_000;
    packets[3].timestamp_ns += 40_000_000;
    let mut webm = Cursor::new(Vec::new());
    mux(&mut webm, (width, height, 12.0, 400.), packets, (0, 0), &[]).unwrap();
    webm.set_position(0);
    let error = decode(webm, |_, _, _| Ok(())).err().unwrap();
    assert_eq!(error.message, "WebM video must have a constant frame rate");
}

#[test]
fn audio_keeps_its_length_through_a_round_trip() {
    let webm = bytes(&encode(artifacts(6, true), &json!(12), &mut |_, _, _| true).unwrap());
    let audio = decode(Cursor::new(&webm), |_, _, _| Ok(()))
        .unwrap()
        .audio
        .unwrap();
    assert_eq!(audio.samples.len(), 48000 * 2);
}

fn video_packets(frames: &[Artifact]) -> (u32, u32, Vec<Packet>) {
    let mut packets = Vec::new();
    let (width, height) = encode_video(frames, 12.0, &mut |_, _, _| true, &mut |packet| {
        packets.push(packet);
        Ok(())
    })
    .unwrap();
    (width, height, packets)
}

fn mux(
    writer: &mut Cursor<Vec<u8>>,
    (width, height, fps, duration_ms): (u32, u32, f64, f64),
    mut packets: Vec<Packet>,
    format: (i32, i32),
    private: &[u8],
) -> Result<(), Error> {
    packets.sort_by_key(|p| (p.timestamp_ns, p.audio));
    let mut muxer = Muxer::new(writer, (width, height, fps), format, private)?;
    for packet in packets {
        muxer.add(packet)?;
    }
    muxer.finish(duration_ms)
}

#[test]
fn an_empty_frame_from_the_demuxer_needs_no_data() {
    assert!(unsafe { frame_data(std::ptr::null(), 0) }.is_empty());
}

#[test]
fn empty_frames_are_rejected() {
    for audio in [false, true] {
        let error = decode(Cursor::new(with_empty_frame(audio)), |_, _, _| Ok(()))
            .err()
            .unwrap();
        assert_eq!(error.code, crate::error::Code::InputInvalid);
        assert_eq!(error.message, "invalid WebM file");
    }
}

fn with_empty_frame(audio: bool) -> Vec<u8> {
    const MARKER: [u8; 2] = [0xab, 0xcd];
    let frames = artifacts(4, false);
    let (width, height, mut packets) = video_packets(&frames);
    let samples: Vec<f32> = (0..12000)
        .map(|i| ((i as f32) * 0.05).sin() * 0.5)
        .collect();
    let encoded = vorbis::encode(1, 24000, &samples).unwrap();
    for (i, packet) in encoded.packets.into_iter().enumerate() {
        packets.push(Packet {
            data: packet.data,
            timestamp_ns: i as u64,
            key: true,
            audio: true,
            discard_padding_ns: 0,
        });
    }
    packets.push(Packet {
        data: MARKER.to_vec(),
        timestamp_ns: 4_000_000_000 / 12,
        key: true,
        audio,
        discard_padding_ns: 0,
    });
    let mut webm = Cursor::new(Vec::new());
    mux(
        &mut webm,
        (width, height, 12.0, 400.),
        packets,
        (1, 24000),
        &xiph_lace(&encoded.headers),
    )
    .unwrap();
    let mut webm = webm.into_inner();
    let at = webm
        .windows(8)
        .position(|w| w[..2] == [0xa3, 0x86] && w[6..] == MARKER)
        .unwrap();
    webm[at + 1] = 0x84;
    webm[at + 6..at + 8].copy_from_slice(&[0xec, 0x80]);
    webm
}

use crate::error::Error;
use aotuv_lancer_vorbis_sys::*;
use ogg_next_sys::*;
use std::{
    io::{self, Write},
    mem::MaybeUninit,
};

const QUALITY: f32 = 0.5;
const CHUNK: usize = 4096;
const SERIAL: i32 = 1;

pub struct Packet {
    pub data: Vec<u8>,
    pub granule: i64,
}

pub struct Encoded {
    pub headers: [Vec<u8>; 3],
    pub packets: Vec<Packet>,
    /// The frames `packets` decode to, which end after the encoded ones.
    pub decoded_frames: usize,
}

unsafe fn bytes(packet: &ogg_packet) -> Vec<u8> {
    unsafe { crate::raw::slice(packet.packet, packet.bytes as usize).to_vec() }
}

pub fn supports(channels: u16, sample_rate: u32) -> bool {
    #[allow(clippy::unnecessary_fallible_conversions)]
    let Some(rate) = std::ffi::c_long::try_from(sample_rate).ok() else {
        return false;
    };
    unsafe {
        let mut info = MaybeUninit::<vorbis_info>::zeroed().assume_init();
        vorbis_info_init(&mut info);
        let supported = vorbis_encode_init_vbr(&mut info, channels.into(), rate, QUALITY) == 0;
        vorbis_info_clear(&mut info);
        supported
    }
}

pub fn encode(channels: u16, sample_rate: u32, samples: &[f32]) -> Result<Encoded, Error> {
    let channels_usize = usize::from(channels);
    #[allow(clippy::unnecessary_fallible_conversions)]
    let rate = std::ffi::c_long::try_from(sample_rate)
        .map_err(|_| Error::internal(format!("Vorbis cannot encode {sample_rate} Hz")))?;
    unsafe {
        let mut info = MaybeUninit::<vorbis_info>::zeroed().assume_init();
        let mut comment = MaybeUninit::<vorbis_comment>::zeroed().assume_init();
        let mut dsp = MaybeUninit::<vorbis_dsp_state>::zeroed().assume_init();
        let mut block = MaybeUninit::<vorbis_block>::zeroed().assume_init();
        vorbis_info_init(&mut info);
        if vorbis_encode_init_vbr(&mut info, channels.into(), rate, QUALITY) != 0 {
            vorbis_info_clear(&mut info);
            return Err(Error::internal(format!(
                "Vorbis cannot encode {channels} channels at {sample_rate} Hz"
            )));
        }
        vorbis_comment_init(&mut comment);
        vorbis_analysis_init(&mut dsp, &mut info);
        vorbis_block_init(&mut dsp, &mut block);
        let mut header = [MaybeUninit::<ogg_packet>::zeroed().assume_init(); 3];
        let [id, comments, code] = &mut header;
        vorbis_analysis_headerout(&mut dsp, &mut comment, id, comments, code);
        let headers = header.map(|packet| bytes(&packet));
        let mut packets = Vec::new();
        let mut block_sizes = Vec::new();
        let mut drain = |dsp: &mut vorbis_dsp_state, block: &mut vorbis_block| {
            let mut packet = MaybeUninit::<ogg_packet>::zeroed().assume_init();
            while vorbis_analysis_blockout(dsp, block) == 1 {
                vorbis_analysis(block, std::ptr::null_mut());
                vorbis_bitrate_addblock(block);
                while vorbis_bitrate_flushpacket(dsp, &mut packet) == 1 {
                    block_sizes.push(vorbis_packet_blocksize(&mut info, &mut packet) as usize);
                    packets.push(Packet {
                        data: bytes(&packet),
                        granule: packet.granulepos,
                    });
                }
            }
        };
        for frames in samples.chunks(CHUNK * channels_usize) {
            let count = frames.len() / channels_usize;
            let buffer = vorbis_analysis_buffer(&mut dsp, count as i32);
            for channel in 0..channels_usize {
                let target = crate::raw::slice_mut(*buffer.add(channel), count);
                for (i, value) in target.iter_mut().enumerate() {
                    *value = frames[i * channels_usize + channel];
                }
            }
            vorbis_analysis_wrote(&mut dsp, count as i32);
            drain(&mut dsp, &mut block);
        }
        vorbis_analysis_wrote(&mut dsp, 0);
        drain(&mut dsp, &mut block);
        vorbis_block_clear(&mut block);
        vorbis_dsp_clear(&mut dsp);
        vorbis_comment_clear(&mut comment);
        vorbis_info_clear(&mut info);
        Ok(Encoded {
            headers,
            packets,
            decoded_frames: block_sizes
                .windows(2)
                .map(|sizes| (sizes[0] + sizes[1]) / 4)
                .sum(),
        })
    }
}

pub fn write_ogg(encoded: &Encoded, out: &mut impl Write) -> io::Result<()> {
    unsafe {
        let mut stream = MaybeUninit::<ogg_stream_state>::zeroed().assume_init();
        ogg_stream_init(&mut stream, SERIAL);
        let mut page = MaybeUninit::<ogg_page>::zeroed().assume_init();
        let mut write_page = |page: &ogg_page| {
            out.write_all(crate::raw::slice(page.header, page.header_len as usize))?;
            out.write_all(crate::raw::slice(page.body, page.body_len as usize))
        };
        let mut result = Ok(());
        let count = encoded.headers.len() + encoded.packets.len();
        let packets = encoded
            .headers
            .iter()
            .map(|data| (data, 0))
            .chain(encoded.packets.iter().map(|p| (&p.data, p.granule)));
        for (number, (data, granule)) in packets.enumerate() {
            let mut packet = ogg_packet {
                packet: data.as_ptr() as *mut u8,
                bytes: data.len() as _,
                b_o_s: (number == 0).into(),
                e_o_s: (number + 1 == count).into(),
                granulepos: granule,
                packetno: number as i64,
            };
            ogg_stream_packetin(&mut stream, &mut packet);
            let flush = number + 1 == encoded.headers.len();
            while result.is_ok()
                && if flush {
                    ogg_stream_flush(&mut stream, &mut page)
                } else {
                    ogg_stream_pageout(&mut stream, &mut page)
                } != 0
            {
                result = write_page(&page);
            }
        }
        while result.is_ok() && ogg_stream_flush(&mut stream, &mut page) != 0 {
            result = write_page(&page);
        }
        ogg_stream_clear(&mut stream);
        result
    }
}

pub struct Decoded {
    pub channels: u16,
    pub sample_rate: u32,
    pub samples: Vec<f32>,
}

pub fn decode<'a>(
    headers: &[Vec<u8>],
    packets: impl IntoIterator<Item = &'a [u8]>,
    frames: Option<usize>,
    max_samples: usize,
) -> io::Result<Decoded> {
    let invalid = || super::unreadable("invalid Vorbis stream");
    let packet = |data: &[u8], number: usize| ogg_packet {
        packet: data.as_ptr() as *mut u8,
        bytes: data.len() as _,
        b_o_s: (number == 0).into(),
        e_o_s: 0,
        granulepos: -1,
        packetno: number as i64,
    };
    unsafe {
        let mut info = MaybeUninit::<vorbis_info>::zeroed().assume_init();
        let mut comment = MaybeUninit::<vorbis_comment>::zeroed().assume_init();
        vorbis_info_init(&mut info);
        vorbis_comment_init(&mut comment);
        let parsed = headers.len() == 3
            && headers.iter().enumerate().all(|(number, data)| {
                vorbis_synthesis_headerin(&mut info, &mut comment, &mut packet(data, number)) == 0
            });
        let mut dsp = MaybeUninit::<vorbis_dsp_state>::zeroed().assume_init();
        let mut block = MaybeUninit::<vorbis_block>::zeroed().assume_init();
        let ready = parsed
            && info.channels > 0
            && vorbis_synthesis_init(&mut dsp, &mut info) == 0
            && vorbis_block_init(&mut dsp, &mut block) == 0;
        let mut samples = Vec::new();
        let mut too_long = false;
        let mut corrupt = false;
        if ready {
            let channels = info.channels as usize;
            for (number, data) in packets.into_iter().enumerate() {
                if data.is_empty() {
                    continue;
                }
                if vorbis_synthesis(&mut block, &mut packet(data, number + 3)) != 0 {
                    corrupt = true;
                    break;
                }
                vorbis_synthesis_blockin(&mut dsp, &mut block);
                let mut pcm = std::ptr::null_mut();
                loop {
                    let count = vorbis_synthesis_pcmout(&mut dsp, &mut pcm);
                    if count <= 0 {
                        break;
                    }
                    if samples.len() + count as usize * channels > max_samples {
                        too_long = true;
                        break;
                    }
                    for i in 0..count as usize {
                        for channel in 0..channels {
                            samples.push(*(*pcm.add(channel)).add(i));
                        }
                    }
                    vorbis_synthesis_read(&mut dsp, count);
                }
                if too_long {
                    break;
                }
            }
            vorbis_block_clear(&mut block);
            vorbis_dsp_clear(&mut dsp);
            if let Some(frames) = frames {
                samples.truncate(frames * channels);
            }
        }
        let decoded = Decoded {
            channels: info.channels as u16,
            sample_rate: info.rate as u32,
            samples,
        };
        vorbis_comment_clear(&mut comment);
        vorbis_info_clear(&mut info);
        if too_long {
            Err(super::unreadable("decoded audio exceeds the 4 GiB limit"))
        } else if corrupt {
            Err(invalid())
        } else if ready {
            Ok(decoded)
        } else {
            Err(invalid())
        }
    }
}

#[test]
fn encoding_is_deterministic_and_decodable() {
    let samples: Vec<f32> = (0..24000)
        .flat_map(|i| {
            let value = (i as f32 * 0.05).sin() * 0.5;
            [value, -value]
        })
        .collect();
    let write = || {
        let mut bytes = Vec::new();
        write_ogg(&encode(2, 24000, &samples).unwrap(), &mut bytes).unwrap();
        bytes
    };
    let bytes = write();
    assert_eq!(bytes, write());
    assert_eq!(&bytes[..4], b"OggS");
    let encoded = encode(2, 24000, &samples).unwrap();
    assert_eq!(encoded.packets.last().unwrap().granule, 24000);
    let decoded = decode(
        &encoded.headers,
        encoded.packets.iter().map(|p| p.data.as_slice()),
        Some(24000),
        usize::MAX,
    )
    .unwrap();
    assert_eq!((decoded.channels, decoded.sample_rate), (2, 24000));
    assert_eq!(decoded.samples.len(), samples.len());
    let error: f32 = decoded
        .samples
        .iter()
        .zip(&samples)
        .map(|(a, b)| (a - b).abs())
        .sum();
    assert!(error / (samples.len() as f32) < 0.05, "{error}");
}

#[test]
fn decoded_frames_are_those_a_decoder_gives() {
    for (channels, rate, frames) in [(1, 8000, 1), (1, 24000, 700), (2, 44100, 30000)] {
        let samples: Vec<f32> = (0..frames * usize::from(channels))
            .map(|i| {
                if i % 9000 < 40 {
                    0.9
                } else {
                    (i as f32 * 0.05).sin() * 0.1
                }
            })
            .collect();
        let encoded = encode(channels, rate, &samples).unwrap();
        let packets = encoded.packets.iter().map(|p| p.data.as_slice());
        let decoded = decode(&encoded.headers, packets, None, usize::MAX).unwrap();
        assert_eq!(
            encoded.decoded_frames,
            decoded.samples.len() / usize::from(channels)
        );
        assert!(encoded.decoded_frames >= frames);
    }
}

#[test]
fn corrupt_packets_are_rejected() {
    let samples = vec![0.1f32; 4800];
    let encoded = encode(1, 24000, &samples).unwrap();
    let mut packets: Vec<Vec<u8>> = encoded.packets.into_iter().map(|p| p.data).collect();
    packets[1][0] |= 1;
    let error = decode(
        &encoded.headers,
        packets.iter().map(Vec::as_slice),
        None,
        usize::MAX,
    )
    .err()
    .unwrap();
    assert_eq!(error.to_string(), "invalid Vorbis stream");
}

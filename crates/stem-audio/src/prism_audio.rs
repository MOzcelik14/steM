//! Integration bridge connecting `steM` to **prisM. Engine** for
//! MP4/M4A/MKV audio extraction, 16-tap Hann `WindowedSinc` resampling,
//! and native AAC-LC (`.m4a`/`.mp4`) export.

use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use media_audio::{convert_audio_frame, AudioFrame, ChannelLayout, SampleFormat, SampleLayout};
use media_codecs::{AacEncoder, AacEncoderConfig, DecodedFrame, Encoder};
use media_container::{Mp4Muxer, Muxer};
use media_core::{FrameInfo, MediaError, MediaType, Metadata, Stream, StreamId, TimeBase};
use media_engine::MediaSession;

fn layout_from_channels(ch: usize) -> Result<ChannelLayout, String> {
    match ch {
        1 => Ok(ChannelLayout::Mono),
        2 => Ok(ChannelLayout::Stereo),
        6 => Ok(ChannelLayout::Surround51),
        n if n > 0 => u16::try_from(n)
            .map(ChannelLayout::Custom)
            .map_err(|_| "channel count overflow".to_owned()),
        _ => Err("audio must have at least 1 channel".to_owned()),
    }
}

fn build_planar_f32_frame(channels: &[Vec<f32>], sample_rate: u32) -> Result<AudioFrame, String> {
    let layout = layout_from_channels(channels.len())?;
    let num_samples = channels.first().map_or(0, Vec::len);
    if channels.iter().any(|c| c.len() != num_samples) {
        return Err("all audio channels must have equal sample counts".to_owned());
    }
    let tb = TimeBase::new(1, sample_rate.max(1)).map_err(|e| e.to_string())?;
    let mut frame = AudioFrame::allocate(
        sample_rate,
        layout,
        SampleFormat::F32,
        SampleLayout::Planar,
        num_samples,
        FrameInfo::new(tb),
    )
    .map_err(|e| e.to_string())?;

    for (ch_idx, src) in channels.iter().enumerate() {
        let plane = &mut frame.buffer.planes_mut()[ch_idx];
        for (dst_chunk, &sample) in plane.chunks_exact_mut(4).zip(src.iter()) {
            dst_chunk.copy_from_slice(&sample.to_le_bytes());
        }
    }
    Ok(frame)
}

fn extract_planar_f32(frame: &AudioFrame) -> Vec<Vec<f32>> {
    let ch_count = usize::from(frame.channel_layout.channels());
    let mut out = Vec::with_capacity(ch_count);
    for ch in 0..ch_count {
        let samples = frame
            .buffer
            .plane(ch)
            .map(|p| {
                p.chunks_exact(4)
                    .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                    .collect()
            })
            .unwrap_or_default();
        out.push(samples);
    }
    out
}

/// Decodes the primary audio stream from `path` (`MP4`/`M4A`/`MOV`/`MKV`/`WebM`)
/// into `(sample_rate, planar_f32_channels)` using **prisM. Engine**.
///
/// Returns `Ok(None)` when the container/codec is unsupported so `steM` can
/// fall back to Symphonia cleanly.
pub fn decode_audio_prism_planar(
    path: impl AsRef<Path>,
) -> Result<Option<(u32, Vec<Vec<f32>>)>, String> {
    let mut session = match MediaSession::open_path_builtin(path) {
        Ok(s) => s,
        Err(err) if err.is_unsupported() => return Ok(None),
        Err(err) => return Err(err.to_string()),
    };

    let Some(audio_stream) = session
        .media_info()
        .streams
        .iter()
        .find(|s| s.media_type == MediaType::Audio)
        .cloned()
    else {
        return Ok(None);
    };

    if !session.has_decoder(audio_stream.id) {
        return Ok(None);
    }

    let sample_rate = audio_stream
        .codec
        .audio
        .as_ref()
        .map_or(48_000, |a| a.sample_rate);
    let mut channels: Vec<Vec<f32>> = Vec::new();

    loop {
        match session.next_frame() {
            Ok((sid, DecodedFrame::Audio(af))) if sid == audio_stream.id => {
                let planar = if af.sample_format == SampleFormat::F32
                    && af.sample_layout == SampleLayout::Planar
                {
                    af
                } else {
                    convert_audio_frame(
                        &af,
                        af.sample_rate,
                        af.channel_layout,
                        SampleFormat::F32,
                        SampleLayout::Planar,
                    )
                    .map_err(|e| e.to_string())?
                };
                let chunk = extract_planar_f32(&planar);
                if channels.is_empty() {
                    channels = chunk;
                } else {
                    for (dst, src) in channels.iter_mut().zip(chunk.into_iter()) {
                        dst.extend_from_slice(&src);
                    }
                }
            }
            Ok(_) => {}
            Err(MediaError::EndOfStream) => break,
            Err(err) => return Err(err.to_string()),
        }
    }

    if channels.is_empty() {
        return Ok(None);
    }
    Ok(Some((sample_rate, channels)))
}

/// Resamples planar `f32` audio from `src_rate` to `dst_rate` using
/// **prisM. Engine**'s 16-tap Hann `WindowedSinc` resampler.
pub fn resample_planar_prism(
    channels: &[Vec<f32>],
    src_rate: u32,
    dst_rate: u32,
) -> Result<Vec<Vec<f32>>, String> {
    if src_rate == dst_rate {
        return Ok(channels.to_vec());
    }
    let frame = build_planar_f32_frame(channels, src_rate)?;
    let converted = convert_audio_frame(
        &frame,
        dst_rate,
        frame.channel_layout,
        SampleFormat::F32,
        SampleLayout::Planar,
    )
    .map_err(|e| e.to_string())?;
    Ok(extract_planar_f32(&converted))
}

/// Encodes planar `f32` audio as AAC-LC and writes an ISO BMFF `.m4a`/`.mp4` file at `path`.
pub fn export_aac_m4a_prism(
    path: impl AsRef<Path>,
    channels: &[Vec<f32>],
    sample_rate: u32,
) -> Result<(), String> {
    let ch_count =
        u16::try_from(channels.len()).map_err(|_| "channel count overflow".to_owned())?;
    let mut enc =
        AacEncoder::new(AacEncoderConfig::new(sample_rate, ch_count)).map_err(|e| e.to_string())?;
    let params = enc.codec_parameters();
    let tb = TimeBase::new(1, sample_rate).map_err(|e| e.to_string())?;
    let stream_id = StreamId(1);
    let stream = Stream {
        id: stream_id,
        index: 0,
        media_type: MediaType::Audio,
        codec: params,
        time_base: tb,
        duration: None,
        start_time: Some(0),
        metadata: Metadata::default(),
    };

    let file = File::create(path).map_err(|e| e.to_string())?;
    let mut muxer = Mp4Muxer::new(BufWriter::new(file));
    muxer.add_stream(&stream).map_err(|e| e.to_string())?;
    muxer.write_header().map_err(|e| e.to_string())?;

    let frame = build_planar_f32_frame(channels, sample_rate)?;
    enc.send_frame(&DecodedFrame::Audio(frame))
        .map_err(|e| e.to_string())?;
    enc.flush().map_err(|e| e.to_string())?;

    loop {
        match enc.receive_packet() {
            Ok(mut pkt) => {
                pkt.stream_id = stream_id;
                muxer.write_packet(&pkt).map_err(|e| e.to_string())?;
            }
            Err(MediaError::NeedMoreData | MediaError::EndOfStream) => break,
            Err(err) => return Err(err.to_string()),
        }
    }

    muxer.finalize().map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::{decode_audio_prism_planar, export_aac_m4a_prism, resample_planar_prism};

    #[test]
    fn prism_audio_resamples_and_roundtrips_aac_m4a() {
        let mut ch0 = Vec::with_capacity(2048);
        let mut ch1 = Vec::with_capacity(2048);
        for i in 0..2048 {
            let t = i as f32 / 44_100.0;
            let v = 0.3 * (2.0 * std::f32::consts::PI * 440.0 * t).sin();
            ch0.push(v);
            ch1.push(-v);
        }

        let resampled = resample_planar_prism(&[ch0, ch1], 44_100, 48_000).expect("resample");
        assert_eq!(resampled.len(), 2);
        assert!(resampled[0].len() > 2100);

        let m4a_path = std::env::temp_dir().join(format!("stem_prism_{}.m4a", std::process::id()));
        export_aac_m4a_prism(&m4a_path, &resampled, 48_000).expect("export m4a");

        let (rate, decoded) = decode_audio_prism_planar(&m4a_path)
            .expect("decode")
            .expect("supported m4a");
        let _ = std::fs::remove_file(&m4a_path);
        assert_eq!(rate, 48_000);
        assert_eq!(decoded.len(), 2);
        assert!(!decoded[0].is_empty());
    }
}

//! Audio resampling wrapper using rubato

use rubato::audioadapter_buffers::direct::SequentialSliceOfVecs;
use rubato::{Async, FixedAsync, PolynomialDegree, Resampler};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ResampleError {
    #[error("Resampler construction failed: {0}")]
    Init(#[from] rubato::ResamplerConstructionError),

    #[error("Resampling processing failed: {0}")]
    Process(#[from] rubato::ResampleError),

    #[error("Invalid audio buffer shape: {0}")]
    Buffer(String),
}

/// Helper to resample multi-channel audio from an input sample rate to a target sample rate.
pub fn resample_audio(
    input_channels: &[Vec<f32>],
    from_rate: u32,
    to_rate: u32,
) -> Result<Vec<Vec<f32>>, ResampleError> {
    if from_rate == to_rate || input_channels.is_empty() {
        return Ok(input_channels.to_vec());
    }

    let num_channels = input_channels.len();
    let input_len = input_channels.iter().map(Vec::len).min().unwrap_or(0);
    if input_len == 0 {
        return Ok(vec![Vec::new(); num_channels]);
    }

    let chunk_size = 1024;
    let mut resampler = Async::<f32>::new_poly(
        to_rate as f64 / from_rate as f64,
        2.0,
        PolynomialDegree::Cubic,
        chunk_size,
        num_channels,
        FixedAsync::Input,
    )?;

    let out_len = resampler.process_all_needed_output_len(input_len);
    let mut output_channels: Vec<Vec<f32>> = vec![vec![0.0_f32; out_len]; num_channels];

    let in_adapter = SequentialSliceOfVecs::new(input_channels, num_channels, input_len)
        .map_err(|e| ResampleError::Buffer(e.to_string()))?;
    let mut out_adapter =
        SequentialSliceOfVecs::new_mut(&mut output_channels, num_channels, out_len)
            .map_err(|e| ResampleError::Buffer(e.to_string()))?;

    let (_in_used, out_written) =
        resampler.process_all_into_buffer(&in_adapter, &mut out_adapter, input_len, None)?;

    for ch in &mut output_channels {
        ch.truncate(out_written);
    }

    Ok(output_channels)
}

/// Time-stretches multi-channel audio without altering pitch using WSOLA
/// (Waveform Similarity Overlap-Add) with a Hann window.
///
/// - `speed_factor > 1.0` speeds up (shortens) the audio.
/// - `speed_factor < 1.0` slows down (lengthens) the audio.
/// - Values are clamped to `0.25..=4.0`.
pub fn time_stretch_wsola(input_channels: &[Vec<f32>], speed_factor: f32) -> Vec<Vec<f32>> {
    if input_channels.is_empty() {
        return Vec::new();
    }
    let speed = if speed_factor.is_finite() {
        speed_factor.clamp(0.25, 4.0) as f64
    } else {
        1.0
    };
    if (speed - 1.0).abs() < 1e-4 {
        return input_channels.to_vec();
    }

    let num_channels = input_channels.len();
    let in_len = input_channels.iter().map(Vec::len).min().unwrap_or(0);
    let win_len: usize = 1024;
    let syn_hop: usize = win_len / 2;
    let search_radius: usize = 256;

    if in_len < win_len {
        return input_channels.to_vec();
    }

    let out_len = ((in_len as f64) / speed).round().max(win_len as f64) as usize;
    let mut output: Vec<Vec<f32>> = vec![vec![0.0_f32; out_len]; num_channels];
    let mut weight_sum: Vec<f32> = vec![0.0_f32; out_len];

    let window: Vec<f32> = (0..win_len)
        .map(|i| {
            let phase = 2.0 * std::f32::consts::PI * i as f32 / win_len as f32;
            0.5 * (1.0 - phase.cos())
        })
        .collect();

    let mut out_pos: usize = 0;
    let mut prev_chosen: usize = 0;

    while out_pos < out_len {
        let target_in = ((out_pos as f64) * speed).round() as usize;
        let max_start = in_len.saturating_sub(win_len);

        let chosen_in = if out_pos == 0 {
            0
        } else {
            // Reference tail from the previous analysis frame for waveform continuity
            let ref_start = (prev_chosen + syn_hop).min(max_start);
            let lo = target_in.saturating_sub(search_radius).min(max_start);
            let hi = (target_in + search_radius).min(max_start);

            let mut best_pos = target_in.min(max_start);
            let mut best_corr = f32::NEG_INFINITY;
            // Use channel 0 for phase alignment with a stride of 4 for fast correlation
            let ref_ch = &input_channels[0];
            let cmp_len = syn_hop.min(in_len.saturating_sub(ref_start));
            let mut cand = lo;
            while cand <= hi {
                let mut corr = 0.0_f32;
                let mut k = 0usize;
                while k < cmp_len {
                    corr += ref_ch[ref_start + k] * ref_ch[cand + k];
                    k += 4;
                }
                if corr > best_corr {
                    best_corr = corr;
                    best_pos = cand;
                }
                cand += 4;
            }
            best_pos
        };

        let copy_len = win_len.min(out_len - out_pos).min(in_len - chosen_in);
        for k in 0..copy_len {
            let w = window[k];
            weight_sum[out_pos + k] += w;
            for ch in 0..num_channels {
                output[ch][out_pos + k] += input_channels[ch][chosen_in + k] * w;
            }
        }

        prev_chosen = chosen_in;
        out_pos = out_pos.saturating_add(syn_hop);
    }

    for (k, &w) in weight_sum.iter().enumerate() {
        if w > 1e-4 {
            let inv = 1.0 / w;
            for ch in &mut output {
                let v = ch[k] * inv;
                ch[k] = if v.is_finite() { v } else { 0.0 };
            }
        }
    }

    output
}

/// Shifts pitch by `semitones` (`-12.0..=12.0`) while preserving original duration.
pub fn pitch_shift_semitones(
    input_channels: &[Vec<f32>],
    semitones: f32,
    sample_rate: u32,
) -> Result<Vec<Vec<f32>>, ResampleError> {
    if input_channels.is_empty() || sample_rate == 0 {
        return Ok(input_channels.to_vec());
    }
    let st = if semitones.is_finite() {
        semitones.clamp(-12.0, 12.0)
    } else {
        0.0
    };
    if st.abs() < 1e-4 {
        return Ok(input_channels.to_vec());
    }

    let ratio = 2.0_f64.powf(st as f64 / 12.0);
    // 1. Time-stretch by `1 / ratio` so resampling back by `ratio` restores original duration
    let stretched = time_stretch_wsola(input_channels, (1.0 / ratio) as f32);
    // 2. Resample to shift pitch by `ratio`
    let virtual_to = ((sample_rate as f64) / ratio)
        .round()
        .clamp(1_000.0, 384_000.0) as u32;
    let mut shifted = resample_audio(&stretched, sample_rate, virtual_to)?;

    let orig_len = input_channels.iter().map(Vec::len).min().unwrap_or(0);
    for ch in &mut shifted {
        ch.resize(orig_len, 0.0);
    }
    Ok(shifted)
}

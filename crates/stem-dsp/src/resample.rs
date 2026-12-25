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

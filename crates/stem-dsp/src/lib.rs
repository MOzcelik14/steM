//! Pure Digital Signal Processing algorithms for steM.
//!
//! Contains filters, dynamics processing, spatial effects, resampling,
//! TPDF dither, loudness measurement, FFT spectral analysis, and peak cache building.
//! Strictly pure DSP with zero file I/O or UI dependencies.

pub mod analysis;
pub mod biquad;
pub mod chain;
pub mod dither;
pub mod dynamics;
pub mod peaks;
pub mod resample;
pub mod restoration;
pub mod spatial;

pub use analysis::{
    analyze_full_dynamics, analyze_loudness, compute_true_peak_dbfs, DynamicsAnalysisResult,
    LoudnessResult, MasteringAssistant, MasteringReport, ReferenceComparison, SpectrogramPalette,
    SpectrumAnalyzer, TonalBalance,
};
pub use biquad::{BiquadCoeffs, BiquadFilter};
pub use chain::{
    CompressorEffect, DelayEffect, EffectChain, EqEffect, InsertEffect, LimiterEffect,
    ReverbEffect, SmoothedParam,
};
pub use dither::TpdfDither;
pub use dynamics::{Compressor, Limiter};
pub use peaks::build_peak_pyramid;
pub use resample::{pitch_shift_semitones, resample_audio, time_stretch_wsola};
pub use restoration::{
    ClickRemover, DeClipper, DeReverberator, HumRemover, NoiseProfile, SpectralGate,
    SpectralRegion, SpectralRepair,
};
pub use spatial::{Delay, Reverb, StereoProcessor, Surround51Pan};

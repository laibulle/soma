use crate::dsp_engine::DspEngine;
use crate::focus_texture::{FocusTexture, FocusTextureConfig};
use crate::noise::{NoiseKind, StereoNoiseGenerator};
use crate::pulse::{SubtlePulseConfig, SubtleRhythmicPulse};
use crate::scene::Scene;
use anyhow::{bail, Context, Result};
use std::path::Path;

pub const DEFAULT_RENDER_SAMPLE_RATE: u32 = 44_100;

#[derive(Debug, Clone, Copy)]
pub struct WavRenderOptions {
    pub sample_rate: u32,
    pub duration_secs: f64,
    pub volume: f32,
}

impl Default for WavRenderOptions {
    fn default() -> Self {
        Self {
            sample_rate: DEFAULT_RENDER_SAMPLE_RATE,
            duration_secs: 30.0,
            volume: 0.5,
        }
    }
}

pub fn render_scene_to_wav_file(
    scene: &Scene,
    output_path: impl AsRef<Path>,
    options: WavRenderOptions,
) -> Result<()> {
    let pcm = render_scene_to_i16_interleaved(scene, options)?;
    let wav = encode_wav_i16_stereo(options.sample_rate, &pcm)?;

    std::fs::write(output_path.as_ref(), wav)
        .with_context(|| format!("Failed to write WAV file: {:?}", output_path.as_ref()))
}

pub fn render_scene_to_i16_interleaved(
    scene: &Scene,
    options: WavRenderOptions,
) -> Result<Vec<i16>> {
    validate_options(options)?;

    let total_frames = (options.sample_rate as f64 * options.duration_secs).round() as usize;
    let mut engine = DspEngine::from_scene(options.sample_rate as f64, scene);
    let delta_time = 1.0 / options.sample_rate as f64;
    let mut samples = Vec::with_capacity(total_frames * 2);

    for _ in 0..total_frames {
        engine.update(delta_time);
        let (left, right) = engine.next_sample();
        samples.push(float_to_i16(left as f32 * options.volume));
        samples.push(float_to_i16(right as f32 * options.volume));
    }

    Ok(samples)
}

pub fn render_noise_to_wav_file(
    kind: NoiseKind,
    output_path: impl AsRef<Path>,
    options: WavRenderOptions,
    seed: u64,
) -> Result<()> {
    let pcm = render_noise_to_i16_interleaved(kind, options, seed)?;
    let wav = encode_wav_i16_stereo(options.sample_rate, &pcm)?;

    std::fs::write(output_path.as_ref(), wav)
        .with_context(|| format!("Failed to write WAV file: {:?}", output_path.as_ref()))
}

pub fn render_noise_to_i16_interleaved(
    kind: NoiseKind,
    options: WavRenderOptions,
    seed: u64,
) -> Result<Vec<i16>> {
    validate_options(options)?;

    let total_frames = (options.sample_rate as f64 * options.duration_secs).round() as usize;
    let mut noise = StereoNoiseGenerator::new(kind, seed);
    let mut samples = Vec::with_capacity(total_frames * 2);

    for _ in 0..total_frames {
        let (left, right) = noise.next_frame();
        samples.push(float_to_i16(left * options.volume));
        samples.push(float_to_i16(right * options.volume));
    }

    Ok(samples)
}

pub fn render_pulsed_noise_to_wav_file(
    kind: NoiseKind,
    pulse_config: SubtlePulseConfig,
    output_path: impl AsRef<Path>,
    options: WavRenderOptions,
    seed: u64,
) -> Result<()> {
    let pcm = render_pulsed_noise_to_i16_interleaved(kind, pulse_config, options, seed)?;
    let wav = encode_wav_i16_stereo(options.sample_rate, &pcm)?;

    std::fs::write(output_path.as_ref(), wav)
        .with_context(|| format!("Failed to write WAV file: {:?}", output_path.as_ref()))
}

pub fn render_pulsed_noise_to_i16_interleaved(
    kind: NoiseKind,
    pulse_config: SubtlePulseConfig,
    options: WavRenderOptions,
    seed: u64,
) -> Result<Vec<i16>> {
    validate_options(options)?;

    let total_frames = (options.sample_rate as f64 * options.duration_secs).round() as usize;
    let mut noise = StereoNoiseGenerator::new(kind, seed);
    let mut pulse = SubtleRhythmicPulse::new(pulse_config, options.sample_rate);
    let mut samples = Vec::with_capacity(total_frames * 2);

    for _ in 0..total_frames {
        let (left, right) = noise.next_frame();
        let (left, right) = pulse.process_frame(left, right);
        samples.push(float_to_i16(left * options.volume));
        samples.push(float_to_i16(right * options.volume));
    }

    Ok(samples)
}

pub fn render_focus_texture_to_wav_file(
    config: FocusTextureConfig,
    output_path: impl AsRef<Path>,
    options: WavRenderOptions,
    seed: u64,
) -> Result<()> {
    let pcm = render_focus_texture_to_i16_interleaved(config, options, seed)?;
    let wav = encode_wav_i16_stereo(options.sample_rate, &pcm)?;

    std::fs::write(output_path.as_ref(), wav)
        .with_context(|| format!("Failed to write WAV file: {:?}", output_path.as_ref()))
}

pub fn render_focus_texture_to_i16_interleaved(
    config: FocusTextureConfig,
    options: WavRenderOptions,
    seed: u64,
) -> Result<Vec<i16>> {
    validate_options(options)?;

    let total_frames = (options.sample_rate as f64 * options.duration_secs).round() as usize;
    let mut texture = FocusTexture::new(config, options.sample_rate, seed);
    let mut samples = Vec::with_capacity(total_frames * 2);

    for _ in 0..total_frames {
        let (left, right) = texture.next_frame();
        samples.push(float_to_i16(left * options.volume));
        samples.push(float_to_i16(right * options.volume));
    }

    Ok(samples)
}

pub fn encode_wav_i16_stereo(sample_rate: u32, samples: &[i16]) -> Result<Vec<u8>> {
    if sample_rate == 0 {
        bail!("sample_rate must be greater than 0");
    }
    if samples.len() % 2 != 0 {
        bail!("stereo sample buffer must contain an even number of samples");
    }

    let num_channels: u16 = 2;
    let bits_per_sample: u16 = 16;
    let block_align = num_channels * bits_per_sample / 8;
    let byte_rate = sample_rate * block_align as u32;
    let data_size = samples
        .len()
        .checked_mul(std::mem::size_of::<i16>())
        .context("WAV data is too large")? as u32;

    let mut out = Vec::with_capacity(44 + data_size as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_size).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&num_channels.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&bits_per_sample.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_size.to_le_bytes());

    for sample in samples {
        out.extend_from_slice(&sample.to_le_bytes());
    }

    Ok(out)
}

fn validate_options(options: WavRenderOptions) -> Result<()> {
    if options.sample_rate == 0 {
        bail!("sample_rate must be greater than 0");
    }
    if options.duration_secs <= 0.0 {
        bail!("duration_secs must be greater than 0");
    }
    if !options.duration_secs.is_finite() {
        bail!("duration_secs must be finite");
    }
    if !(0.0..=1.0).contains(&options.volume) {
        bail!("volume must be between 0.0 and 1.0");
    }
    Ok(())
}

fn float_to_i16(sample: f32) -> i16 {
    (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_minimal_wav_header() {
        let wav = encode_wav_i16_stereo(44_100, &[0, 0, i16::MAX, i16::MIN]).unwrap();

        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[12..16], b"fmt ");
        assert_eq!(&wav[36..40], b"data");
        assert_eq!(wav.len(), 44 + 8);
    }
}

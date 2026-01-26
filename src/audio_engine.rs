use crate::generators::AudioGenerator;
use crate::presets::{get_chord_progression, get_preset, BrainwaveMode};
use anyhow::{Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SizedSample};
use std::sync::{Arc, Mutex};

pub fn run_audio(
    carrier_freq: f32,
    beat_freq: f32,
    volume: f32,
    with_noise: bool,
    noise_type: &str,
    mode: BrainwaveMode,
    music_level: f32,
    classic_mode: bool,
) -> Result<()> {
    let host = cpal::default_host();

    let device = host
        .default_output_device()
        .context("No output device available")?;

    println!("Using audio device: {}", device.name()?);

    let config = device.default_output_config()?;
    println!("Sample rate: {} Hz", config.sample_rate().0);
    println!("Channels: {}", config.channels());

    match config.sample_format() {
        cpal::SampleFormat::I8 => run_stream::<i8>(
            &device,
            &config.into(),
            carrier_freq,
            beat_freq,
            volume,
            with_noise,
            noise_type,
            mode,
            music_level,
            classic_mode,
        ),
        cpal::SampleFormat::I16 => run_stream::<i16>(
            &device,
            &config.into(),
            carrier_freq,
            beat_freq,
            volume,
            with_noise,
            noise_type,
            mode,
            music_level,
            classic_mode,
        ),
        cpal::SampleFormat::I32 => run_stream::<i32>(
            &device,
            &config.into(),
            carrier_freq,
            beat_freq,
            volume,
            with_noise,
            noise_type,
            mode,
            music_level,
            classic_mode,
        ),
        cpal::SampleFormat::I64 => run_stream::<i64>(
            &device,
            &config.into(),
            carrier_freq,
            beat_freq,
            volume,
            with_noise,
            noise_type,
            mode,
            music_level,
            classic_mode,
        ),
        cpal::SampleFormat::U8 => run_stream::<u8>(
            &device,
            &config.into(),
            carrier_freq,
            beat_freq,
            volume,
            with_noise,
            noise_type,
            mode,
            music_level,
            classic_mode,
        ),
        cpal::SampleFormat::U16 => run_stream::<u16>(
            &device,
            &config.into(),
            carrier_freq,
            beat_freq,
            volume,
            with_noise,
            noise_type,
            mode,
            music_level,
            classic_mode,
        ),
        cpal::SampleFormat::U32 => run_stream::<u32>(
            &device,
            &config.into(),
            carrier_freq,
            beat_freq,
            volume,
            with_noise,
            noise_type,
            mode,
            music_level,
            classic_mode,
        ),
        cpal::SampleFormat::U64 => run_stream::<u64>(
            &device,
            &config.into(),
            carrier_freq,
            beat_freq,
            volume,
            with_noise,
            noise_type,
            mode,
            music_level,
            classic_mode,
        ),
        cpal::SampleFormat::F32 => run_stream::<f32>(
            &device,
            &config.into(),
            carrier_freq,
            beat_freq,
            volume,
            with_noise,
            noise_type,
            mode,
            music_level,
            classic_mode,
        ),
        cpal::SampleFormat::F64 => run_stream::<f64>(
            &device,
            &config.into(),
            carrier_freq,
            beat_freq,
            volume,
            with_noise,
            noise_type,
            mode,
            music_level,
            classic_mode,
        ),
        sample_format => Err(anyhow::anyhow!(
            "Unsupported sample format: {}",
            sample_format
        )),
    }
}

#[allow(clippy::too_many_arguments)]
fn run_stream<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    carrier_freq: f32,
    beat_freq: f32,
    volume: f32,
    with_noise: bool,
    noise_type: &str,
    mode: BrainwaveMode,
    music_level: f32,
    classic_mode: bool,
) -> Result<()>
where
    T: SizedSample + FromSample<f32>,
{
    let sample_rate = config.sample_rate.0 as f32;
    let channels = config.channels as usize;

    let generator = Arc::new(Mutex::new(AudioGenerator::new(sample_rate)));
    let noise_type = noise_type.to_string();

    // Get preset and chord progression for this mode
    let preset = get_preset(mode);
    let chord_progression = Arc::new(Mutex::new(get_chord_progression(mode)));
    let modulation_depth = preset.modulation_depth;

    // Set initial chord
    {
        let mut gen = generator.lock().unwrap();
        let prog = chord_progression.lock().unwrap();
        gen.set_chord(prog.current_chord());
    }

    let err_fn = |err| eprintln!("Error in audio stream: {}", err);

    let generator_clone = Arc::clone(&generator);
    let chord_progression_clone = Arc::clone(&chord_progression);

    let delta_time = 1.0 / sample_rate;

    let stream = device.build_output_stream(
        config,
        move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
            let mut gen = generator_clone.lock().unwrap();
            let mut prog = chord_progression_clone.lock().unwrap();

            for frame in data.chunks_mut(channels) {
                let (left, right) = if classic_mode {
                    // Legacy mode: old behavior
                    gen.neural_entrainment(carrier_freq, beat_freq, &noise_type, with_noise)
                } else {
                    // New brain.fm-style mode
                    gen.update_chord(&mut prog, delta_time);
                    gen.brain_entrainment(
                        carrier_freq,
                        beat_freq,
                        &noise_type,
                        music_level,
                        modulation_depth,
                    )
                };

                let left_sample = T::from_sample((left * volume).clamp(-1.0, 1.0));
                let right_sample = T::from_sample((right * volume).clamp(-1.0, 1.0));

                // Fill all channels (stereo or more)
                if channels >= 2 {
                    frame[0] = left_sample;
                    frame[1] = right_sample;
                    // Fill remaining channels with right sample if needed
                    for ch in &mut frame[2..] {
                        *ch = right_sample;
                    }
                } else if channels == 1 {
                    // Mono: mix left and right
                    let mono = T::from_sample(((left + right) * 0.5 * volume).clamp(-1.0, 1.0));
                    frame[0] = mono;
                }
            }
        },
        err_fn,
        None,
    )?;

    stream.play()?;

    // Keep the stream alive
    println!("Audio stream started successfully!");
    std::thread::park();

    Ok(())
}

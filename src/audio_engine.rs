use crate::dsp_engine::{get_chords_for_mode, DspEngine};
use crate::generators::AudioGenerator;
use crate::presets::{get_chord_progression, get_preset, BrainwaveMode};
use anyhow::{Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SizedSample};
use std::sync::{Arc, Mutex};

#[allow(clippy::too_many_arguments)]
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

    if classic_mode {
        run_classic_stream(
            &device,
            &config.into(),
            carrier_freq,
            beat_freq,
            volume,
            with_noise,
            noise_type,
            mode,
            music_level,
        )
    } else {
        run_fundsp_stream(
            &device,
            &config.into(),
            carrier_freq,
            beat_freq,
            volume,
            mode,
            music_level,
        )
    }
}

/// New FunDSP-based audio stream with high-quality synthesis
fn run_fundsp_stream(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    carrier_freq: f32,
    beat_freq: f32,
    volume: f32,
    mode: BrainwaveMode,
    music_level: f32,
) -> Result<()> {
    let sample_rate = config.sample_rate.0 as f64;
    let channels = config.channels as usize;

    let preset = get_preset(mode);

    // Get chord progression for this mode
    let mode_str = match mode {
        BrainwaveMode::Focus => "focus",
        BrainwaveMode::Relax => "relax",
        BrainwaveMode::Sleep => "sleep",
        BrainwaveMode::Creativity => "creativity",
    };
    let chords = get_chords_for_mode(mode_str);

    // Create FunDSP engine
    let engine = Arc::new(Mutex::new(DspEngine::new(
        sample_rate,
        carrier_freq as f64,
        beat_freq as f64,
        chords,
        preset.chord_change_seconds as f64,
        preset.modulation_depth as f64,
        music_level as f64,
    )));

    let err_fn = |err| eprintln!("Error in audio stream: {}", err);

    let engine_clone = Arc::clone(&engine);
    let delta_time = 1.0 / sample_rate;

    let stream = device.build_output_stream(
        config,
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            let mut eng = engine_clone.lock().unwrap();

            for frame in data.chunks_mut(channels) {
                eng.update(delta_time);
                let (left, right) = eng.next_sample();

                let left_sample = (left as f32 * volume).clamp(-1.0, 1.0);
                let right_sample = (right as f32 * volume).clamp(-1.0, 1.0);

                if channels >= 2 {
                    frame[0] = left_sample;
                    frame[1] = right_sample;
                    for ch in &mut frame[2..] {
                        *ch = right_sample;
                    }
                } else if channels == 1 {
                    frame[0] = ((left + right) * 0.5 * volume as f64) as f32;
                }
            }
        },
        err_fn,
        None,
    )?;

    stream.play()?;

    println!("Audio stream started successfully!");
    println!("Using FunDSP engine with reverb and warm synthesis");
    std::thread::park();

    Ok(())
}

/// Classic mode using hand-rolled DSP (backward compatibility)
#[allow(clippy::too_many_arguments)]
fn run_classic_stream(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    carrier_freq: f32,
    beat_freq: f32,
    volume: f32,
    with_noise: bool,
    noise_type: &str,
    mode: BrainwaveMode,
    music_level: f32,
) -> Result<()> {
    let sample_rate = config.sample_rate.0 as f32;
    let channels = config.channels as usize;

    let generator = Arc::new(Mutex::new(AudioGenerator::new(sample_rate)));
    let noise_type = noise_type.to_string();

    let preset = get_preset(mode);
    let chord_progression = Arc::new(Mutex::new(get_chord_progression(mode)));
    let modulation_depth = preset.modulation_depth;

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
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            let mut gen = generator_clone.lock().unwrap();
            let mut prog = chord_progression_clone.lock().unwrap();

            for frame in data.chunks_mut(channels) {
                gen.update_chord(&mut prog, delta_time);
                let (left, right) = if with_noise {
                    gen.brain_entrainment(
                        carrier_freq,
                        beat_freq,
                        &noise_type,
                        music_level,
                        modulation_depth,
                    )
                } else {
                    gen.neural_entrainment(carrier_freq, beat_freq, &noise_type, false)
                };

                let left_sample = (left * volume).clamp(-1.0, 1.0);
                let right_sample = (right * volume).clamp(-1.0, 1.0);

                if channels >= 2 {
                    frame[0] = left_sample;
                    frame[1] = right_sample;
                    for ch in &mut frame[2..] {
                        *ch = right_sample;
                    }
                } else if channels == 1 {
                    frame[0] = ((left + right) * 0.5 * volume).clamp(-1.0, 1.0);
                }
            }
        },
        err_fn,
        None,
    )?;

    stream.play()?;

    println!("Audio stream started successfully!");
    println!("Using classic engine");
    std::thread::park();

    Ok(())
}

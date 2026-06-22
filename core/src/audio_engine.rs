use crate::audio_loader;
use crate::dsp_engine::DspEngine;
use crate::focus_texture::{FocusTexture, FocusTextureConfig};
use crate::scene::Scene;
use anyhow::{Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use log::{error, info};
use std::sync::{Arc, Mutex};

pub fn run_scene(scene: Scene, volume: f32) -> Result<()> {
    let _stream = play_scene(scene, volume)?;

    // Keep the thread alive while the stream plays
    std::thread::park();

    Ok(())
}

pub fn play_scene(scene: Scene, volume: f32) -> Result<cpal::Stream> {
    let host = cpal::default_host();

    let device = host
        .default_output_device()
        .context("No output device available")?;

    info!("play_scene: got default output device");

    play_scene_on_device(scene, volume, &device, None)
}

pub fn run_focus_texture(config: FocusTextureConfig, volume: f32, seed: u64) -> Result<()> {
    let _stream = play_focus_texture(config, volume, seed)?;
    std::thread::park();
    Ok(())
}

pub fn play_focus_texture(
    texture_config: FocusTextureConfig,
    volume: f32,
    seed: u64,
) -> Result<cpal::Stream> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .context("No output device available")?;
    let config = device.default_output_config()?;

    create_focus_texture_stream(&device, &config.into(), texture_config, volume, seed)
}

pub fn create_focus_texture_stream(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    texture_config: FocusTextureConfig,
    volume: f32,
    seed: u64,
) -> Result<cpal::Stream> {
    let sample_rate = config.sample_rate.0;
    let channels = config.channels as usize;
    let texture = Arc::new(Mutex::new(FocusTexture::new(
        texture_config,
        sample_rate,
        seed,
    )));
    let texture_clone = Arc::clone(&texture);
    let err_fn = |err| error!("Error in focus texture stream: {}", err);

    let stream = device.build_output_stream(
        config,
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            let mut texture = texture_clone.lock().unwrap();

            for frame in data.chunks_mut(channels) {
                let (left, right) = texture.next_frame();
                let left = (left * volume).clamp(-1.0, 1.0);
                let right = (right * volume).clamp(-1.0, 1.0);

                if channels >= 2 {
                    frame[0] = left;
                    frame[1] = right;
                    for ch in &mut frame[2..] {
                        *ch = right;
                    }
                } else if channels == 1 {
                    frame[0] = (left + right) * 0.5;
                }
            }
        },
        err_fn,
        None,
    )?;

    stream.play()?;
    info!("Focus texture stream started successfully!");

    Ok(stream)
}

pub fn play_scene_on_device(
    scene: Scene,
    volume: f32,
    device: &cpal::Device,
    atmosphere_bytes: Option<&[u8]>,
) -> Result<cpal::Stream> {
    info!("Using audio device: {}", device.name()?);

    let config = device.default_output_config()?;
    let sample_rate = config.sample_rate().0;
    info!(
        "Audio config: sample_rate={} Hz, channels={}, format={:?}",
        sample_rate,
        config.channels(),
        config.sample_format()
    );

    // Load atmosphere file if enabled and present
    let atmosphere_buffer = if scene.atmosphere.enabled {
        if let Some(bytes) = atmosphere_bytes {
            info!(
                "Loading atmosphere from provided bytes: {} bytes",
                bytes.len()
            );
            match audio_loader::load_audio_from_bytes(bytes, sample_rate) {
                Ok(samples) => {
                    info!(
                        "Loaded {} samples from memory ({:.1}s)",
                        samples.len(),
                        samples.len() as f32 / 2.0 / sample_rate as f32
                    );
                    Some(samples)
                }
                Err(e) => {
                    error!("Failed to load atmosphere from bytes: {}", e);
                    None
                }
            }
        } else if let Some(file_path) = &scene.atmosphere.file {
            info!("Loading atmosphere file: {}", file_path);
            match audio_loader::load_audio_file(file_path, sample_rate) {
                Ok(samples) => {
                    info!(
                        "Loaded {} samples ({:.1}s)",
                        samples.len(),
                        samples.len() as f32 / 2.0 / sample_rate as f32
                    );
                    Some(samples)
                }
                Err(e) => {
                    error!("Failed to load atmosphere file '{}': {}", file_path, e);
                    None
                }
            }
        } else {
            None
        }
    } else {
        None
    };

    create_fundsp_stream(device, &config.into(), scene, volume, atmosphere_buffer)
}

/// New FunDSP-based audio stream with high-quality synthesis
pub fn create_fundsp_stream(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    scene: Scene,
    volume: f32,
    atmosphere_buffer: Option<Vec<f32>>,
) -> Result<cpal::Stream> {
    let sample_rate = config.sample_rate.0 as f64;
    let channels = config.channels as usize;

    // Prepare scene for DSP engine
    // If we have an external buffer, disable the internal generated atmosphere
    let mut dsp_scene = scene.clone();
    if atmosphere_buffer.is_some() {
        dsp_scene.atmosphere.enabled = false;
    }

    // Create FunDSP engine from Scene
    let engine = Arc::new(Mutex::new(DspEngine::from_scene(sample_rate, &dsp_scene)));

    let err_fn = |err| error!("Error in audio stream: {}", err);

    let engine_clone = Arc::clone(&engine);
    let delta_time = 1.0 / sample_rate;

    // Prepare atmosphere buffer for mixing
    let atm_buffer = atmosphere_buffer.map(Arc::new);
    let mut atm_cursor = 0;
    let atm_level = scene.atmosphere.level as f32;

    let stream = device.build_output_stream(
        config,
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            let mut eng = engine_clone.lock().unwrap();

            // Local ref to buffer
            let atm = atm_buffer.as_deref();

            for frame in data.chunks_mut(channels) {
                eng.update(delta_time);
                let (dsp_l, dsp_r) = eng.next_sample();

                let mut mix_l = dsp_l;
                let mut mix_r = dsp_r;

                // Mix atmosphere if present
                if let Some(buf) = atm {
                    if !buf.is_empty() {
                        // Stereo buffer assumed
                        let idx = atm_cursor;
                        if idx + 1 < buf.len() {
                            mix_l += buf[idx] as f64 * atm_level as f64;
                            mix_r += buf[idx + 1] as f64 * atm_level as f64;
                            atm_cursor += 2;
                        } else {
                            // Loop back
                            atm_cursor = 0;
                            mix_l += buf[0] as f64;
                            mix_r += buf[1] as f64;
                            atm_cursor += 2;
                        }

                        // Handle potential edge case where buffer len is odd (shouldn't happen with loader)
                        if atm_cursor >= buf.len() {
                            atm_cursor = 0;
                        }
                    }
                }

                let left_sample = (mix_l as f32 * volume).clamp(-1.0, 1.0);
                let right_sample = (mix_r as f32 * volume).clamp(-1.0, 1.0);

                if channels >= 2 {
                    frame[0] = left_sample;
                    frame[1] = right_sample;
                    for ch in &mut frame[2..] {
                        *ch = right_sample;
                    }
                } else if channels == 1 {
                    frame[0] = ((mix_l + mix_r) * 0.5 * volume as f64) as f32;
                }
            }
        },
        err_fn,
        None,
    )?;

    stream.play()?;
    info!("Audio stream started successfully!");

    Ok(stream)
}

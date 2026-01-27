use crate::dsp_engine::DspEngine;
use crate::scene::Scene;
use anyhow::{Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{Arc, Mutex};

pub fn run_scene(
    scene: Scene,
    volume: f32,
) -> Result<()> {
    let _stream = play_scene(scene, volume)?;
    
    // Keep the thread alive while the stream plays
    std::thread::park();

    Ok(())
}

pub fn play_scene(
    scene: Scene,
    volume: f32,
) -> Result<cpal::Stream> {
    let host = cpal::default_host();

    let device = host
        .default_output_device()
        .context("No output device available")?;

    play_scene_on_device(scene, volume, &device)
}

pub fn play_scene_on_device(
    scene: Scene,
    volume: f32,
    device: &cpal::Device,
) -> Result<cpal::Stream> {
    println!("Using audio device: {}", device.name()?);

    let config = device.default_output_config()?;
    println!("Sample rate: {} Hz", config.sample_rate().0);
    println!("Channels: {}", config.channels());

    create_fundsp_stream(
        device,
        &config.into(),
        scene,
        volume,
    )
}

/// New FunDSP-based audio stream with high-quality synthesis
pub fn create_fundsp_stream(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    scene: Scene,
    volume: f32,
) -> Result<cpal::Stream> {
    let sample_rate = config.sample_rate.0 as f64;
    let channels = config.channels as usize;

    // Create FunDSP engine from Scene
    let engine = Arc::new(Mutex::new(DspEngine::from_scene(sample_rate, &scene)));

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

    Ok(stream)
}

use crate::focus_texture::{FocusTexture, FocusTextureConfig, HarmonyTexture};
use anyhow::{Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use log::{error, info};
use std::sync::{Arc, Mutex};

pub fn run_focus_texture(config: FocusTextureConfig, volume: f32, seed: u64) -> Result<()> {
    let _stream = play_focus_texture(config, volume, seed)?;
    std::thread::park();
    Ok(())
}

pub fn run_harmony(config: FocusTextureConfig, volume: f32, seed: u64) -> Result<()> {
    let _stream = play_harmony(config, volume, seed)?;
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

pub fn play_harmony(
    texture_config: FocusTextureConfig,
    volume: f32,
    seed: u64,
) -> Result<cpal::Stream> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .context("No output device available")?;
    let config = device.default_output_config()?;

    create_harmony_stream(&device, &config.into(), texture_config, volume, seed)
}

pub fn create_focus_texture_stream(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    texture_config: FocusTextureConfig,
    volume: f32,
    seed: u64,
) -> Result<cpal::Stream> {
    let sample_rate = config.sample_rate.0;
    let texture = FocusTexture::new(texture_config, sample_rate, seed);

    create_frame_stream(device, config, texture, volume, "focus texture")
}

pub fn create_harmony_stream(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    texture_config: FocusTextureConfig,
    volume: f32,
    seed: u64,
) -> Result<cpal::Stream> {
    let sample_rate = config.sample_rate.0;
    let texture = HarmonyTexture::new(texture_config, sample_rate, seed);

    create_frame_stream(device, config, texture, volume, "harmony texture")
}

fn create_frame_stream<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    texture: T,
    volume: f32,
    label: &'static str,
) -> Result<cpal::Stream>
where
    T: StereoFrameSource + Send + 'static,
{
    let channels = config.channels as usize;
    let texture = Arc::new(Mutex::new(texture));
    let texture_clone = Arc::clone(&texture);
    let err_fn = move |err| error!("Error in {} stream: {}", label, err);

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
    info!("{} stream started successfully!", label);

    Ok(stream)
}

trait StereoFrameSource {
    fn next_frame(&mut self) -> (f32, f32);
}

impl StereoFrameSource for FocusTexture {
    fn next_frame(&mut self) -> (f32, f32) {
        self.next_frame()
    }
}

impl StereoFrameSource for HarmonyTexture {
    fn next_frame(&mut self) -> (f32, f32) {
        self.next_frame()
    }
}

mod encoder;
mod visualizer;

use anyhow::{Context, Result};
use clap::Parser;
use soma_core::dsp_engine::DspEngine;
use soma_core::scene::Scene;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Parser)]
#[command(name = "soma-stream")]
#[command(about = "SOMA livestream — neural entrainment audio + visualizer over RTMP")]
struct Cli {
    /// Path to scene JSON file
    #[arg(short, long, value_name = "FILE")]
    scene: PathBuf,

    /// RTMP URL (e.g. rtmp://a.rtmp.youtube.com/live2/YOUR-STREAM-KEY)
    #[arg(short, long)]
    rtmp_url: String,

    /// Volume (0.0 to 1.0)
    #[arg(short, long, default_value_t = 0.5)]
    volume: f32,

    /// Video width in pixels
    #[arg(long, default_value_t = 1280)]
    width: u32,

    /// Video height in pixels
    #[arg(long, default_value_t = 720)]
    height: u32,

    /// Frames per second
    #[arg(long, default_value_t = 30)]
    fps: u32,
}

const SAMPLE_RATE: u32 = 44100;

fn main() -> Result<()> {
    let cli = Cli::parse();

    let content = std::fs::read_to_string(&cli.scene)
        .context(format!("Failed to read scene file: {:?}", cli.scene))?;
    let scene = Scene::from_json(&content)?;

    println!("SOMA Stream");
    println!("===========");
    println!("Scene: {}", scene.name);
    println!("Resolution: {}x{} @ {} fps", cli.width, cli.height, cli.fps);
    println!("RTMP target: {}", cli.rtmp_url);
    println!("Volume: {:.0}%", cli.volume * 100.0);
    println!("===========");

    // Create DSP engine
    let mut engine = DspEngine::from_scene(SAMPLE_RATE as f64, &scene);
    let delta_time = 1.0 / SAMPLE_RATE as f64;

    // Create visualizer
    let mut vis = visualizer::Visualizer::new(cli.width, cli.height);

    // Create RTMP encoder
    let mut enc = encoder::StreamEncoder::new(
        &cli.rtmp_url,
        cli.width,
        cli.height,
        cli.fps,
        SAMPLE_RATE,
    )?;

    println!("Stream started. Press Ctrl+C to stop.\n");

    // Graceful shutdown
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();
    ctrlc_flag(&r);

    // Number of audio samples (stereo frames) per video frame
    let samples_per_frame = SAMPLE_RATE / cli.fps;
    let volume = cli.volume;

    while running.load(Ordering::Relaxed) {
        // Generate audio for one video frame duration
        let mut audio_buf: Vec<f32> = Vec::with_capacity((samples_per_frame * 2) as usize);

        for _ in 0..samples_per_frame {
            engine.update(delta_time);
            let (l, r) = engine.next_sample();
            audio_buf.push((l as f32 * volume).clamp(-1.0, 1.0));
            audio_buf.push((r as f32 * volume).clamp(-1.0, 1.0));
        }

        // Feed audio to visualizer
        vis.push_samples(&audio_buf);

        // Render video frame
        let rgb = vis.render_frame();

        // Encode and send
        enc.encode_video_frame(&rgb)?;
        enc.encode_audio_samples(&audio_buf)?;
    }

    println!("\nShutting down stream...");
    enc.finish()?;
    println!("Stream ended.");

    Ok(())
}

/// Sets the AtomicBool to false on Ctrl+C. Falls back silently if the handler
/// cannot be installed (e.g. no TTY).
fn ctrlc_flag(flag: &Arc<AtomicBool>) {
    let f = flag.clone();
    let _ = ctrlc::set_handler(move || {
        f.store(false, Ordering::Relaxed);
    });
}

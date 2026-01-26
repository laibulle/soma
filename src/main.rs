mod audio_engine;
mod dsp_engine;
mod scene;

use anyhow::{Context, Result};
use clap::Parser;
use std::io::{self, Read};
use std::path::PathBuf;
use scene::Scene;

#[derive(Parser)]
#[command(name = "soma")]
#[command(about = "Real-time neural entrainment audio generator", long_about = None)]
struct Cli {
    /// Path to scene JSON file (use "-" to read from stdin)
    #[arg(value_name = "FILE")]
    input: Option<PathBuf>,

    /// Volume (0.0 to 1.0)
    #[arg(short, long, default_value_t = 0.5)]
    volume: f32,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let scene = if let Some(path) = cli.input {
        if path.to_str() == Some("-") {
            read_scene_from_stdin()?
        } else {
            let content = std::fs::read_to_string(&path)
                .context(format!("Failed to read file: {:?}", path))?;
            Scene::from_json(&content)?
        }
    } else if !atty::is(atty::Stream::Stdin) {
        read_scene_from_stdin()?
    } else {
        // Default fallback if no input provided
        println!("No input provided. Using default Focus scene.");
        Scene::default_focus()
    };

    println!("SOMA - Neural Entrainment Audio Generator");
    println!("=========================================");
    println!("Scene: {}", scene.name);
    println!("Description: {}", scene.description);
    println!("Tags: {:?}", scene.tags);
    println!("Carrier: {:.2} Hz", scene.entrainment.carrier_hz);
    println!("Beat: {:.2} Hz ({:?})", scene.entrainment.beat_hz, scene.entrainment.wave_type);
    println!("Volume: {:.0}%", cli.volume * 100.0);
    println!("=========================================");
    println!("Press Ctrl+C to stop\n");

    audio_engine::run_scene(scene, cli.volume)?;

    Ok(())
}

fn read_scene_from_stdin() -> Result<Scene> {
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    Scene::from_json(&buffer).context("Failed to parse JSON from stdin")
}

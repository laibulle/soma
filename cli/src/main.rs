use anyhow::{Context, Result};
use clap::Parser;
use soma_core::audio_engine;
use soma_core::scene::Scene;
use std::io::{self, Read};
use std::path::PathBuf;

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

    /// Play only the musical layer (disable atmosphere and entrainment)
    #[arg(long, default_value_t = false)]
    musical_only: bool,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let mut scene = if let Some(path) = cli.input {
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

    if cli.musical_only {
        println!("Mode: Musical Only (Atmosphere & Entrainment Disabled)");
        scene.atmosphere.enabled = false;
        scene.entrainment.enabled = false;
        scene.sparkle.enabled = false; // Also disable sparkles for pure musical chords? 
                                       // The prompt said "play only this section" referring to "musical".
                                       // Sparkle is separate "sparkle" section.
                                       // Let's assume musical-only means ONLY "musical" section.
                                       // So yes, disable sparkle too.
    }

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

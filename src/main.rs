mod audio_engine;
mod generators;
mod presets;

use anyhow::Result;
use clap::{Parser, ValueEnum};
use presets::BrainwaveMode;

#[derive(Parser)]
#[command(name = "soma")]
#[command(about = "Real-time neural entrainment audio for focus, relaxation, and sleep", long_about = None)]
struct Cli {
    /// Brainwave mode to use
    #[arg(short, long, value_enum, default_value_t = BrainwaveMode::Focus)]
    mode: BrainwaveMode,

    /// Volume (0.0 to 1.0)
    #[arg(short, long, default_value_t = 0.3)]
    volume: f32,

    /// Carrier frequency in Hz (base tone)
    #[arg(short, long)]
    carrier: Option<f32>,

    /// Beat frequency in Hz (binaural beat difference)
    #[arg(short, long)]
    beat: Option<f32>,

    /// Enable ambient noise layer
    #[arg(short, long, default_value_t = true)]
    noise: bool,

    /// Noise type (white, pink, brown)
    #[arg(short = 'n', long, default_value = "pink")]
    noise_type: String,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    println!("🧠 SOMA - Neural Entrainment Audio Generator");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    let preset = presets::get_preset(cli.mode);

    let carrier_freq = cli.carrier.unwrap_or(preset.carrier_frequency);
    let beat_freq = cli.beat.unwrap_or(preset.beat_frequency);

    println!("Mode: {}", preset.name);
    println!("Description: {}", preset.description);
    println!("Carrier Frequency: {:.2} Hz", carrier_freq);
    println!("Beat Frequency: {:.2} Hz ({})", beat_freq, preset.brainwave_type);
    println!("Volume: {:.0}%", cli.volume * 100.0);

    if cli.noise {
        println!("Ambient Noise: {} noise", cli.noise_type);
    }

    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Press Ctrl+C to stop\n");

    audio_engine::run_audio(
        carrier_freq,
        beat_freq,
        cli.volume,
        cli.noise,
        &cli.noise_type,
    )?;

    Ok(())
}

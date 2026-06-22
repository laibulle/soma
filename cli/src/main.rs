use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use soma_core::audio_engine;
use soma_core::focus_texture::FocusTextureConfig;
use soma_core::harmony_memory::{FocusChord, HarmonyMemory, HarmonyMemoryConfig};
use soma_core::noise::NoiseKind;
use soma_core::pulse::SubtlePulseConfig;
use soma_core::render::{
    render_focus_texture_to_wav_file, render_noise_to_wav_file, render_pulsed_noise_to_wav_file,
    render_scene_to_wav_file, WavRenderOptions,
};
use soma_core::scene::Scene;
use std::io::{self, Read};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "soma")]
#[command(about = "Soma audio SDK debug CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Play a scene through the system output device.
    Play(SceneInput),
    /// Play the custom DSP focus texture in real time.
    PlayFocusTexture(PlayFocusTextureCommand),
    /// Render a scene to a stereo 16-bit PCM WAV file for analysis.
    Render(RenderCommand),
    /// Render a standalone noise bed from Soma's own DSP.
    RenderNoise(RenderNoiseCommand),
    /// Render a subtle rhythmic pulse applied to a noise bed.
    RenderPulse(RenderPulseCommand),
    /// Render masked focus texture: stable brown bed plus pulsed mid layer.
    RenderFocusTexture(RenderFocusTextureCommand),
    /// Predict a focus-safe chord progression using recent harmonic history.
    PredictHarmony(PredictHarmonyCommand),
}

#[derive(Parser)]
struct SceneInput {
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

#[derive(Parser)]
struct RenderCommand {
    #[command(flatten)]
    scene: SceneInput,

    /// Output WAV path.
    #[arg(short, long, value_name = "FILE")]
    output: PathBuf,

    /// Duration to render in seconds.
    #[arg(short, long, default_value_t = 30.0)]
    duration: f64,

    /// WAV sample rate.
    #[arg(long, default_value_t = 44_100)]
    sample_rate: u32,
}

#[derive(Parser)]
struct RenderNoiseCommand {
    /// Noise type to render: white, pink, or brown.
    #[arg(long, default_value = "brown")]
    kind: NoiseKind,

    /// Output WAV path.
    #[arg(short, long, value_name = "FILE")]
    output: PathBuf,

    /// Duration to render in seconds.
    #[arg(short, long, default_value_t = 30.0)]
    duration: f64,

    /// WAV sample rate.
    #[arg(long, default_value_t = 44_100)]
    sample_rate: u32,

    /// Volume (0.0 to 1.0)
    #[arg(short, long, default_value_t = 0.5)]
    volume: f32,

    /// Deterministic noise seed.
    #[arg(long, default_value_t = 26)]
    seed: u64,
}

#[derive(Parser)]
struct RenderPulseCommand {
    /// Noise bed type: white, pink, or brown.
    #[arg(long, default_value = "brown")]
    kind: NoiseKind,

    /// Output WAV path.
    #[arg(short, long, value_name = "FILE")]
    output: PathBuf,

    /// Pulse frequency in Hz.
    #[arg(long, default_value_t = 16.0)]
    frequency: f32,

    /// Pulse depth from 0.0 to 1.0.
    #[arg(long, default_value_t = 0.14)]
    depth: f32,

    /// Minimum gain floor from 0.0 to 1.0.
    #[arg(long, default_value_t = 0.90)]
    floor: f32,

    /// Curve exponent; higher values make the pulse more tucked-in.
    #[arg(long, default_value_t = 2.2)]
    shape: f32,

    /// Seconds used to fade the pulse depth in.
    #[arg(long, default_value_t = 5.0)]
    fade_in: f32,

    /// Duration to render in seconds.
    #[arg(short, long, default_value_t = 30.0)]
    duration: f64,

    /// WAV sample rate.
    #[arg(long, default_value_t = 44_100)]
    sample_rate: u32,

    /// Volume (0.0 to 1.0)
    #[arg(short, long, default_value_t = 0.5)]
    volume: f32,

    /// Deterministic noise seed.
    #[arg(long, default_value_t = 26)]
    seed: u64,
}

#[derive(Parser)]
struct RenderFocusTextureCommand {
    /// Output WAV path.
    #[arg(short, long, value_name = "FILE")]
    output: PathBuf,

    /// Pulse frequency in Hz.
    #[arg(long, default_value_t = 16.0)]
    frequency: f32,

    /// Pulse depth from 0.0 to 1.0.
    #[arg(long, default_value_t = 0.22)]
    depth: f32,

    /// Minimum pulse gain floor from 0.0 to 1.0.
    #[arg(long, default_value_t = 0.84)]
    floor: f32,

    /// Pulse curve exponent.
    #[arg(long, default_value_t = 1.9)]
    shape: f32,

    /// Seconds used to fade the pulse depth in.
    #[arg(long, default_value_t = 5.0)]
    fade_in: f32,

    /// Stable brown bed gain.
    #[arg(long, default_value_t = 0.72)]
    base_gain: f32,

    /// Pulsed mid-band layer gain.
    #[arg(long, default_value_t = 0.55)]
    pulse_layer_gain: f32,

    /// Harmonic pad gain.
    #[arg(long, default_value_t = 0.08)]
    harmony_gain: f32,

    /// Harmonic root frequency.
    #[arg(long, default_value_t = 65.40639)]
    harmony_root: f32,

    /// Seconds between harmonic predictions.
    #[arg(long, default_value_t = 36.0)]
    harmony_change: f32,

    /// Seconds used to crossfade harmonic changes.
    #[arg(long, default_value_t = 8.0)]
    harmony_crossfade: f32,

    /// Mid-band low cut frequency.
    #[arg(long, default_value_t = 250.0)]
    low_cut: f32,

    /// Mid-band high cut frequency.
    #[arg(long, default_value_t = 1200.0)]
    high_cut: f32,

    /// Duration to render in seconds.
    #[arg(short, long, default_value_t = 30.0)]
    duration: f64,

    /// WAV sample rate.
    #[arg(long, default_value_t = 44_100)]
    sample_rate: u32,

    /// Volume (0.0 to 1.0)
    #[arg(short, long, default_value_t = 0.5)]
    volume: f32,

    /// Deterministic noise seed.
    #[arg(long, default_value_t = 26)]
    seed: u64,
}

#[derive(Parser)]
struct PlayFocusTextureCommand {
    /// Pulse frequency in Hz.
    #[arg(long, default_value_t = 16.0)]
    frequency: f32,

    /// Pulse depth from 0.0 to 1.0.
    #[arg(long, default_value_t = 0.22)]
    depth: f32,

    /// Minimum pulse gain floor from 0.0 to 1.0.
    #[arg(long, default_value_t = 0.84)]
    floor: f32,

    /// Pulse curve exponent.
    #[arg(long, default_value_t = 1.9)]
    shape: f32,

    /// Seconds used to fade the pulse depth in.
    #[arg(long, default_value_t = 5.0)]
    fade_in: f32,

    /// Stable brown bed gain.
    #[arg(long, default_value_t = 0.72)]
    base_gain: f32,

    /// Pulsed mid-band layer gain.
    #[arg(long, default_value_t = 0.55)]
    pulse_layer_gain: f32,

    /// Harmonic pad gain.
    #[arg(long, default_value_t = 0.08)]
    harmony_gain: f32,

    /// Harmonic root frequency.
    #[arg(long, default_value_t = 65.40639)]
    harmony_root: f32,

    /// Seconds between harmonic predictions.
    #[arg(long, default_value_t = 36.0)]
    harmony_change: f32,

    /// Seconds used to crossfade harmonic changes.
    #[arg(long, default_value_t = 8.0)]
    harmony_crossfade: f32,

    /// Mid-band low cut frequency.
    #[arg(long, default_value_t = 250.0)]
    low_cut: f32,

    /// Mid-band high cut frequency.
    #[arg(long, default_value_t = 1200.0)]
    high_cut: f32,

    /// Volume (0.0 to 1.0)
    #[arg(short, long, default_value_t = 0.35)]
    volume: f32,

    /// Deterministic noise seed.
    #[arg(long, default_value_t = 26)]
    seed: u64,
}

#[derive(Parser)]
struct PredictHarmonyCommand {
    /// Number of future chords to predict.
    #[arg(short, long, default_value_t = 12)]
    steps: usize,

    /// Starting history, comma separated. Example: I,Iadd9,vi
    #[arg(long, default_value = "I")]
    history: String,

    /// Root frequency used for frequency output.
    #[arg(long, default_value_t = 65.40639)]
    root_hz: f32,

    /// Deterministic seed.
    #[arg(long, default_value_t = 26)]
    seed: u64,

    /// Recent history length used by the predictor.
    #[arg(long, default_value_t = 6)]
    history_len: usize,

    /// Randomness amount.
    #[arg(long, default_value_t = 0.16)]
    novelty: f32,

    /// Bias toward tonic/add9/sus2 center.
    #[arg(long, default_value_t = 0.20)]
    center_pull: f32,

    /// Maximum preferred tension before penalties.
    #[arg(long, default_value_t = 0.36)]
    max_tension: f32,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Some(Command::Play(input)) => play(input),
        Some(Command::PlayFocusTexture(command)) => play_focus_texture(command),
        Some(Command::Render(command)) => render(command),
        Some(Command::RenderNoise(command)) => render_noise(command),
        Some(Command::RenderPulse(command)) => render_pulse(command),
        Some(Command::RenderFocusTexture(command)) => render_focus_texture(command),
        Some(Command::PredictHarmony(command)) => predict_harmony(command),
        None => play(SceneInput {
            input: None,
            volume: 0.5,
            musical_only: false,
        }),
    }
}

fn focus_texture_config(
    frequency: f32,
    depth: f32,
    floor: f32,
    shape: f32,
    fade_in: f32,
    base_gain: f32,
    pulse_layer_gain: f32,
    harmony_gain: f32,
    harmony_root: f32,
    harmony_change: f32,
    harmony_crossfade: f32,
    low_cut: f32,
    high_cut: f32,
) -> FocusTextureConfig {
    FocusTextureConfig {
        base_gain,
        pulse_layer_gain,
        harmony_gain,
        harmony_root_hz: harmony_root,
        harmony_change_secs: harmony_change,
        harmony_crossfade_secs: harmony_crossfade,
        low_cut_hz: low_cut,
        high_cut_hz: high_cut,
        pulse: SubtlePulseConfig {
            frequency_hz: frequency,
            depth,
            floor,
            shape,
            fade_in_secs: fade_in,
        },
    }
}

fn play_focus_texture(command: PlayFocusTextureCommand) -> Result<()> {
    let config = focus_texture_config(
        command.frequency,
        command.depth,
        command.floor,
        command.shape,
        command.fade_in,
        command.base_gain,
        command.pulse_layer_gain,
        command.harmony_gain,
        command.harmony_root,
        command.harmony_change,
        command.harmony_crossfade,
        command.low_cut,
        command.high_cut,
    );

    println!("SOMA - Live Custom Focus Texture");
    println!("=========================================");
    println!("Pulse: {:.2} Hz", command.frequency);
    println!("Depth: {:.2}", command.depth);
    println!("Floor: {:.2}", command.floor);
    println!("Shape: {:.2}", command.shape);
    println!("Fade in: {:.2}s", command.fade_in);
    println!("Base gain: {:.2}", command.base_gain);
    println!("Pulse layer gain: {:.2}", command.pulse_layer_gain);
    println!("Harmony gain: {:.2}", command.harmony_gain);
    println!(
        "Harmony: root {:.2} Hz, change {:.1}s, crossfade {:.1}s",
        command.harmony_root, command.harmony_change, command.harmony_crossfade
    );
    println!("Band: {:.0}-{:.0} Hz", command.low_cut, command.high_cut);
    println!("Volume: {:.0}%", command.volume * 100.0);
    println!("Seed: {}", command.seed);
    println!("=========================================");
    println!("Press Ctrl+C to stop\n");

    audio_engine::run_focus_texture(config, command.volume, command.seed)
}

fn play(input: SceneInput) -> Result<()> {
    let scene = load_scene(input)?;

    print_scene_summary(&scene, "Play");
    println!("Press Ctrl+C to stop\n");

    let LoadedScene(scene, volume) = scene;
    audio_engine::run_scene(scene, volume)?;

    Ok(())
}

fn render(command: RenderCommand) -> Result<()> {
    let scene = load_scene(command.scene)?;
    let options = WavRenderOptions {
        sample_rate: command.sample_rate,
        duration_secs: command.duration,
        volume: scene.volume(),
    };

    print_scene_summary(&scene, "Render WAV");
    println!("Duration: {:.2}s", command.duration);
    println!("Sample rate: {} Hz", command.sample_rate);
    println!("Output: {}", command.output.display());
    println!("=========================================");

    render_scene_to_wav_file(&scene.0, &command.output, options)?;
    println!("WAV written: {}", command.output.display());

    Ok(())
}

fn render_noise(command: RenderNoiseCommand) -> Result<()> {
    let options = WavRenderOptions {
        sample_rate: command.sample_rate,
        duration_secs: command.duration,
        volume: command.volume,
    };

    println!("SOMA - Noise DSP Renderer");
    println!("=========================================");
    println!("Kind: {:?}", command.kind);
    println!("Duration: {:.2}s", command.duration);
    println!("Sample rate: {} Hz", command.sample_rate);
    println!("Volume: {:.0}%", command.volume * 100.0);
    println!("Seed: {}", command.seed);
    println!("Output: {}", command.output.display());
    println!("=========================================");

    render_noise_to_wav_file(command.kind, &command.output, options, command.seed)?;
    println!("WAV written: {}", command.output.display());

    Ok(())
}

fn render_pulse(command: RenderPulseCommand) -> Result<()> {
    let options = WavRenderOptions {
        sample_rate: command.sample_rate,
        duration_secs: command.duration,
        volume: command.volume,
    };
    let pulse = SubtlePulseConfig {
        frequency_hz: command.frequency,
        depth: command.depth,
        floor: command.floor,
        shape: command.shape,
        fade_in_secs: command.fade_in,
    };

    println!("SOMA - Subtle Rhythmic Pulse Renderer");
    println!("=========================================");
    println!("Noise: {:?}", command.kind);
    println!("Pulse: {:.2} Hz", command.frequency);
    println!("Depth: {:.2}", command.depth);
    println!("Floor: {:.2}", command.floor);
    println!("Shape: {:.2}", command.shape);
    println!("Fade in: {:.2}s", command.fade_in);
    println!("Duration: {:.2}s", command.duration);
    println!("Sample rate: {} Hz", command.sample_rate);
    println!("Volume: {:.0}%", command.volume * 100.0);
    println!("Seed: {}", command.seed);
    println!("Output: {}", command.output.display());
    println!("=========================================");

    render_pulsed_noise_to_wav_file(command.kind, pulse, &command.output, options, command.seed)?;
    println!("WAV written: {}", command.output.display());

    Ok(())
}

fn render_focus_texture(command: RenderFocusTextureCommand) -> Result<()> {
    let options = WavRenderOptions {
        sample_rate: command.sample_rate,
        duration_secs: command.duration,
        volume: command.volume,
    };
    let config = focus_texture_config(
        command.frequency,
        command.depth,
        command.floor,
        command.shape,
        command.fade_in,
        command.base_gain,
        command.pulse_layer_gain,
        command.harmony_gain,
        command.harmony_root,
        command.harmony_change,
        command.harmony_crossfade,
        command.low_cut,
        command.high_cut,
    );

    println!("SOMA - Masked Focus Texture Renderer");
    println!("=========================================");
    println!("Pulse: {:.2} Hz", command.frequency);
    println!("Depth: {:.2}", command.depth);
    println!("Floor: {:.2}", command.floor);
    println!("Shape: {:.2}", command.shape);
    println!("Fade in: {:.2}s", command.fade_in);
    println!("Base gain: {:.2}", command.base_gain);
    println!("Pulse layer gain: {:.2}", command.pulse_layer_gain);
    println!("Harmony gain: {:.2}", command.harmony_gain);
    println!(
        "Harmony: root {:.2} Hz, change {:.1}s, crossfade {:.1}s",
        command.harmony_root, command.harmony_change, command.harmony_crossfade
    );
    println!("Band: {:.0}-{:.0} Hz", command.low_cut, command.high_cut);
    println!("Duration: {:.2}s", command.duration);
    println!("Sample rate: {} Hz", command.sample_rate);
    println!("Volume: {:.0}%", command.volume * 100.0);
    println!("Seed: {}", command.seed);
    println!("Output: {}", command.output.display());
    println!("=========================================");

    render_focus_texture_to_wav_file(config, &command.output, options, command.seed)?;
    println!("WAV written: {}", command.output.display());

    Ok(())
}

fn predict_harmony(command: PredictHarmonyCommand) -> Result<()> {
    let config = HarmonyMemoryConfig {
        history_len: command.history_len,
        novelty: command.novelty,
        center_pull: command.center_pull,
        max_tension: command.max_tension,
    };
    let mut memory = HarmonyMemory::new(config, command.seed);

    for chord in command.history.split(',').filter(|s| !s.trim().is_empty()) {
        memory.observe(chord.parse::<FocusChord>().map_err(anyhow::Error::msg)?);
    }

    println!("SOMA - Harmony Memory Predictor");
    println!("=========================================");
    println!("Initial history: {}", command.history);
    println!("Steps: {}", command.steps);
    println!("Seed: {}", command.seed);
    println!("Root: {:.2} Hz", command.root_hz);
    println!("=========================================");

    for step in 0..command.steps {
        let chord = memory.predict_next();
        let freqs = chord.to_frequencies(command.root_hz);
        println!(
            "{:02}. {:<8} tension={:.2} freqs=[{:.2}, {:.2}, {:.2}, {:.2}]",
            step + 1,
            chord.name(),
            chord.tension(),
            freqs[0],
            freqs[1],
            freqs[2],
            freqs[3]
        );
    }

    Ok(())
}

struct LoadedScene(Scene, f32);

impl LoadedScene {
    fn volume(&self) -> f32 {
        self.1
    }
}

fn load_scene(input: SceneInput) -> Result<LoadedScene> {
    let mut scene = if let Some(path) = input.input {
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

    if input.musical_only {
        println!("Mode: Musical Only (Atmosphere & Entrainment Disabled)");
        scene.atmosphere.enabled = false;
        scene.entrainment.enabled = false;
        scene.melody.enabled = false;
    }

    Ok(LoadedScene(scene, input.volume))
}

fn print_scene_summary(scene: &LoadedScene, mode: &str) {
    println!("SOMA - Neural Entrainment Audio Generator");
    println!("=========================================");
    println!("Mode: {}", mode);
    println!("Scene: {}", scene.0.name);
    println!("Description: {}", scene.0.description);
    println!("Tags: {:?}", scene.0.tags);
    println!("Carrier: {:.2} Hz", scene.0.entrainment.carrier_hz);
    println!(
        "Beat: {:.2} Hz ({:?})",
        scene.0.entrainment.beat_hz, scene.0.entrainment.wave_type
    );
    println!("Volume: {:.0}%", scene.volume() * 100.0);
    println!("=========================================");
}

fn read_scene_from_stdin() -> Result<Scene> {
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    Scene::from_json(&buffer).context("Failed to parse JSON from stdin")
}

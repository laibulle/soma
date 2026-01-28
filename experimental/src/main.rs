//! Experimental Real-Time Generative Music
//!
//! A live music generation system using Rohrmeier's harmonic grammar and fundsp synthesis.

use anyhow::Result;
use clap::Parser;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use fundsp::hacker::*;
use harmonic_grammar::{GeneratorConfig, PitchClass, Progression, ProgressionGenerator};
use rand::Rng;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Experimental real-time generative music player
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Key (C, D, E, F, G, A, B)
    #[arg(short, long, default_value = "C")]
    key: String,

    /// Progression length (number of chords)
    #[arg(short, long, default_value_t = 8)]
    length: usize,

    /// Beats per minute
    #[arg(short, long, default_value_t = 80)]
    bpm: u32,

    /// Beats per chord
    #[arg(short = 'c', long, default_value_t = 4)]
    beats_per_chord: u32,

    /// Random seed (for reproducibility)
    #[arg(short, long)]
    seed: Option<u64>,

    /// Seventh chord probability (0.0-1.0)
    #[arg(short = '7', long, default_value_t = 0.7)]
    seventh_prob: f32,

    /// Generate new progression every N bars
    #[arg(short = 'r', long, default_value_t = 4)]
    regenerate_bars: u32,
}

/// Shared state between audio thread and main thread
struct GenerativeState {
    progression: Progression,
    current_chord_index: usize,
    last_change_time: Instant,
    chord_duration: Duration,
    regenerate_interval: Duration,
    last_regeneration: Instant,
    generator: ProgressionGenerator,
    tonic: PitchClass,
}

impl GenerativeState {
    fn new(
        progression: Progression,
        bpm: u32,
        beats_per_chord: u32,
        regenerate_bars: u32,
        generator: ProgressionGenerator,
        tonic: PitchClass,
    ) -> Self {
        let beat_duration = Duration::from_secs_f64(60.0 / bpm as f64);
        let chord_duration = beat_duration * beats_per_chord;
        let regenerate_interval = chord_duration * (4 * regenerate_bars); // 4 beats per bar

        GenerativeState {
            progression,
            current_chord_index: 0,
            last_change_time: Instant::now(),
            chord_duration,
            regenerate_interval,
            last_regeneration: Instant::now(),
            generator,
            tonic,
        }
    }

    fn update(&mut self) -> bool {
        let now = Instant::now();
        let mut changed = false;

        // Check if we should regenerate the entire progression
        if now.duration_since(self.last_regeneration) >= self.regenerate_interval {
            let length = self.progression.len();
            self.progression = self.generator.generate(length, self.tonic);
            self.current_chord_index = 0;
            self.last_regeneration = now;
            self.last_change_time = now;
            changed = true;
            println!("\n🔄 New progression: {}", self.progression.to_string());
        }
        // Check if we should advance to the next chord
        else if now.duration_since(self.last_change_time) >= self.chord_duration {
            self.current_chord_index = (self.current_chord_index + 1) % self.progression.len();
            self.last_change_time = now;
            changed = true;
        }

        changed
    }

    fn current_chord_frequencies(&self) -> Vec<f32> {
        self.progression.chords[self.current_chord_index].frequencies(3)
    }

    fn current_chord_name(&self) -> String {
        self.progression.chords[self.current_chord_index].to_string()
    }
}

/// Creates a simple pad synth for a chord
fn create_pad_synth(frequencies: &[f32]) -> Box<dyn AudioUnit> {
    // Pad the frequencies to exactly 4 voices
    let mut freqs = [261.63f32, 329.63, 392.0, 493.88]; // Default C major
    for (i, &f) in frequencies.iter().enumerate().take(4) {
        freqs[i] = f;
    }

    // Create 4-voice pad with detune and sub oscillators
    let synth = (
        // Voice 1
        (saw_hz(freqs[0]) + saw_hz(freqs[0] * 1.003) + sine_hz(freqs[0] * 0.5)) * 0.08
            // Voice 2
            + (saw_hz(freqs[1]) + saw_hz(freqs[1] * 1.006) + sine_hz(freqs[1] * 0.5)) * 0.08
            // Voice 3
            + (saw_hz(freqs[2]) + saw_hz(freqs[2] * 1.009) + sine_hz(freqs[2] * 0.5)) * 0.08
            // Voice 4
            + (saw_hz(freqs[3]) + saw_hz(freqs[3] * 1.012) + sine_hz(freqs[3] * 0.5)) * 0.08
    ) >> lowpole_hz(2000.0)
        >> split::<U2>()
        >> reverb_stereo(40.0, 3.0, 0.5)
        >> limiter_stereo(0.5, 5.0)
        * 0.4;

    Box::new(synth)
}

fn parse_key(key_str: &str) -> Result<PitchClass> {
    match key_str.to_uppercase().as_str() {
        "C" => Ok(PitchClass::C),
        "DB" | "C#" => Ok(PitchClass::Db),
        "D" => Ok(PitchClass::D),
        "EB" | "D#" => Ok(PitchClass::Eb),
        "E" => Ok(PitchClass::E),
        "F" => Ok(PitchClass::F),
        "GB" | "F#" => Ok(PitchClass::Gb),
        "G" => Ok(PitchClass::G),
        "AB" | "G#" => Ok(PitchClass::Ab),
        "A" => Ok(PitchClass::A),
        "BB" | "A#" => Ok(PitchClass::Bb),
        "B" => Ok(PitchClass::B),
        _ => Err(anyhow::anyhow!("Invalid key: {}", key_str)),
    }
}

fn main() -> Result<()> {
    let args = Args::parse();

    println!("🎹 Experimental Generative Music Player");
    println!("==========================================");

    // Parse key
    let tonic = parse_key(&args.key)?;
    println!("Key: {}", args.key);
    println!("Progression length: {} chords", args.length);
    println!("Tempo: {} BPM", args.bpm);
    println!("Chord duration: {} beats", args.beats_per_chord);
    println!("Regenerate every: {} bars", args.regenerate_bars);

    // Create generator
    let config = GeneratorConfig {
        max_depth: 3,
        prolongation_probability: 0.4,
        preparation_probability: 0.6,
        seventh_probability: args.seventh_prob,
    };

    let seed = args.seed.unwrap_or_else(|| rand::thread_rng().gen());
    println!("Seed: {}", seed);

    let mut generator = ProgressionGenerator::with_config(seed, config);

    // Generate initial progression
    let progression = generator.generate(args.length, tonic);
    println!("\n📊 Initial progression: {}", progression.to_string());

    let analysis = progression.analyze();
    println!("  Cadences: {}", analysis.cadence_count);
    println!("  Valid: {}", analysis.is_valid);
    println!();

    // Create shared state
    let state = Arc::new(Mutex::new(GenerativeState::new(
        progression,
        args.bpm,
        args.beats_per_chord,
        args.regenerate_bars,
        generator,
        tonic,
    )));

    // Setup audio output
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or_else(|| anyhow::anyhow!("No output device available"))?;

    println!("🔊 Audio device: {}", device.name()?);

    let config = device.default_output_config()?;
    let sample_rate = config.sample_rate().0 as f64;

    println!("Sample rate: {} Hz", sample_rate);
    println!();
    println!("▶️  Playing... (Press Ctrl+C to stop)");
    println!();

    // Create initial synth
    let state_clone = Arc::clone(&state);
    let initial_freqs = state_clone.lock().unwrap().current_chord_frequencies();
    let mut current_synth = create_pad_synth(&initial_freqs);
    current_synth.reset();
    current_synth.set_sample_rate(sample_rate);

    // For crossfading
    let mut next_synth: Option<Box<dyn AudioUnit>> = None;
    let mut crossfade_progress = 1.0f32;
    let crossfade_duration = 1.0; // seconds
    let crossfade_samples = (sample_rate * crossfade_duration) as usize;
    let mut crossfade_counter = 0;

    // Audio callback
    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => device.build_output_stream(
            &config.into(),
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                for frame in data.chunks_mut(2) {
                    // Check if chord changed
                    let mut state_lock = state_clone.lock().unwrap();
                    if state_lock.update() {
                        let new_freqs = state_lock.current_chord_frequencies();
                        let chord_name = state_lock.current_chord_name();
                        drop(state_lock);

                        // Create new synth
                        let new_synth = create_pad_synth(&new_freqs);
                        let mut new_synth = new_synth;
                        new_synth.reset();
                        new_synth.set_sample_rate(sample_rate);
                        next_synth = Some(new_synth);
                        crossfade_progress = 0.0;
                        crossfade_counter = 0;

                        println!("🎵 → {}", chord_name);
                    } else {
                        drop(state_lock);
                    }

                    // Generate audio with crossfading
                    let (left, right) = if let Some(ref mut new_synth) = next_synth {
                        let old_sample = current_synth.get_stereo();
                        let new_sample = new_synth.get_stereo();

                        crossfade_counter += 1;
                        crossfade_progress =
                            (crossfade_counter as f32 / crossfade_samples as f32).min(1.0);

                        // Equal power crossfade
                        let old_gain = ((1.0 - crossfade_progress) * std::f32::consts::FRAC_PI_2).cos();
                        let new_gain = (crossfade_progress * std::f32::consts::FRAC_PI_2).sin();

                        let left = old_sample.0 * old_gain + new_sample.0 * new_gain;
                        let right = old_sample.1 * old_gain + new_sample.1 * new_gain;

                        if crossfade_progress >= 1.0 {
                            current_synth = next_synth.take().unwrap();
                        }

                        (left, right)
                    } else {
                        current_synth.get_stereo()
                    };

                    frame[0] = left as f32;
                    frame[1] = right as f32;
                }
            },
            |err| eprintln!("Audio stream error: {}", err),
            None,
        )?,
        _ => return Err(anyhow::anyhow!("Unsupported sample format")),
    };

    stream.play()?;

    // Print current progression
    println!("Current progression:");
    let state_lock = state.lock().unwrap();
    for (i, chord) in state_lock.progression.chords.iter().enumerate() {
        if i == state_lock.current_chord_index {
            print!(" > ");
        } else {
            print!("   ");
        }
        println!("{}", chord);
    }
    drop(state_lock);

    // Keep the stream alive
    std::thread::sleep(Duration::from_secs(u64::MAX));

    Ok(())
}

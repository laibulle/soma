use anyhow::Result;
use clap::Parser;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use fundsp::prelude::*;
use renick_bell::density::DensityMap;
use renick_bell::player::Player;
use renick_bell::harmonic_map::{ChordMap, LSystem};
use renick_bell::pad::PadAgent;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Parser, Debug)]
#[command(author, version, about = "Renick Bell Algorithmic Composition CLI")]
struct Args {
    /// Initial density level (0-10)
    #[arg(short, long, default_value_t = 2)]
    density: usize,

    /// BPM
    #[arg(short, long, default_value_t = 120.0)]
    bpm: f64,
}

fn main() -> Result<()> {
    let args = Args::parse();

    // 1. Setup Harmonic Logic (L-System)
    let lsys = LSystem::new();
    let sequence = lsys.generate(3); // Generates a chord progression string
    println!("Chord Sequence: {}", sequence);
    
    // Each chord lasts 32 seconds (very slow changes for focus)
    let chord_map = ChordMap::new(&sequence, 32.0);
    
    // 2. Setup Agents
    let base_pattern = vec![16.0, 16.0];
    let density_map = DensityMap::new(base_pattern, 10);
    
    let mut player = Player::new(0, density_map, chord_map.clone());
    player.set_density(args.density);
    let player = Arc::new(Mutex::new(player));
    let player_clone = Arc::clone(&player);
    
    let pad_agent = PadAgent::new(chord_map.clone());

    // 3. Setup Audio Engine (fundsp)
    
    // --- Layer 1: Drone (Static Texture) ---
    let am_depth = shared(0.0);
    let am_depth_var = var(&am_depth);
    let drone_source = pink::<f64>() * 0.5 + triangle_hz(110.0) * 0.3;
    let entrainment_lfo = 1.0 + am_depth_var * sine_hz::<f64>(16.0);
    let low_band = lowpass_hz(200.0, 1.0);
    let mid_band = (highpass_hz(200.0, 1.0) >> lowpass_hz(1000.0, 1.0)) * entrainment_lfo;
    let high_band = highpass_hz(1000.0, 1.0) >> lowpass_hz(3000.0, 1.0);
    let drone = drone_source >> (low_band & mid_band & high_band);

    // --- Layer 2: Melodic Keys (Cello Shimmer) ---
    let pitch = shared(440.0);
    let pitch_var = var(&pitch);
    let pitch_smoothed = pitch_var >> lowpass_hz(5.0, 1.0);
    
    // Cello Synthesis
    // Vibrato: Reduced to ~3.0Hz, +/- 1.5Hz depth (Less roughness/salience)
    let vibrato = sine_hz::<f64>(3.0) * 1.5;
    let cello_freq = pitch_smoothed.clone() + vibrato;
    
    // Source: Sawtooth for rich string harmonics
    let cello_raw = cello_freq >> saw();
    
    // Filter: Stacked Lowpass to simulate body resonance and remove harshness
    let cello_filtered = cello_raw >> lowpass_hz(1000.0, 1.0) >> lowpass_hz(1000.0, 1.0);
    let shimmer_source = cello_filtered >> pan(0.0);
    
    let shimmer_amp = shared(0.0);
    let shimmer_control_raw = var(&shimmer_amp);
    // Very slow smoothing (0.5Hz) for "swelling" attack/release (Low Salience)
    let shimmer_control_smoothed = shimmer_control_raw >> lowpass_hz(0.5, 1.0); 
    let shimmer_amp_stereo = shimmer_control_smoothed.clone() | shimmer_control_smoothed;
    let shimmer = shimmer_source * shimmer_amp_stereo;
    
    // --- Layer 3: Harmonic Pad (Soft Flutes/Organ) ---
    let pad_pitch = shared(220.0);
    let pad_pitch_var = var(&pad_pitch);
    // Very slow glide for chords
    let pad_pitch_smoothed = pad_pitch_var >> lowpass_hz(1.0, 1.0); 
    
    // Osc 1: Root (Triangle for softer tone)
    let pad_osc1 = pad_pitch_smoothed.clone() >> triangle();
    // Osc 2: 5th (Triangle) - 1.5x freq
    let pad_osc2 = (pad_pitch_smoothed * 1.5) >> triangle();
    
    let pad_mix = (pad_osc1 + pad_osc2) * 0.5;
    let pad_filtered = pad_mix >> lowpass_hz(600.0, 1.0); // Slightly brighter than before since triangle is duller
    let pad_node = pad_filtered >> pan(0.0);

    // Final Mix
    let drone_stereo = drone >> pan(0.0);
    // Reduced shimmer volume to 0.3 for background presence
    let mut audio_node = (drone_stereo * 0.5) & (pad_node * 0.4) & (shimmer * 0.3);

    // 4. Setup CPAL
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .expect("No output device available");
    let config = device.default_output_config()?;
    let _sample_rate: f64 = config.sample_rate() as f64;

    // Controls shared with threads
    let shimmer_amp_control = shimmer_amp.clone();
    let pitch_control = pitch.clone();
    let pad_pitch_control = pad_pitch.clone();
    let am_depth_control = am_depth.clone();

    let stream = device.build_output_stream(
        &config.into(),
        move |data: &mut [f32], _| {
            for frame in data.chunks_mut(2) {
                let (l, r) = audio_node.get_stereo();
                frame[0] = l as f32;
                frame[1] = r as f32;
            }
        },
        |err| eprintln!("Audio stream error: {}", err),
        None,
    )?;

    stream.play()?;
    
    // Envelope Decay Thread
    let shimmer_decay = shimmer_amp.clone();
    std::thread::spawn(move || {
        loop {
            let current = shimmer_decay.value();
            if current > 0.001 {
                shimmer_decay.set_value(current * 0.995);
            } else {
                shimmer_decay.set_value(0.0);
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    });

    // Scheduler Loop
    let bpm_factor = 60.0 / args.bpm;
    
    std::thread::spawn(move || {
        let mut loop_time = 0.0;
        
        loop {
            // 1. Update Harmony (Pad)
            // We use loop_time which is accumulated duration.
            // (Note: this drifts slightly from wall clock, but ensures rhythm consistency)
            let root_freq = pad_agent.get_current_root(loop_time);
            pad_pitch_control.set_value(root_freq as f32);

            // 2. Update Melody (Shimmer)
            let (wait_duration, frequency) = {
                let mut p = player_clone.lock().unwrap();
                let d = p.current_density as f64 / 10.0; 
                am_depth_control.set_value(d as f32);
                p.next_event().unwrap_or((1.0, 440.0))
            };
            
            pitch_control.set_value(frequency as f32);
            shimmer_amp_control.set_value(0.4);
            
            loop_time += wait_duration;
            
            // Visual
            print!("."); 
            use std::io::Write;
            let _ = std::io::stdout().flush();
            
            std::thread::sleep(Duration::from_secs_f64(wait_duration * bpm_factor));
        }
    });

    println!("Renick Bell Autonomous CLI started!");
    println!("BPM: {}", args.bpm);
    println!("Initial Density: {}", args.density);
    println!("Commands: 'd <num>' to change density, 'q' to quit");

    use std::io::{self, Write};
    let stdin = io::stdin();
    let mut input = String::new();

    loop {
        print!("> ");
        io::stdout().flush()?;
        input.clear();
        stdin.read_line(&mut input)?;
        let cmd = input.trim();

        if cmd == "q" {
            break;
        } else if cmd.starts_with("d ") {
            if let Ok(new_density) = cmd[2..].parse::<usize>() {
                println!("Setting density to {}", new_density);
                player.lock().unwrap().set_density(new_density);
            }
        }
    }

    Ok(())
}

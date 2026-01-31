use anyhow::Result;
use clap::Parser;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use fundsp::prelude::*;
use renick_bell::density::DensityMap;
use renick_bell::player::Player;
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

    // 1. Setup Renick Bell Logic
    let base_pattern = vec![1.0, 1.0, 1.0, 1.0];
    let density_map = DensityMap::new(base_pattern, 10);
    let mut player = Player::new(0, density_map);
    player.set_density(args.density);

    let player = Arc::new(Mutex::new(player));
    let player_clone = Arc::clone(&player);

    // 2. Setup Audio Engine (fundsp)
    // Layer 1: Entrainment Drone (Pink Noise + Soft Triangle)
    // - Split into 3 bands.
    // - Mid band (200-1000Hz) modulated by 16Hz AM (Beta waves for focus).
    // - AM depth controlled by 'density'.
    
    // Control for AM depth (0.0 to 1.0)
    let am_depth = shared(0.0);
    let am_depth_var = var(&am_depth);
    
    // Drone Source: Pink noise for texture, Triangle for tonality
    // We mix them: Pink is -1..1, Triangle is -1..1.
    let drone_source = pink::<f64>() * 0.5 + triangle_hz(110.0) * 0.3;
    
    // Entrainment Modulator: 1.0 + depth * sin(16Hz)
    let entrainment_lfo = 1.0 + am_depth_var * sine_hz::<f64>(16.0);
    
    // Band Processing
    // Low: < 200Hz (Steady)
    let low_band = lowpass_hz(200.0, 1.0);
    
    // Mid: 200-1000Hz (Modulated)
    let mid_band = (highpass_hz(200.0, 1.0) >> lowpass_hz(1000.0, 1.0)) * entrainment_lfo;
    
    // High: > 1000Hz (Steady but rolled off to avoid harshness)
    let high_band = highpass_hz(1000.0, 1.0) >> lowpass_hz(3000.0, 1.0);
    
    // Combine Bands
    let drone = drone_source >> (low_band & mid_band & high_band);

    // Layer 2: Melodic Strings (Renick Bell Events)
    // Sound: Bowed String / Soft Pluck
    // Source: Sawtooth wave -> Lowpass Filter -> Envelope
    
    let pitch = shared(440.0);
    let pitch_var = var(&pitch);
    
    // Smooth the pitch changes to avoid zipper noise (portamento)
    // 5Hz lag = ~200ms slide.
    let pitch_smoothed = pitch_var >> lowpass_hz(5.0, 1.0);
    
    // Oscillator
    // Use smoothed pitch signal as frequency input to saw().
    let string_osc = pitch_smoothed.clone() >> saw();
    
    // Filter: Dynamic brightness based on pitch (Keyboard Tracking)
    // We want the filter to open up for higher notes.
    let string_filter_cutoff = pitch_smoothed.clone() * 4.0; // 4th harmonic
    
    // lowpass() takes 3 inputs: Signal, Cutoff, Q.
    // We stack them using '|'.
    let filter_input = string_osc | string_filter_cutoff | dc(1.0);
    let string_filtered = filter_input >> lowpass::<f64>(); 
    
    let shimmer_source = string_filtered >> pan(0.0);
    
    let shimmer_amp = shared(0.0);
    // Pan produces stereo output. We need a stereo control to multiply it.
    
    // SMOOTHING: We run the control signal through a lowpass filter (20Hz).
    // This removes the "click" attack, turning the square pulse into a soft envelope.
    let shimmer_control_raw = var(&shimmer_amp);
    let shimmer_control_smoothed = shimmer_control_raw >> lowpass_hz(5.0, 1.0); // 5Hz = very slow bow attack
    
    let shimmer_amp_stereo = shimmer_control_smoothed.clone() | shimmer_control_smoothed;
    
    let shimmer = shimmer_source * shimmer_amp_stereo;
    
    // Final Mix
    let drone_stereo = drone >> pan(0.0);
    let mut audio_node = (drone_stereo * 0.5) & (shimmer * 0.6);

    // 3. Setup CPAL
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .expect("No output device available");
    let config = device.default_output_config()?;
    
    // Attempt to access sample rate - cpal versions vary
    let _sample_rate: f64 = config.sample_rate() as f64;

    // Controls shared with threads
    let shimmer_amp_control = shimmer_amp.clone();
    let pitch_control = pitch.clone();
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
    
    // 5. Envelope Decay Thread (Control Rate)
    // Decays the shimmer amplitude exponentially.
    let shimmer_decay = shimmer_amp.clone();
    std::thread::spawn(move || {
        loop {
            let current = shimmer_decay.value();
            if current > 0.001 {
                shimmer_decay.set_value(current * 0.95); // Slower decay for strings (sustain)
            } else {
                shimmer_decay.set_value(0.0);
            }
            std::thread::sleep(Duration::from_millis(10)); // 100Hz control rate
        }
    });

    // 4. Scheduler Loop
    let bpm_factor = 60.0 / args.bpm;
    std::thread::spawn(move || {
        loop {
            // Update AM Depth based on density
            // Density 0 -> Depth 0.0
            // Density 10 -> Depth 0.8
            // wait_duration
            let (wait_duration, frequency) = {
                let mut p = player_clone.lock().unwrap();
                // Update AM depth sync with player state
                let d = p.current_density as f64 / 10.0; 
                am_depth_control.set_value(d as f32);
                
                p.next_event().unwrap_or((1.0, 440.0))
            };
            
            // Set Pitch
            pitch_control.set_value(frequency as f32);

            // Trigger Envelope
            shimmer_amp_control.set_value(0.4);
            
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

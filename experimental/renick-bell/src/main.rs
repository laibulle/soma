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

    // Layer 2: Shimmer Events (Renick Bell "Beeps" replaced by soft noise bursts)
    // This will be controlled by our manual amplitude envelope.
    // High-passed white noise for a "shhh" cymbal-like texture.
    let shimmer_source = white() * 0.1 >> highpass_hz(4000.0, 1.0) >> pan(0.0);
    
    let shimmer_amp = shared(0.0);
    // Pan produces stereo output. We need a stereo control to multiply it.
    let shimmer_amp_stereo = var(&shimmer_amp) | var(&shimmer_amp);
    
    let shimmer = shimmer_source * shimmer_amp_stereo;
    
    // Final Mix
    let drone_stereo = drone >> pan(0.0);
    let mut audio_node = (drone_stereo * 0.6) & (shimmer * 0.8);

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
                shimmer_decay.set_value(current * 0.90); // Fast decay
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
            let wait_duration = {
                let mut p = player_clone.lock().unwrap();
                // Update AM depth sync with player state
                let d = p.current_density as f64 / 10.0; 
                am_depth_control.set_value(d as f32);
                
                p.next_event().unwrap_or(1.0)
            };

            // Trigger Shimmer by setting amplitude high
            shimmer_amp_control.set_value(0.3);
            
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

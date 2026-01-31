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
    let mut audio_node = (sine_hz::<f64>(440.0) + white()) >> lowpass_hz(1000.0, 1.0) >> pan(0.0);

    // 3. Setup CPAL
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .expect("No output device available");
    let config = device.default_output_config()?;
    
    // Attempt to access sample rate - cpal versions vary
    let _sample_rate: f64 = config.sample_rate() as f64;

    // Trigger control using AtomicBool to avoid Mutex in audio thread
    use std::sync::atomic::{AtomicBool, Ordering};
    let trigger = Arc::new(AtomicBool::new(false));
    let trigger_clone = Arc::clone(&trigger);

    // Local state for the audio thread
    let mut current_amp = 0.0f32;

    let stream = device.build_output_stream(
        &config.into(),
        move |data: &mut [f32], _| {
            for frame in data.chunks_mut(2) {
                // Check for trigger
                if trigger_clone.swap(false, Ordering::Relaxed) {
                    current_amp = 0.5;
                }

                let (l, r) = audio_node.get_stereo();
                frame[0] = (l as f32) * current_amp;
                frame[1] = (r as f32) * current_amp;
                
                // Exponential decay
                current_amp *= 0.9995; 
            }
        },
        |err| eprintln!("Audio stream error: {}", err),
        None,
    )?;

    stream.play()?;

    // 4. Scheduler Loop
    let bpm_factor = 60.0 / args.bpm;
    std::thread::spawn(move || {
        loop {
            let wait_duration = {
                let mut p = player_clone.lock().unwrap();
                p.next_event().unwrap_or(1.0)
            };

            // Fire trigger
            trigger.store(true, Ordering::Relaxed);
            print!("."); // Visual feedback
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
use anyhow::Result;
use clap::Parser;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use glicol::Engine;
use std::sync::{Arc, Mutex};
use std::io::{self, Write};

#[derive(Parser, Debug)]
#[command(author, version, about = "Glicol Experimental CLI")]
struct Args {
    /// Initial BPM
    #[arg(short, long, default_value_t = 120.0)]
    bpm: f32,
}

fn main() -> Result<()> {
    let _args = Args::parse();

    // 1. Setup Glicol Engine
    // Block size of 128 is typical for Glicol
    // Note: For more programmatic use without the string DSL, 
    // you can use `glicol_synth` directly to build audio graphs in Rust code.
    let mut engine = Engine::<128>::new();
    engine.update_with_code("o: sin 440 >> mul 0.1");
    
    let engine = Arc::new(Mutex::new(engine));
    let engine_clone = Arc::clone(&engine);

    // 2. Setup CPAL
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .expect("No output device available");
    let config = device.default_output_config()?;
    let sample_rate = config.sample_rate().0 as f32;

    println!("Output device: {}", device.name()?);
    println!("Sample rate: {}", sample_rate);

    // Set sample rate in engine if possible
    // (Glicol engine typically defaults to 44100, let's see if we can update it)
    {
        let mut engine_locked = engine.lock().unwrap();
        engine_locked.set_sr(sample_rate as usize);
    }

    let mut samples_buffer = Vec::new();

    let stream = device.build_output_stream(
        &config.into(),
        move |data: &mut [f32], _| {
            let mut engine_locked = engine_clone.lock().unwrap();
            
            for frame in data.chunks_mut(2) {
                if samples_buffer.is_empty() {
                    // Get next block from Glicol
                    // next_block returns a tuple (&[Buffer<N>], [u8; 256])
                    let (block, _info) = engine_locked.next_block(vec![]);
                    
                    // We need to interleave the samples for CPAL
                    // Assuming stereo output from Glicol if configured, or mono
                    let num_channels = block.len();
                    if num_channels > 0 {
                        let block_size = 128; // Fixed block size for Glicol Engine<128>
                        
                        for i in (0..block_size).rev() {
                            if num_channels >= 2 {
                                samples_buffer.push(block[1][i]);
                                samples_buffer.push(block[0][i]);
                            } else {
                                samples_buffer.push(block[0][i]);
                                samples_buffer.push(block[0][i]);
                            }
                        }
                    }
                }
                
                if let Some(r) = samples_buffer.pop() {
                    if let Some(l) = samples_buffer.pop() {
                        frame[0] = l;
                        frame[1] = r;
                    }
                }
            }
        },
        |err| eprintln!("Audio stream error: {}", err),
        None,
    )?;

    stream.play()?;

    println!("Glicol Experimental CLI started!");
    println!("Default sound: sin 440");
    println!("Enter Glicol code to update (e.g., 'o: saw 220 >> lpf 500 1.0 >> mul 0.2')");
    println!("Type 'q' to quit");

    let stdin = io::stdin();
    let mut input = String::new();

    loop {
        print!("glicol> ");
        io::stdout().flush()?;
        input.clear();
        stdin.read_line(&mut input)?;
        let cmd = input.trim();

        if cmd == "q" {
            break;
        } else if !cmd.is_empty() {
            let mut engine_locked = engine.lock().unwrap();
            engine_locked.update_with_code(cmd);
            println!("Updated engine with: {}", cmd);
        }
    }

    Ok(())
}

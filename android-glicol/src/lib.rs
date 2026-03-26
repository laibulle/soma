use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use glicol::Engine;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::thread;
use std::time::Duration;

uniffi::setup_scaffolding!();

#[no_mangle]
pub extern "C" fn JNI_OnLoad(
    vm: *mut jni::sys::JavaVM,
    _reserved: *mut std::ffi::c_void,
) -> jni::sys::jint {
    unsafe {
        ndk_context::initialize_android_context(vm as *mut _, std::ptr::null_mut());
    }
    jni::sys::JNI_VERSION_1_6
}

#[uniffi::export]
pub fn init_logging() {
    #[cfg(target_os = "android")]
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Debug)
            .with_tag("GlicolAudio"),
    );
    log::info!("Logging initialized");
}

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum GlicolError {
    #[error("Playback failed: {0}")]
    PlaybackFailed(String),
}

#[derive(uniffi::Object)]
pub struct GlicolPlayer {
    engine: Arc<Mutex<Engine<128>>>,
    is_playing: Arc<AtomicBool>,
    stop_tx: Mutex<Option<Sender<()>>>,
}

#[uniffi::export]
impl GlicolPlayer {
    #[uniffi::constructor]
    pub fn new() -> Self {
        let mut engine = Engine::<128>::new();
        engine.update_with_code("o: sin 440 >> mul 0.1;");
        Self {
            engine: Arc::new(Mutex::new(engine)),
            is_playing: Arc::new(AtomicBool::new(false)),
            stop_tx: Mutex::new(None),
        }
    }

    pub fn update_code(&self, code: String) {
        let mut engine = self.engine.lock().unwrap();
        // Ensure the code ends with a semicolon for Glicol's parser safety
        let clean_code = if code.trim().ends_with(';') { code } else { format!("{};", code) };
        engine.update_with_code(&clean_code);
        log::info!("Glicol code updated: {}", clean_code);
    }

    pub fn play(&self) -> Result<(), GlicolError> {
        log::info!("Play requested");
        self.stop();
        
        // Small delay to ensure previous stream is cleaned up
        thread::sleep(Duration::from_millis(50));

        let (tx, rx) = channel();
        {
            let mut guard = self.stop_tx.lock().unwrap();
            *guard = Some(tx);
        }

        let engine_clone = Arc::clone(&self.engine);
        let is_playing_clone = Arc::clone(&self.is_playing);

        thread::spawn(move || {
            log::info!("Audio thread started");
            is_playing_clone.store(true, Ordering::SeqCst);
            
            let host = cpal::default_host();
            let device = match host.default_output_device() {
                Some(d) => d,
                None => {
                    log::error!("No output device available");
                    is_playing_clone.store(false, Ordering::SeqCst);
                    return;
                }
            };
            
            let device_name = device.name().unwrap_or_else(|_| "Unknown".to_string());
            log::info!("Using device: {}", device_name);

            let config = match device.default_output_config() {
                Ok(c) => c,
                Err(e) => {
                    log::error!("Failed to get default output config: {}", e);
                    is_playing_clone.store(false, Ordering::SeqCst);
                    return;
                }
            };
            
            let sample_rate = config.sample_rate().0 as f32;
            let channels = config.channels() as usize;
            log::info!("Config: sr={}, channels={}", sample_rate, channels);

            {
                let mut engine = engine_clone.lock().unwrap();
                engine.set_sr(sample_rate as usize);
                // Prime the engine
                engine.next_block(vec![]);
            }

            let mut samples_buffer: Vec<f32> = Vec::new();

            let stream = match device.build_output_stream(
                &config.into(),
                move |data: &mut [f32], _| {
                    let mut engine_locked = engine_clone.lock().unwrap();
                    
                    for frame in data.chunks_mut(channels) {
                        if samples_buffer.is_empty() {
                            let (block, _info) = engine_locked.next_block(vec![]);
                            let num_channels = block.len();
                            if num_channels > 0 {
                                // Glicol block size is 128
                                for i in (0..128).rev() {
                                    if num_channels >= 2 {
                                        samples_buffer.push(block[1][i]);
                                        samples_buffer.push(block[0][i]);
                                    } else {
                                        samples_buffer.push(block[0][i]);
                                        samples_buffer.push(block[0][i]);
                                    }
                                }
                            } else {
                                // Fill with silence if no channels returned
                                for _ in 0..256 { samples_buffer.push(0.0); }
                            }
                        }
                        
                        if let (Some(l), Some(r)) = (samples_buffer.pop(), samples_buffer.pop()) {
                            if channels >= 2 {
                                frame[0] = l;
                                frame[1] = r;
                                for ch in &mut frame[2..] {
                                    *ch = r;
                                }
                            } else if channels == 1 {
                                frame[0] = (l + r) * 0.5;
                            }
                        }
                    }
                },
                |err| log::error!("Audio stream error: {}", err),
                None,
            ) {
                Ok(s) => s,
                Err(e) => {
                    log::error!("Failed to build output stream: {}", e);
                    is_playing_clone.store(false, Ordering::SeqCst);
                    return;
                }
            };

            if let Err(e) = stream.play() {
                log::error!("Failed to start stream: {}", e);
                is_playing_clone.store(false, Ordering::SeqCst);
                return;
            }

            log::info!("Glicol stream is now playing");
            
            // Wait for stop signal
            let _ = rx.recv();
            
            log::info!("Glicol stream stopping and dropping");
            drop(stream);
            is_playing_clone.store(false, Ordering::SeqCst);
        });

        Ok(())
    }

    pub fn stop(&self) {
        let mut guard = self.stop_tx.lock().unwrap();
        if let Some(tx) = guard.take() {
            let _ = tx.send(());
            log::info!("Stop signal sent to audio thread");
        }
    }

    pub fn is_playing(&self) -> bool {
        self.is_playing.load(Ordering::SeqCst)
    }
}

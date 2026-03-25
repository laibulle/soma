use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use glicol::Engine;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};

uniffi::setup_scaffolding!();

/// Called by the JVM when `System.loadLibrary("android_glicol")` is invoked.
/// Initializes the Android NDK context needed by cpal/oboe.
#[no_mangle]
pub extern "C" fn JNI_OnLoad(
    vm: *mut jni::sys::JavaVM,
    _reserved: *mut std::ffi::c_void,
) -> jni::sys::jint {
    // Initialize ndk-context so cpal/oboe can access the Android audio system
    unsafe {
        ndk_context::initialize_android_context(vm as *mut _, std::ptr::null_mut());
    }
    jni::sys::JNI_VERSION_1_6
}

/// Initialize Android logging so that Rust log macros appear in logcat.
#[uniffi::export]
pub fn init_logging() {
    #[cfg(target_os = "android")]
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Debug)
            .with_tag("GlicolAudio"),
    );

    // Route panics to logcat
    std::panic::set_hook(Box::new(|info| {
        log::error!("RUST PANIC: {}", info);
    }));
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
    stream: Mutex<Option<cpal::Stream>>,
}

#[uniffi::export]
impl GlicolPlayer {
    #[uniffi::constructor]
    pub fn new() -> Self {
        let mut engine = Engine::<128>::new();
        engine.update_with_code("o: sin 440 >> mul 0.1");
        Self {
            engine: Arc::new(Mutex::new(engine)),
            is_playing: Arc::new(AtomicBool::new(false)),
            stream: Mutex::new(None),
        }
    }

    pub fn update_code(&self, code: String) {
        let mut engine = self.engine.lock().unwrap();
        engine.update_with_code(&code);
        log::info!("Glicol code updated: {}", code);
    }

    pub fn play(&self) -> Result<(), GlicolError> {
        self.stop();

        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or_else(|| GlicolError::PlaybackFailed("No output device available".to_string()))?;
        
        let config = device.default_output_config()
            .map_err(|e| GlicolError::PlaybackFailed(format!("Failed to get default output config: {}", e)))?;
        
        let sample_rate = config.sample_rate().0 as f32;
        let channels = config.channels() as usize;

        {
            let mut engine = self.engine.lock().unwrap();
            engine.set_sr(sample_rate as usize);
        }

        let engine_clone = Arc::clone(&self.engine);
        let mut samples_buffer: Vec<f32> = Vec::new();
        let is_playing_clone = Arc::clone(&self.is_playing);

        let stream = device.build_output_stream(
            &config.into(),
            move |data: &mut [f32], _| {
                let mut engine_locked = engine_clone.lock().unwrap();
                
                for frame in data.chunks_mut(channels) {
                    if samples_buffer.is_empty() {
                        // Get next block from Glicol
                        let (block, _info) = engine_locked.next_block(vec![]);
                        
                        let num_channels = block.len();
                        if num_channels > 0 {
                            let block_size = 128;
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
        ).map_err(|e| GlicolError::PlaybackFailed(format!("Failed to build output stream: {}", e)))?;

        stream.play().map_err(|e| GlicolError::PlaybackFailed(format!("Failed to start stream: {}", e)))?;
        
        let mut guard = self.stream.lock().unwrap();
        *guard = Some(stream);
        is_playing_clone.store(true, Ordering::SeqCst);
        
        log::info!("Glicol stream started");
        Ok(())
    }

    pub fn stop(&self) {
        let mut guard = self.stream.lock().unwrap();
        *guard = None;
        self.is_playing.store(false, Ordering::SeqCst);
        log::info!("Glicol stream stopped");
    }

    pub fn is_playing(&self) -> bool {
        self.is_playing.load(Ordering::SeqCst)
    }
}

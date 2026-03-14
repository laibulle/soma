use soma_core::audio_engine::play_scene;
use soma_core::dsp_engine::DspEngine;
use soma_core::scene::Scene;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::thread;

uniffi::setup_scaffolding!();

/// Called by the JVM when `System.loadLibrary("soma_android")` is invoked.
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
/// Call this once from Kotlin/Java before using any other API.
#[uniffi::export]
pub fn init_logging() {
    #[cfg(target_os = "android")]
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Debug)
            .with_tag("SomaAudio"),
    );

    // Route panics to logcat
    std::panic::set_hook(Box::new(|info| {
        log::error!("RUST PANIC: {}", info);
    }));
}

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum PlayerError {
    #[error("Failed to parse scene configuration: {0}")]
    InvalidConfiguration(String),
    #[error("Failed to play scene: {0}")]
    PlaybackFailed(String),
}

enum AudioCommand {
    Stop,
}

#[derive(Clone, Debug, uniffi::Record)]
pub struct PlayerMetadata {
    pub title: String,
    pub artist: String,
    pub is_playing: bool,
}

#[derive(uniffi::Object)]
pub struct SomaPlayer {
    command_tx: Mutex<Option<Sender<AudioCommand>>>,
    is_playing: Arc<AtomicBool>,
    current_title: Mutex<String>,
}

#[uniffi::export]
impl SomaPlayer {
    #[uniffi::constructor]
    pub fn new() -> Self {
        Self {
            command_tx: Mutex::new(None),
            is_playing: Arc::new(AtomicBool::new(false)),
            current_title: Mutex::new("Soma Focus".to_string()),
        }
    }

    pub fn is_playing(&self) -> bool {
        self.is_playing.load(Ordering::SeqCst)
    }

    pub fn get_metadata(&self) -> PlayerMetadata {
        PlayerMetadata {
            title: self.current_title.lock().unwrap().clone(),
            artist: "Soma Focus".to_string(),
            is_playing: self.is_playing(),
        }
    }

    pub fn play_scene(&self, json_config: String, volume: f32) -> Result<(), PlayerError> {
        let scene = Scene::from_json(&json_config)
            .map_err(|e| PlayerError::InvalidConfiguration(e.to_string()))?;

        {
            let mut title = self.current_title.lock().unwrap();
            *title = scene.name.clone();
        }

        self.play_internal(scene, volume)
    }

    pub fn play_default_focus(&self, volume: f32) -> Result<(), PlayerError> {
        let scene = Scene::default_focus();
        {
            let mut title = self.current_title.lock().unwrap();
            *title = scene.name.clone();
        }
        self.play_internal(scene, volume)
    }

    pub fn stop(&self) {
        let mut guard = self.command_tx.lock().unwrap();
        if let Some(tx) = guard.take() {
            let _ = tx.send(AudioCommand::Stop);
        }
    }

    /// Render a scene to a WAV file (offline, no speaker output).
    /// Returns the absolute path of the written file.
    pub fn render_to_wav(
        &self,
        json_config: String,
        volume: f32,
        duration_secs: u32,
        output_path: String,
    ) -> Result<String, PlayerError> {
        let scene = Scene::from_json(&json_config)
            .map_err(|e| PlayerError::InvalidConfiguration(e.to_string()))?;

        const SAMPLE_RATE: u32 = 44100;
        let total_samples = SAMPLE_RATE as u64 * duration_secs as u64;
        let mut engine = DspEngine::from_scene(SAMPLE_RATE as f64, &scene);
        let delta_time = 1.0 / SAMPLE_RATE as f64;

        // Build WAV file in memory then write
        let num_channels: u16 = 2;
        let bits_per_sample: u16 = 16;
        let byte_rate = SAMPLE_RATE * num_channels as u32 * bits_per_sample as u32 / 8;
        let block_align = num_channels * bits_per_sample / 8;
        let data_size = total_samples as u32 * block_align as u32;

        let mut buf: Vec<u8> = Vec::with_capacity(44 + data_size as usize);

        // RIFF header
        buf.extend_from_slice(b"RIFF");
        buf.extend_from_slice(&(36 + data_size).to_le_bytes());
        buf.extend_from_slice(b"WAVE");
        // fmt chunk
        buf.extend_from_slice(b"fmt ");
        buf.extend_from_slice(&16u32.to_le_bytes());
        buf.extend_from_slice(&1u16.to_le_bytes()); // PCM
        buf.extend_from_slice(&num_channels.to_le_bytes());
        buf.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
        buf.extend_from_slice(&byte_rate.to_le_bytes());
        buf.extend_from_slice(&block_align.to_le_bytes());
        buf.extend_from_slice(&bits_per_sample.to_le_bytes());
        // data chunk
        buf.extend_from_slice(b"data");
        buf.extend_from_slice(&data_size.to_le_bytes());

        for _ in 0..total_samples {
            engine.update(delta_time);
            let (l, r) = engine.next_sample();
            let ls = ((l * volume as f64).clamp(-1.0, 1.0) * 32767.0) as i16;
            let rs = ((r * volume as f64).clamp(-1.0, 1.0) * 32767.0) as i16;
            buf.extend_from_slice(&ls.to_le_bytes());
            buf.extend_from_slice(&rs.to_le_bytes());
        }

        std::fs::write(&output_path, &buf)
            .map_err(|e| PlayerError::PlaybackFailed(format!("Failed to write WAV: {}", e)))?;

        log::info!("Rendered {} seconds to {}", duration_secs, output_path);
        Ok(output_path)
    }
}

impl SomaPlayer {
    fn play_internal(&self, scene: Scene, volume: f32) -> Result<(), PlayerError> {
        self.stop();

        let (tx, rx) = channel();
        let is_playing_flag = self.is_playing.clone();

        {
            let mut guard = self.command_tx.lock().unwrap();
            *guard = Some(tx);
        }

        thread::spawn(move || {
            is_playing_flag.store(true, Ordering::SeqCst);

            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                play_scene(scene, volume)
            }));

            match result {
                Ok(Ok(_stream)) => {
                    log::info!("Audio stream started, waiting for stop signal");
                    // Stream is playing — block until stop signal
                    let _ = rx.recv();
                    log::info!("Stop signal received");
                }
                Ok(Err(e)) => {
                    log::error!("Failed to play scene: {}", e);
                }
                Err(panic_err) => {
                    let msg = if let Some(s) = panic_err.downcast_ref::<&str>() {
                        s.to_string()
                    } else if let Some(s) = panic_err.downcast_ref::<String>() {
                        s.clone()
                    } else {
                        "Unknown panic".to_string()
                    };
                    log::error!("Audio thread panicked: {}", msg);
                }
            }

            is_playing_flag.store(false, Ordering::SeqCst);
        });

        Ok(())
    }
}

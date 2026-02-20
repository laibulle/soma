use soma_core::audio_engine::play_scene;
use soma_core::scene::Scene;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

uniffi::setup_scaffolding!();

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

            match play_scene(scene, volume) {
                Ok(_stream) => {
                    // Stream is playing — block until stop signal
                    let _ = rx.recv();
                }
                Err(e) => {
                    log::error!("Failed to play scene: {}", e);
                }
            }

            is_playing_flag.store(false, Ordering::SeqCst);
        });

        Ok(())
    }
}

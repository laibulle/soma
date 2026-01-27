use soma_core::audio_engine::play_scene;
use soma_core::scene::Scene;
use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;
use std::thread;

uniffi::setup_scaffolding!();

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

#[derive(uniffi::Object)]
pub struct SomaPlayer {
    // We hold a sender to control the background audio thread
    command_tx: Mutex<Option<Sender<AudioCommand>>>,
}

#[uniffi::export]
impl SomaPlayer {
    #[uniffi::constructor]
    pub fn new() -> Self {
        Self {
            command_tx: Mutex::new(None),
        }
    }

    pub fn play_scene(&self, json_config: String, volume: f32) -> Result<(), PlayerError> {
        let scene = Scene::from_json(&json_config)
            .map_err(|e| PlayerError::InvalidConfiguration(e.to_string()))?;
        
        self.play_internal(scene, volume)
    }

    pub fn play_default_focus(&self, volume: f32) -> Result<(), PlayerError> {
        self.play_internal(Scene::default_focus(), volume)
    }

    pub fn stop(&self) {
        let mut guard = self.command_tx.lock().unwrap();
        if let Some(tx) = guard.take() {
            // Sending the signal (or dropping the sender) will cause the receiver to unblock
            let _ = tx.send(AudioCommand::Stop);
        }
    }
}

impl SomaPlayer {
    fn play_internal(&self, scene: Scene, volume: f32) -> Result<(), PlayerError> {
        // Stop existing stream if any
        self.stop();

        let (tx, rx) = channel();

        {
            let mut guard = self.command_tx.lock().unwrap();
            *guard = Some(tx);
        }

        thread::spawn(move || {
            // We create the stream on this thread. It must stay on this thread.
            match play_scene(scene, volume) {
                Ok(_stream) => {
                    // Stream is playing. Block this thread until we receive a stop signal.
                    // The stream is dropped when this scope ends, which stops playback.
                    let _ = rx.recv();
                }
                Err(e) => {
                    eprintln!("Failed to play scene: {}", e);
                }
            }
        });

        Ok(())
    }
}

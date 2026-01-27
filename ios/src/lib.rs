use soma_core::audio_engine::play_scene;
use soma_core::scene::Scene;
use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;
use std::thread;

uniffi::setup_scaffolding!();

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum PlayerError {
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

    pub fn play_default_focus(&self) -> Result<(), PlayerError> {
        // Stop existing stream if any
        self.stop();

        let (tx, rx) = channel();

        {
            let mut guard = self.command_tx.lock().unwrap();
            *guard = Some(tx);
        }

        thread::spawn(move || {
            let scene = Scene::default_focus();
            // We create the stream on this thread. It must stay on this thread.
            match play_scene(scene, 0.5) {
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

    pub fn stop(&self) {
        let mut guard = self.command_tx.lock().unwrap();
        if let Some(tx) = guard.take() {
            // Sending the signal (or dropping the sender) will cause the receiver to unblock
            let _ = tx.send(AudioCommand::Stop);
        }
    }
}

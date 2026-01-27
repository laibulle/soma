use soma_core::audio_engine::{play_scene, play_scene_on_device};
use soma_core::scene::Scene;
use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;
use std::thread;
use cpal::traits::{HostTrait, DeviceTrait};

uniffi::setup_scaffolding!();

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum PlayerError {
    #[error("Failed to parse scene configuration: {0}")]
    InvalidConfiguration(String),
    #[error("Failed to play scene: {0}")]
    PlaybackFailed(String),
    #[error("Device not found")]
    DeviceNotFound,
}

enum AudioCommand {
    Stop,
}

#[derive(uniffi::Object)]
pub struct SomaPlayer {
    // We hold a sender to control the background audio thread
    command_tx: Mutex<Option<Sender<AudioCommand>>>,
    preferred_device: Mutex<Option<String>>,
}

#[uniffi::export]
impl SomaPlayer {
    #[uniffi::constructor]
    pub fn new() -> Self {
        Self {
            command_tx: Mutex::new(None),
            preferred_device: Mutex::new(None),
        }
    }

    pub fn get_available_devices(&self) -> Vec<String> {
        let host = cpal::default_host();
        match host.output_devices() {
            Ok(devices) => devices
                .filter_map(|d| d.name().ok())
                .collect(),
            Err(_) => vec![],
        }
    }

    pub fn set_output_device(&self, device_name: Option<String>) {
        let mut guard = self.preferred_device.lock().unwrap();
        *guard = device_name;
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
        
        // Capture preferred device name
        let device_name = self.preferred_device.lock().unwrap().clone();

        {
            let mut guard = self.command_tx.lock().unwrap();
            *guard = Some(tx);
        }

        thread::spawn(move || {
            let stream_result = if let Some(name) = device_name {
                let host = cpal::default_host();
                if let Some(device) = host.output_devices().ok().and_then(|mut devices| {
                    devices.find(|d| d.name().ok().as_deref() == Some(&name))
                }) {
                     play_scene_on_device(scene, volume, &device, None)
                } else {
                     // Fallback to default if preferred not found, or error out?
                     // For robustness, let's error so user knows
                     Err(anyhow::anyhow!("Preferred device '{}' not found", name))
                }
            } else {
                 play_scene(scene, volume)
            };

            // We create the stream on this thread. It must stay on this thread.
            match stream_result {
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

use cpal::traits::{DeviceTrait, HostTrait};
use soma_core::audio_engine::{create_focus_texture_stream, play_focus_texture};
use soma_core::focus_texture::FocusTextureConfig;
use soma_core::render::{render_focus_texture_to_wav_file, WavRenderOptions};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::thread;

uniffi::setup_scaffolding!();

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum PlayerError {
    #[error("Failed to parse focus configuration: {0}")]
    InvalidConfiguration(String),
    #[error("Failed to play focus texture: {0}")]
    PlaybackFailed(String),
    #[error("Device not found")]
    DeviceNotFound,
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
    // We hold a sender to control the background audio thread
    command_tx: Mutex<Option<Sender<AudioCommand>>>,
    preferred_device: Mutex<Option<String>>,
    // Shared state with the background thread
    is_playing: Arc<AtomicBool>,
    current_title: Mutex<String>,
}

#[uniffi::export]
impl SomaPlayer {
    #[uniffi::constructor]
    pub fn new() -> Self {
        Self {
            command_tx: Mutex::new(None),
            preferred_device: Mutex::new(None),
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

    pub fn get_available_devices(&self) -> Vec<String> {
        let host = cpal::default_host();
        match host.output_devices() {
            Ok(devices) => devices.filter_map(|d| d.name().ok()).collect(),
            Err(_) => vec![],
        }
    }

    pub fn set_output_device(&self, device_name: Option<String>) {
        let mut guard = self.preferred_device.lock().unwrap();
        *guard = device_name;
    }

    pub fn play_focus(&self, json_config: String, volume: f32) -> Result<(), PlayerError> {
        let config = FocusTextureConfig::from_json(&json_config)
            .map_err(|e| PlayerError::InvalidConfiguration(e.to_string()))?;
        self.play_internal(config, volume)
    }

    pub fn play_default_focus(&self, volume: f32) -> Result<(), PlayerError> {
        self.play_internal(FocusTextureConfig::comfortable(), volume)
    }

    /// Render a focus texture to a WAV file (offline, no speaker output).
    /// Returns the absolute path of the written file.
    pub fn render_to_wav(
        &self,
        json_config: String,
        volume: f32,
        duration_secs: u32,
        output_path: String,
    ) -> Result<String, PlayerError> {
        let config = FocusTextureConfig::from_json(&json_config)
            .map_err(|e| PlayerError::InvalidConfiguration(e.to_string()))?;

        let options = WavRenderOptions {
            sample_rate: 44_100,
            duration_secs: duration_secs as f64,
            volume,
        };

        render_focus_texture_to_wav_file(config, &output_path, options, 26)
            .map_err(|e| PlayerError::PlaybackFailed(e.to_string()))?;

        Ok(output_path)
    }

    pub fn stop(&self) {
        let mut guard = self.command_tx.lock().unwrap();
        if let Some(tx) = guard.take() {
            // Sending the signal (or dropping the sender) will cause the receiver to unblock
            let _ = tx.send(AudioCommand::Stop);
        }
        // State update happens in the thread, but we can optimistically set it here too if we want immediate feedback
        // However, the thread handles the reliable transition to false.
    }
}

impl SomaPlayer {
    fn play_internal(&self, config: FocusTextureConfig, volume: f32) -> Result<(), PlayerError> {
        // Stop existing stream if any
        self.stop();

        let (tx, rx) = channel();

        // Capture preferred device name
        let device_name = self.preferred_device.lock().unwrap().clone();

        // Clone the is_playing flag for the thread
        let is_playing_flag = self.is_playing.clone();

        {
            let mut guard = self.command_tx.lock().unwrap();
            *guard = Some(tx);
        }

        thread::spawn(move || {
            // Mark as playing
            is_playing_flag.store(true, Ordering::SeqCst);

            let stream_result = if let Some(name) = device_name {
                let host = cpal::default_host();
                if let Some(device) = host.output_devices().ok().and_then(|mut devices| {
                    devices.find(|d| d.name().ok().as_deref() == Some(&name))
                }) {
                    device
                        .default_output_config()
                        .map_err(|e| anyhow::anyhow!("Failed to read output config: {}", e))
                        .and_then(|output_config| {
                            create_focus_texture_stream(
                                &device,
                                &output_config.into(),
                                config,
                                volume,
                                26,
                            )
                        })
                } else {
                    // Fallback to default if preferred not found, or error out?
                    // For robustness, let's error so user knows
                    Err(anyhow::anyhow!("Preferred device '{}' not found", name))
                }
            } else {
                play_focus_texture(config, volume, 26)
            };

            // We create the stream on this thread. It must stay on this thread.
            match stream_result {
                Ok(_stream) => {
                    // Stream is playing. Block this thread until we receive a stop signal.
                    let _ = rx.recv();
                }
                Err(e) => {
                    eprintln!("Failed to play focus texture: {}", e);
                }
            }

            // Mark as stopped when thread exits (stream dropped)
            is_playing_flag.store(false, Ordering::SeqCst);
        });

        Ok(())
    }
}

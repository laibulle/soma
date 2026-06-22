use cpal::traits::DeviceTrait;
use soma_core::audio_engine;
use soma_core::focus_texture::FocusTextureConfig;
use wasm_bindgen::prelude::*;

// Expose the panic hook for better debugging in the browser
#[wasm_bindgen]
pub fn init_panic_hook() {
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
pub struct SomaPlayer {
    // We must keep the stream alive.
    // In cpal, the stream plays as long as this object is not dropped.
    // However, cpal::Stream is not Send/Sync automatically in all cases,
    // but for WASM it's usually fine to hold it here.
    // We wrap it in Option to allow stopping/replacing it.
    stream: Option<cpal::Stream>,
}

#[wasm_bindgen]
impl SomaPlayer {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self { stream: None }
    }

    /// Play a focus texture provided as a JSON string.
    /// Volume is a float between 0.0 and 1.0.
    #[wasm_bindgen]
    pub fn play_focus_json(&mut self, json_data: &str, volume: Option<f32>) -> Result<(), JsValue> {
        let config = FocusTextureConfig::from_json(json_data)
            .map_err(|e| JsValue::from_str(&format!("Failed to parse focus JSON: {}", e)))?;

        self.play(config, volume.unwrap_or(1.0))
    }

    /// Play a focus texture (internal helper)
    fn play(&mut self, config: FocusTextureConfig, volume: f32) -> Result<(), JsValue> {
        // Stop existing stream if any
        self.stream = None;

        let host = cpal::default_host();
        use cpal::traits::HostTrait;

        let device = host
            .default_output_device()
            .ok_or_else(|| JsValue::from_str("No audio output device found"))?;

        let output_config = device
            .default_output_config()
            .map_err(|e| JsValue::from_str(&format!("Audio config error: {}", e)))?;
        let stream = audio_engine::create_focus_texture_stream(
            &device,
            &output_config.into(),
            config,
            volume,
            26,
        )
        .map_err(|e| JsValue::from_str(&format!("Audio error: {}", e)))?;

        self.stream = Some(stream);

        Ok(())
    }

    #[wasm_bindgen]
    pub fn stop(&mut self) {
        self.stream = None;
    }
}

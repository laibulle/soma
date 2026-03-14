use soma_core::audio_engine;
use soma_core::scene::Scene;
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

    /// Play a scene provided as a JSON string.
    /// Optionally accepts atmosphere audio data (mp3 bytes) to bypass file loading.
    /// Volume is a float between 0.0 and 1.0.
    #[wasm_bindgen]
    pub fn play_scene_json(
        &mut self,
        json_data: &str,
        atmosphere_data: Option<Vec<u8>>,
        volume: Option<f32>,
    ) -> Result<(), JsValue> {
        let scene: Scene = serde_json::from_str(json_data)
            .map_err(|e| JsValue::from_str(&format!("Failed to parse scene JSON: {}", e)))?;

        self.play(scene, atmosphere_data.as_deref(), volume.unwrap_or(1.0))
    }

    /// Play a scene (internal helper)
    fn play(
        &mut self,
        scene: Scene,
        atmosphere_data: Option<&[u8]>,
        volume: f32,
    ) -> Result<(), JsValue> {
        // Stop existing stream if any
        self.stream = None;

        let host = cpal::default_host();
        use cpal::traits::HostTrait;

        let device = host
            .default_output_device()
            .ok_or_else(|| JsValue::from_str("No audio output device found"))?;

        let stream = audio_engine::play_scene_on_device(scene, volume, &device, atmosphere_data)
            .map_err(|e| JsValue::from_str(&format!("Audio error: {}", e)))?;

        self.stream = Some(stream);

        Ok(())
    }

    #[wasm_bindgen]
    pub fn stop(&mut self) {
        self.stream = None;
    }
}

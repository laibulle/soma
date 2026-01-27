use wasm_bindgen::prelude::*;
use soma_core::scene::Scene;
use soma_core::audio_engine;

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

    /// Play a scene provided as a JSON string
    #[wasm_bindgen]
    pub fn play_scene_json(&mut self, json_data: &str) -> Result<(), JsValue> {
        let scene: Scene = serde_json::from_str(json_data)
            .map_err(|e| JsValue::from_str(&format!("Failed to parse scene JSON: {}", e)))?;
        
        self.play(scene)
    }

    /// Play a scene (internal helper)
    fn play(&mut self, scene: Scene) -> Result<(), JsValue> {
        // Stop existing stream if any
        self.stream = None;

        // In the browser, we often need to resume the AudioContext context 
        // after a user gesture, but cpal handles the creation.
        // If the context is suspended, cpal might not auto-resume it 
        // depending on the browser policy. Usually the JS side calls this 
        // inside a click handler.

        let stream = audio_engine::play_scene(scene, 1.0)
            .map_err(|e| JsValue::from_str(&format!("Audio error: {}", e)))?;

        self.stream = Some(stream);
        
        Ok(())
    }

    #[wasm_bindgen]
    pub fn stop(&mut self) {
        self.stream = None;
    }
}

# Algorithm Improvements & Brain.fm Reference

This document outlines necessary improvements to the Soma audio engine based on Brain.fm's algorithm, focusing on ambient complexity and smooth transitions.

## 1. Ambient Complexity & Composition

To address the issue of the ambient sound being "too simple," we must move towards a hybrid human-AI composition model with specific acoustic characteristics.

### Key Principles

*   **Hybrid Composition:** Use human-composed musical "blocks" or motifs rather than pure algorithmic generation. The AI's role is arrangement (ordering/layering), not raw sound generation.
*   **Tempo & Alignment:**
    *   Set global tempo to **120 BPM (2 Hz)**.
    *   This aligns the **16 Hz modulation** frequency with **32nd notes** ($2 \text{ Hz} \times 8 = 16 \text{ Hz}$), turning the neurological effect into a musical rhythmic texture rather than a mechanical buzz.
*   **Frequency-Specific Modulation:**
    *   Apply Amplitude Modulation (AM) primarily to the **Low-Mid frequency range (200 Hz - 1 kHz)**.
    *   **Avoid** modulating high frequencies to prevent "roughness" and listening fatigue.
*   **Spatialization:**
    *   Implement **HRTFs (Head-Related Transfer Functions)** to externalize sound.
    *   Goal: Create the illusion that sound is coming from the room/environment, not from "inside" the user's head (which causes fatigue).
*   **Salience Reduction:**
    *   Maintain constant **textural density** (number/type of active instruments).
    *   Avoid sudden spikes in volume, vocals, or sharp pitch changes (hooks) that trigger the brain's salience network (attention-grabbing).

### Implementation Strategy

1.  **Block System:** Define `AudioBlock` structures containing pre-composed stems (Pad, Texture, Bass, Melody).
2.  **Spectral Filtering:** Split the signal chain. Apply the 16Hz LFO only to the band-passed 200Hz-1kHz signal, then mix back with high frequencies.
3.  **3D Audio:** Integrate a spatial audio DSP chain (binaural panning) for each block.

## 2. Smoothing Transitions

To fix "aggressive" transitions, we must implement strict grid alignment and parameter ramping.

### Key Principles

*   **Grid-Locked Transitions:**
    *   Transitions between blocks must **only** occur at musical boundaries (e.g., end of a 4-bar or 8-bar phrase).
    *   Never switch immediately upon a logic trigger. Queue the change for the next `MeasureStart`.
*   **Global LFO Phase:**
    *   The 16Hz modulation LFO must be a **Global Singleton**.
    *   It does **not** reset when blocks change. This ensures the "wobble" phase is continuous across track switches.
*   **State Crossfading:**
    *   Use **Equal Power Crossfades** (linear gain ramping) over 2-5 seconds when switching layers.
    *   **Preserve Playback Position:** If fading from *Block A* to *Block B*, start *Block B* at the exact same measure/beat index as *Block A*, not from the beginning.
*   **Parameter Ramping:**
    *   Never instant-switch parameters (e.g., Modulation Depth 0.0 -> 0.8).
    *   Use **Linear Interpolation (Lerp)** over long durations (10-30 seconds) for intensity changes.

### Implementation Strategy

1.  **Global Clock:** Implement a sample-accurate global clock that broadcasts `Beat` and `Measure` events.
2.  **Transition Queue:** The `Scene` manager should not swap sources immediately but schedule a `Crossfade` event at the next `Measure` boundary.
3.  **Ramped Values:** Replace all instant `set_value()` calls with `ramp_to(target, duration)` logic in the DSP engine.

## Summary Checklist

- [ ] **Lock Tempo:** Fixed 120 BPM.
- [ ] **Band-Split Modulation:** Apply 16Hz AM only to 200Hz-1kHz.
- [ ] **Global LFO:** Ensure phase continuity across scenes.
- [ ] **Grid Quantization:** Queue transitions to occur on bar lines.
- [ ] **Crossfader:** Implement equal-power crossfading (2-5s) preserving relative track position.

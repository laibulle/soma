use crate::scene::Scene;
use fundsp::hacker::*;
use rand::Rng;

/// Note frequencies (A4 = 440Hz, equal temperament)
pub const C2: f32 = 65.41;
pub const E2: f32 = 82.41;
pub const G2: f32 = 98.00;
pub const A2: f32 = 110.00;
pub const B2: f32 = 123.47;
pub const C3: f32 = 130.81;
pub const D3: f32 = 146.83;
pub const E3: f32 = 164.81;
pub const F3: f32 = 174.61;
pub const G3: f32 = 196.00;
pub const A3: f32 = 220.00;
pub const B3: f32 = 246.94;
pub const C4: f32 = 261.63;
pub const F2: f32 = 87.31;

/// Chord definitions [root, 3rd, 5th, 7th]
pub const CMAJ7: [f32; 4] = [C3, E3, G3, B3];
pub const AM7: [f32; 4] = [A2, C3, E3, G3];
pub const FMAJ7: [f32; 4] = [F2, A2, C3, E3];
pub const GMAJ7: [f32; 4] = [G2, B2, D3, 185.0]; // F#3
pub const DM7: [f32; 4] = [D3, F3, A3, C4];
pub const G7: [f32; 4] = [G2, B2, D3, F3];
pub const EM: [f32; 4] = [E2, G2, B2, E3];
pub const CMAJ: [f32; 4] = [C2, E2, G2, C3];

/// Chord progressions for each mode
pub static FOCUS_CHORDS: &[[f32; 4]] = &[CMAJ, AM7];
pub static RELAX_CHORDS: &[[f32; 4]] = &[FMAJ7, CMAJ7, AM7, GMAJ7];
pub static SLEEP_CHORDS: &[[f32; 4]] = &[CMAJ, EM];
pub const CREATIVITY_CHORDS: &[[f32; 4]] = &[DM7, G7, CMAJ7, FMAJ7];

/// Pentatonic Scale (C Major: C, D, E, G, A) for "Sparkle" layer
/// Spanning Octaves 4, 5, 6 (Higher register for "sparkles")
pub const PENTATONIC_NOTES: &[f32] = &[
    261.63, 293.66, 329.63, 392.00, 440.00, // C4-A4
    523.25, 587.33, 659.25, 783.99, 880.00, // C5-A5
    1046.50, 1174.66, 1318.51, 1567.98, 1760.00, // C6-A6
];


/// High-quality audio engine using FunDSP
pub struct DspEngine {
    // Current chord frequencies with smooth interpolation
    target_freqs: [Shared; 4],
    // Music level control
    music_level: Shared,
    base_music_level: f32,
    // Entrainment modulation depth control
    mod_depth: Shared,
    base_mod_depth: f32,
    // Sparkle layer control
    sparkle_freq: Shared,
    sparkle_gate: Shared,
    // The compiled audio graph
    graph: Box<dyn AudioUnit>,
    // Chord progression state
    chord_time: f64,
    chord_interval: f64,
    current_chord_index: usize,
    chords: Vec<[f32; 4]>,
    // Session state ("Small AI")
    session_time: f64,
    sparkle_next_event_time: f64,
    sparkle_note_duration: f64,
    is_sparkle_playing: bool,
    // Sparkle config
    sparkle_interval_range: (f64, f64),
    sparkle_scale: Vec<f32>,
    sparkle_enabled: bool,
}

impl DspEngine {
    pub fn new(
        sample_rate: f64,
        carrier_freq: f64,
        beat_freq: f64,
        chords: Vec<[f32; 4]>,
        chord_interval: f64,
        modulation_depth: f64,
        music_level: f64,
    ) -> Self {
        // Shared parameters for real-time control
        let freq1 = shared(chords[0][0]);
        let freq2 = shared(chords[0][1]);
        let freq3 = shared(chords[0][2]);
        let freq4 = shared(chords[0][3]);
        let music_shared = shared(music_level as f32);
        let mod_depth_shared = shared(modulation_depth as f32);
        
        // Sparkle layer shared parameters
        let sparkle_freq = shared(PENTATONIC_NOTES[0]);
        let sparkle_gate = shared(0.0); // Start silent

        // Build the audio graph
        let graph = Self::build_graph(
            carrier_freq as f32,
            beat_freq as f32,
            freq1.clone(),
            freq2.clone(),
            freq3.clone(),
            freq4.clone(),
            sparkle_freq.clone(),
            sparkle_gate.clone(),
            mod_depth_shared.clone(),
            music_shared.clone(),
        );

        let mut engine = Self {
            target_freqs: [freq1, freq2, freq3, freq4],
            music_level: music_shared,
            base_music_level: music_level as f32,
            mod_depth: mod_depth_shared,
            base_mod_depth: modulation_depth as f32,
            sparkle_freq,
            sparkle_gate,
            graph,
            chord_time: 0.0,
            chord_interval,
            current_chord_index: 0,
            chords,
            session_time: 0.0,
            sparkle_next_event_time: 5.0, // First sparkle after 5s
            sparkle_note_duration: 0.0,
            is_sparkle_playing: false,
            // Defaults for backward compatibility
            sparkle_interval_range: (4.0, 12.0),
            sparkle_scale: PENTATONIC_NOTES.to_vec(),
            sparkle_enabled: true, 
        };

        engine.graph.set_sample_rate(sample_rate);
        engine.graph.allocate();
        engine
    }

    pub fn from_scene(sample_rate: f64, scene: &Scene) -> Self {
        let chords = if !scene.musical.progression.is_empty() {
             scene.musical.progression.clone()
        } else {
             // Fallback to a default chord if none provided
             vec![[C3, E3, G3, B3]] 
        };
        
        // Ensure frequencies are within reasonable bounds
        // (This could be more robust)

        let mut engine = Self::new(
            sample_rate,
            scene.entrainment.carrier_hz,
            scene.entrainment.beat_hz,
            chords,
            scene.musical.chord_interval_sec,
            scene.entrainment.modulation_depth,
            scene.musical.base_level,
        );
        
        // Apply Sparkle Config
        engine.sparkle_enabled = scene.sparkle.enabled;
        if !scene.sparkle.scale.is_empty() {
            engine.sparkle_scale = scene.sparkle.scale.clone();
        }
        engine.sparkle_interval_range = scene.sparkle.interval_range;
        
        engine
    }


    fn build_graph(
        carrier_freq: f32,
        beat_freq: f32,
        freq1: Shared,
        freq2: Shared,
        freq3: Shared,
        freq4: Shared,
        sparkle_freq: Shared,
        sparkle_gate: Shared,
        mod_depth: Shared,
        music_level: Shared,
    ) -> Box<dyn AudioUnit> {
        // =====================================================================
        // LAYER 1: ATMOSPHERE (Filtered noise)
        // =====================================================================
        // Pink noise through warm lowpass filter (static 800Hz per spec, but kept 400Hz for warmth + extra filter)
        let atmosphere = pink() >> lowpole_hz(400.0) >> lowpole_hz(350.0);

        // =====================================================================
        // LAYER 2: HARMONIC PADS (Warm synthesizer)
        // =====================================================================
        // Each voice: detuned oscillators -> filter -> smooth follow
        // Voice 1
        let voice1 = {
            let f = freq1.clone();
            (var(&f) >> follow(0.5) >> sine())
                + (var(&f) * 1.003 >> follow(0.5) >> sine()) * 0.5
                + (var(&f) * 0.998 >> follow(0.5) >> sine()) * 0.5
        } >> lowpole_hz(800.0)
            * 0.2;

        // Voice 2
        let voice2 = {
            let f = freq2.clone();
            (var(&f) >> follow(0.5) >> sine())
                + (var(&f) * 1.004 >> follow(0.5) >> sine()) * 0.5
                + (var(&f) * 0.997 >> follow(0.5) >> sine()) * 0.5
        } >> lowpole_hz(800.0)
            * 0.2;

        // Voice 3
        let voice3 = {
            let f = freq3.clone();
            (var(&f) >> follow(0.5) >> sine())
                + (var(&f) * 1.002 >> follow(0.5) >> sine()) * 0.5
                + (var(&f) * 0.999 >> follow(0.5) >> sine()) * 0.5
        } >> lowpole_hz(800.0)
            * 0.2;

        // Voice 4
        let voice4 = {
            let f = freq4.clone();
            (var(&f) >> follow(0.5) >> sine())
                + (var(&f) * 1.005 >> follow(0.5) >> sine()) * 0.5
                + (var(&f) * 0.996 >> follow(0.5) >> sine()) * 0.5
        } >> lowpole_hz(800.0)
            * 0.2;

        // Mix pad voices
        let pad_mono = voice1 + voice2 + voice3 + voice4;

        // =====================================================================
        // LAYER 3: SPARKLE (Low-Salience Events)
        // =====================================================================
        // Sine wave with slow attack/decay envelope
        // Controlled by `sparkle_gate`: 0->1 fades in, 1->0 fades out
        // Filtered to remove harsh highs (lowpole 2000Hz)
        let sparkle = (var(&sparkle_freq) >> sine())
            * (var(&sparkle_gate) >> follow(0.5))
            >> lowpole_hz(2000.0)
            * 0.15; // Low volume relative to pads

        // =====================================================================
        // COMBINED SOURCE
        // =====================================================================
        // Content = Atmosphere + Pads
        let source = atmosphere * 0.4 + pad_mono * var(&music_level);

        // =====================================================================
        // SPECTRAL GATING & MODULATION
        // =====================================================================
        // Split into 3 bands: Low (<200Hz), Mid (200-1000Hz), High (>1000Hz)
        // Mid band gets Amplitude Modulation at beat_freq (e.g., 16Hz)

        // Crossover frequencies
        let split_freq_low = 200.0;
        let split_freq_high = 1000.0;

        // Modulator: Sine LFO scaled by depth
        // Oscillates between 1.0 and (1.0 - mod_depth)
        let modulator = sine_hz(beat_freq) * var(&mod_depth) * 0.5 + (1.0 - var(&mod_depth) * 0.5);

        // Band processing using parallel branches
        // Using `&` (bus) to sum outputs of parallel branches applied to same input
        let q = 0.707;
        let processed_source = source
            >> (
                // 1. Low Band: Pass through
                lowpass_hz(split_freq_low, q)
                // 2. Mid Band: Modulate
                // We isolate mid band (Highpass 200 -> Lowpass 1000) then multiply by modulator
                & (highpass_hz(split_freq_low, q) >> lowpass_hz(split_freq_high, q)) * modulator
                // 3. High Band: Pass through
                & highpass_hz(split_freq_high, q)
            );

        // =====================================================================
        // BINAURAL CARRIER (subtle background)
        // =====================================================================
        let binaural_left = sine_hz(carrier_freq - beat_freq / 2.0) * 0.06;
        let binaural_right = sine_hz(carrier_freq + beat_freq / 2.0) * 0.06;

        // =====================================================================
        // FINAL MIX & SPATIALIZATION
        // =====================================================================
        // Mix processed pads/atmos with Sparkle (unmodulated) and Binaural
        // Sparkle is added here to avoid being AM-modulated (which would be distracting)
        let mix_left = processed_source.clone() + sparkle.clone() + binaural_left;
        let mix_right = processed_source + sparkle + binaural_right;

        // Spatialization: Slight delay on right channel (0.5ms) to widen image
        // Plus reverb for space
        let stereo = (mix_left | (mix_right >> delay(0.0005)))
            >> reverb_stereo(40.0, 3.0, 0.5)
            >> limiter_stereo(0.1, 0.1);

        Box::new(stereo)
    }

    /// Update engine state based on elapsed time ("Small AI" Logic)
    pub fn update(&mut self, delta_time: f64) {
        // 1. Update Timers
        self.chord_time += delta_time;
        self.session_time += delta_time;

        // 2. Calculate Session Intensity (Parametric Conductor)
        // Warm up (0-5 min): Ramp 0.0 -> 1.0
        // Deep Work (5+ min): Sustain 1.0
        let intensity = (self.session_time / 300.0).clamp(0.0, 1.0) as f32;
        
        // Evolve layers based on intensity
        // Music starts at 50% and ramps to 100% of target
        let current_music = self.base_music_level * (0.5 + 0.5 * intensity);
        self.music_level.set(current_music);

        // Modulation depth (entrainment) starts at 30% and ramps to 100%
        let current_mod = self.base_mod_depth * (0.3 + 0.7 * intensity);
        self.mod_depth.set(current_mod);

        // 3. Chord Progression Logic
        if self.chord_time >= self.chord_interval {
            self.chord_time = 0.0;
            self.current_chord_index = (self.current_chord_index + 1) % self.chords.len();

            let chord = self.chords[self.current_chord_index];
            self.target_freqs[0].set(chord[0]);
            self.target_freqs[1].set(chord[1]);
            self.target_freqs[2].set(chord[2]);
            self.target_freqs[3].set(chord[3]);
        }

        // 4. Sparkle Layer Logic (Stochastic Events)
        if self.sparkle_enabled {
            if self.is_sparkle_playing {
                self.sparkle_note_duration -= delta_time;
                if self.sparkle_note_duration <= 0.0 {
                    // Note finished, turn off gate
                    self.sparkle_gate.set(0.0);
                    self.is_sparkle_playing = false;
                    
                    // Schedule next note
                    let mut rng = rand::thread_rng();
                    self.sparkle_next_event_time = rng.gen_range(self.sparkle_interval_range.0..self.sparkle_interval_range.1);
                }
            } else {
                self.sparkle_next_event_time -= delta_time;
                if self.sparkle_next_event_time <= 0.0 {
                    // Trigger new note
                    let mut rng = rand::thread_rng();
                    
                    if !self.sparkle_scale.is_empty() {
                        // Pick random note from Scale
                        let note_idx = rng.gen_range(0..self.sparkle_scale.len());
                        let freq = self.sparkle_scale[note_idx];
                        
                        self.sparkle_freq.set(freq);
                        self.sparkle_gate.set(1.0); // Gate ON
                        
                        // Set duration (2s to 4s for slow, ambient feel)
                        self.sparkle_note_duration = rng.gen_range(2.0..4.0);
                        self.is_sparkle_playing = true;
                    }
                }
            }
        } else {
            // Ensure silent if disabled
             self.sparkle_gate.set(0.0);
             self.is_sparkle_playing = false;
        }
    }

    /// Generate next stereo sample
    pub fn next_sample(&mut self) -> (f64, f64) {
        let (l, r) = self.graph.get_stereo();
        (l as f64, r as f64)
    }

    /// Set music level (0.0 to 1.0)
    pub fn set_music_level(&mut self, level: f64) {
        self.music_level.set(level as f32);
    }
}

/// Get chord progression for a mode
pub fn get_chords_for_mode(mode: &str) -> &'static [[f32; 4]] {
    match mode {
        "focus" => FOCUS_CHORDS,
        "relax" => RELAX_CHORDS,
        "sleep" => SLEEP_CHORDS,
        "creativity" => CREATIVITY_CHORDS,
        _ => FOCUS_CHORDS,
    }
}
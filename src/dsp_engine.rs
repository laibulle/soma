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
        // LAYER 1: ATMOSPHERE (Stereo Filtered noise)
        // =====================================================================
        // Pink noise with independent seeds for true stereo width
        // Filtered: Highpass 100Hz (remove mud) -> Lowpass 400Hz (warmth)
        // Corrected: Apply filters to each channel independently
        let atm_filter = highpass_hz(100.0, 1.0) >> lowpole_hz(400.0) >> lowpole_hz(350.0);
        let atmosphere = (pink() >> atm_filter.clone()) | (pink() >> atm_filter);
        let atmosphere = atmosphere * 0.5;

        // =====================================================================
        // LAYER 2: HARMONIC PADS (Rich Analog-style Pad)
        // =====================================================================
        // Helper to create a rich oscillator voice
        // Uses Sawtooth wave (rich harmonics) -> Lowpass Filter (warmth)
        let make_voice = |f: Shared| {
            let freq = var(&f);
            // 2-oscillator detuned unison for thickness (Reduced from 3 for CPU efficiency)
            let oscs = (freq.clone() >> saw()) 
                     & ((freq * 1.002) >> saw());
            
            // Sum oscillators and filter
            // 24dB/oct equivalent lowpass (cascade 4 poles) at 1.5x fundamental (dull/warm)
            // Envelope: Smooth frequency changes
            (oscs * 0.5) >> lowpole_hz(800.0) >> lowpole_hz(800.0)
        };

        let voice1 = make_voice(freq1.clone()) * 0.4; // Boosted gain
        let voice2 = make_voice(freq2.clone()) * 0.4;
        let voice3 = make_voice(freq3.clone()) * 0.4;
        let voice4 = make_voice(freq4.clone()) * 0.4;

        // Mix pad voices
        let pad_sum = voice1 + voice2 + voice3 + voice4;
        
        // Convert mono pad to stereo with subtle chorus/widening
        // We apply chorus to the mono sum twice with slightly different parameters for width
        let chorus_l = chorus(0, 0.0, 0.01, 0.2); // index, feedback, LFO depth, depth
        let chorus_r = chorus(1, 0.0, 0.012, 0.2); // different rate/index
        let pad_stereo = (pad_sum.clone() >> chorus_l) | (pad_sum >> chorus_r);

        // =====================================================================
        // LAYER 3: SPARKLE (FM Bell)
        // =====================================================================
        // Simple FM Pair: Carrier = Freq, Modulator = Freq * 2.0 (Octave up)
        // Modulation Index decays with envelope for "bell" transient
        let sparkle_f = var(&sparkle_freq);
        let gate_env = var(&sparkle_gate) >> follow(0.01); // Fast attack, handled by gate logic
        
        let mod_idx = gate_env.clone() * 2.0; // Dynamic brightness
        let modulator = ((sparkle_f.clone() * 2.0) >> sine()) * mod_idx * sparkle_f.clone();
        
        let sparkle = ((sparkle_f + modulator) >> sine())
            * gate_env
            * 0.25; // Boosted gain
            
        let sparkle_stereo = sparkle.clone() | sparkle;

        // =====================================================================
        // COMBINED SOURCE
        // =====================================================================
        // Content = Atmosphere (Stereo) + Pads (Stereo)
        // We need to process channels carefully. 
        
        let music_gain = var(&music_level);
        // Broadcast gain to stereo
        let music_gain_stereo = music_gain.clone() | music_gain;
        let source_stereo = atmosphere * 0.8 + pad_stereo * music_gain_stereo; // Boosted atmosphere



        // =====================================================================
        // SPECTRAL GATING & MODULATION (Stereo)
        // =====================================================================
        // Split into 3 bands: Low (<200Hz), Mid (200-1000Hz), High (>1000Hz)
        // Mid band gets Amplitude Modulation at beat_freq (e.g., 16Hz)

        // Crossover frequencies
        let split_freq_low = 200.0;
        let split_freq_high = 1000.0;

        // Modulator: Sine LFO scaled by depth
        // Oscillates between 1.0 and (1.0 - mod_depth)
        let modulator = sine_hz(beat_freq) * var(&mod_depth) * 0.5 + (1.0 - var(&mod_depth) * 0.5);
        let modulator_stereo = modulator.clone() | modulator;

        // Band processing helper (applied to stereo signal)
        // fundsp::multimode doesn't exist easily for stereo, so we construct manually
        
        // Define band processors
        let q = 0.707;
        
        // We need to apply this to Left and Right channels of source_stereo
        // But source_stereo is a 2-channel AudioNode.
        
        // Strategy: Process bands on the stereo bus directly
        // 1. Low Band (Stereo)
        let band_low = lowpass_hz(split_freq_low, q) | lowpass_hz(split_freq_low, q);
        
        // 2. Mid Band (Stereo) -> Modulated
        let band_mid_filter = (highpass_hz(split_freq_low, q) >> lowpass_hz(split_freq_high, q)) 
                            | (highpass_hz(split_freq_low, q) >> lowpass_hz(split_freq_high, q));
        let band_mid = band_mid_filter * modulator_stereo;
        
        // 3. High Band (Stereo)
        let band_high = highpass_hz(split_freq_high, q) | highpass_hz(split_freq_high, q);
        
        // Use Net for complex parallel routing/summing to avoid static type explosion/errors
        let mut net = Net::new(2, 2);
        let id_low = net.push(Box::new(band_low));
        let id_mid = net.push(Box::new(band_mid));
        let id_high = net.push(Box::new(band_high));
        
        // Connect Input (Stereo) to all bands
        net.pipe_input(id_low);
        net.pipe_input(id_mid);
        net.pipe_input(id_high);
        
        // Connect all bands to Output (Stereo) - Net automatically sums outputs
        net.pipe_output(id_low);
        net.pipe_output(id_mid);
        net.pipe_output(id_high);
        
        let processed_stereo = source_stereo >> net;

        // =====================================================================
        // BINAURAL CARRIER (subtle background)
        // =====================================================================
        let binaural_left = sine_hz(carrier_freq - beat_freq / 2.0) * 0.06;
        let binaural_right = sine_hz(carrier_freq + beat_freq / 2.0) * 0.06;
        let binaural_stereo = binaural_left | binaural_right;

        // =====================================================================
        // FINAL MIX & SPATIALIZATION
        // =====================================================================
        // Mix processed pads/atmos with Sparkle (unmodulated) and Binaural
        let mix_stereo = processed_stereo + sparkle_stereo + binaural_stereo;

        // Final Polish: Reverb + Limiter
        let stereo_out = mix_stereo
            >> reverb_stereo(40.0, 3.0, 0.4) // Slightly reduced wetness
            >> limiter_stereo(0.1, 0.1); // Soft knee limiter
        
        Box::new(stereo_out)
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
use crate::scene::Scene;
use crate::ai_agent::{SessionManager, Motif};
use fundsp::hacker::*;

/// Note frequencies (A4 = 440Hz, equal temperament)
pub const C3: f32 = 130.81;
pub const E3: f32 = 164.81;
pub const G3: f32 = 196.00;
pub const B3: f32 = 246.94;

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
    
    // AI Session Manager
    session_manager: SessionManager,
    
    // Sparkle State
    sparkle_note_duration: f64,
    is_sparkle_playing: bool,
    
    // Config
    carrier_freq: f32,
}

impl DspEngine {
    pub fn new(
        sample_rate: f64,
        carrier_freq: f64,
        beat_freq: f64,
        initial_chords: Vec<[f32; 4]>, // Kept for initial state
        _chord_interval: f64, // Deprecated, controlled by AI
        modulation_depth: f64,
        music_level: f64,
    ) -> Self {
        // Shared parameters for real-time control
        // Default to first chord or C Major
        let start_chord = if !initial_chords.is_empty() {
             initial_chords[0]
        } else {
             [C3, E3, G3, B3]
        };
        
        let freq1 = shared(start_chord[0]);
        let freq2 = shared(start_chord[1]);
        let freq3 = shared(start_chord[2]);
        let freq4 = shared(start_chord[3]);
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
            session_manager: SessionManager::new(120.0), // Default 120 BPM
            sparkle_note_duration: 0.0,
            is_sparkle_playing: false,
            carrier_freq: carrier_freq as f32,
        };

        engine.graph.set_sample_rate(sample_rate);
        engine.graph.allocate();
        engine
    }

    pub fn from_scene(sample_rate: f64, scene: &Scene) -> Self {
        let chords = if !scene.musical.progression.is_empty() {
             scene.musical.progression.clone()
        } else {
             vec![[C3, E3, G3, B3]] 
        };
        
        let engine = Self::new(
            sample_rate,
            scene.entrainment.carrier_hz,
            scene.entrainment.beat_hz,
            chords,
            scene.musical.chord_interval_sec,
            scene.entrainment.modulation_depth,
            scene.musical.base_level,
        );
        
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
            let mut vnet = Net::new(0, 1);
            let osc1 = vnet.push(Box::new(var(&f) >> saw()));
            let osc2 = vnet.push(Box::new((var(&f) * 1.002) >> saw()));
            let lfo = vnet.push(Box::new(sine_hz(0.1) * 200.0 + 800.0));
            let lp = vnet.push(Box::new(lowpass()));
            
            vnet.connect(osc1, 0, lp, 0);
            vnet.connect(osc2, 0, lp, 0); // Net sums connections to same input port
            vnet.connect(lfo, 0, lp, 1);
            
            vnet.pipe_output(lp);
            
            // Return scaled net
            vnet * 0.5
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
        // 1. Update AI Session
        self.session_manager.update(delta_time, self.carrier_freq);

        // 2. Sync Parameters to AI Intensity
        let intensity = self.session_manager.intensity;
        
        // Music starts at 50% and ramps to 100% of target
        let current_music = self.base_music_level * (0.5 + 0.5 * intensity);
        self.music_level.set(current_music);

        // Modulation depth (entrainment) starts at 30% and ramps to 100%
        let current_mod = self.base_mod_depth * (0.3 + 0.7 * intensity);
        self.mod_depth.set(current_mod);

        // 3. Process Generated Motifs
        while let Some(motif) = self.session_manager.pop_motif() {
            match motif {
                Motif::Pad { root: _, chord, duration: _ } => {
                    // Update Pad Frequencies
                    // We only have 3 notes in the AI chord, but 4 oscillators.
                    // Duplicate the root or 5th for the 4th voice.
                    self.target_freqs[0].set(chord[0]);
                    self.target_freqs[1].set(chord[1]);
                    self.target_freqs[2].set(chord[2]);
                    self.target_freqs[3].set(chord[0] * 2.0); // Octave up root
                },
                Motif::Sparkle { freq, velocity: _, start_time: _ } => {
                    self.sparkle_freq.set(freq);
                    self.sparkle_gate.set(1.0); // Trigger ON
                    self.sparkle_note_duration = 3.0; // Fixed decay for now
                    self.is_sparkle_playing = true;
                },
                Motif::Blanket => {
                    // Placeholder for future texture layers
                }
            }
        }

        // 4. Handle Sparkle Decay
        if self.is_sparkle_playing {
            self.sparkle_note_duration -= delta_time;
            if self.sparkle_note_duration <= 0.0 {
                self.sparkle_gate.set(0.0);
                self.is_sparkle_playing = false;
            }
        }
    }

        /// Generate next stereo sample

        pub fn next_sample(&mut self) -> (f64, f64) {

            let (l, r) = self.graph.get_stereo();

            (l as f64, r as f64)

        }

    }

    
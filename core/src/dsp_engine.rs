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

#[derive(Clone, Copy, PartialEq)]
enum ActiveVoice {
    A,
    B,
}

/// High-quality audio engine using FunDSP
pub struct DspEngine {
    // Dual Voice Architecture for Crossfading
    voice_a_freqs: [Shared; 4],
    voice_b_freqs: [Shared; 4],
    
    // Crossfader control (0.0 = Voice A, 1.0 = Voice B)
    crossfader: Shared,
    crossfade_target: f32,
    crossfade_current: f32,
    active_voice: ActiveVoice,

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
        atmosphere_enabled: bool,
        entrainment_enabled: bool,
    ) -> Self {
        // Shared parameters for real-time control
        // Default to first chord or C Major
        let start_chord = if !initial_chords.is_empty() {
             initial_chords[0]
        } else {
             [C3, E3, G3, B3]
        };
        
        // Initialize Voice A
        let freq_a1 = shared(start_chord[0]);
        let freq_a2 = shared(start_chord[1]);
        let freq_a3 = shared(start_chord[2]);
        let freq_a4 = shared(start_chord[3]);

        // Initialize Voice B (same start for smooth init)
        let freq_b1 = shared(start_chord[0]);
        let freq_b2 = shared(start_chord[1]);
        let freq_b3 = shared(start_chord[2]);
        let freq_b4 = shared(start_chord[3]);

        let music_shared = shared(music_level as f32);
        let mod_depth_shared = shared(modulation_depth as f32);
        
        // Crossfader starts at 0.0 (Voice A)
        let crossfader = shared(0.0);

        // Sparkle layer shared parameters
        let sparkle_freq = shared(PENTATONIC_NOTES[0]);
        let sparkle_gate = shared(0.0); // Start silent

        // Build the audio graph
        let graph = Self::build_graph(
            carrier_freq as f32,
            beat_freq as f32,
            [freq_a1.clone(), freq_a2.clone(), freq_a3.clone(), freq_a4.clone()],
            [freq_b1.clone(), freq_b2.clone(), freq_b3.clone(), freq_b4.clone()],
            crossfader.clone(),
            sparkle_freq.clone(),
            sparkle_gate.clone(),
            mod_depth_shared.clone(),
            music_shared.clone(),
            atmosphere_enabled,
            entrainment_enabled,
        );

        let mut engine = Self {
            voice_a_freqs: [freq_a1, freq_a2, freq_a3, freq_a4],
            voice_b_freqs: [freq_b1, freq_b2, freq_b3, freq_b4],
            crossfader,
            crossfade_target: 0.0,
            crossfade_current: 0.0,
            active_voice: ActiveVoice::A,

            music_level: music_shared,
            base_music_level: music_level as f32,
            mod_depth: mod_depth_shared,
            base_mod_depth: modulation_depth as f32,
            sparkle_freq,
            sparkle_gate,
            graph,
            session_manager: SessionManager::new(120.0, initial_chords.clone()), // Default 120 BPM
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
            scene.atmosphere.enabled,
            scene.entrainment.enabled,
        );
        
        engine
    }


    fn build_graph(
        carrier_freq: f32,
        beat_freq: f32,
        freqs_a: [Shared; 4],
        freqs_b: [Shared; 4],
        crossfader: Shared,
        sparkle_freq: Shared,
        sparkle_gate: Shared,
        mod_depth: Shared,
        music_level: Shared,
        atmosphere_enabled: bool,
        entrainment_enabled: bool,
    ) -> Box<dyn AudioUnit> {
        // =====================================================================
        // LAYER 1: ATMOSPHERE (Stereo Filtered noise)
        // =====================================================================
        // Pink noise with independent seeds for true stereo width
        // Filtered: Highpass 100Hz (remove mud) -> Lowpass 400Hz (warmth)
        let atm_filter = highpass_hz(100.0, 1.0) >> lowpole_hz(400.0) >> lowpole_hz(350.0);
        let atm_gain = if atmosphere_enabled { 0.5 } else { 0.0 };
        let atmosphere = ((pink() >> atm_filter.clone()) | (pink() >> atm_filter)) * atm_gain;

        // =====================================================================
        // LAYER 2: HARMONIC PADS (Rich Analog-style Pad) with Dual Voice Crossfade
        // =====================================================================
        // Helper to create a rich oscillator voice
        let make_voice_bank = |freqs: &[Shared; 4]| {
            let make_osc = |f: Shared, lfo_rate: f32| {
                let mut vnet = Net::new(0, 1);
                
                // Main voices: Detuned Sawtooths
                let osc1 = vnet.push(Box::new(var(&f) >> saw()));
                let osc2 = vnet.push(Box::new((var(&f) * 1.003) >> saw()));
                let osc3 = vnet.push(Box::new((var(&f) * 0.997) >> saw()));
                
                // Sub voice: Sine wave one octave down for body
                let sub = vnet.push(Box::new((var(&f) * 0.5) >> sine()));
                
                // Filter LFO: slow movement (400Hz to 1200Hz)
                let lfo = vnet.push(Box::new(sine_hz(lfo_rate) * 400.0 + 800.0));
                let lp = vnet.push(Box::new(lowpass_q(1.0))); 
                
                vnet.connect(osc1, 0, lp, 0);
                vnet.connect(osc2, 0, lp, 0);
                vnet.connect(osc3, 0, lp, 0);
                vnet.connect(sub, 0, lp, 0);
                vnet.connect(lfo, 0, lp, 1);
                
                vnet.pipe_output(lp);
                vnet * 0.4 // Boosted gain per voice (was 0.2)
            };

            // Create 4 voices with different LFO rates and pan them
            let v1 = make_osc(freqs[0].clone(), 0.11) >> pan(-0.6);
            let v2 = make_osc(freqs[1].clone(), 0.13) >> pan(0.6);
            let v3 = make_osc(freqs[2].clone(), 0.17) >> pan(-0.2);
            let v4 = make_osc(freqs[3].clone(), 0.19) >> pan(0.2);
            
            v1 + v2 + v3 + v4
        };

        let bank_a = make_voice_bank(&freqs_a);
        let bank_b = make_voice_bank(&freqs_b);

        let t = var(&crossfader);
        let t_stereo = t.clone() | t;
        let pad_stereo = (bank_a * (1.0 - t_stereo.clone())) + (bank_b * t_stereo);

        // Since pad_stereo is now already stereo, we just add the chorus/widening on top
        let pad_stereo = pad_stereo >> (chorus(0, 0.0, 0.01, 0.2) | chorus(1, 0.0, 0.012, 0.2));

        // =====================================================================
        // LAYER 3: SPARKLE (FM Bell)
        // =====================================================================
        let sparkle_f = var(&sparkle_freq);
        let gate_env = var(&sparkle_gate) >> follow(0.01); 
        
        let mod_idx = gate_env.clone() * 2.0; 
        let modulator = ((sparkle_f.clone() * 2.0) >> sine()) * mod_idx * sparkle_f.clone();
        
        let sparkle = ((sparkle_f + modulator) >> sine())
            * gate_env
            * 0.4; // Slightly boosted for clarity
            
        let sparkle_stereo = sparkle.clone() | sparkle;

        // =====================================================================
        // COMBINED SOURCE
        // =====================================================================
        let music_gain = var(&music_level);
        let music_gain_stereo = music_gain.clone() | music_gain;
        // Atmosphere reduced significantly to let chords shine
        let source_stereo = atmosphere * 0.05 + pad_stereo * music_gain_stereo; 

        // =====================================================================
        // SPECTRAL GATING & MODULATION (Stereo)
        // =====================================================================
        // Brain.fm Strategy: Modulate Low/Mid frequencies, keep Highs steady to avoid roughness.
        // We split at 1000Hz to preserve air, but avoid splitting at 200Hz to protect chords.
        
        let split_freq = 1000.0;
        let q = 0.707;

        // Modulator: Sine LFO scaled by depth
        // If entrainment disabled, force depth to 0 (effectively 1.0 amplitude)
        let entrainment_gain = if entrainment_enabled { 1.0 } else { 0.0 };
        let effective_mod_depth = var(&mod_depth) * entrainment_gain;

        let modulator = sine_hz(beat_freq) * effective_mod_depth.clone() * 0.5 + (1.0 - effective_mod_depth * 0.5);
        let modulator_stereo = modulator.clone() | modulator;

        // 1. Low/Mid Band (<1000Hz) -> Modulated
        // We use a lowpass filter. Chords (150-300Hz) will pass through here safely.
        let band_lower = lowpass_hz(split_freq, q) | lowpass_hz(split_freq, q);
        let band_lower_mod = band_lower * modulator_stereo;
        
        // 2. High Band (>1000Hz) -> Unmodulated
        let band_upper = highpass_hz(split_freq, q) | highpass_hz(split_freq, q);
        
        // Sum bands using a Net to handle routing correctly (Split 2->2+2 and Sum 2+2->2)
        let mut net = Net::new(2, 2);
        let id_lower = net.push(Box::new(band_lower_mod));
        let id_upper = net.push(Box::new(band_upper));
        
        // Route Input (Stereo) to both bands
        net.pipe_input(id_lower);
        net.pipe_input(id_upper);
        
        // Route both bands to Output (Stereo) - Net sums them
        net.pipe_output(id_lower);
        net.pipe_output(id_upper);
        
        let processed_stereo = source_stereo >> net;

        // =====================================================================
        // BINAURAL CARRIER (subtle background)
        // =====================================================================
        let binaural_gain = if entrainment_enabled { 0.02 } else { 0.0 };
        let binaural_left = sine_hz(carrier_freq - beat_freq / 2.0) * binaural_gain;
        let binaural_right = sine_hz(carrier_freq + beat_freq / 2.0) * binaural_gain;
        let binaural_stereo = binaural_left | binaural_right;

        // =====================================================================
        // FINAL MIX & SPATIALIZATION
        // =====================================================================
        // Mix processed pads/atmos with Sparkle (unmodulated) and Binaural
        let mix_stereo = processed_stereo + sparkle_stereo + binaural_stereo;

        // Final Polish: Reverb + Limiter
        let stereo_out = mix_stereo
            >> reverb_stereo(40.0, 3.0, 0.4) 
            >> limiter_stereo(0.1, 0.1);
        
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

        let current_mod = self.base_mod_depth * (0.3 + 0.7 * intensity);
        self.mod_depth.set(current_mod);

        // 3. Handle Crossfade Ramping
        if (self.crossfade_current - self.crossfade_target).abs() > 0.001 {
            // Ramp speed: 5 seconds full transition (1.0 / 5.0)
            let ramp_speed = delta_time as f32 / 5.0; 
            
            if self.crossfade_current < self.crossfade_target {
                self.crossfade_current = (self.crossfade_current + ramp_speed).min(self.crossfade_target);
            } else {
                self.crossfade_current = (self.crossfade_current - ramp_speed).max(self.crossfade_target);
            }
            self.crossfader.set(self.crossfade_current);
        }

        // 4. Process Generated Motifs
        while let Some(motif) = self.session_manager.pop_motif() {
            match motif {
                Motif::Pad { root: _, chord, duration } => {
                    println!(" [DSP] New Chord: {:?} (Duration: {:.1}s)", chord, duration);
                    
                    // Trigger Crossfade
                    match self.active_voice {
                        ActiveVoice::A => {
                            println!(" [DSP] Switching to Voice B (Crossfading 0.0 -> 1.0)");
                            // Currently A, Switch to B
                            self.voice_b_freqs[0].set(chord[0]);
                            self.voice_b_freqs[1].set(chord[1]);
                            self.voice_b_freqs[2].set(chord[2]);
                            self.voice_b_freqs[3].set(chord[3]);
                            
                            self.crossfade_target = 1.0;
                            self.active_voice = ActiveVoice::B;
                        },
                        ActiveVoice::B => {
                            println!(" [DSP] Switching to Voice A (Crossfading 1.0 -> 0.0)");
                            // Currently B, Switch to A
                            self.voice_a_freqs[0].set(chord[0]);
                            self.voice_a_freqs[1].set(chord[1]);
                            self.voice_a_freqs[2].set(chord[2]);
                            self.voice_a_freqs[3].set(chord[3]);
                            
                            self.crossfade_target = 0.0;
                            self.active_voice = ActiveVoice::A;
                        }
                    }
                },
                Motif::Sparkle { freq, velocity: _, start_time: _ } => {
                    println!(" [DSP] Sparkle Triggered: {:.1} Hz", freq);
                    self.sparkle_freq.set(freq);
                    self.sparkle_gate.set(1.0); 
                    self.sparkle_note_duration = 3.0; 
                    self.is_sparkle_playing = true;
                },
                Motif::Blanket => {}
            }
        }

        // 5. Handle Sparkle Decay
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

    
use crate::scene::Scene;
use crate::ai_agent::{SessionManager, Motif};
use fundsp::hacker::*;

/// Note frequencies (A4 = 440Hz, equal temperament)
pub const C3: f32 = 130.81;
pub const E3: f32 = 164.81;
pub const G3: f32 = 196.00;
pub const B3: f32 = 246.94;

/// Pentatonic Scale (C Major: C, D, E, G, A) for "Sparkle" layer
/// Spanning Octaves 3, 4, 5 (Lowered from 4, 5, 6 to address "too high" complaint)
pub const PENTATONIC_NOTES: &[f32] = &[
    130.81, 146.83, 164.81, 196.00, 220.00, // C3-A3
    261.63, 293.66, 329.63, 392.00, 440.00, // C4-A4
    523.25, 587.33, 659.25, 783.99, 880.00, // C5-A5
];

#[derive(Debug, Clone, Copy, PartialEq)]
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
    // Atmosphere level control
    atmosphere_level: Shared,
    // The compiled audio graph
    graph: Box<dyn AudioUnit>,
    
    // AI Session Manager
    session_manager: SessionManager,
    
    // Sparkle State
    sparkle_note_duration: f64,
    is_sparkle_playing: bool,
    sparkle_enabled: bool,
    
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
        sparkle_enabled: bool,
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
        let atm_level_shared = shared(0.5); // Default, will be set in from_scene
        
        // Crossfader starts at 0.0 (Voice A)
        let crossfader = shared(0.0);

        // Sparkle layer shared parameters
        let sparkle_freq = shared(PENTATONIC_NOTES[0]);
        let sparkle_gate = shared(0.0); // Start silent

        // Build the audio graph
        let graph = Self::build_graph(
            sample_rate as f32,
            carrier_freq as f32,
            beat_freq as f32,
            [freq_a1.clone(), freq_a2.clone(), freq_a3.clone(), freq_a4.clone()],
            [freq_b1.clone(), freq_b2.clone(), freq_b3.clone(), freq_b4.clone()],
            crossfader.clone(),
            sparkle_freq.clone(),
            sparkle_gate.clone(),
            mod_depth_shared.clone(),
            music_shared.clone(),
            atm_level_shared.clone(),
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
            atmosphere_level: atm_level_shared,
            graph,
            session_manager: SessionManager::new(120.0, initial_chords.clone()), // Default 120 BPM
            sparkle_note_duration: 0.0,
            is_sparkle_playing: false,
            sparkle_enabled,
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
            scene.sparkle.enabled,
        );
        
        engine.atmosphere_level.set(scene.atmosphere.level as f32);
        
        engine
    }


    fn build_graph(
        sample_rate: f32,
        carrier_freq: f32,
        beat_freq: f32,
        freqs_a: [Shared; 4],
        freqs_b: [Shared; 4],
        crossfader: Shared,
        sparkle_freq: Shared,
        sparkle_gate: Shared,
        _mod_depth: Shared,
        music_level: Shared,
        atmosphere_level: Shared,
        atmosphere_enabled: bool,
        entrainment_enabled: bool,
    ) -> Box<dyn AudioUnit> {
        println!("[DSP] Build Graph: Sample Rate = {:.1} Hz", sample_rate);

        // =====================================================================
        // LAYER 1: ATMOSPHERE (Stereo Filtered noise)
        // =====================================================================
        let atm_filter = highpass_hz(100.0, 1.0) >> lowpole_hz(400.0) >> lowpole_hz(350.0);
        let atm_gain = if atmosphere_enabled { 1.0 } else { 0.0 };
        let atm_l_shared = var(&atmosphere_level) * atm_gain;
        let atmosphere = ((pink() >> atm_filter.clone()) | (pink() >> atm_filter)) >> ((pass() | pass()) * (atm_l_shared.clone() | atm_l_shared));

        // =====================================================================
        // LAYER 2: HARMONIC PADS (Simplified)
        // =====================================================================
        // Helper to create a rich oscillator voice
        let make_voice_bank = |freqs: &[Shared; 4]| {
            let make_osc = |f: Shared| {
                // Simple Detuned Sawtooths + Sub Sine
                let osc1 = var(&f) >> saw();
                let osc2 = (var(&f) * 1.003) >> saw();
                let osc3 = (var(&f) * 0.997) >> saw();
                let sub = (var(&f) * 0.5) >> sine();
                
                // Higher gain for better visibility/audibility + Lowpass for warmth
                (osc1 + osc2 + osc3 + sub) >> lowpass_hz(800.0, 1.0) * 0.2
            };

            // Create 4 voices and pan them
            let v1 = make_osc(freqs[0].clone()) >> pan(-0.6);
            let v2 = make_osc(freqs[1].clone()) >> pan(0.6);
            let v3 = make_osc(freqs[2].clone()) >> pan(-0.2);
            let v4 = make_osc(freqs[3].clone()) >> pan(0.2);
            
            v1 + v2 + v3 + v4
        };

        let bank_a = make_voice_bank(&freqs_a);
        let bank_b = make_voice_bank(&freqs_b);

        let t = var(&crossfader);
        let t_inv = dc(1.0) - t.clone();
        // Use (pass() | pass()) * (ctrl | ctrl) to apply mono crossfader to stereo banks
        let pad_stereo = (bank_a >> ((pass() | pass()) * (t_inv.clone() | t_inv))) 
                       + (bank_b >> ((pass() | pass()) * (t.clone() | t)));

        // Simple Chorus
        let pad_stereo = pad_stereo >> (chorus(0, 0.0, 0.01, 0.2) | chorus(1, 0.0, 0.012, 0.2));

        // =====================================================================
        // LAYER 3: SPARKLE (FM Bell -> Soft Pluck)
        // =====================================================================
        let sparkle_f = var(&sparkle_freq);
        // Slower attack/release (was 0.01) to reduce transient sharpness
        let gate_env = var(&sparkle_gate) >> follow(0.1); 
        
        // Reduced modulation index (was 2.0) for less "metallic" sound
        let mod_idx = gate_env.clone() * 1.0; 
        let modulator = ((sparkle_f.clone() * 2.0) >> sine()) * mod_idx * sparkle_f.clone();
        
        let sparkle = ((sparkle_f + modulator) >> sine())
            * gate_env
            * 0.3; // Slightly reduced gain (was 0.4)
            
        // Filter out harsh highs (> 2.5kHz)
        let sparkle_filtered = sparkle >> lowpass_hz(2500.0, 1.0);
        let sparkle_stereo = sparkle_filtered.clone() | sparkle_filtered;

        // =====================================================================
        // COMBINED SOURCE
        // =====================================================================
        let music_gain = var(&music_level);
        let m_gain = music_gain * 1.5;
        
        // MIXING: Simple Sum
        let source_stereo = (atmosphere * 0.1) + (pad_stereo >> ((pass() | pass()) * (m_gain.clone() | m_gain))); 

        // =====================================================================
        // BINAURAL CARRIER
        // =====================================================================
        let binaural_gain = if entrainment_enabled { 0.02 } else { 0.0 };
        let binaural_left = sine_hz(carrier_freq - beat_freq / 2.0) * binaural_gain;
        let binaural_right = sine_hz(carrier_freq + beat_freq / 2.0) * binaural_gain;
        let binaural_stereo = binaural_left | binaural_right;

        // =====================================================================
        // FINAL MIX
        // =====================================================================
        let mix_stereo = source_stereo + sparkle_stereo + binaural_stereo;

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

        // Debug prints every ~1 second (assuming ~60fps updates or similar, but delta_time varies)
        // Let's print every 1.0s of elapsed time
        let prev_second = (self.session_manager.current_time - delta_time).floor();
        let curr_second = self.session_manager.current_time.floor();
        if curr_second > prev_second {
            println!(" [DSP] T={:.0}s | Int={:.2} | MusicLvl={:.3} | XFade={:.2} | Active={:?}",
                curr_second,
                intensity,
                current_music,
                self.crossfade_current,
                self.active_voice
            );
        }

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
                    if self.sparkle_enabled {
                        println!(" [DSP] Sparkle Triggered: {:.1} Hz", freq);
                        self.sparkle_freq.set(freq);
                        self.sparkle_gate.set(1.0); 
                        self.sparkle_note_duration = 3.0; 
                        self.is_sparkle_playing = true;
                    }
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

    
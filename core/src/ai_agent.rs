//! Small AI agent for procedural ambient music generation (see docs/AI.md)
//! Implements a probabilistic arranger and parametric conductor for ambient tracks.

use rand::seq::SliceRandom;
use rand::Rng;

use crate::harmony_memory::{HarmonyMemory, HarmonyMemoryConfig};
use crate::scene::MelodyConfig;

/// Pentatonic major scale ratios (relative to root)
pub const PENTATONIC_RATIOS: [f32; 5] = [1.0, 9.0 / 8.0, 5.0 / 4.0, 3.0 / 2.0, 5.0 / 3.0];

/// Represents a musical motif/block (predefined pad, noise, or melody event)
#[derive(Debug, Clone)]
pub enum Motif {
    Pad {
        root: f32,
        chord: [f32; 4],
        duration: f64,
    },
    Melody {
        freq: f32,
        velocity: f32,
        duration: f64,
    },
    Blanket,
}

/// MelodyAgent: generates musical phrases based on configuration
pub struct MelodyAgent {
    pub config: MelodyConfig,
    pub current_phrase: Vec<f32>,
    pub phrase_index: usize,
    pub last_note_time: f64,
    pub current_chord: Option<[f32; 4]>,
}

impl MelodyAgent {
    pub fn new(config: MelodyConfig) -> Self {
        Self {
            config,
            current_phrase: Vec::new(),
            phrase_index: 0,
            last_note_time: -10.0,
            current_chord: None,
        }
    }

    pub fn update(
        &mut self,
        current_time: f64,
        intensity: f32,
        root_freq: f32,
        bpm: f32,
    ) -> Vec<Motif> {
        if !self.config.enabled {
            return Vec::new();
        }

        let mut motifs = Vec::new();
        let mut rng = rand::thread_rng();

        // Timing based on BPM and intensity
        // Focus (motif_loop): Quarter or Half notes (slower)
        // Relax (sparse_pings): random intervals (very slow)
        let beat_duration = 60.0 / bpm as f64;

        let interval = match self.config.algorithm.as_str() {
            // Slower: Quarter notes (1.0) or Half notes (2.0)
            "motif_loop" => beat_duration * 2.0,
            "sparse_pings" => beat_duration * (8.0 + rng.gen_range(0.0..16.0)), // Much sparser
            "wandering" => beat_duration * (2.0 + if rng.gen_bool(0.3) { 2.0 } else { 0.0 }),
            _ => beat_duration * 2.0,
        };

        if current_time - self.last_note_time > interval {
            // Generate or continue phrase
            if self.current_phrase.is_empty()
                || (self.config.algorithm == "wandering" && rng.gen_bool(0.1))
            {
                self.generate_phrase(root_freq);
            }

            // 30% chance to play a rest (silence) in low complexity mode to reduce density
            let play_rest = self.config.complexity == "low" && rng.gen_bool(0.3);

            if !play_rest {
                // Determine if this is a "smart" note generation
                let note = if self.config.algorithm == "motif_loop" {
                    // Reuse phrase
                    if let Some(&freq) = self.current_phrase.get(self.phrase_index) {
                        freq
                    } else {
                        // Fallback
                        let beat_pos = (current_time * (bpm as f64 / 60.0)) % 4.0;
                        self.get_smart_note(root_freq, beat_pos)
                    }
                } else {
                    // Generative / Wandering: Use Harmony Awareness
                    let beat_pos = (current_time * (bpm as f64 / 60.0)) % 4.0;
                    self.get_smart_note(root_freq, beat_pos)
                };

                motifs.push(Motif::Melody {
                    freq: note,
                    velocity: 0.2 + (intensity * 0.15), // Lower velocity cap
                    duration: interval * 1.5,           // Longer, smoother notes
                });
            }

            self.phrase_index = (self.phrase_index + 1) % self.current_phrase.len();

            // Brain.fm style: occasionally mutate the loop in Focus mode (Smart Mutation)
            if self.config.algorithm == "motif_loop" && self.phrase_index == 0 && rng.gen_bool(0.1)
            {
                let mutate_idx = rng.gen_range(0..self.current_phrase.len());
                // Use smart generation for mutation too
                let beat_pos = (mutate_idx as f64 * 0.5) % 4.0; // Assume 8th note grid roughly
                let new_note = self.get_smart_note(root_freq, beat_pos);
                self.current_phrase[mutate_idx] = new_note;
            }

            self.last_note_time = current_time;
        }

        motifs
    }

    fn get_smart_note(&self, root_freq: f32, beat_pos: f64) -> f32 {
        let mut rng = rand::thread_rng();

        // 1. Identify Context
        let chord_tones = if let Some(chord) = self.current_chord {
            chord.to_vec()
        } else {
            // Fallback to Pentatonic Chord Tones
            vec![
                root_freq,
                root_freq * PENTATONIC_RATIOS[1], // "Third"ish
                root_freq * PENTATONIC_RATIOS[3], // Fifth
            ]
        };

        // 2. Strong Beat Rule (Beats 1.0, 3.0 +/- tolerance)
        let is_strong_beat =
            (beat_pos - 1.0).abs() < 0.2 || (beat_pos - 3.0).abs() < 0.2 || beat_pos < 0.2;

        if is_strong_beat {
            // Strict Rule: Must be a Chord Tone (Root, 3rd, 5th, 7th)
            // Bias towards lower chord tones for stability
            *chord_tones.choose(&mut rng).unwrap_or(&root_freq)
        } else {
            // Weak Beat: Passing tones allowed
            // Select from full pentatonic scale or chord tones
            // 70% chance of stepwise motion if we had a previous note (not implemented yet, so just random pentatonic for now)
            let octave = rng.gen_range(0..2) as f32;
            let ratio = PENTATONIC_RATIOS[rng.gen_range(0..5)];
            root_freq * ratio * (2.0_f32.powf(octave))
        }
    }

    fn generate_phrase(&mut self, root_freq: f32) {
        let len = match self.config.complexity.as_str() {
            "low" => 4,
            "medium" => 8,
            "high" => 16,
            _ => 8,
        };

        self.current_phrase.clear();
        for i in 0..len {
            // Assume simple 8th note spacing for phrase generation context
            let beat_pos = (i as f64 * 0.5) % 4.0;
            self.current_phrase
                .push(self.get_smart_note(root_freq, beat_pos));
        }
        self.phrase_index = 0;
    }
}

/// SessionManager: controls global intensity, density, and motif scheduling
pub struct SessionManager {
    pub current_time: f64,
    pub intensity: f32, // 0.0 to 1.0
    pub bpm: f32,
    pub motifs: Vec<Motif>,
    pub melody_agent: MelodyAgent,
    pub last_pad_time: f64,
    pub next_pad_time: f64,

    // Grid alignment state
    pub current_beat: f64,
    pub current_measure: u32,
    pub last_processed_measure: u32,

    // Musical content
    pub chord_progression: Vec<[f32; 4]>,
    pub current_chord_index: usize,
    pub current_chord_freqs: Option<[f32; 4]>,
    pub harmony_memory: HarmonyMemory,
}

impl SessionManager {
    pub fn new(bpm: f32, progression: Vec<[f32; 4]>, melody_config: MelodyConfig) -> Self {
        let initial_chord = if !progression.is_empty() {
            Some(progression[0])
        } else {
            None
        };

        Self {
            current_time: 0.0,
            intensity: 0.0,
            bpm,
            motifs: Vec::new(),
            melody_agent: MelodyAgent::new(melody_config),
            last_pad_time: -10.0,
            next_pad_time: 0.0,
            current_beat: 0.0,
            current_measure: 0,
            last_processed_measure: u32::MAX,
            chord_progression: progression,
            current_chord_index: 0,
            current_chord_freqs: initial_chord,
            harmony_memory: HarmonyMemory::new(HarmonyMemoryConfig::default(), 26),
        }
    }

    /// Update session state by delta time
    pub fn update(&mut self, dt: f64, root_freq: f32) {
        self.current_time += dt;

        // Calculate musical grid
        let beat_duration = 60.0 / self.bpm as f64;
        self.current_beat = self.current_time / beat_duration;
        self.current_measure = (self.current_beat / 4.0).floor() as u32; // 4/4 time

        self.update_intensity();
        self.schedule_motifs(root_freq);

        // Update Melody Agent Context
        self.melody_agent.current_chord = self.current_chord_freqs;

        let melody_motifs =
            self.melody_agent
                .update(self.current_time, self.intensity, root_freq, self.bpm);
        self.motifs.extend(melody_motifs);
    }

    /// Update global intensity based on elapsed time (circadian/ultradian logic)
    fn update_intensity(&mut self) {
        let elapsed = self.current_time as f32; // Cast to f32 for intensity calcs
        self.intensity = if elapsed < 60.0 {
            // Faster warm up (1 min): Ramp 0.2 -> 0.6
            0.2 + (elapsed / 60.0 * 0.4)
        } else if elapsed < 600.0 {
            // Deep work (1-10 min): Ramp 0.6 -> 1.0
            0.6 + ((elapsed - 60.0) / 540.0) * 0.4
        } else {
            // After 10 min, slowly decrease
            (1.0 - ((elapsed - 600.0) / 600.0)).max(0.3)
        };
    }

    /// Schedule motifs probabilistically based on intensity
    fn schedule_motifs(&mut self, root_freq: f32) {
        let mut rng = rand::thread_rng();

        // 1. Pad Scheduling (Chords) - GRID LOCKED
        // Only evaluate at the start of a new measure
        if self.current_measure != self.last_processed_measure {
            if self.current_time >= self.next_pad_time {
                // Ensure we only change every 4 or 8 measures for stability
                if self.current_measure % 4 == 0 {
                    // Schedule next pad
                    let measure_duration = (60.0 / self.bpm as f64) * 4.0;
                    let num_measures = 4 + (rng.gen_range(0..2) * 4); // 4 or 8 measures
                    let duration = num_measures as f64 * measure_duration;

                    let chord = if !self.chord_progression.is_empty() {
                        // Use defined progression (preserve 7th chords)
                        let c = self.chord_progression[self.current_chord_index];
                        self.current_chord_index =
                            (self.current_chord_index + 1) % self.chord_progression.len();
                        [c[0], c[1], c[2], c[3]]
                    } else {
                        self.harmony_memory.predict_next().to_frequencies(root_freq)
                    };

                    self.current_chord_freqs = Some(chord);

                    self.motifs.push(Motif::Pad {
                        root: root_freq,
                        chord,
                        duration,
                    });

                    self.last_pad_time = self.current_time;
                    self.next_pad_time = self.current_time + duration;
                }
            }
            self.last_processed_measure = self.current_measure;
        }
    }

    /// Pop the next available motif from the queue
    pub fn pop_motif(&mut self) -> Option<Motif> {
        if self.motifs.is_empty() {
            None
        } else {
            Some(self.motifs.remove(0))
        }
    }

    /// Generate random pentatonic ratios for a triad
    #[allow(dead_code)]
    fn random_pentatonic_chord_ratios(rng: &mut impl Rng) -> [f32; 3] {
        let mut ratios = PENTATONIC_RATIOS.to_vec();
        ratios.shuffle(rng);
        [ratios[0], ratios[1], ratios[2]]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn melody_config_disabled() -> MelodyConfig {
        MelodyConfig {
            enabled: false,
            instrument: "marimba".to_string(),
            scale: "pentatonic_c".to_string(),
            complexity: "low".to_string(),
            algorithm: "motif_loop".to_string(),
            volume: 0.2,
        }
    }

    #[test]
    fn session_uses_harmony_memory_without_explicit_progression() {
        let mut session = SessionManager::new(120.0, Vec::new(), melody_config_disabled());

        for _ in 0..(44_100 * 9) {
            session.update(1.0 / 44_100.0, 65.40639);
        }

        let motif = session.pop_motif();
        assert!(matches!(motif, Some(Motif::Pad { .. })));
        assert!(session.current_chord_freqs.is_some());
        assert!(!session.harmony_memory.history().is_empty());
    }
}

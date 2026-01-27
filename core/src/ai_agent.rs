//! Small AI agent for procedural ambient music generation (see docs/AI.md)
//! Implements a probabilistic arranger and parametric conductor for ambient tracks.

use rand::Rng;
use rand::seq::SliceRandom;

/// Pentatonic major scale ratios (relative to root)
pub const PENTATONIC_RATIOS: [f32; 5] = [1.0, 9.0 / 8.0, 5.0 / 4.0, 3.0 / 2.0, 5.0 / 3.0];

/// Represents a musical motif/block (predefined pad, noise, or sparkle event)
#[derive(Debug, Clone)]
pub enum Motif {
    Pad {
        root: f32,
        chord: [f32; 4], // Changed to 4 notes for 7th chords
        duration: f64,
    },
    Sparkle {
        freq: f32,
        velocity: f32,
        start_time: f64,
    },
    Blanket,
}

/// SessionManager: controls global intensity, density, and motif scheduling
pub struct SessionManager {
    pub current_time: f64,
    pub intensity: f32, // 0.0 to 1.0
    pub bpm: f32,
    pub motifs: Vec<Motif>,
    pub last_sparkle_time: f64,
    pub last_pad_time: f64,
    pub next_pad_time: f64,
    
    // Grid alignment state
    pub current_beat: f64,
    pub current_measure: u32,
    pub last_processed_measure: u32,

    // Musical content
    pub chord_progression: Vec<[f32; 4]>,
    pub current_chord_index: usize,
}

impl SessionManager {
    pub fn new(bpm: f32, progression: Vec<[f32; 4]>) -> Self {
        Self {
            current_time: 0.0,
            intensity: 0.0,
            bpm,
            motifs: Vec::new(),
            last_sparkle_time: -10.0,
            last_pad_time: -10.0,
            next_pad_time: 0.0,
            current_beat: 0.0,
            current_measure: 0,
            last_processed_measure: u32::MAX,
            chord_progression: progression,
            current_chord_index: 0,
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
                        self.current_chord_index = (self.current_chord_index + 1) % self.chord_progression.len();
                        [c[0], c[1], c[2], c[3]]
                    } else {
                        // Fallback: Random pentatonic triad + Octave Root
                        let ratios = Self::random_pentatonic_chord_ratios(&mut rng);
                        [
                            root_freq * ratios[0],
                            root_freq * ratios[1],
                            root_freq * ratios[2],
                            root_freq * 2.0, // Add octave root as 4th voice
                        ]
                    };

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

        // 2. Sparkle Scheduling
        // Density increases with intensity
        let sparkle_interval = (8.0 - 6.0 * self.intensity) as f64; // Cast to f64
        if self.current_time - self.last_sparkle_time > sparkle_interval {
            // 30% chance to skip if low intensity
            if self.intensity > 0.3 || rng.gen_bool(0.5) {
                 let freq_mult = PENTATONIC_RATIOS[rng.gen_range(0..5)] * rng.gen_range(2.0..4.0); // High pitch
                 let freq = root_freq * freq_mult;
                 
                 self.motifs.push(Motif::Sparkle {
                    freq,
                    velocity: rng.gen_range(0.1..0.3),
                    start_time: self.current_time,
                 });
            }
            // Add some jitter to the interval
            self.last_sparkle_time = self.current_time + rng.gen_range(-1.0..1.0);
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
    fn random_pentatonic_chord_ratios(rng: &mut impl Rng) -> [f32; 3] {
        let mut ratios = PENTATONIC_RATIOS.to_vec();
        ratios.shuffle(rng);
        [ratios[0], ratios[1], ratios[2]]
    }
}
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
        chord: [f32; 3], // Changed to actual frequencies for easier consumption
        duration: f64,   // Changed to f64 seconds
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
}

impl SessionManager {
    pub fn new(bpm: f32) -> Self {
        Self {
            current_time: 0.0,
            intensity: 0.0,
            bpm,
            motifs: Vec::new(),
            last_sparkle_time: -10.0, // Allow immediate start
            last_pad_time: -10.0,
            next_pad_time: 0.0,
        }
    }

    /// Update session state by delta time
    pub fn update(&mut self, dt: f64, root_freq: f32) {
        self.current_time += dt;
        self.update_intensity();
        self.schedule_motifs(root_freq);
    }

    /// Update global intensity based on elapsed time (circadian/ultradian logic)
    fn update_intensity(&mut self) {
        let elapsed = self.current_time as f32; // Cast to f32 for intensity calcs
        self.intensity = if elapsed < 300.0 {
            // Warm up (0-5 min): Ramp 0.0 -> 0.5
            elapsed / 300.0 * 0.5
        } else if elapsed < 1200.0 {
            // Deep work (5-20 min): Ramp 0.5 -> 1.0
            0.5 + ((elapsed - 300.0) / 900.0) * 0.5
        } else {
            // After 20 min, slowly decrease
            (1.0 - ((elapsed - 1200.0) / 600.0)).max(0.2)
        };
    }

    /// Schedule motifs probabilistically based on intensity
    fn schedule_motifs(&mut self, root_freq: f32) {
        let mut rng = rand::thread_rng();
        
        // 1. Pad Scheduling (Chords)
        if self.current_time >= self.next_pad_time {
            // Schedule next pad
            let duration = 8.0 + rng.gen_range(0.0..4.0); // 8-12 seconds per chord
            
            // Pick a pentatonic chord
            // Convert ratios to frequencies
            let ratios = Self::random_pentatonic_chord_ratios(&mut rng);
            let chord = [
                root_freq * ratios[0],
                root_freq * ratios[1],
                root_freq * ratios[2],
            ];

            self.motifs.push(Motif::Pad {
                root: root_freq,
                chord,
                duration,
            });

            self.last_pad_time = self.current_time;
            self.next_pad_time = self.current_time + duration;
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

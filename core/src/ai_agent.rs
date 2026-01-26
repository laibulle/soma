//! Small AI agent for procedural ambient music generation (see docs/AI.md)
//! Implements a probabilistic arranger and parametric conductor for ambient tracks.

use rand::Rng;
use rand::seq::SliceRandom;
use std::time::{Duration, Instant};

/// Pentatonic major scale ratios (relative to root)
pub const PENTATONIC_RATIOS: [f32; 5] = [1.0, 9.0 / 8.0, 5.0 / 4.0, 3.0 / 2.0, 5.0 / 3.0];

/// Represents a musical motif/block (predefined pad, noise, or sparkle event)
pub enum Motif {
    Pad {
        root: f32,
        chord: [usize; 3],
        duration: Duration,
    },
    Sparkle {
        freq: f32,
        velocity: f32,
        time: Instant,
    },
    Blanket,
}

/// SessionManager: controls global intensity, density, and motif scheduling
pub struct SessionManager {
    pub start_time: Instant,
    pub intensity: f32, // 0.0 to 1.0
    pub bpm: f32,
    pub motifs: Vec<Motif>,
    pub last_sparkle: Instant,
}

impl SessionManager {
    pub fn new(bpm: f32) -> Self {
        Self {
            start_time: Instant::now(),
            intensity: 0.0,
            bpm,
            motifs: Vec::new(),
            last_sparkle: Instant::now(),
        }
    }

    /// Update global intensity based on elapsed time (circadian/ultradian logic)
    pub fn update_intensity(&mut self) {
        let elapsed = self.start_time.elapsed().as_secs_f32();
        self.intensity = if elapsed < 300.0 {
            // Warm up (0-5 min)
            elapsed / 300.0 * 0.5
        } else if elapsed < 1200.0 {
            // Deep work (5-20 min)
            0.5 + ((elapsed - 300.0) / 900.0) * 0.5
        } else {
            // After 20 min, slowly decrease
            (1.0 - ((elapsed - 1200.0) / 600.0)).max(0.2)
        };
    }

    /// Schedule motifs probabilistically based on intensity
    pub fn schedule_motifs(&mut self, root_freq: f32) {
        let mut rng = rand::thread_rng();
        // Blanket always present
        if !self.motifs.iter().any(|m| matches!(m, Motif::Blanket)) {
            self.motifs.push(Motif::Blanket);
        }
        // Pad: select a random pentatonic chord
        if rng.gen_bool(self.intensity as f64) {
            let chord = Self::random_pentatonic_chord(&mut rng);
            self.motifs.push(Motif::Pad {
                root: root_freq,
                chord,
                duration: Duration::from_secs(8),
            });
        }
        // Sparkle: sparse, stochastic, only if enough time has passed
        let now = Instant::now();
        if now.duration_since(self.last_sparkle).as_secs_f32() > 8.0 - 6.0 * self.intensity {
            let freq = root_freq * PENTATONIC_RATIOS[rng.gen_range(0..5)] * rng.gen_range(2.0..4.0);
            self.motifs.push(Motif::Sparkle {
                freq,
                velocity: rng.gen_range(0.1..0.3),
                time: now,
            });
            self.last_sparkle = now;
        }
    }

    /// Generate a random pentatonic chord (3 notes)
    fn random_pentatonic_chord(rng: &mut impl Rng) -> [usize; 3] {
        let mut idxs = [0, 1, 2, 3, 4];
        idxs.shuffle(rng);
        [idxs[0], idxs[1], idxs[2]]
    }

    /// Enforce salience control: no sharp transients, all envelopes >500ms attack
    pub fn envelope_attack() -> f32 {
        0.5
    } // seconds

    /// Get modulation depth for carrier (AM) based on intensity
    pub fn modulation_depth(&self) -> f32 {
        0.2 + 0.6 * self.intensity
    }

    /// Get current energy/automation curve (0.0-1.0)
    pub fn energy(&self) -> f32 {
        self.intensity
    }
}

// Example usage in audio engine:
// let mut session = SessionManager::new(120.0);
// session.update_intensity();
// session.schedule_motifs(220.0);
// for motif in &session.motifs { ... }

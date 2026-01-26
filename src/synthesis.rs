use std::f32::consts::PI;

// Note frequencies (A4 = 440Hz, equal temperament)
pub const C2: f32 = 65.41;
pub const D2: f32 = 73.42;
pub const E2: f32 = 82.41;
pub const F2: f32 = 87.31;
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
pub const D4: f32 = 293.66;
pub const E4: f32 = 329.63;
pub const F4: f32 = 349.23;
pub const G4: f32 = 392.00;
pub const A4: f32 = 440.00;
pub const B4: f32 = 493.88;

// Chord types as frequency arrays [root, 3rd, 5th, 7th or octave]
// Using low octaves for warm pad sound

/// C major 7 (C E G B)
pub const CMAJ7: [f32; 4] = [C3, E3, G3, B3];
/// A minor 7 (A C E G)
pub const AM7: [f32; 4] = [A2, C3, E3, G3];
/// F major 7 (F A C E)
pub const FMAJ7: [f32; 4] = [F2, A2, C3, E3];
/// G major 7 (G B D F#)
pub const GMAJ7: [f32; 4] = [G2, B2, D3, 185.0]; // F#3
/// D minor 7 (D F A C)
pub const DM7: [f32; 4] = [D3, F3, A3, C4];
/// G7 (G B D F)
pub const G7: [f32; 4] = [G2, B2, D3, F3];
/// E minor (E G B E)
pub const EM: [f32; 4] = [E2, G2, B2, E3];
/// C major (C E G C)
pub const CMAJ: [f32; 4] = [C2, E2, G2, C3];

/// Chord progression with timing
pub struct ChordProgression {
    chords: &'static [[f32; 4]],
    pub current_index: usize,
    pub change_interval: f32, // seconds
}

impl ChordProgression {
    pub fn new(chords: &'static [[f32; 4]], change_interval: f32) -> Self {
        Self {
            chords,
            current_index: 0,
            change_interval,
        }
    }

    pub fn current_chord(&self) -> [f32; 4] {
        self.chords[self.current_index]
    }

    pub fn advance(&mut self) {
        self.current_index = (self.current_index + 1) % self.chords.len();
    }

    pub fn len(&self) -> usize {
        self.chords.len()
    }
}

// Preset chord progressions for each mode
pub static FOCUS_CHORDS: &[[f32; 4]] = &[CMAJ, AM7]; // Minimal, 2 chords
pub static RELAX_CHORDS: &[[f32; 4]] = &[FMAJ7, CMAJ7, AM7, GMAJ7]; // Soft jazz
pub static SLEEP_CHORDS: &[[f32; 4]] = &[CMAJ, EM]; // Very sparse
pub static CREATIVITY_CHORDS: &[[f32; 4]] = &[DM7, G7, CMAJ7, FMAJ7]; // ii-V-I-IV jazz

/// Pad synthesizer using multiple detuned oscillators for warmth
pub struct PadOscillator {
    sample_rate: f32,
    phases: [f32; 4],      // Phase for each voice
    target_freqs: [f32; 4], // Target frequencies (from chord)
    current_freqs: [f32; 4], // Current frequencies (for glide)
    detune: [f32; 4],       // Detune amounts in Hz
    glide_speed: f32,       // How fast to glide to new notes
}

impl PadOscillator {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            phases: [0.0; 4],
            target_freqs: CMAJ7,
            current_freqs: CMAJ7,
            // Slight detune for richness (+0, +1.5, -1.2, +0.8 Hz)
            detune: [0.0, 1.5, -1.2, 0.8],
            glide_speed: 0.001, // Very slow glide for smooth transitions
        }
    }

    pub fn set_chord(&mut self, chord: [f32; 4]) {
        self.target_freqs = chord;
    }

    /// Generate stereo pad sample with slight spread
    pub fn generate(&mut self) -> (f32, f32) {
        let mut left = 0.0f32;
        let mut right = 0.0f32;

        for i in 0..4 {
            // Glide towards target frequency
            self.current_freqs[i] += (self.target_freqs[i] - self.current_freqs[i]) * self.glide_speed;

            let freq = self.current_freqs[i] + self.detune[i];

            // Generate sine with subtle harmonics for warmth
            let fundamental = (2.0 * PI * self.phases[i]).sin();
            let second_harmonic = (4.0 * PI * self.phases[i]).sin() * 0.3;
            let third_harmonic = (6.0 * PI * self.phases[i]).sin() * 0.1;

            let voice = fundamental + second_harmonic + third_harmonic;

            // Stereo spread: voices 0,2 slightly left, 1,3 slightly right
            if i % 2 == 0 {
                left += voice * 0.6;
                right += voice * 0.4;
            } else {
                left += voice * 0.4;
                right += voice * 0.6;
            }

            // Advance phase
            self.phases[i] += freq / self.sample_rate;
            if self.phases[i] >= 1.0 {
                self.phases[i] -= 1.0;
            }
        }

        // Normalize (4 voices with harmonics)
        let scale = 0.15;
        (left * scale, right * scale)
    }
}

/// Slow LFO for subtle movement in the sound
pub struct Lfo {
    sample_rate: f32,
    phase: f32,
    frequency: f32, // Very slow, like 0.1 Hz
}

impl Lfo {
    pub fn new(sample_rate: f32, frequency: f32) -> Self {
        Self {
            sample_rate,
            phase: 0.0,
            frequency,
        }
    }

    /// Returns value between 0.0 and 1.0
    pub fn tick(&mut self) -> f32 {
        let value = (2.0 * PI * self.phase).sin() * 0.5 + 0.5;
        self.phase += self.frequency / self.sample_rate;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        value
    }
}

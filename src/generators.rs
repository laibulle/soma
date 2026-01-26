use rand::Rng;
use std::f32::consts::PI;

use crate::filters::{LowPassFilter, SmoothingFilter};
use crate::synthesis::{ChordProgression, Lfo, PadOscillator};

pub struct AudioGenerator {
    sample_rate: f32,
    time: f32,
    pink_noise_state: PinkNoiseState,
    brown_noise_last: f32,

    // Layer 1: Atmosphere
    atmosphere_filter: LowPassFilter,

    // Layer 2: Harmonic
    pad: PadOscillator,
    chord_time: f32,
    filter_lfo: Lfo,

    // Modulator smoothing
    mod_smoother: SmoothingFilter,
}

struct PinkNoiseState {
    b0: f32,
    b1: f32,
    b2: f32,
    b3: f32,
    b4: f32,
    b5: f32,
    b6: f32,
}

impl AudioGenerator {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            time: 0.0,
            pink_noise_state: PinkNoiseState {
                b0: 0.0,
                b1: 0.0,
                b2: 0.0,
                b3: 0.0,
                b4: 0.0,
                b5: 0.0,
                b6: 0.0,
            },
            brown_noise_last: 0.0,

            // Atmosphere: warm low-pass filter at 400Hz
            atmosphere_filter: LowPassFilter::new(sample_rate, 400.0, 0.7),

            // Harmonic layer
            pad: PadOscillator::new(sample_rate),
            chord_time: 0.0,
            filter_lfo: Lfo::new(sample_rate, 0.05), // Very slow modulation

            // Smooth the modulation to avoid clicks
            mod_smoother: SmoothingFilter::new(sample_rate, 50.0), // 50ms smoothing
        }
    }

    /// Generate a binaural beat sample
    /// carrier_freq: base frequency in Hz
    /// beat_freq: the difference frequency that creates the binaural beat
    /// Returns (left_channel, right_channel)
    pub fn binaural_beat(&mut self, carrier_freq: f32, beat_freq: f32) -> (f32, f32) {
        let left_freq = carrier_freq - (beat_freq / 2.0);
        let right_freq = carrier_freq + (beat_freq / 2.0);

        let left = (2.0 * PI * left_freq * self.time).sin();
        let right = (2.0 * PI * right_freq * self.time).sin();

        self.time += 1.0 / self.sample_rate;

        (left, right)
    }

    /// Generate an isochronic tone sample
    /// carrier_freq: base frequency
    /// pulse_freq: frequency of on/off pulses
    pub fn isochronic_tone(&mut self, carrier_freq: f32, pulse_freq: f32) -> f32 {
        let carrier = (2.0 * PI * carrier_freq * self.time).sin();

        // Smooth the modulation to avoid clicks
        let smooth_mod = self.smooth_square(pulse_freq);

        self.time += 1.0 / self.sample_rate;

        carrier * smooth_mod
    }

    /// Smooth square wave using sine for less harsh transitions
    fn smooth_square(&self, freq: f32) -> f32 {
        let phase = (2.0 * PI * freq * self.time).sin();
        if phase > 0.0 { 1.0 } else { 0.0 }
    }

    /// Generate white noise (random values)
    pub fn white_noise(&self) -> f32 {
        let mut rng = rand::thread_rng();
        rng.gen_range(-1.0..1.0)
    }

    /// Generate pink noise (1/f noise - more natural, less harsh than white)
    /// Using the Voss-McCartney algorithm
    pub fn pink_noise(&mut self) -> f32 {
        let mut rng = rand::thread_rng();
        let white = rng.gen_range(-1.0..1.0);

        self.pink_noise_state.b0 = 0.99886 * self.pink_noise_state.b0 + white * 0.0555179;
        self.pink_noise_state.b1 = 0.99332 * self.pink_noise_state.b1 + white * 0.0750759;
        self.pink_noise_state.b2 = 0.96900 * self.pink_noise_state.b2 + white * 0.1538520;
        self.pink_noise_state.b3 = 0.86650 * self.pink_noise_state.b3 + white * 0.3104856;
        self.pink_noise_state.b4 = 0.55000 * self.pink_noise_state.b4 + white * 0.5329522;
        self.pink_noise_state.b5 = -0.7616 * self.pink_noise_state.b5 - white * 0.0168980;

        let pink = self.pink_noise_state.b0
            + self.pink_noise_state.b1
            + self.pink_noise_state.b2
            + self.pink_noise_state.b3
            + self.pink_noise_state.b4
            + self.pink_noise_state.b5
            + self.pink_noise_state.b6
            + white * 0.5362;

        self.pink_noise_state.b6 = white * 0.115926;

        pink * 0.11 // Scale down
    }

    /// Generate brown noise (even deeper than pink, good for sleep)
    pub fn brown_noise(&mut self) -> f32 {
        let mut rng = rand::thread_rng();
        let white = rng.gen_range(-1.0..1.0);

        self.brown_noise_last = (self.brown_noise_last + 0.02 * white) / 1.02;
        self.brown_noise_last * 3.5 // Scale up
    }

    /// Generate a combined neural entrainment sample (LEGACY - classic mode)
    /// Combines binaural beats with isochronic tones for enhanced effect
    pub fn neural_entrainment(
        &mut self,
        carrier_freq: f32,
        beat_freq: f32,
        noise_type: &str,
        with_noise: bool,
    ) -> (f32, f32) {
        // Binaural beats (stereo)
        let (left_binaural, right_binaural) = self.binaural_beat(carrier_freq, beat_freq);

        // Isochronic tone (mono, applied to both channels)
        let isochronic = self.isochronic_tone(carrier_freq * 0.8, beat_freq);

        // Ambient noise layer
        let noise = if with_noise {
            match noise_type {
                "white" => self.white_noise(),
                "brown" => self.brown_noise(),
                _ => self.pink_noise(), // Default to pink
            }
        } else {
            0.0
        };

        // Mix: 40% binaural, 30% isochronic, 30% noise
        let left = left_binaural * 0.4 + isochronic * 0.3 + noise * 0.3;
        let right = right_binaural * 0.4 + isochronic * 0.3 + noise * 0.3;

        (left, right)
    }

    // =========================================================================
    // NEW BRAIN.FM-STYLE ARCHITECTURE
    // =========================================================================

    /// Layer 1: Atmosphere - filtered noise texture
    fn atmosphere(&mut self, noise_type: &str) -> f32 {
        let noise = match noise_type {
            "white" => self.white_noise(),
            "brown" => self.brown_noise(),
            _ => self.pink_noise(),
        };

        // Apply warm low-pass filter
        self.atmosphere_filter.process(noise)
    }

    /// Layer 2: Harmonic pad generation
    fn harmonic_pad(&mut self) -> (f32, f32) {
        self.pad.generate()
    }

    /// Update chord based on time elapsed
    pub fn update_chord(&mut self, progression: &mut ChordProgression, delta_time: f32) {
        self.chord_time += delta_time;

        if self.chord_time >= progression.change_interval {
            self.chord_time = 0.0;
            progression.advance();
            self.pad.set_chord(progression.current_chord());
        }
    }

    /// Set the current chord directly
    pub fn set_chord(&mut self, chord: [f32; 4]) {
        self.pad.set_chord(chord);
    }

    /// Set atmosphere filter cutoff (for different modes)
    pub fn set_atmosphere_cutoff(&mut self, cutoff: f32) {
        self.atmosphere_filter.set_cutoff(cutoff);
    }

    /// Smooth entrainment modulator
    /// Returns a value that pulses at the beat frequency
    /// Uses smooth sine-based modulation instead of harsh square wave
    fn entrainment_modulator(&mut self, beat_freq: f32, depth: f32) -> f32 {
        // Sine wave at the beat frequency
        let raw = (2.0 * PI * beat_freq * self.time).sin();

        // Convert to 0-1 range and apply depth
        // depth=0 means no modulation, depth=1 means full modulation
        let target = 1.0 - depth * (1.0 - raw) * 0.5;

        // Smooth the modulation
        self.mod_smoother.process(target)
    }

    /// NEW MAIN FUNCTION: Brain.fm-style entrainment
    /// Applies entrainment modulation TO the content layers
    ///
    /// Architecture: S(t) = [Atmosphere + Harmonic] × Modulator + Binaural
    pub fn brain_entrainment(
        &mut self,
        carrier_freq: f32,
        beat_freq: f32,
        noise_type: &str,
        music_level: f32,      // 0.0 to 1.0
        modulation_depth: f32, // 0.0 to 1.0 (how much pulsing)
    ) -> (f32, f32) {
        // Generate Layer 1: Atmosphere (filtered noise)
        let atmos = self.atmosphere(noise_type);

        // Generate Layer 2: Harmonic pad
        let (pad_l, pad_r) = self.harmonic_pad();

        // Subtle LFO for filter movement
        let lfo = self.filter_lfo.tick();
        let cutoff = 300.0 + lfo * 200.0; // Sweep between 300-500Hz
        self.atmosphere_filter.set_cutoff(cutoff);

        // Mix atmosphere + harmonic content
        let atmosphere_level = 0.6;
        let content_l = atmos * atmosphere_level + pad_l * music_level;
        let content_r = atmos * atmosphere_level + pad_r * music_level;

        // Apply entrainment modulation TO the content
        let modulator = self.entrainment_modulator(beat_freq, modulation_depth);
        let modulated_l = content_l * modulator;
        let modulated_r = content_r * modulator;

        // Subtle binaural component (low in the mix)
        // Don't double-increment time since binaural_beat does it
        let time_before = self.time;
        let (bin_l, bin_r) = self.binaural_beat(carrier_freq, beat_freq);
        // Restore time to avoid double increment (we want to track it ourselves)
        self.time = time_before + 1.0 / self.sample_rate;

        let binaural_level = 0.12;
        let left = modulated_l + bin_l * binaural_level;
        let right = modulated_r + bin_r * binaural_level;

        (left, right)
    }
}

use rand::Rng;
use std::f32::consts::PI;

pub struct AudioGenerator {
    sample_rate: f32,
    time: f32,
    pink_noise_state: PinkNoiseState,
    brown_noise_last: f32,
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

        // Square wave modulation for the pulse
        let modulation = if (pulse_freq * self.time).fract() < 0.5 {
            1.0
        } else {
            0.0
        };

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

    /// Generate a combined neural entrainment sample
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
}

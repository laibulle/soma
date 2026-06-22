use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct SubtlePulseConfig {
    pub frequency_hz: f32,
    pub depth: f32,
    pub floor: f32,
    pub shape: f32,
    pub fade_in_secs: f32,
}

impl SubtlePulseConfig {
    pub fn focus_beta() -> Self {
        Self {
            frequency_hz: 16.0,
            depth: 0.14,
            floor: 0.90,
            shape: 2.2,
            fade_in_secs: 5.0,
        }
    }

    pub fn strong_focus_beta() -> Self {
        Self {
            frequency_hz: 16.0,
            depth: 0.35,
            floor: 0.72,
            shape: 1.7,
            fade_in_secs: 0.0,
        }
    }
}

impl Default for SubtlePulseConfig {
    fn default() -> Self {
        Self::focus_beta()
    }
}

pub struct SubtleRhythmicPulse {
    config: SubtlePulseConfig,
    sample_rate: f32,
    phase: f32,
    frame_index: u64,
}

impl SubtleRhythmicPulse {
    pub fn new(config: SubtlePulseConfig, sample_rate: u32) -> Self {
        Self {
            config,
            sample_rate: sample_rate as f32,
            phase: 0.0,
            frame_index: 0,
        }
    }

    pub fn next_gain(&mut self) -> f32 {
        let raw = 0.5 + 0.5 * self.phase.sin();
        let shaped = raw.powf(self.config.shape.max(0.2));
        let depth = self.config.depth.clamp(0.0, 1.0) * self.fade_in_amount();
        let floor = self.config.floor.clamp(0.0, 1.0);
        let gain = 1.0 - depth + depth * shaped;
        let gain = gain.max(floor);

        self.phase += TAU * self.config.frequency_hz / self.sample_rate;
        if self.phase >= TAU {
            self.phase -= TAU;
        }
        self.frame_index += 1;

        gain
    }

    pub fn process_frame(&mut self, left: f32, right: f32) -> (f32, f32) {
        let gain = self.next_gain();
        (left * gain, right * gain)
    }

    fn fade_in_amount(&self) -> f32 {
        if self.config.fade_in_secs <= 0.0 {
            return 1.0;
        }
        let elapsed = self.frame_index as f32 / self.sample_rate;
        let t = (elapsed / self.config.fade_in_secs).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gain_stays_bounded() {
        let mut pulse = SubtleRhythmicPulse::new(SubtlePulseConfig::strong_focus_beta(), 44_100);

        for _ in 0..44_100 {
            let gain = pulse.next_gain();
            assert!((0.0..=1.0).contains(&gain));
        }
    }

    #[test]
    fn focus_beta_has_expected_cycles() {
        let sample_rate = 1_000;
        let mut pulse =
            SubtleRhythmicPulse::new(SubtlePulseConfig::strong_focus_beta(), sample_rate);
        let mut rising_crossings = 0;
        let mut previous = pulse.next_gain();

        for _ in 1..sample_rate {
            let current = pulse.next_gain();
            if previous < 0.86 && current >= 0.86 {
                rising_crossings += 1;
            }
            previous = current;
        }

        assert!((15..=17).contains(&rising_crossings));
    }

    #[test]
    fn comfortable_focus_fades_in() {
        let mut pulse = SubtleRhythmicPulse::new(SubtlePulseConfig::focus_beta(), 1_000);
        let first = pulse.next_gain();

        for _ in 0..5_000 {
            pulse.next_gain();
        }
        let after_fade = pulse.next_gain();

        assert!(first > 0.99);
        assert!(after_fade < 1.0);
    }
}

use crate::filter::GentleBandPass;
use crate::noise::{NoiseKind, StereoNoiseGenerator};
use crate::pulse::{SubtlePulseConfig, SubtleRhythmicPulse};

#[derive(Debug, Clone, Copy)]
pub struct FocusTextureConfig {
    pub base_gain: f32,
    pub pulse_layer_gain: f32,
    pub low_cut_hz: f32,
    pub high_cut_hz: f32,
    pub pulse: SubtlePulseConfig,
}

impl FocusTextureConfig {
    pub fn comfortable() -> Self {
        Self {
            base_gain: 0.72,
            pulse_layer_gain: 0.55,
            low_cut_hz: 250.0,
            high_cut_hz: 1200.0,
            pulse: SubtlePulseConfig {
                frequency_hz: 16.0,
                depth: 0.22,
                floor: 0.84,
                shape: 1.9,
                fade_in_secs: 5.0,
            },
        }
    }
}

pub struct FocusTexture {
    base: StereoNoiseGenerator,
    pulse_source: StereoNoiseGenerator,
    pulse: SubtleRhythmicPulse,
    left_band: GentleBandPass,
    right_band: GentleBandPass,
    config: FocusTextureConfig,
}

impl FocusTexture {
    pub fn new(config: FocusTextureConfig, sample_rate: u32, seed: u64) -> Self {
        Self {
            base: StereoNoiseGenerator::new(NoiseKind::Brown, seed),
            pulse_source: StereoNoiseGenerator::new(NoiseKind::Pink, seed ^ 0xd1b5_4a32_d192_ed03),
            pulse: SubtleRhythmicPulse::new(config.pulse, sample_rate),
            left_band: GentleBandPass::new(config.low_cut_hz, config.high_cut_hz, sample_rate),
            right_band: GentleBandPass::new(config.low_cut_hz, config.high_cut_hz, sample_rate),
            config,
        }
    }

    pub fn next_frame(&mut self) -> (f32, f32) {
        let (base_l, base_r) = self.base.next_frame();
        let (pulse_l, pulse_r) = self.pulse_source.next_frame();
        let pulse_l = self.left_band.process(pulse_l);
        let pulse_r = self.right_band.process(pulse_r);
        let (pulse_l, pulse_r) = self.pulse.process_frame(pulse_l, pulse_r);

        let left = base_l * self.config.base_gain + pulse_l * self.config.pulse_layer_gain;
        let right = base_r * self.config.base_gain + pulse_r * self.config.pulse_layer_gain;

        (left.clamp(-1.0, 1.0), right.clamp(-1.0, 1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_texture_stays_bounded() {
        let mut texture = FocusTexture::new(FocusTextureConfig::comfortable(), 44_100, 26);

        for _ in 0..50_000 {
            let (left, right) = texture.next_frame();
            assert!((-1.0..=1.0).contains(&left));
            assert!((-1.0..=1.0).contains(&right));
        }
    }
}

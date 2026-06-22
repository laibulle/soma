use crate::filter::GentleBandPass;
use crate::harmony_memory::{FocusChord, HarmonyMemory, HarmonyMemoryConfig};
use crate::noise::{NoiseKind, StereoNoiseGenerator};
use crate::pulse::{SubtlePulseConfig, SubtleRhythmicPulse};
use std::f32::consts::TAU;

#[derive(Debug, Clone, Copy)]
pub struct FocusTextureConfig {
    pub base_gain: f32,
    pub pulse_layer_gain: f32,
    pub harmony_gain: f32,
    pub harmony_root_hz: f32,
    pub harmony_change_secs: f32,
    pub harmony_crossfade_secs: f32,
    pub low_cut_hz: f32,
    pub high_cut_hz: f32,
    pub pulse: SubtlePulseConfig,
}

impl FocusTextureConfig {
    pub fn comfortable() -> Self {
        Self {
            base_gain: 0.72,
            pulse_layer_gain: 0.55,
            harmony_gain: 0.08,
            harmony_root_hz: 65.40639,
            harmony_change_secs: 36.0,
            harmony_crossfade_secs: 8.0,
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
    harmony: HarmonyPad,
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
            harmony: HarmonyPad::new(config, sample_rate, seed ^ 0x7a5f_4923_c0de_2601),
            config,
        }
    }

    pub fn next_frame(&mut self) -> (f32, f32) {
        let (base_l, base_r) = self.base.next_frame();
        let (pulse_l, pulse_r) = self.pulse_source.next_frame();
        let pulse_l = self.left_band.process(pulse_l);
        let pulse_r = self.right_band.process(pulse_r);
        let (pulse_l, pulse_r) = self.pulse.process_frame(pulse_l, pulse_r);
        let (harmony_l, harmony_r) = self.harmony.next_frame();

        let left = base_l * self.config.base_gain
            + pulse_l * self.config.pulse_layer_gain
            + harmony_l * self.config.harmony_gain;
        let right = base_r * self.config.base_gain
            + pulse_r * self.config.pulse_layer_gain
            + harmony_r * self.config.harmony_gain;

        (left.clamp(-1.0, 1.0), right.clamp(-1.0, 1.0))
    }
}

struct HarmonyPad {
    sample_rate: f32,
    root_hz: f32,
    change_secs: f32,
    crossfade_secs: f32,
    elapsed_since_change: f32,
    crossfade_elapsed: f32,
    current_freqs: [f32; 4],
    next_freqs: [f32; 4],
    current_phases: [f32; 4],
    next_phases: [f32; 4],
    crossfading: bool,
    memory: HarmonyMemory,
}

impl HarmonyPad {
    fn new(config: FocusTextureConfig, sample_rate: u32, seed: u64) -> Self {
        let mut memory = HarmonyMemory::new(HarmonyMemoryConfig::default(), seed);
        memory.observe(FocusChord::I);
        memory.observe(FocusChord::IAdd9);
        let current_freqs = FocusChord::IAdd9.to_frequencies(config.harmony_root_hz);

        Self {
            sample_rate: sample_rate as f32,
            root_hz: config.harmony_root_hz,
            change_secs: config.harmony_change_secs.max(1.0),
            crossfade_secs: config.harmony_crossfade_secs.max(0.01),
            elapsed_since_change: 0.0,
            crossfade_elapsed: 0.0,
            current_freqs,
            next_freqs: current_freqs,
            current_phases: [0.0, 1.7, 3.1, 4.2],
            next_phases: [0.4, 2.0, 3.5, 4.8],
            crossfading: false,
            memory,
        }
    }

    fn next_frame(&mut self) -> (f32, f32) {
        let dt = 1.0 / self.sample_rate;
        self.elapsed_since_change += dt;

        if !self.crossfading && self.elapsed_since_change >= self.change_secs {
            let next = self.memory.predict_next();
            self.next_freqs = next.to_frequencies(self.root_hz);
            self.next_phases = self.current_phases;
            self.crossfade_elapsed = 0.0;
            self.crossfading = true;
        }

        let current = self.render_bank(self.current_freqs, true);

        if self.crossfading {
            let next = self.render_bank(self.next_freqs, false);
            self.crossfade_elapsed += dt;
            let t = smoothstep((self.crossfade_elapsed / self.crossfade_secs).clamp(0.0, 1.0));

            if t >= 1.0 {
                self.current_freqs = self.next_freqs;
                self.current_phases = self.next_phases;
                self.elapsed_since_change = 0.0;
                self.crossfading = false;
                return next;
            }

            (
                current.0 * (1.0 - t) + next.0 * t,
                current.1 * (1.0 - t) + next.1 * t,
            )
        } else {
            current
        }
    }

    fn render_bank(&mut self, freqs: [f32; 4], current: bool) -> (f32, f32) {
        let phases = if current {
            &mut self.current_phases
        } else {
            &mut self.next_phases
        };
        let pans = [-0.45, 0.35, -0.15, 0.50];
        let weights = [0.30, 0.24, 0.22, 0.18];
        let mut left = 0.0;
        let mut right = 0.0;

        for i in 0..4 {
            let sample = phases[i].sin() * weights[i];
            let pan = pans[i];
            let left_gain = if pan < 0.0 { 1.0 } else { 1.0 - pan };
            let right_gain = if pan > 0.0 { 1.0 } else { 1.0 + pan };
            left += sample * left_gain;
            right += sample * right_gain;
            phases[i] = wrap_phase(phases[i] + TAU * freqs[i] / self.sample_rate);
        }

        (left * 0.35, right * 0.35)
    }
}

fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn wrap_phase(phase: f32) -> f32 {
    if phase >= TAU {
        phase - TAU
    } else {
        phase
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

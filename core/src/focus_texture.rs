use crate::filter::GentleBandPass;
use crate::harmony_memory::{FocusChord, HarmonyMemory, HarmonyMemoryConfig};
use crate::noise::{NoiseKind, StereoNoiseGenerator};
use crate::pulse::{SubtlePulseConfig, SubtleRhythmicPulse};
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

const HARMONY_VOICES: usize = 4;
const MASK_PARTIALS: usize = 8;
const MASK_STATES: usize = 2;
const MASK_BANDS: usize = HARMONY_VOICES * MASK_PARTIALS * MASK_STATES;
const INITIAL_HARMONY_CHANGE_SECS: f32 = 4.0;
const VOICE_WEIGHTS: [f32; HARMONY_VOICES] = [0.30, 0.24, 0.22, 0.18];

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct FocusTextureConfig {
    pub base_gain: f32,
    pub pulse_layer_gain: f32,
    pub percussion_gain: f32,
    pub harmony_gain: f32,
    pub harmony_brightness: f32,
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
            base_gain: 0.56,
            pulse_layer_gain: 0.38,
            percussion_gain: 0.60,
            harmony_gain: 0.55,
            harmony_brightness: 0.42,
            harmony_root_hz: 65.40639,
            harmony_change_secs: 18.0,
            harmony_crossfade_secs: 5.0,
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

    pub fn from_json(json: &str) -> serde_json::Result<Self> {
        serde_json::from_str(json)
    }

    pub fn to_json(&self) -> serde_json::Result<String> {
        serde_json::to_string_pretty(self)
    }
}

impl Default for FocusTextureConfig {
    fn default() -> Self {
        Self::comfortable()
    }
}

pub struct FocusTexture {
    base: StereoNoiseGenerator,
    pulse_source: StereoNoiseGenerator,
    pulse: SubtleRhythmicPulse,
    left_band: GentleBandPass,
    right_band: GentleBandPass,
    noise_eq: StereoSpectralMasker,
    percussion: GhostPercussion,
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
            noise_eq: StereoSpectralMasker::new(sample_rate, 0.62),
            percussion: GhostPercussion::new(
                sample_rate,
                seed ^ 0x6b1d_fade_2601_0001,
                config.harmony_change_secs,
            ),
            harmony: HarmonyPad::new(config, sample_rate, seed ^ 0x7a5f_4923_c0de_2601),
            config,
        }
    }

    pub fn next_frame(&mut self) -> (f32, f32) {
        let mask_bands = self.harmony.mask_bands();
        let (base_l, base_r) = self.base.next_frame();

        let (pulse_l, pulse_r) = self.pulse_source.next_frame();
        let pulse_l = self.left_band.process(pulse_l);
        let pulse_r = self.right_band.process(pulse_r);
        let (pulse_l, pulse_r) = self.pulse.process_frame(pulse_l, pulse_r);
        let (harmony_l, harmony_r) = self.harmony.next_frame();
        let (perc_l, perc_r) = self.percussion.next_frame();

        let noise_l = base_l * self.config.base_gain
            + pulse_l * self.config.pulse_layer_gain
            + perc_l * self.config.percussion_gain;
        let noise_r = base_r * self.config.base_gain
            + pulse_r * self.config.pulse_layer_gain
            + perc_r * self.config.percussion_gain;
        let (noise_l, noise_r) = self.noise_eq.process_frame(noise_l, noise_r, mask_bands);

        let left = noise_l + harmony_l * self.config.harmony_gain;
        let right = noise_r + harmony_r * self.config.harmony_gain;

        (left.clamp(-1.0, 1.0), right.clamp(-1.0, 1.0))
    }
}

pub struct HarmonyTexture {
    pad: HarmonyPad,
}

impl HarmonyTexture {
    pub fn new(config: FocusTextureConfig, sample_rate: u32, seed: u64) -> Self {
        Self {
            pad: HarmonyPad::new(config, sample_rate, seed ^ 0x7a5f_4923_c0de_2601),
        }
    }

    pub fn next_frame(&mut self) -> (f32, f32) {
        self.pad.next_frame()
    }
}

struct GhostPercussion {
    sample_rate: f32,
    interval_samples: usize,
    samples_until_trigger: usize,
    envelope_sample: usize,
    active: bool,
    phase: f32,
    seed: u64,
}

impl GhostPercussion {
    fn new(sample_rate: u32, seed: u64, harmony_change_secs: f32) -> Self {
        let sample_rate = sample_rate as f32;
        let harmony_cycle_secs = harmony_change_secs.max(1.0);
        let interval_secs = (harmony_cycle_secs / 8.0).clamp(1.25, 3.0);
        let first_trigger_secs = INITIAL_HARMONY_CHANGE_SECS.min(harmony_cycle_secs * 0.75);
        let interval_samples = (sample_rate * interval_secs).round() as usize;

        Self {
            sample_rate,
            interval_samples,
            samples_until_trigger: (sample_rate * first_trigger_secs).round() as usize,
            envelope_sample: 0,
            active: false,
            phase: 0.0,
            seed,
        }
    }

    fn next_frame(&mut self) -> (f32, f32) {
        if self.samples_until_trigger == 0 {
            self.active = true;
            self.envelope_sample = 0;
            self.samples_until_trigger = self.next_interval();
        } else {
            self.samples_until_trigger -= 1;
        }

        if !self.active {
            return (0.0, 0.0);
        }

        let time = self.envelope_sample as f32 / self.sample_rate;
        let env = ghost_percussion_envelope(time);
        if env <= 0.0001 && self.envelope_sample > (self.sample_rate * 0.8) as usize {
            self.active = false;
            return (0.0, 0.0);
        }

        let freq = 72.0 - 18.0 * (time * 5.0).clamp(0.0, 1.0);
        self.phase = wrap_phase(self.phase + TAU * freq / self.sample_rate);
        let clickless_thump = self.phase.sin() * env;
        let air = (self.next_noise_sample() * env * 0.08).tanh();
        self.envelope_sample += 1;

        let sample = clickless_thump * 0.85 + air * 0.15;
        (sample * 0.9, sample * 0.82)
    }

    fn next_interval(&mut self) -> usize {
        self.interval_samples
    }

    fn next_noise_sample(&mut self) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let value = ((self.seed >> 32) as u32) as f32 / u32::MAX as f32;
        value * 2.0 - 1.0
    }
}

fn ghost_percussion_envelope(time: f32) -> f32 {
    let attack = (time / 0.16).clamp(0.0, 1.0);
    let decay = (-time / 0.62).exp();
    smoothstep(attack) * decay
}

struct HarmonyPad {
    sample_rate: f32,
    root_hz: f32,
    change_secs: f32,
    crossfade_secs: f32,
    elapsed_since_change: f32,
    crossfade_elapsed: f32,
    current_freqs: [f32; HARMONY_VOICES],
    next_freqs: [f32; HARMONY_VOICES],
    current_phases: [f32; HARMONY_VOICES],
    next_phases: [f32; HARMONY_VOICES],
    crossfading: bool,
    memory: HarmonyMemory,
    brightness: f32,
    mask_drive: f32,
}

impl HarmonyPad {
    fn new(config: FocusTextureConfig, sample_rate: u32, seed: u64) -> Self {
        let mut memory = HarmonyMemory::new(HarmonyMemoryConfig::default(), seed);
        memory.observe(FocusChord::I);
        memory.observe(FocusChord::IAdd9);
        let current_freqs = FocusChord::IAdd9.to_frequencies(config.harmony_root_hz);
        let change_secs = config.harmony_change_secs.max(1.0);
        let initial_change_secs = INITIAL_HARMONY_CHANGE_SECS.min(change_secs * 0.75);

        Self {
            sample_rate: sample_rate as f32,
            root_hz: config.harmony_root_hz,
            change_secs,
            crossfade_secs: config.harmony_crossfade_secs.max(0.01),
            elapsed_since_change: change_secs - initial_change_secs,
            crossfade_elapsed: 0.0,
            current_freqs,
            next_freqs: current_freqs,
            current_phases: [0.0, 1.7, 3.1, 4.2],
            next_phases: [0.4, 2.0, 3.5, 4.8],
            crossfading: false,
            memory,
            brightness: config.harmony_brightness.clamp(0.0, 1.0),
            mask_drive: config.harmony_gain.clamp(0.0, 1.0),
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

    fn mask_bands(&self) -> [MaskBandTarget; MASK_BANDS] {
        let mut bands = [MaskBandTarget::silent(); MASK_BANDS];
        let next_gain = self.crossfade_position();
        let current_gain = 1.0 - next_gain;
        write_mask_partials(
            &mut bands,
            0,
            self.current_freqs,
            current_gain,
            self.brightness,
            self.mask_drive,
        );

        if self.crossfading {
            write_mask_partials(
                &mut bands,
                HARMONY_VOICES * MASK_PARTIALS,
                self.next_freqs,
                next_gain,
                self.brightness,
                self.mask_drive,
            );
        }

        bands
    }

    fn crossfade_position(&self) -> f32 {
        if self.crossfading {
            smoothstep((self.crossfade_elapsed / self.crossfade_secs).clamp(0.0, 1.0))
        } else {
            0.0
        }
    }

    fn render_bank(&mut self, freqs: [f32; HARMONY_VOICES], current: bool) -> (f32, f32) {
        let phases = if current {
            &mut self.current_phases
        } else {
            &mut self.next_phases
        };
        let pans = [-0.45, 0.35, -0.15, 0.50];
        let mut left = 0.0;
        let mut right = 0.0;

        for i in 0..HARMONY_VOICES {
            let phase = phases[i];
            let harmonic_mix = phase.sin()
                + (phase * 2.0).sin() * self.brightness * 0.35
                + (phase * 3.0).sin() * self.brightness * 0.18;
            let normalizer = 1.0 + self.brightness * 0.53;
            let sample = (harmonic_mix / normalizer) * VOICE_WEIGHTS[i];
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

fn write_mask_partials(
    bands: &mut [MaskBandTarget; MASK_BANDS],
    offset: usize,
    voice_frequencies: [f32; HARMONY_VOICES],
    weight: f32,
    brightness: f32,
    mask_drive: f32,
) {
    let normalizer = 1.0 + brightness * 0.53;
    for (voice_index, frequency) in voice_frequencies.iter().enumerate() {
        for partial in 0..MASK_PARTIALS {
            let partial_number = partial as f32 + 1.0;
            let voice_weight = VOICE_WEIGHTS[voice_index] / VOICE_WEIGHTS[0];
            let partial_weight = partial_mask_weight(partial_number, brightness, normalizer);
            bands[offset + voice_index * MASK_PARTIALS + partial] = MaskBandTarget {
                frequency: *frequency * partial_number,
                weight: weight * mask_drive * voice_weight * partial_weight,
            };
        }
    }
}

fn partial_mask_weight(partial_number: f32, brightness: f32, normalizer: f32) -> f32 {
    let synthesized = match partial_number as usize {
        1 => 1.0,
        2 => brightness * 0.35,
        3 => brightness * 0.18,
        _ => 0.0,
    };
    let psychoacoustic_tail = if partial_number <= 3.0 {
        0.0
    } else {
        brightness * 0.10 / partial_number.sqrt()
    };

    ((synthesized / normalizer) + psychoacoustic_tail).clamp(0.0, 1.0)
}

#[derive(Clone, Copy)]
struct MaskBandTarget {
    frequency: f32,
    weight: f32,
}

impl MaskBandTarget {
    const fn silent() -> Self {
        Self {
            frequency: 0.0,
            weight: 0.0,
        }
    }
}

struct StereoSpectralMasker {
    left: SpectralMasker,
    right: SpectralMasker,
}

impl StereoSpectralMasker {
    fn new(sample_rate: u32, amount: f32) -> Self {
        Self {
            left: SpectralMasker::new(sample_rate, amount),
            right: SpectralMasker::new(sample_rate, amount),
        }
    }

    fn process_frame(
        &mut self,
        left: f32,
        right: f32,
        bands: [MaskBandTarget; MASK_BANDS],
    ) -> (f32, f32) {
        (
            self.left.process(left, bands),
            self.right.process(right, bands),
        )
    }
}

struct SpectralMasker {
    bands: [DynamicEqBand; MASK_BANDS],
    sample_rate: f32,
    amount: f32,
}

impl SpectralMasker {
    fn new(sample_rate: u32, amount: f32) -> Self {
        Self {
            bands: [DynamicEqBand::new(); MASK_BANDS],
            sample_rate: sample_rate as f32,
            amount: amount.clamp(0.0, 1.0),
        }
    }

    fn process(&mut self, sample: f32, targets: [MaskBandTarget; MASK_BANDS]) -> f32 {
        let mut out = sample;

        for (band, target) in self.bands.iter_mut().zip(targets) {
            out = band.process(out, target, self.sample_rate, self.amount);
        }

        out
    }
}

#[derive(Clone, Copy)]
struct DynamicEqBand {
    low: f32,
    band: f32,
    wet: f32,
    frequency: f32,
}

impl DynamicEqBand {
    fn new() -> Self {
        Self {
            low: 0.0,
            band: 0.0,
            wet: 0.0,
            frequency: 0.0,
        }
    }

    fn process(
        &mut self,
        sample: f32,
        target: MaskBandTarget,
        sample_rate: f32,
        amount: f32,
    ) -> f32 {
        let valid =
            target.frequency >= 35.0 && target.frequency <= sample_rate * 0.45 && amount > 0.0;
        let target_wet = if valid {
            amount * target.weight.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.smooth_wet(target_wet, sample_rate);

        if !valid || self.wet <= 0.0001 {
            return sample;
        }

        self.reseed_if_frequency_jumps(target.frequency);

        let band_sample = self.process_bandpass(sample, sample_rate);

        sample - band_sample * self.wet
    }

    fn smooth_wet(&mut self, target: f32, sample_rate: f32) {
        let time_secs = if target > self.wet { 0.35 } else { 1.8 };
        let coeff = 1.0 - (-1.0 / (sample_rate * time_secs)).exp();
        self.wet += (target - self.wet) * coeff;
    }

    fn reseed_if_frequency_jumps(&mut self, target_frequency: f32) {
        if self.frequency == 0.0 {
            self.frequency = target_frequency;
            return;
        }

        let ratio = (target_frequency / self.frequency).max(self.frequency / target_frequency);
        if ratio > 1.03 {
            self.low = 0.0;
            self.band = 0.0;
            self.wet *= 0.5;
        }

        self.frequency = target_frequency;
    }

    fn process_bandpass(&mut self, sample: f32, sample_rate: f32) -> f32 {
        let q = 4.0;
        let f =
            (2.0 * (std::f32::consts::PI * self.frequency / sample_rate).sin()).clamp(0.0, 0.95);
        let damping = 1.0 / q;
        self.low += f * self.band;
        let high = sample - self.low - damping * self.band;
        self.band += f * high;
        self.band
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

    #[test]
    fn harmony_texture_stays_bounded() {
        let mut texture = HarmonyTexture::new(FocusTextureConfig::comfortable(), 44_100, 26);

        for _ in 0..50_000 {
            let (left, right) = texture.next_frame();
            assert!((-1.0..=1.0).contains(&left));
            assert!((-1.0..=1.0).contains(&right));
        }
    }
}

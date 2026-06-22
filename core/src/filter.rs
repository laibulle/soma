use std::f32::consts::PI;

#[derive(Debug, Clone, Copy)]
pub struct OnePoleLowPass {
    alpha: f32,
    z: f32,
}

impl OnePoleLowPass {
    pub fn new(cutoff_hz: f32, sample_rate: u32) -> Self {
        let dt = 1.0 / sample_rate as f32;
        let rc = 1.0 / (2.0 * PI * cutoff_hz.max(1.0));
        let alpha = dt / (rc + dt);
        Self { alpha, z: 0.0 }
    }

    pub fn process(&mut self, sample: f32) -> f32 {
        self.z += self.alpha * (sample - self.z);
        self.z
    }
}

#[derive(Debug, Clone, Copy)]
pub struct OnePoleHighPass {
    alpha: f32,
    previous_input: f32,
    previous_output: f32,
}

impl OnePoleHighPass {
    pub fn new(cutoff_hz: f32, sample_rate: u32) -> Self {
        let dt = 1.0 / sample_rate as f32;
        let rc = 1.0 / (2.0 * PI * cutoff_hz.max(1.0));
        let alpha = rc / (rc + dt);
        Self {
            alpha,
            previous_input: 0.0,
            previous_output: 0.0,
        }
    }

    pub fn process(&mut self, sample: f32) -> f32 {
        let out = self.alpha * (self.previous_output + sample - self.previous_input);
        self.previous_input = sample;
        self.previous_output = out;
        out
    }
}

#[derive(Debug, Clone, Copy)]
pub struct GentleBandPass {
    high_pass: OnePoleHighPass,
    low_pass: OnePoleLowPass,
}

impl GentleBandPass {
    pub fn new(low_cut_hz: f32, high_cut_hz: f32, sample_rate: u32) -> Self {
        Self {
            high_pass: OnePoleHighPass::new(low_cut_hz, sample_rate),
            low_pass: OnePoleLowPass::new(high_cut_hz, sample_rate),
        }
    }

    pub fn process(&mut self, sample: f32) -> f32 {
        let sample = self.high_pass.process(sample);
        self.low_pass.process(sample)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_pass_reaches_constant_signal() {
        let mut filter = OnePoleLowPass::new(100.0, 44_100);
        let mut out = 0.0;

        for _ in 0..44_100 {
            out = filter.process(1.0);
        }

        assert!(out > 0.99);
    }

    #[test]
    fn high_pass_rejects_constant_signal() {
        let mut filter = OnePoleHighPass::new(100.0, 44_100);
        let mut out = 0.0;

        for _ in 0..44_100 {
            out = filter.process(1.0);
        }

        assert!(out.abs() < 0.001);
    }
}

use std::f32::consts::PI;

/// Biquad Low-Pass Filter for warm, smooth sound
/// Uses the RBJ Audio EQ Cookbook formulas
pub struct LowPassFilter {
    sample_rate: f32,
    cutoff: f32,
    q: f32,
    // Coefficients
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    // State
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl LowPassFilter {
    pub fn new(sample_rate: f32, cutoff: f32, q: f32) -> Self {
        let mut filter = Self {
            sample_rate,
            cutoff,
            q,
            b0: 0.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        };
        filter.calculate_coefficients();
        filter
    }

    fn calculate_coefficients(&mut self) {
        let omega = 2.0 * PI * self.cutoff / self.sample_rate;
        let sin_omega = omega.sin();
        let cos_omega = omega.cos();
        let alpha = sin_omega / (2.0 * self.q);

        let b0 = (1.0 - cos_omega) / 2.0;
        let b1 = 1.0 - cos_omega;
        let b2 = (1.0 - cos_omega) / 2.0;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_omega;
        let a2 = 1.0 - alpha;

        // Normalize by a0
        self.b0 = b0 / a0;
        self.b1 = b1 / a0;
        self.b2 = b2 / a0;
        self.a1 = a1 / a0;
        self.a2 = a2 / a0;
    }

    pub fn set_cutoff(&mut self, cutoff: f32) {
        if (self.cutoff - cutoff).abs() > 0.1 {
            self.cutoff = cutoff;
            self.calculate_coefficients();
        }
    }

    pub fn process(&mut self, input: f32) -> f32 {
        let output = self.b0 * input + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;

        self.x2 = self.x1;
        self.x1 = input;
        self.y2 = self.y1;
        self.y1 = output;

        output
    }

    pub fn reset(&mut self) {
        self.x1 = 0.0;
        self.x2 = 0.0;
        self.y1 = 0.0;
        self.y2 = 0.0;
    }
}

/// Simple one-pole smoothing filter for parameter changes
pub struct SmoothingFilter {
    value: f32,
    coefficient: f32,
}

impl SmoothingFilter {
    pub fn new(sample_rate: f32, smoothing_time_ms: f32) -> Self {
        let coefficient = (-2.0 * PI * 1000.0 / (smoothing_time_ms * sample_rate)).exp();
        Self {
            value: 0.0,
            coefficient,
        }
    }

    pub fn process(&mut self, target: f32) -> f32 {
        self.value = self.coefficient * self.value + (1.0 - self.coefficient) * target;
        self.value
    }

    pub fn set(&mut self, value: f32) {
        self.value = value;
    }
}

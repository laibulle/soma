use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoiseKind {
    White,
    Pink,
    Brown,
}

impl FromStr for NoiseKind {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "white" => Ok(Self::White),
            "pink" => Ok(Self::Pink),
            "brown" | "brownian" | "red" => Ok(Self::Brown),
            other => Err(format!("Unknown noise kind: {other}")),
        }
    }
}

pub struct NoiseGenerator {
    kind: NoiseKind,
    rng: XorShift64,
    pink: PinkState,
    brown: BrownState,
}

impl NoiseGenerator {
    pub fn new(kind: NoiseKind, seed: u64) -> Self {
        Self {
            kind,
            rng: XorShift64::new(seed),
            pink: PinkState::default(),
            brown: BrownState::default(),
        }
    }

    pub fn next_sample(&mut self) -> f32 {
        match self.kind {
            NoiseKind::White => self.next_white(),
            NoiseKind::Pink => self.next_pink(),
            NoiseKind::Brown => self.next_brown(),
        }
    }

    fn next_white(&mut self) -> f32 {
        self.rng.next_bipolar()
    }

    fn next_pink(&mut self) -> f32 {
        let white = self.next_white();
        self.pink.b0 = 0.99886 * self.pink.b0 + white * 0.0555179;
        self.pink.b1 = 0.99332 * self.pink.b1 + white * 0.0750759;
        self.pink.b2 = 0.96900 * self.pink.b2 + white * 0.1538520;
        self.pink.b3 = 0.86650 * self.pink.b3 + white * 0.3104856;
        self.pink.b4 = 0.55000 * self.pink.b4 + white * 0.5329522;
        self.pink.b5 = -0.7616 * self.pink.b5 - white * 0.0168980;

        let out = self.pink.b0
            + self.pink.b1
            + self.pink.b2
            + self.pink.b3
            + self.pink.b4
            + self.pink.b5
            + self.pink.b6
            + white * 0.5362;
        self.pink.b6 = white * 0.115926;

        (out * 0.11).clamp(-1.0, 1.0)
    }

    fn next_brown(&mut self) -> f32 {
        let white = self.next_white();
        self.brown.value = (self.brown.value + white * 0.035).clamp(-1.0, 1.0);
        self.brown.value *= 0.997;
        self.brown.value
    }
}

pub struct StereoNoiseGenerator {
    left: NoiseGenerator,
    right: NoiseGenerator,
}

impl StereoNoiseGenerator {
    pub fn new(kind: NoiseKind, seed: u64) -> Self {
        Self {
            left: NoiseGenerator::new(kind, seed),
            right: NoiseGenerator::new(kind, seed ^ 0x9e37_79b9_7f4a_7c15),
        }
    }

    pub fn next_frame(&mut self) -> (f32, f32) {
        (self.left.next_sample(), self.right.next_sample())
    }
}

#[derive(Default)]
struct PinkState {
    b0: f32,
    b1: f32,
    b2: f32,
    b3: f32,
    b4: f32,
    b5: f32,
    b6: f32,
}

#[derive(Default)]
struct BrownState {
    value: f32,
}

struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    fn new(seed: u64) -> Self {
        let state = if seed == 0 {
            0x1234_5678_9abc_def0
        } else {
            seed
        };
        Self { state }
    }

    fn next_u32(&mut self) -> u32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        (x >> 32) as u32
    }

    fn next_bipolar(&mut self) -> f32 {
        let unit = self.next_u32() as f32 / u32::MAX as f32;
        unit * 2.0 - 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn white_noise_is_deterministic_for_seed() {
        let mut a = NoiseGenerator::new(NoiseKind::White, 42);
        let mut b = NoiseGenerator::new(NoiseKind::White, 42);

        for _ in 0..1000 {
            assert_eq!(a.next_sample(), b.next_sample());
        }
    }

    #[test]
    fn samples_stay_bounded() {
        for kind in [NoiseKind::White, NoiseKind::Pink, NoiseKind::Brown] {
            let mut noise = NoiseGenerator::new(kind, 7);
            for _ in 0..50_000 {
                let sample = noise.next_sample();
                assert!((-1.0..=1.0).contains(&sample));
            }
        }
    }

    #[test]
    fn brown_noise_moves_more_slowly_than_white_noise() {
        let white_delta = mean_abs_delta(NoiseGenerator::new(NoiseKind::White, 99));
        let brown_delta = mean_abs_delta(NoiseGenerator::new(NoiseKind::Brown, 99));

        assert!(brown_delta < white_delta * 0.25);
    }

    fn mean_abs_delta(mut noise: NoiseGenerator) -> f32 {
        let mut prev = noise.next_sample();
        let mut sum = 0.0;
        let count = 10_000;

        for _ in 0..count {
            let next = noise.next_sample();
            sum += (next - prev).abs();
            prev = next;
        }

        sum / count as f32
    }
}

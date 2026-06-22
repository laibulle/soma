use std::collections::VecDeque;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusChord {
    I,
    IAdd9,
    ISus2,
    Vi,
    Iv,
    V,
    VSus4,
    Bvii,
}

impl FocusChord {
    pub fn all() -> [Self; 8] {
        [
            Self::I,
            Self::IAdd9,
            Self::ISus2,
            Self::Vi,
            Self::Iv,
            Self::V,
            Self::VSus4,
            Self::Bvii,
        ]
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::I => "I",
            Self::IAdd9 => "I(add9)",
            Self::ISus2 => "Isus2",
            Self::Vi => "vi",
            Self::Iv => "iv",
            Self::V => "V",
            Self::VSus4 => "Vsus4",
            Self::Bvii => "bVII",
        }
    }

    pub fn tension(&self) -> f32 {
        match self {
            Self::I => 0.05,
            Self::IAdd9 => 0.10,
            Self::ISus2 => 0.12,
            Self::Vi => 0.22,
            Self::Iv => 0.26,
            Self::V => 0.42,
            Self::VSus4 => 0.34,
            Self::Bvii => 0.30,
        }
    }

    pub fn intervals(&self) -> [i32; 4] {
        match self {
            Self::I => [0, 7, 12, 16],
            Self::IAdd9 => [0, 7, 14, 16],
            Self::ISus2 => [0, 7, 14, 19],
            Self::Vi => [9, 12, 16, 21],
            Self::Iv => [5, 12, 17, 20],
            Self::V => [7, 14, 19, 23],
            Self::VSus4 => [7, 14, 17, 19],
            Self::Bvii => [10, 14, 17, 22],
        }
    }

    pub fn to_frequencies(&self, root_hz: f32) -> [f32; 4] {
        let intervals = self.intervals();
        [
            semitone_ratio(intervals[0]) * root_hz,
            semitone_ratio(intervals[1]) * root_hz,
            semitone_ratio(intervals[2]) * root_hz,
            semitone_ratio(intervals[3]) * root_hz,
        ]
    }
}

impl FromStr for FocusChord {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "i" => Ok(Self::I),
            "iadd9" | "i(add9)" | "add9" => Ok(Self::IAdd9),
            "isus2" | "sus2" => Ok(Self::ISus2),
            "vi" => Ok(Self::Vi),
            "iv" => Ok(Self::Iv),
            "v" => Ok(Self::V),
            "vsus4" | "sus4" => Ok(Self::VSus4),
            "bvii" | "b7" | "flat7" => Ok(Self::Bvii),
            other => Err(format!("Unknown focus chord: {other}")),
        }
    }
}

#[derive(Debug, Clone)]
pub struct HarmonyMemoryConfig {
    pub history_len: usize,
    pub novelty: f32,
    pub center_pull: f32,
    pub max_tension: f32,
}

impl Default for HarmonyMemoryConfig {
    fn default() -> Self {
        Self {
            history_len: 6,
            novelty: 0.16,
            center_pull: 0.20,
            max_tension: 0.36,
        }
    }
}

pub struct HarmonyMemory {
    config: HarmonyMemoryConfig,
    history: VecDeque<FocusChord>,
    rng: XorShift64,
}

impl HarmonyMemory {
    pub fn new(config: HarmonyMemoryConfig, seed: u64) -> Self {
        Self {
            config,
            history: VecDeque::new(),
            rng: XorShift64::new(seed),
        }
    }

    pub fn observe(&mut self, chord: FocusChord) {
        self.history.push_back(chord);
        while self.history.len() > self.config.history_len {
            self.history.pop_front();
        }
    }

    pub fn predict_next(&mut self) -> FocusChord {
        let previous = self.history.back().copied().unwrap_or(FocusChord::I);
        let mut best = FocusChord::I;
        let mut best_score = f32::MIN;

        for candidate in FocusChord::all() {
            let score = self.score_candidate(previous, candidate);
            if score > best_score {
                best = candidate;
                best_score = score;
            }
        }

        self.observe(best);
        best
    }

    pub fn history(&self) -> Vec<FocusChord> {
        self.history.iter().copied().collect()
    }

    fn score_candidate(&mut self, previous: FocusChord, candidate: FocusChord) -> f32 {
        let mut score = transition_affinity(previous, candidate);
        score -= self.repetition_penalty(candidate);
        score -= tension_penalty(candidate, self.config.max_tension);

        if matches!(
            candidate,
            FocusChord::I | FocusChord::IAdd9 | FocusChord::ISus2
        ) {
            score += self.config.center_pull;
        }

        score + self.rng.next_bipolar() * self.config.novelty
    }

    fn repetition_penalty(&self, candidate: FocusChord) -> f32 {
        let mut penalty = 0.0;
        for (age, chord) in self.history.iter().rev().enumerate() {
            if *chord == candidate {
                penalty += 0.48 / (age as f32 + 1.0);
            }
        }
        if is_center_chord(candidate) {
            let recent_center_count = self
                .history
                .iter()
                .rev()
                .take(4)
                .filter(|chord| is_center_chord(**chord))
                .count();
            if recent_center_count >= 3 {
                penalty += 0.22;
            }
        }
        penalty
    }
}

fn is_center_chord(chord: FocusChord) -> bool {
    matches!(chord, FocusChord::I | FocusChord::IAdd9 | FocusChord::ISus2)
}

fn transition_affinity(previous: FocusChord, candidate: FocusChord) -> f32 {
    use FocusChord::*;

    if previous == candidate {
        return 0.18;
    }

    match (previous, candidate) {
        (I, IAdd9) | (IAdd9, I) | (I, ISus2) | (ISus2, I) => 0.92,
        (I, Vi) | (Vi, I) | (IAdd9, Vi) | (Vi, IAdd9) => 0.78,
        (I, Iv) | (Iv, I) | (IAdd9, Iv) | (Iv, IAdd9) => 0.74,
        (Vi, Iv) | (Iv, Vi) => 0.68,
        (Iv, VSus4) | (VSus4, I) | (VSus4, IAdd9) => 0.70,
        (I, Bvii) | (Bvii, I) | (Bvii, Iv) => 0.58,
        (V, I) | (V, IAdd9) => 0.52,
        (_, V) => 0.26,
        _ => 0.42,
    }
}

fn tension_penalty(candidate: FocusChord, max_tension: f32) -> f32 {
    (candidate.tension() - max_tension).max(0.0) * 1.8
}

fn semitone_ratio(semitones: i32) -> f32 {
    2.0_f32.powf(semitones as f32 / 12.0)
}

struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    fn new(seed: u64) -> Self {
        let state = if seed == 0 {
            0x9e37_79b9_7f4a_7c15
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
    fn predictor_uses_history_without_getting_stuck() {
        let mut memory = HarmonyMemory::new(HarmonyMemoryConfig::default(), 26);
        memory.observe(FocusChord::I);

        let mut generated = Vec::new();
        for _ in 0..16 {
            generated.push(memory.predict_next());
        }

        assert!(generated.windows(4).all(|w| !w.iter().all(|c| *c == w[0])));
    }

    #[test]
    fn generated_tension_stays_focus_safe() {
        let mut memory = HarmonyMemory::new(HarmonyMemoryConfig::default(), 42);

        for _ in 0..32 {
            let chord = memory.predict_next();
            assert!(chord.tension() <= 0.42);
        }
    }

    #[test]
    fn chord_frequency_arrays_are_ascending() {
        let freqs = FocusChord::IAdd9.to_frequencies(65.40639);

        assert!(freqs.windows(2).all(|w| w[1] > w[0]));
    }
}

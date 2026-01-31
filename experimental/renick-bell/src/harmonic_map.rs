#[derive(Clone, Debug)]
pub struct ChordMap {
    // Maps end_time -> root_frequency
    // We use a BTreeMap for efficient time lookups? 
    // Actually, for a simple linear timeline, a sorted Vec is fine.
    // Or just a function that computes it if the pattern is regular.
    // But L-System generates a sequence.
    timeline: Vec<(f64, f64)>, // (duration, root_freq) sequence
    cycle_duration: f64,
}

impl ChordMap {
    pub fn new(sequence: &str, chord_duration: f64) -> Self {
        let mut timeline = Vec::new();
        for char in sequence.chars() {
            let freq = match char {
                'A' => 220.0, // A3 (Am)
                'B' => 261.63, // C4 (C Major)
                'C' => 196.00, // G3 (G Major)
                'D' => 164.81, // E3 (Em)
                _ => 220.0,
            };
            timeline.push((chord_duration, freq));
        }
        
        let cycle_duration = timeline.iter().map(|(d, _)| d).sum();
        
        Self {
            timeline,
            cycle_duration,
        }
    }

    pub fn get_current_root(&self, time: f64) -> f64 {
        let mut t = time % self.cycle_duration; // Loop
        if t < 0.0 { t += self.cycle_duration; }
        
        for (duration, freq) in &self.timeline {
            if t < *duration {
                return *freq;
            }
            t -= duration;
        }
        220.0 // Fallback
    }
}

pub struct LSystem {
    axiom: String,
    rules: Vec<(char, String)>,
}

impl LSystem {
    pub fn new() -> Self {
        Self {
            axiom: "A".to_string(),
            rules: vec![
                ('A', "ABC".to_string()), // A -> A B C
                ('B', "DA".to_string()),  // B -> D A
                ('C', "B".to_string()),   // C -> B
                ('D', "C".to_string()),   // D -> C
            ],
        }
    }

    pub fn generate(&self, iterations: usize) -> String {
        let mut current = self.axiom.clone();
        for _ in 0..iterations {
            let mut next = String::new();
            for c in current.chars() {
                let mut found = false;
                for (rule_char, rule_str) in &self.rules {
                    if c == *rule_char {
                        next.push_str(rule_str);
                        found = true;
                        break;
                    }
                }
                if !found {
                    next.push(c);
                }
            }
            current = next;
        }
        current
    }
}

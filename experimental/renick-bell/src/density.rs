use rand::Rng;
use std::collections::HashMap;

pub type Pattern = Vec<f64>;

#[derive(Debug, Clone)]
pub struct DensityMap {
    patterns: HashMap<usize, Pattern>,
    _max_density: usize,
}

impl DensityMap {
    /// Creates a new DensityMap starting from a base pattern (level 0)
    /// and generating variations up to max_density.
    pub fn new(base_pattern: Pattern, max_density: usize) -> Self {
        let mut patterns = HashMap::new();
        
        // Level 0 is the base pattern
        patterns.insert(0, base_pattern.clone());
        
        let mut current = base_pattern;
        
        for level in 1..=max_density {
            current = Self::increase_density(&current);
            patterns.insert(level, current.clone());
        }
        
        Self {
            patterns,
            _max_density: max_density,
        }
    }

    pub fn get_pattern(&self, level: usize) -> Option<&Pattern> {
        self.patterns.get(&level)
    }

    /// Increases density by splitting a random note in the pattern.
    fn increase_density(pattern: &Pattern) -> Pattern {
        if pattern.is_empty() {
            return pattern.clone();
        }

        let mut rng = rand::rng();
        let mut new_pattern = pattern.clone();

        // Pick a random index to split
        let index = rng.random_range(0..new_pattern.len());
        let duration = new_pattern[index];
        
        // Split into two halves. 
        // Future improvement: Allow different split ratios or recursive subdivisions.
        let half = duration / 2.0;
        
        new_pattern[index] = half;
        new_pattern.insert(index + 1, half);
        
        new_pattern
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_density_generation() {
        let base = vec![1.0, 1.0]; // 2 beats
        let map = DensityMap::new(base, 5);
        
        assert_eq!(map.get_pattern(0).unwrap().len(), 2);
        assert_eq!(map.get_pattern(1).unwrap().len(), 3); // 1 split -> 2 + 1 = 3 notes
        assert_eq!(map.get_pattern(5).unwrap().len(), 7); // 5 splits -> 2 + 5 = 7 notes
        
        // Check conservation of total duration
        let total_duration: f64 = map.get_pattern(5).unwrap().iter().sum();
        assert!((total_duration - 2.0).abs() < 1e-6);
    }
}

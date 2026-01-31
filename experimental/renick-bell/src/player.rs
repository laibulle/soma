use crate::density::DensityMap;
use rand::Rng;

#[derive(Debug)]
pub struct Player {
    pub id: usize,
    density_map: DensityMap,
    pub current_density: usize,
    current_step: usize,
    /// Time elapsed within the current cycle
    current_time_in_cycle: f64,
    /// Total duration of the cycle (assumed constant across densities)
    cycle_duration: f64,
    
    // Melodic State
    scale: Vec<f64>,
    current_note_index: usize,
}

impl Player {
    pub fn new(id: usize, density_map: DensityMap) -> Self {
        // Calculate cycle duration from base pattern (level 0)
        let cycle_duration = density_map
            .get_pattern(0)
            .map(|p| p.iter().sum())
            .unwrap_or(0.0);

        // A Minor Pentatonic Scale (A3 to A5)
        let scale = vec![
            220.00, 261.63, 293.66, 329.63, 392.00, // A3 - G3
            440.00, 523.25, 587.33, 659.25, 783.99, // A4 - G4
            880.00                                  // A5
        ];

        Self {
            id,
            density_map,
            current_density: 0,
            current_step: 0,
            current_time_in_cycle: 0.0,
            cycle_duration,
            scale,
            current_note_index: 5, // Start at middle A4
        }
    }

    pub fn set_density(&mut self, level: usize) {
        if self.density_map.get_pattern(level).is_some() {
            self.current_density = level;
            self.sync_step_to_time();
        }
    }

    /// Finds the correct step index in the new pattern corresponding to the current time in cycle.
    fn sync_step_to_time(&mut self) {
        if let Some(pattern) = self.density_map.get_pattern(self.current_density) {
            let mut accumulated_time = 0.0;
            for (i, &duration) in pattern.iter().enumerate() {
                accumulated_time += duration;
                if accumulated_time > self.current_time_in_cycle {
                    self.current_step = i;
                    return;
                }
            }
            self.current_step = 0;
            self.current_time_in_cycle = 0.0;
        }
    }

    /// Returns (duration, frequency) for the next event.
    pub fn next_event(&mut self) -> Option<(f64, f64)> {
        let pattern = self.density_map.get_pattern(self.current_density)?;
        
        if self.current_step >= pattern.len() {
            self.current_step = 0;
            self.current_time_in_cycle = 0.0;
        }
        
        let duration = pattern[self.current_step];
        
        // Melodic Logic: Random Walk
        // 40% stay, 30% up, 30% down
        let mut rng = rand::rng();
        let r = rng.random_range(0..10);
        if r < 3 && self.current_note_index > 0 {
            self.current_note_index -= 1;
        } else if r > 6 && self.current_note_index < self.scale.len() - 1 {
            self.current_note_index += 1;
        }
        // If 3-6, stay on same note (repetition anchors the melody)
        
        let frequency = self.scale[self.current_note_index];
        
        // Advance state
        self.current_time_in_cycle += duration;
        self.current_step += 1;
        
        if self.current_time_in_cycle >= self.cycle_duration {
             self.current_time_in_cycle -= self.cycle_duration;
        }
        
        Some((duration, frequency))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_player_cycle() {
        let base = vec![1.0, 1.0]; // 2.0s cycle
        let map = DensityMap::new(base, 2);
        let mut player = Player::new(1, map);
        
        // Play through level 0
        assert_eq!(player.next_event(), Some(1.0));
        assert_eq!(player.next_event(), Some(1.0));
        assert_eq!(player.next_event(), Some(1.0)); // Loops
        
        // Change density
        player.set_density(2);
        // Should now play shorter notes (density 2 has 2 extra splits -> 4 notes total of 0.5s avg, depends on RNG)
        let dur = player.next_event().unwrap();
        assert!(dur <= 1.0);
    }
}

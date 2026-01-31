use crate::density::DensityMap;
use crate::harmonic_map::ChordMap;
use rand::Rng;

#[derive(Debug)]
pub struct Player {
    pub id: usize,
    density_map: DensityMap,
    chord_map: ChordMap,
    pub current_density: usize,
    current_step: usize,
    /// Time elapsed within the current rhythmic cycle
    current_time_in_cycle: f64,
    /// Global time for harmony lookup
    global_time: f64,
    /// Total duration of the cycle (assumed constant across densities)
    cycle_duration: f64,
    
    // Melodic State
    current_note_index: usize,
}

impl Player {
    pub fn new(id: usize, density_map: DensityMap, chord_map: ChordMap) -> Self {
        // Calculate cycle duration from base pattern (level 0)
        let cycle_duration = density_map
            .get_pattern(0)
            .map(|p| p.iter().sum())
            .unwrap_or(0.0);

        Self {
            id,
            density_map,
            chord_map,
            current_density: 0,
            current_step: 0,
            current_time_in_cycle: 0.0,
            global_time: 0.0,
            cycle_duration,
            current_note_index: 2, // Start middle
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
        
        // Harmonic Logic
        let root = self.chord_map.get_current_root(self.global_time);
        
        // Construct Pentatonic Scale based on current root
        // Minor Pentatonic: 1, b3, 4, 5, b7
        let scale = vec![
            root * 0.5,      // Octave down
            root * 0.75,     // 5th down
            root * 1.0,      // Root
            root * 1.2,      // b3
            root * 1.333,    // 4
            root * 1.5,      // 5
            root * 1.777,    // b7
            root * 2.0,      // Octave up
            root * 2.4,      // b3 up
        ];

        // Melodic Random Walk
        let mut rng = rand::rng();
        let r = rng.random_range(0..10);
        if r < 3 && self.current_note_index > 0 {
            self.current_note_index -= 1;
        } else if r > 6 && self.current_note_index < scale.len() - 1 {
            self.current_note_index += 1;
        }
        
        // Safety clamp
        if self.current_note_index >= scale.len() {
            self.current_note_index = scale.len() - 1;
        }
        
        let frequency = scale[self.current_note_index];
        
        // Advance state
        self.current_time_in_cycle += duration;
        self.global_time += duration; // Advance global time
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

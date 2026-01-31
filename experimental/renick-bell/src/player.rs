use crate::density::DensityMap;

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
}

impl Player {
    pub fn new(id: usize, density_map: DensityMap) -> Self {
        // Calculate cycle duration from base pattern (level 0)
        let cycle_duration = density_map
            .get_pattern(0)
            .map(|p| p.iter().sum())
            .unwrap_or(0.0);

        Self {
            id,
            density_map,
            current_density: 0,
            current_step: 0,
            current_time_in_cycle: 0.0,
            cycle_duration,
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
                    // Note: We might be "mid-note" here. 
                    // For a strict scheduler, we'd handle the remainder.
                    // For this abstract simulation, pointing to the start of the "next" logical note 
                    // covering this time is a reasonable approximation, or we point to the note that *contains* this time.
                    // If we set current_step = i, the next call to next_event will play pattern[i].
                    // But we are at `current_time_in_cycle`.
                    // Ideally, we shouldn't change the currently *playing* note's duration mid-air, 
                    // but the next event should respect the new grid.
                    
                    // Simple approach: Set step to the one that *contains* current time,
                    // but since next_event() is usually called *after* a wait is done,
                    // we are technically at the beginning of a note.
                    // If we change density asynchronously, we might want to wait until the next event triggers to switch.
                    return;
                }
            }
            // If we fall through (shouldn't happen due to float precision if cycle_duration is correct), wrap
            self.current_step = 0;
            self.current_time_in_cycle = 0.0;
        }
    }

    /// Returns the duration to wait until the next event.
    /// Advances the internal state.
    pub fn next_event(&mut self) -> Option<f64> {
        let pattern = self.density_map.get_pattern(self.current_density)?;
        
        if self.current_step >= pattern.len() {
            self.current_step = 0;
            // Loop adjustment if time drifted (simple reset for now)
            self.current_time_in_cycle = 0.0;
        }
        
        let duration = pattern[self.current_step];
        
        // Advance state
        self.current_time_in_cycle += duration;
        self.current_step += 1;
        
        // Handle wrap-around of time for precision stability over long runs
        if self.current_time_in_cycle >= self.cycle_duration {
             self.current_time_in_cycle -= self.cycle_duration;
             // current_step is already incremented, logic at top of function handles index wrapping
        }
        
        Some(duration)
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

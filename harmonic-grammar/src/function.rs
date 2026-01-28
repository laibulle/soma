//! Harmonic Function Definitions
//!
//! Defines the functional categories in Rohrmeier's grammar:
//! - Tonic (T): Stable, resolution function
//! - Dominant (D): Tension, leading to tonic
//! - Subdominant (S): Pre-dominant, preparation function
//! - Tonic Preparation (TP): Extended tonic region
//! - Dominant Preparation (DP): Extended dominant region

use serde::{Deserialize, Serialize};

/// Primary harmonic functions in tonal music
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HarmonicFunction {
    /// Tonic - Stable, home function (I)
    Tonic,
    /// Dominant - Tension function (V, VII)
    Dominant,
    /// Subdominant - Pre-dominant function (IV, II)
    Subdominant,
    /// Tonic Preparation - Extended tonic region
    TonicPreparation,
    /// Dominant Preparation - Extended dominant region (e.g., II-V)
    DominantPreparation,
}

/// Functional categories that group related harmonic functions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FunctionalCategory {
    /// Tonic region (stability)
    TonicRegion,
    /// Dominant region (tension)
    DominantRegion,
    /// Subdominant region (preparation)
    SubdominantRegion,
}

impl HarmonicFunction {
    /// Returns the functional category for this harmonic function
    pub fn category(&self) -> FunctionalCategory {
        match self {
            HarmonicFunction::Tonic | HarmonicFunction::TonicPreparation => {
                FunctionalCategory::TonicRegion
            }
            HarmonicFunction::Dominant | HarmonicFunction::DominantPreparation => {
                FunctionalCategory::DominantRegion
            }
            HarmonicFunction::Subdominant => FunctionalCategory::SubdominantRegion,
        }
    }

    /// Returns whether this function can resolve to the target function
    pub fn can_resolve_to(&self, target: &HarmonicFunction) -> bool {
        match (self, target) {
            // Dominant resolves to Tonic (V -> I)
            (HarmonicFunction::Dominant, HarmonicFunction::Tonic) => true,
            // Subdominant can go to Dominant or Tonic (IV -> V or IV -> I)
            (HarmonicFunction::Subdominant, HarmonicFunction::Dominant) => true,
            (HarmonicFunction::Subdominant, HarmonicFunction::Tonic) => true,
            // Tonic can go anywhere (restart phrase)
            (HarmonicFunction::Tonic, _) => true,
            // Preparations resolve to their main functions
            (HarmonicFunction::TonicPreparation, HarmonicFunction::Tonic) => true,
            (HarmonicFunction::DominantPreparation, HarmonicFunction::Dominant) => true,
            // Subdominant can lead to dominant preparation (IV -> II)
            (HarmonicFunction::Subdominant, HarmonicFunction::DominantPreparation) => true,
            // Any function can move within its region
            (a, b) if a.category() == b.category() => true,
            _ => false,
        }
    }

    /// Returns the typical scale degrees for this harmonic function
    pub fn scale_degrees(&self) -> Vec<i32> {
        match self {
            HarmonicFunction::Tonic => vec![1, 3, 6],           // I, III, VI
            HarmonicFunction::Dominant => vec![5, 7],           // V, VII
            HarmonicFunction::Subdominant => vec![2, 4],        // II, IV
            HarmonicFunction::TonicPreparation => vec![3, 6],   // III, VI
            HarmonicFunction::DominantPreparation => vec![2, 7], // II, VII
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_function_resolution() {
        assert!(HarmonicFunction::Dominant.can_resolve_to(&HarmonicFunction::Tonic));
        assert!(HarmonicFunction::Subdominant.can_resolve_to(&HarmonicFunction::Dominant));
        // Tonic can go anywhere (it restarts the phrase)
        assert!(HarmonicFunction::Tonic.can_resolve_to(&HarmonicFunction::Subdominant));
    }

    #[test]
    fn test_functional_categories() {
        assert_eq!(
            HarmonicFunction::Tonic.category(),
            FunctionalCategory::TonicRegion
        );
        assert_eq!(
            HarmonicFunction::Dominant.category(),
            FunctionalCategory::DominantRegion
        );
    }
}

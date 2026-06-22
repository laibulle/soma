//! Harmonic Grammar Library
//!
//! Implementation of Martin Rohrmeier's hierarchical generative grammar for tonal harmony.
//! This library models chord progressions using formal grammar rules that capture the
//! hierarchical structure of tonal music.
//!
//! # References
//! - Rohrmeier, M. (2011). "Towards a generative syntax of tonal harmony"
//! - Rohrmeier, M. & Koelsch, S. (2012). "Predictive information processing in music cognition"

pub mod chord;
pub mod function;
pub mod generator;
pub mod grammar;
pub mod progression;

pub use chord::{Chord, ChordQuality, Pitch, PitchClass};
pub use function::{FunctionalCategory, HarmonicFunction};
pub use generator::{GeneratorConfig, ProgressionGenerator};
pub use grammar::{GrammarRule, HierarchyLevel, PhraseNode};
pub use progression::Progression;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_progression() {
        let mut generator = ProgressionGenerator::new(42);
        let progression = generator.generate(8, PitchClass::C);
        assert_eq!(progression.len(), 8);
        assert!(progression.validate());
    }
}

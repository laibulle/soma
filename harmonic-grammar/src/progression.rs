//! Chord Progression
//!
//! Represents sequences of chords and provides validation methods.

use crate::chord::{Chord, PitchClass};
use crate::function::HarmonicFunction;
use serde::{Deserialize, Serialize};

/// A sequence of chords forming a harmonic progression
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Progression {
    pub chords: Vec<Chord>,
    pub tonic: PitchClass,
}

impl Progression {
    /// Creates a new progression
    pub fn new(chords: Vec<Chord>, tonic: PitchClass) -> Self {
        Progression { chords, tonic }
    }

    /// Returns the length of the progression
    pub fn len(&self) -> usize {
        self.chords.len()
    }

    /// Returns whether the progression is empty
    pub fn is_empty(&self) -> bool {
        self.chords.is_empty()
    }

    /// Validates the progression according to grammar rules
    pub fn validate(&self) -> bool {
        if self.chords.is_empty() {
            return false;
        }

        // Check that first chord is tonic
        if self.chords[0].function != HarmonicFunction::Tonic {
            return false;
        }

        // Check that last chord is tonic (cadence)
        if self.chords[self.chords.len() - 1].function != HarmonicFunction::Tonic {
            return false;
        }

        // Check that each transition is valid
        for i in 0..self.chords.len() - 1 {
            let current = &self.chords[i];
            let next = &self.chords[i + 1];

            if !current.function.can_resolve_to(&next.function) {
                return false;
            }
        }

        true
    }

    /// Returns the harmonic rhythm (function changes)
    pub fn harmonic_rhythm(&self) -> Vec<(usize, HarmonicFunction)> {
        let mut rhythm = Vec::new();
        if self.chords.is_empty() {
            return rhythm;
        }

        let mut current_function = self.chords[0].function;
        rhythm.push((0, current_function));

        for (i, chord) in self.chords.iter().enumerate().skip(1) {
            if chord.function != current_function {
                current_function = chord.function;
                rhythm.push((i, current_function));
            }
        }

        rhythm
    }

    /// Returns all chords as frequency arrays (4-voice chords)
    pub fn as_frequency_arrays(&self, octave: i32) -> Vec<Vec<f32>> {
        self.chords
            .iter()
            .map(|chord| {
                let mut freqs = chord.frequencies(octave);
                // Ensure 4 voices by padding or truncating
                freqs.resize(4, freqs[0]); // Pad with root if needed
                freqs
            })
            .collect()
    }

    /// Converts to SOMA-compatible format (Vec<[f32; 4]>)
    pub fn to_soma_format(&self, octave: i32) -> Vec<[f32; 4]> {
        self.as_frequency_arrays(octave)
            .iter()
            .map(|freqs| {
                let mut arr = [freqs[0]; 4];
                for (i, &f) in freqs.iter().enumerate().take(4) {
                    arr[i] = f;
                }
                arr
            })
            .collect()
    }

    /// Returns a textual representation of the progression
    pub fn to_string(&self) -> String {
        self.chords
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join(" - ")
    }

    /// Analyzes the progression and returns statistics
    pub fn analyze(&self) -> ProgressionAnalysis {
        let mut analysis = ProgressionAnalysis::default();
        analysis.length = self.chords.len();

        // Count function usage
        for chord in &self.chords {
            match chord.function {
                HarmonicFunction::Tonic => analysis.tonic_count += 1,
                HarmonicFunction::Dominant => analysis.dominant_count += 1,
                HarmonicFunction::Subdominant => analysis.subdominant_count += 1,
                _ => analysis.other_count += 1,
            }
        }

        // Find cadences (D -> T transitions)
        for i in 0..self.chords.len() - 1 {
            if self.chords[i].function == HarmonicFunction::Dominant
                && self.chords[i + 1].function == HarmonicFunction::Tonic
            {
                analysis.cadence_count += 1;
            }
        }

        analysis.harmonic_rhythm = self.harmonic_rhythm();
        analysis.is_valid = self.validate();

        analysis
    }
}

/// Analysis results for a progression
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct ProgressionAnalysis {
    pub length: usize,
    pub tonic_count: usize,
    pub dominant_count: usize,
    pub subdominant_count: usize,
    pub other_count: usize,
    pub cadence_count: usize,
    pub harmonic_rhythm: Vec<(usize, HarmonicFunction)>,
    pub is_valid: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chord::ChordQuality;

    #[test]
    fn test_progression_validation() {
        let chords = vec![
            Chord::new(PitchClass::C, ChordQuality::Major, HarmonicFunction::Tonic),
            Chord::new(
                PitchClass::F,
                ChordQuality::Major,
                HarmonicFunction::Subdominant,
            ),
            Chord::new(
                PitchClass::G,
                ChordQuality::Major,
                HarmonicFunction::Dominant,
            ),
            Chord::new(PitchClass::C, ChordQuality::Major, HarmonicFunction::Tonic),
        ];

        let progression = Progression::new(chords, PitchClass::C);
        assert!(progression.validate());
    }

    #[test]
    fn test_harmonic_rhythm() {
        let chords = vec![
            Chord::new(PitchClass::C, ChordQuality::Major, HarmonicFunction::Tonic),
            Chord::new(PitchClass::C, ChordQuality::Major, HarmonicFunction::Tonic),
            Chord::new(
                PitchClass::G,
                ChordQuality::Major,
                HarmonicFunction::Dominant,
            ),
            Chord::new(PitchClass::C, ChordQuality::Major, HarmonicFunction::Tonic),
        ];

        let progression = Progression::new(chords, PitchClass::C);
        let rhythm = progression.harmonic_rhythm();

        assert_eq!(rhythm.len(), 3); // T, D, T
        assert_eq!(rhythm[0], (0, HarmonicFunction::Tonic));
        assert_eq!(rhythm[1], (2, HarmonicFunction::Dominant));
        assert_eq!(rhythm[2], (3, HarmonicFunction::Tonic));
    }
}

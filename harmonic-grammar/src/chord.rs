//! Chord Representation
//!
//! Defines pitch classes, chord qualities, and chord structures.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Pitch class in 12-tone equal temperament
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PitchClass {
    C = 0,
    Db = 1,
    D = 2,
    Eb = 3,
    E = 4,
    F = 5,
    Gb = 6,
    G = 7,
    Ab = 8,
    A = 9,
    Bb = 10,
    B = 11,
}

impl PitchClass {
    /// Returns all pitch classes
    pub fn all() -> [PitchClass; 12] {
        [
            PitchClass::C,
            PitchClass::Db,
            PitchClass::D,
            PitchClass::Eb,
            PitchClass::E,
            PitchClass::F,
            PitchClass::Gb,
            PitchClass::G,
            PitchClass::Ab,
            PitchClass::A,
            PitchClass::Bb,
            PitchClass::B,
        ]
    }

    /// Transposes the pitch class by semitones
    pub fn transpose(&self, semitones: i32) -> PitchClass {
        let current = *self as i32;
        let new_pitch = (current + semitones).rem_euclid(12);
        PitchClass::from_semitone(new_pitch)
    }

    /// Creates a pitch class from a semitone value (0-11)
    pub fn from_semitone(semitone: i32) -> PitchClass {
        match semitone.rem_euclid(12) {
            0 => PitchClass::C,
            1 => PitchClass::Db,
            2 => PitchClass::D,
            3 => PitchClass::Eb,
            4 => PitchClass::E,
            5 => PitchClass::F,
            6 => PitchClass::Gb,
            7 => PitchClass::G,
            8 => PitchClass::Ab,
            9 => PitchClass::A,
            10 => PitchClass::Bb,
            11 => PitchClass::B,
            _ => unreachable!(),
        }
    }

    /// Returns the scale degree relative to a tonic (1-7)
    pub fn scale_degree_in_key(&self, tonic: PitchClass) -> i32 {
        let interval = (*self as i32 - tonic as i32).rem_euclid(12);
        match interval {
            0 => 1,  // Tonic
            2 => 2,  // Supertonic
            4 => 3,  // Mediant
            5 => 4,  // Subdominant
            7 => 5,  // Dominant
            9 => 6,  // Submediant
            11 => 7, // Leading tone
            _ => 0,  // Chromatic (not in major scale)
        }
    }
}

impl fmt::Display for PitchClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            PitchClass::C => "C",
            PitchClass::Db => "Db",
            PitchClass::D => "D",
            PitchClass::Eb => "Eb",
            PitchClass::E => "E",
            PitchClass::F => "F",
            PitchClass::Gb => "Gb",
            PitchClass::G => "G",
            PitchClass::Ab => "Ab",
            PitchClass::A => "A",
            PitchClass::Bb => "Bb",
            PitchClass::B => "B",
        };
        write!(f, "{}", name)
    }
}

/// Pitch with octave information
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pitch {
    pub pitch_class: PitchClass,
    pub octave: i32,
}

impl Pitch {
    /// Creates a new pitch
    pub fn new(pitch_class: PitchClass, octave: i32) -> Self {
        Pitch {
            pitch_class,
            octave,
        }
    }

    /// Returns the MIDI note number
    pub fn midi_note(&self) -> i32 {
        (self.octave + 1) * 12 + self.pitch_class as i32
    }

    /// Returns the frequency in Hz (A4 = 440 Hz)
    pub fn frequency(&self) -> f32 {
        440.0 * 2f32.powf((self.midi_note() - 69) as f32 / 12.0)
    }
}

/// Chord quality (triad or seventh chord types)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChordQuality {
    Major,
    Minor,
    Diminished,
    Augmented,
    MajorSeventh,
    MinorSeventh,
    DominantSeventh,
    HalfDiminishedSeventh,
    DiminishedSeventh,
}

impl ChordQuality {
    /// Returns the intervals (in semitones) from the root for this chord quality
    pub fn intervals(&self) -> Vec<i32> {
        match self {
            ChordQuality::Major => vec![0, 4, 7],
            ChordQuality::Minor => vec![0, 3, 7],
            ChordQuality::Diminished => vec![0, 3, 6],
            ChordQuality::Augmented => vec![0, 4, 8],
            ChordQuality::MajorSeventh => vec![0, 4, 7, 11],
            ChordQuality::MinorSeventh => vec![0, 3, 7, 10],
            ChordQuality::DominantSeventh => vec![0, 4, 7, 10],
            ChordQuality::HalfDiminishedSeventh => vec![0, 3, 6, 10],
            ChordQuality::DiminishedSeventh => vec![0, 3, 6, 9],
        }
    }
}

impl fmt::Display for ChordQuality {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            ChordQuality::Major => "",
            ChordQuality::Minor => "m",
            ChordQuality::Diminished => "dim",
            ChordQuality::Augmented => "aug",
            ChordQuality::MajorSeventh => "maj7",
            ChordQuality::MinorSeventh => "m7",
            ChordQuality::DominantSeventh => "7",
            ChordQuality::HalfDiminishedSeventh => "m7b5",
            ChordQuality::DiminishedSeventh => "dim7",
        };
        write!(f, "{}", name)
    }
}

/// A chord with root, quality, and function
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chord {
    pub root: PitchClass,
    pub quality: ChordQuality,
    pub function: crate::function::HarmonicFunction,
}

impl Chord {
    /// Creates a new chord
    pub fn new(
        root: PitchClass,
        quality: ChordQuality,
        function: crate::function::HarmonicFunction,
    ) -> Self {
        Chord {
            root,
            quality,
            function,
        }
    }

    /// Returns the pitches in this chord (without octave information)
    pub fn pitch_classes(&self) -> Vec<PitchClass> {
        self.quality
            .intervals()
            .iter()
            .map(|&interval| self.root.transpose(interval))
            .collect()
    }

    /// Returns the chord tones as frequencies in a given octave
    pub fn frequencies(&self, octave: i32) -> Vec<f32> {
        self.pitch_classes()
            .iter()
            .enumerate()
            .map(|(i, &pc)| {
                let pitch_octave = if pc < self.root && i > 0 {
                    octave + 1 // Voice leading: put upper notes in next octave
                } else {
                    octave
                };
                Pitch::new(pc, pitch_octave).frequency()
            })
            .collect()
    }

    /// Returns the scale degree of the root in the given key
    pub fn scale_degree(&self, tonic: PitchClass) -> i32 {
        self.root.scale_degree_in_key(tonic)
    }
}

impl fmt::Display for Chord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.root, self.quality)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pitch_class_transpose() {
        assert_eq!(PitchClass::C.transpose(7), PitchClass::G);
        assert_eq!(PitchClass::A.transpose(3), PitchClass::C);
        assert_eq!(PitchClass::G.transpose(-2), PitchClass::F);
    }

    #[test]
    fn test_chord_pitch_classes() {
        let c_major = Chord::new(
            PitchClass::C,
            ChordQuality::Major,
            crate::function::HarmonicFunction::Tonic,
        );
        let pitches = c_major.pitch_classes();
        assert_eq!(pitches, vec![PitchClass::C, PitchClass::E, PitchClass::G]);
    }

    #[test]
    fn test_pitch_frequency() {
        let a4 = Pitch::new(PitchClass::A, 4);
        assert!((a4.frequency() - 440.0).abs() < 0.01);
    }
}

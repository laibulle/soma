//! Progression Generator
//!
//! Generates chord progressions using Rohrmeier's hierarchical grammar.

use crate::chord::{Chord, ChordQuality, PitchClass};
use crate::function::HarmonicFunction;
use crate::grammar::{GrammarRule, HierarchyLevel, PhraseNode};
use crate::progression::Progression;
use rand::{rngs::StdRng, Rng, SeedableRng};

/// Configuration for progression generation
#[derive(Debug, Clone)]
pub struct GeneratorConfig {
    /// Maximum depth of hierarchical expansion
    pub max_depth: usize,
    /// Probability of using prolongation rules (0.0-1.0)
    pub prolongation_probability: f32,
    /// Probability of using preparation functions (0.0-1.0)
    pub preparation_probability: f32,
    /// Prefer seventh chords over triads (0.0-1.0)
    pub seventh_probability: f32,
}

impl Default for GeneratorConfig {
    fn default() -> Self {
        GeneratorConfig {
            max_depth: 3,
            prolongation_probability: 0.3,
            preparation_probability: 0.5,
            seventh_probability: 0.6,
        }
    }
}

/// Generates chord progressions using hierarchical grammar
pub struct ProgressionGenerator {
    rng: StdRng,
    config: GeneratorConfig,
}

impl ProgressionGenerator {
    /// Creates a new generator with a seed
    pub fn new(seed: u64) -> Self {
        ProgressionGenerator {
            rng: StdRng::seed_from_u64(seed),
            config: GeneratorConfig::default(),
        }
    }

    /// Creates a new generator with custom configuration
    pub fn with_config(seed: u64, config: GeneratorConfig) -> Self {
        ProgressionGenerator {
            rng: StdRng::seed_from_u64(seed),
            config,
        }
    }

    /// Generates a progression of the specified length in the given key
    pub fn generate(&mut self, length: usize, tonic: PitchClass) -> Progression {
        // Generate the functional sequence
        let functions = self.generate_function_sequence(length);

        // Convert functions to chords
        let chords = functions
            .iter()
            .map(|&function| self.function_to_chord(function, tonic))
            .collect();

        Progression::new(chords, tonic)
    }

    /// Generates a hierarchical phrase structure
    pub fn generate_phrase_tree(&mut self, target_length: usize) -> PhraseNode {
        let root = PhraseNode::branch(HarmonicFunction::Tonic, HierarchyLevel::Phrase, Vec::new());

        self.expand_node(root, target_length, 0)
    }

    /// Recursively expands a phrase node
    fn expand_node(
        &mut self,
        mut node: PhraseNode,
        target_length: usize,
        depth: usize,
    ) -> PhraseNode {
        if depth >= self.config.max_depth || target_length <= 1 {
            return PhraseNode::leaf(node.function);
        }

        // Choose an expansion rule
        let rules = self.select_expansion_rules(node.function);
        if rules.is_empty() {
            return PhraseNode::leaf(node.function);
        }

        let rule = rules[self.rng.gen_range(0..rules.len())];
        let expanded_functions = rule.apply();

        // Distribute target length among children
        let child_length = target_length / expanded_functions.len().max(1);

        node.children = expanded_functions
            .iter()
            .map(|&func| {
                let child = PhraseNode::branch(func, rule.level(), Vec::new());
                self.expand_node(child, child_length, depth + 1)
            })
            .collect();

        node
    }

    /// Generates a flat sequence of harmonic functions
    fn generate_function_sequence(&mut self, length: usize) -> Vec<HarmonicFunction> {
        if length == 0 {
            return Vec::new();
        }

        if length == 1 {
            return vec![HarmonicFunction::Tonic];
        }

        let mut sequence = Vec::new();

        // Start with tonic
        sequence.push(HarmonicFunction::Tonic);

        // Generate middle section (leave room for final tonic)
        while sequence.len() < length - 1 {
            let last_function = *sequence.last().unwrap();
            let next_function = self.choose_next_function(last_function);
            sequence.push(next_function);
        }

        // Always end with tonic (cadence)
        sequence.push(HarmonicFunction::Tonic);

        sequence
    }

    /// Chooses the next harmonic function based on grammar rules
    fn choose_next_function(&mut self, current: HarmonicFunction) -> HarmonicFunction {
        let rules = self.select_expansion_rules(current);
        if rules.is_empty() {
            return HarmonicFunction::Tonic;
        }

        let rule = rules[self.rng.gen_range(0..rules.len())];
        let expanded = rule.apply();

        // Return the first function in the expansion
        expanded.first().copied().unwrap_or(HarmonicFunction::Tonic)
    }

    /// Selects appropriate expansion rules based on probabilities
    fn select_expansion_rules(&mut self, function: HarmonicFunction) -> Vec<GrammarRule> {
        let mut rules = GrammarRule::expansions_for(function);

        // Filter based on probabilities
        rules.retain(|rule| match rule {
            GrammarRule::TonicProlongation
            | GrammarRule::SubdominantProlongation
            | GrammarRule::DominantProlongation => {
                self.rng.gen::<f32>() < self.config.prolongation_probability
            }
            GrammarRule::DominantWithPreparation => {
                self.rng.gen::<f32>() < self.config.preparation_probability
            }
            _ => true,
        });

        if rules.is_empty() {
            // Fallback to basic rules
            rules = vec![GrammarRule::FunctionToChord(function)];
        }

        rules
    }

    /// Converts a harmonic function to a concrete chord
    fn function_to_chord(&mut self, function: HarmonicFunction, tonic: PitchClass) -> Chord {
        let scale_degrees = function.scale_degrees();
        let scale_degree = scale_degrees[self.rng.gen_range(0..scale_degrees.len())];

        // Calculate root pitch class
        let root = self.scale_degree_to_pitch(scale_degree, tonic);

        // Choose chord quality based on function and scale degree
        let quality = self.choose_chord_quality(function, scale_degree);

        Chord::new(root, quality, function)
    }

    /// Converts a scale degree to a pitch class in the given key
    fn scale_degree_to_pitch(&self, degree: i32, tonic: PitchClass) -> PitchClass {
        let intervals = [0, 2, 4, 5, 7, 9, 11]; // Major scale intervals
        let index = (degree - 1).rem_euclid(7) as usize;
        tonic.transpose(intervals[index])
    }

    /// Chooses an appropriate chord quality for the function and scale degree
    fn choose_chord_quality(
        &mut self,
        function: HarmonicFunction,
        scale_degree: i32,
    ) -> ChordQuality {
        let use_seventh = self.rng.gen::<f32>() < self.config.seventh_probability;

        match (function, scale_degree, use_seventh) {
            // Tonic chords
            (HarmonicFunction::Tonic, 1, false) => ChordQuality::Major,
            (HarmonicFunction::Tonic, 1, true) => ChordQuality::MajorSeventh,
            (HarmonicFunction::Tonic, 6, false) => ChordQuality::Minor,
            (HarmonicFunction::Tonic, 6, true) => ChordQuality::MinorSeventh,

            // Dominant chords
            (HarmonicFunction::Dominant, 5, false) => ChordQuality::Major,
            (HarmonicFunction::Dominant, 5, true) => ChordQuality::DominantSeventh,
            (HarmonicFunction::Dominant, 7, false) => ChordQuality::Diminished,
            (HarmonicFunction::Dominant, 7, true) => ChordQuality::HalfDiminishedSeventh,

            // Subdominant chords
            (HarmonicFunction::Subdominant, 4, false) => ChordQuality::Major,
            (HarmonicFunction::Subdominant, 4, true) => ChordQuality::MajorSeventh,
            (HarmonicFunction::Subdominant, 2, false) => ChordQuality::Minor,
            (HarmonicFunction::Subdominant, 2, true) => ChordQuality::MinorSeventh,

            // Dominant preparation (usually ii)
            (HarmonicFunction::DominantPreparation, 2, false) => ChordQuality::Minor,
            (HarmonicFunction::DominantPreparation, 2, true) => ChordQuality::MinorSeventh,

            // Default fallback
            _ => {
                if use_seventh {
                    ChordQuality::MajorSeventh
                } else {
                    ChordQuality::Major
                }
            }
        }
    }

    /// Generates a common progression pattern by name
    pub fn generate_pattern(&mut self, pattern: &str, tonic: PitchClass) -> Progression {
        let functions = match pattern {
            "I-IV-V-I" => vec![
                HarmonicFunction::Tonic,
                HarmonicFunction::Subdominant,
                HarmonicFunction::Dominant,
                HarmonicFunction::Tonic,
            ],
            "I-VI-IV-V" => vec![
                HarmonicFunction::Tonic,
                HarmonicFunction::Tonic, // vi acts as tonic substitute
                HarmonicFunction::Subdominant,
                HarmonicFunction::Dominant,
            ],
            "II-V-I" => vec![
                HarmonicFunction::DominantPreparation,
                HarmonicFunction::Dominant,
                HarmonicFunction::Tonic,
            ],
            "I-V-VI-IV" => vec![
                HarmonicFunction::Tonic,
                HarmonicFunction::Dominant,
                HarmonicFunction::Tonic,
                HarmonicFunction::Subdominant,
            ],
            _ => vec![
                HarmonicFunction::Tonic,
                HarmonicFunction::Subdominant,
                HarmonicFunction::Dominant,
                HarmonicFunction::Tonic,
            ],
        };

        let chords = functions
            .iter()
            .enumerate()
            .map(|(i, &function)| {
                let root = match (pattern, i) {
                    ("I-IV-V-I", 0) | ("I-IV-V-I", 3) => tonic,
                    ("I-IV-V-I", 1) => tonic.transpose(5), // IV
                    ("I-IV-V-I", 2) => tonic.transpose(7), // V
                    ("I-VI-IV-V", 0) => tonic,
                    ("I-VI-IV-V", 1) => tonic.transpose(9), // VI
                    ("I-VI-IV-V", 2) => tonic.transpose(5), // IV
                    ("I-VI-IV-V", 3) => tonic.transpose(7), // V
                    ("II-V-I", 0) => tonic.transpose(2),    // II
                    ("II-V-I", 1) => tonic.transpose(7),    // V
                    ("II-V-I", 2) => tonic,
                    ("I-V-VI-IV", 0) => tonic,
                    ("I-V-VI-IV", 1) => tonic.transpose(7), // V
                    ("I-V-VI-IV", 2) => tonic.transpose(9), // VI
                    ("I-V-VI-IV", 3) => tonic.transpose(5), // IV
                    _ => tonic,
                };
                let quality = self.choose_chord_quality(function, root.scale_degree_in_key(tonic));
                Chord::new(root, quality, function)
            })
            .collect();

        Progression::new(chords, tonic)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_progression() {
        let mut generator = ProgressionGenerator::new(42);
        let progression = generator.generate(8, PitchClass::C);

        assert_eq!(progression.len(), 8);
        assert_eq!(progression.chords[0].function, HarmonicFunction::Tonic);
        assert_eq!(
            progression.chords[progression.len() - 1].function,
            HarmonicFunction::Tonic
        );
    }

    #[test]
    fn test_generate_pattern() {
        let mut generator = ProgressionGenerator::new(42);
        let progression = generator.generate_pattern("I-IV-V-I", PitchClass::C);

        assert_eq!(progression.len(), 4);
        assert!(progression.validate());
    }

    #[test]
    fn test_phrase_tree() {
        let mut generator = ProgressionGenerator::new(42);
        let tree = generator.generate_phrase_tree(8);

        let flattened = tree.flatten();
        assert!(!flattened.is_empty());
        assert_eq!(flattened[0], HarmonicFunction::Tonic);
    }
}

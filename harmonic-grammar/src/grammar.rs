//! Grammar Rules for Tonal Harmony
//!
//! Implements Rohrmeier's hierarchical generative grammar rules.
//! The grammar defines how harmonic functions can combine and expand.

use crate::function::HarmonicFunction;
use serde::{Deserialize, Serialize};

/// Hierarchy levels in the grammar
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HierarchyLevel {
    /// Phrase level (highest)
    Phrase,
    /// Cadence level
    Cadence,
    /// Functional level
    Functional,
    /// Surface level (lowest - actual chords)
    Surface,
}

/// Grammar production rules
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GrammarRule {
    /// Phrase expands to tonic region
    /// P -> TR
    PhraseToTonic,

    /// Tonic region expands to tonic function
    /// TR -> T
    TonicRegionToTonic,

    /// Tonic region expands with departure and return
    /// TR -> T SR T
    TonicRegionWithDeparture,

    /// Subdominant region expands to subdominant function
    /// SR -> S
    SubdominantToFunction,

    /// Subdominant region expands to subdominant + dominant
    /// SR -> S DR
    SubdominantToDominant,

    /// Dominant region expands to dominant function
    /// DR -> D
    DominantToFunction,

    /// Dominant region expands with preparation
    /// DR -> DP D
    DominantWithPreparation,

    /// Tonic prolongation (repeat/embellish tonic)
    /// T -> T T
    TonicProlongation,

    /// Subdominant prolongation
    /// S -> S S
    SubdominantProlongation,

    /// Dominant prolongation
    /// D -> D D
    DominantProlongation,

    /// Surface realization (function to actual chord)
    FunctionToChord(HarmonicFunction),
}

impl GrammarRule {
    /// Returns all possible expansion rules for a given harmonic function
    pub fn expansions_for(function: HarmonicFunction) -> Vec<GrammarRule> {
        match function {
            HarmonicFunction::Tonic => vec![
                GrammarRule::TonicRegionToTonic,
                GrammarRule::TonicRegionWithDeparture,
                GrammarRule::TonicProlongation,
            ],
            HarmonicFunction::Subdominant => vec![
                GrammarRule::SubdominantToFunction,
                GrammarRule::SubdominantToDominant,
                GrammarRule::SubdominantProlongation,
            ],
            HarmonicFunction::Dominant => vec![
                GrammarRule::DominantToFunction,
                GrammarRule::DominantWithPreparation,
                GrammarRule::DominantProlongation,
            ],
            HarmonicFunction::TonicPreparation => vec![GrammarRule::FunctionToChord(function)],
            HarmonicFunction::DominantPreparation => vec![GrammarRule::FunctionToChord(function)],
        }
    }

    /// Applies the rule and returns the resulting sequence of functions
    pub fn apply(&self) -> Vec<HarmonicFunction> {
        match self {
            GrammarRule::PhraseToTonic => vec![HarmonicFunction::Tonic],
            GrammarRule::TonicRegionToTonic => vec![HarmonicFunction::Tonic],
            GrammarRule::TonicRegionWithDeparture => vec![
                HarmonicFunction::Tonic,
                HarmonicFunction::Subdominant,
                HarmonicFunction::Tonic,
            ],
            GrammarRule::SubdominantToFunction => vec![HarmonicFunction::Subdominant],
            GrammarRule::SubdominantToDominant => {
                vec![HarmonicFunction::Subdominant, HarmonicFunction::Dominant]
            }
            GrammarRule::DominantToFunction => vec![HarmonicFunction::Dominant],
            GrammarRule::DominantWithPreparation => vec![
                HarmonicFunction::DominantPreparation,
                HarmonicFunction::Dominant,
            ],
            GrammarRule::TonicProlongation => {
                vec![HarmonicFunction::Tonic, HarmonicFunction::Tonic]
            }
            GrammarRule::SubdominantProlongation => {
                vec![HarmonicFunction::Subdominant, HarmonicFunction::Subdominant]
            }
            GrammarRule::DominantProlongation => {
                vec![HarmonicFunction::Dominant, HarmonicFunction::Dominant]
            }
            GrammarRule::FunctionToChord(f) => vec![*f],
        }
    }

    /// Returns the hierarchy level of this rule
    pub fn level(&self) -> HierarchyLevel {
        match self {
            GrammarRule::PhraseToTonic => HierarchyLevel::Phrase,
            GrammarRule::TonicRegionToTonic | GrammarRule::TonicRegionWithDeparture => {
                HierarchyLevel::Cadence
            }
            GrammarRule::SubdominantToFunction
            | GrammarRule::SubdominantToDominant
            | GrammarRule::DominantToFunction
            | GrammarRule::DominantWithPreparation => HierarchyLevel::Functional,
            GrammarRule::TonicProlongation
            | GrammarRule::SubdominantProlongation
            | GrammarRule::DominantProlongation
            | GrammarRule::FunctionToChord(_) => HierarchyLevel::Surface,
        }
    }
}

/// Phrase structure tree node
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhraseNode {
    pub function: HarmonicFunction,
    pub level: HierarchyLevel,
    pub children: Vec<PhraseNode>,
}

impl PhraseNode {
    /// Creates a new leaf node
    pub fn leaf(function: HarmonicFunction) -> Self {
        PhraseNode {
            function,
            level: HierarchyLevel::Surface,
            children: Vec::new(),
        }
    }

    /// Creates a new branch node
    pub fn branch(
        function: HarmonicFunction,
        level: HierarchyLevel,
        children: Vec<PhraseNode>,
    ) -> Self {
        PhraseNode {
            function,
            level,
            children,
        }
    }

    /// Flattens the tree to a sequence of surface-level functions
    pub fn flatten(&self) -> Vec<HarmonicFunction> {
        if self.children.is_empty() {
            vec![self.function]
        } else {
            self.children
                .iter()
                .flat_map(|child| child.flatten())
                .collect()
        }
    }

    /// Returns the depth of the tree
    pub fn depth(&self) -> usize {
        if self.children.is_empty() {
            1
        } else {
            1 + self.children.iter().map(|c| c.depth()).max().unwrap_or(0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rule_application() {
        let rule = GrammarRule::SubdominantToDominant;
        let result = rule.apply();
        assert_eq!(
            result,
            vec![HarmonicFunction::Subdominant, HarmonicFunction::Dominant]
        );
    }

    #[test]
    fn test_phrase_tree_flatten() {
        let tree = PhraseNode::branch(
            HarmonicFunction::Tonic,
            HierarchyLevel::Phrase,
            vec![
                PhraseNode::leaf(HarmonicFunction::Tonic),
                PhraseNode::leaf(HarmonicFunction::Subdominant),
                PhraseNode::leaf(HarmonicFunction::Dominant),
                PhraseNode::leaf(HarmonicFunction::Tonic),
            ],
        );

        let flattened = tree.flatten();
        assert_eq!(flattened.len(), 4);
        assert_eq!(flattened[0], HarmonicFunction::Tonic);
        assert_eq!(flattened[3], HarmonicFunction::Tonic);
    }
}

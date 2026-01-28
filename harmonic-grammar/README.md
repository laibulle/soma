# Harmonic Grammar

Implementation of Martin Rohrmeier's hierarchical generative grammar for tonal harmony. This library models chord progressions using formal grammar rules that capture the hierarchical structure of tonal music.

## Overview

This library provides a computational framework for generating and analyzing tonal chord progressions based on linguistic principles. It implements:

- **Hierarchical harmonic functions** (Tonic, Dominant, Subdominant)
- **Grammar rules** for chord progression generation
- **Phrase structure trees** with multiple levels of hierarchy
- **Validation** of progressions according to tonal grammar
- **Conversion utilities** for integration with SOMA's audio engine

## Theory Background

Rohrmeier's theory proposes that tonal harmony has a hierarchical syntactic structure similar to natural language. Key concepts:

1. **Functional Categories**: Harmonic functions (T, D, S) group chords by their role in the key
2. **Hierarchical Levels**:
   - Phrase level (highest)
   - Cadence level
   - Functional level
   - Surface level (actual chords)
3. **Grammar Rules**: Production rules that expand higher-level structures into lower-level ones
4. **Prolongation**: Repetition and elaboration of harmonic functions

## Usage

### Basic Progression Generation

```rust
use harmonic_grammar::{ProgressionGenerator, PitchClass};

// Create a generator with a seed for reproducibility
let mut generator = ProgressionGenerator::new(42);

// Generate an 8-chord progression in C major
let progression = generator.generate(8, PitchClass::C);

// Validate according to grammar rules
assert!(progression.validate());

// Get progression as string
println!("Progression: {}", progression.to_string());

// Convert to SOMA-compatible frequency arrays
let frequencies = progression.to_soma_format(3); // Octave 3
```

### Named Pattern Generation

```rust
// Generate common patterns
let i_iv_v_i = generator.generate_pattern("I-IV-V-I", PitchClass::C);
let ii_v_i = generator.generate_pattern("II-V-I", PitchClass::G);
let axis = generator.generate_pattern("I-V-VI-IV", PitchClass::D);
```

### Hierarchical Phrase Trees

```rust
// Generate a hierarchical phrase structure
let tree = generator.generate_phrase_tree(8);

// Examine the tree depth
println!("Tree depth: {}", tree.depth());

// Flatten to get the chord sequence
let functions = tree.flatten();
```

### Custom Configuration

```rust
use harmonic_grammar::{ProgressionGenerator, GeneratorConfig};

let config = GeneratorConfig {
    max_depth: 4,
    prolongation_probability: 0.5,
    preparation_probability: 0.7,
    seventh_probability: 0.8,
};

let mut generator = ProgressionGenerator::with_config(42, config);
let progression = generator.generate(16, PitchClass::A);
```

### Progression Analysis

```rust
// Analyze a progression
let analysis = progression.analyze();

println!("Length: {}", analysis.length);
println!("Cadences: {}", analysis.cadence_count);
println!("Valid: {}", analysis.is_valid);
println!("Harmonic rhythm: {:?}", analysis.harmonic_rhythm);
```

### Integration with SOMA

```rust
// Convert progression to SOMA's format (Vec<[f32; 4]>)
let chord_sequence = progression.to_soma_format(3);

// Use in SOMA's scene configuration
let musical_config = MusicalConfig {
    chord_progression: chord_sequence,
    // ... other config
};
```

## API Reference

### Core Types

- `HarmonicFunction`: Enum for Tonic, Dominant, Subdominant, etc.
- `Chord`: Represents a chord with root, quality, and function
- `Progression`: A sequence of chords with validation
- `ProgressionGenerator`: Main generator using grammar rules
- `PhraseNode`: Hierarchical tree structure

### Key Methods

- `ProgressionGenerator::generate(length, tonic)`: Generate progression
- `ProgressionGenerator::generate_pattern(pattern, tonic)`: Generate named pattern
- `Progression::validate()`: Validate according to grammar rules
- `Progression::to_soma_format(octave)`: Convert to SOMA frequency arrays
- `Progression::analyze()`: Get detailed analysis

## Grammar Rules

The library implements these production rules:

```
Phrase → TonicRegion
TonicRegion → T | T SubdominantRegion T
SubdominantRegion → S | S DominantRegion
DominantRegion → D | DominantPreparation D
T → T T (prolongation)
S → S S (prolongation)
D → D D (prolongation)
```

## Examples

See `examples/` directory for complete examples:

- `basic_generation.rs`: Simple progression generation
- `integration_with_soma.rs`: Using with SOMA audio engine

## References

- Rohrmeier, M. (2011). "Towards a generative syntax of tonal harmony". Journal of Mathematics and Music, 5(1), 35-53.
- Rohrmeier, M., & Koelsch, S. (2012). "Predictive information processing in music cognition". International Journal of Psychophysiology, 83(2), 164-175.

## License

Part of the SOMA project.

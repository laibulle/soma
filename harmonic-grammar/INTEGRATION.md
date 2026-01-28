# Integration with SOMA Core

This document explains how to integrate the harmonic-grammar crate with soma-core to generate intelligent chord progressions based on Rohrmeier's theory.

## Adding to soma-core dependencies

Add `harmonic-grammar` to `core/Cargo.toml`:

```toml
[dependencies]
harmonic-grammar = { path = "../harmonic-grammar" }
```

## Usage in SOMA

### Generating Chord Progressions for Scenes

```rust
use harmonic_grammar::{ProgressionGenerator, PitchClass, GeneratorConfig};

// Create a progression generator
let mut generator = ProgressionGenerator::new(42); // Use a seed for reproducibility

// Generate a progression
let progression = generator.generate(8, PitchClass::C);

// Convert to SOMA's format (Vec<[f32; 4]>)
let chord_sequence = progression.to_soma_format(3); // Octave 3

// Use in scene configuration
let musical_config = MusicalConfig {
    chord_progression: chord_sequence,
    measures_per_chord: 4,
    bpm: 60,
    // ... other config
};
```

### Dynamic Progression Generation

```rust
// In ai_agent.rs or similar

use harmonic_grammar::{ProgressionGenerator, GeneratorConfig, PitchClass};

pub struct EnhancedAIAgent {
    session_manager: SessionManager,
    melody_agent: MelodyAgent,
    harmony_generator: ProgressionGenerator,
}

impl EnhancedAIAgent {
    pub fn new() -> Self {
        let config = GeneratorConfig {
            max_depth: 3,
            prolongation_probability: 0.4,
            preparation_probability: 0.6,
            seventh_probability: 0.7,
        };

        EnhancedAIAgent {
            session_manager: SessionManager::new(),
            melody_agent: MelodyAgent::new(),
            harmony_generator: ProgressionGenerator::with_config(
                rand::random(),
                config
            ),
        }
    }

    /// Generate a new chord progression based on current intensity
    pub fn generate_harmonic_section(&mut self, intensity: f32) -> Vec<[f32; 4]> {
        // Adjust complexity based on intensity
        let length = if intensity < 0.3 {
            4 // Simple progressions at low intensity
        } else if intensity < 0.7 {
            8 // Medium complexity
        } else {
            16 // Complex progressions at high intensity
        };

        // Choose key based on intensity (brighter keys for higher intensity)
        let key = match intensity {
            i if i < 0.3 => PitchClass::C,  // C major (neutral)
            i if i < 0.5 => PitchClass::D,  // D major (brighter)
            i if i < 0.7 => PitchClass::E,  // E major (energetic)
            _ => PitchClass::G,              // G major (very bright)
        };

        let progression = self.harmony_generator.generate(length, key);
        progression.to_soma_format(3)
    }
}
```

### Pattern-Based Generation

```rust
// Generate specific patterns for different moods

pub fn generate_calm_progression() -> Vec<[f32; 4]> {
    let mut gen = ProgressionGenerator::new(42);
    gen.generate_pattern("I-IV-V-I", PitchClass::C)
        .to_soma_format(3)
}

pub fn generate_jazz_progression() -> Vec<[f32; 4]> {
    let mut gen = ProgressionGenerator::new(42);
    gen.generate_pattern("II-V-I", PitchClass::F)
        .to_soma_format(3)
}

pub fn generate_modern_progression() -> Vec<[f32; 4]> {
    let mut gen = ProgressionGenerator::new(42);
    gen.generate_pattern("I-V-VI-IV", PitchClass::G)
        .to_soma_format(3)
}
```

### Analysis and Validation

```rust
// Validate generated progressions
pub fn validate_and_analyze(progression: &harmonic_grammar::Progression) {
    let analysis = progression.analyze();

    println!("Progression: {}", progression.to_string());
    println!("Valid: {}", analysis.is_valid);
    println!("Cadences: {}", analysis.cadence_count);
    println!("Harmonic rhythm changes: {}", analysis.harmonic_rhythm.len());

    // Only use if valid
    if analysis.is_valid {
        let frequencies = progression.to_soma_format(3);
        // Use frequencies in SOMA
    }
}
```

## Example: Enhanced Scene Configuration

```rust
// In scene.rs or configuration

use harmonic_grammar::{ProgressionGenerator, PitchClass};

pub fn create_intelligent_scene(intensity: f32) -> Scene {
    let mut harmony_gen = ProgressionGenerator::new(rand::random());

    // Generate chord progression
    let progression = harmony_gen.generate(8, PitchClass::C);
    let chord_sequence = progression.to_soma_format(3);

    // Use analysis to inform other parameters
    let analysis = progression.analyze();
    let has_tension = analysis.dominant_count > 0;

    Scene {
        musical: MusicalConfig {
            chord_progression: chord_sequence,
            measures_per_chord: if has_tension { 2 } else { 4 },
            bpm: 60,
        },
        melody: MelodyConfig {
            algorithm: if has_tension {
                MelodyAlgorithm::Wandering
            } else {
                MelodyAlgorithm::MotifLoop
            },
            complexity: MelodyComplexity::Medium,
            instrument: Instrument::SoftSine,
        },
        // ... other config
    }
}
```

## Benefits of Integration

1. **Music Theory Foundation**: Progressions follow established harmonic grammar rules
2. **Hierarchical Structure**: Multi-level organization mirrors natural musical phrasing
3. **Controllable Generation**: Config parameters allow fine-tuning of output
4. **Validation**: Built-in checks ensure musical coherence
5. **Analysis**: Understand generated content for adaptive behavior
6. **Reproducibility**: Seed-based generation for consistent results

## Performance Notes

- Progression generation is lightweight (microseconds for typical lengths)
- No heap allocations for simple progressions
- Suitable for real-time use in SOMA's audio thread
- Consider pre-generating progressions if needed

## Future Extensions

- Add support for modal harmony (Dorian, Phrygian, etc.)
- Implement chord voicing algorithms
- Add support for chromatic alterations and borrowed chords
- Create progression templates for different genres
- Add machine learning for style transfer

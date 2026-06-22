//! Basic progression generation example
//!
//! Demonstrates how to use the harmonic grammar library to generate
//! chord progressions and analyze them.

use harmonic_grammar::{GeneratorConfig, PitchClass, ProgressionGenerator};

fn main() {
    println!("=== Harmonic Grammar: Basic Progression Generation ===\n");

    // Create a generator with a seed
    let mut generator = ProgressionGenerator::new(42);

    // Generate progressions in different keys
    println!("1. Generating 8-chord progression in C major:");
    let c_major = generator.generate(8, PitchClass::C);
    print_progression(&c_major);

    println!("\n2. Generating 8-chord progression in D major:");
    let d_major = generator.generate(8, PitchClass::D);
    print_progression(&d_major);

    // Generate named patterns
    println!("\n3. Common progression patterns:");
    println!("\n  I-IV-V-I in G major:");
    let pattern1 = generator.generate_pattern("I-IV-V-I", PitchClass::G);
    print_progression(&pattern1);

    println!("\n  II-V-I (jazz cadence) in F major:");
    let pattern2 = generator.generate_pattern("II-V-I", PitchClass::F);
    print_progression(&pattern2);

    println!("\n  I-V-VI-IV (axis progression) in A major:");
    let pattern3 = generator.generate_pattern("I-V-VI-IV", PitchClass::A);
    print_progression(&pattern3);

    // Custom configuration
    println!("\n4. Custom generator configuration:");
    let config = GeneratorConfig {
        max_depth: 4,
        prolongation_probability: 0.6,
        preparation_probability: 0.8,
        seventh_probability: 0.9,
    };

    let mut custom_generator = ProgressionGenerator::with_config(123, config);
    let custom_prog = custom_generator.generate(12, PitchClass::E);
    print_progression(&custom_prog);

    // Hierarchical phrase tree
    println!("\n5. Hierarchical phrase structure:");
    let tree = custom_generator.generate_phrase_tree(8);
    println!("  Tree depth: {}", tree.depth());
    println!("  Flattened functions: {:?}", tree.flatten());

    // Frequency conversion for audio
    println!("\n6. SOMA-compatible frequency output:");
    let freqs = c_major.to_soma_format(3);
    println!("  First chord frequencies (Hz): {:?}", freqs[0]);
    println!(
        "  Last chord frequencies (Hz): {:?}",
        freqs[freqs.len() - 1]
    );
}

fn print_progression(progression: &harmonic_grammar::Progression) {
    println!("  Progression: {}", progression.to_string());

    let analysis = progression.analyze();
    println!("  Length: {} chords", analysis.length);
    println!("  Valid: {}", analysis.is_valid);
    println!("  Cadences (D→T): {}", analysis.cadence_count);
    println!("  Function usage:");
    println!("    Tonic: {}", analysis.tonic_count);
    println!("    Dominant: {}", analysis.dominant_count);
    println!("    Subdominant: {}", analysis.subdominant_count);
    println!("    Other: {}", analysis.other_count);

    println!("  Harmonic rhythm (function changes):");
    for (position, function) in &analysis.harmonic_rhythm {
        println!("    Position {}: {:?}", position, function);
    }
}

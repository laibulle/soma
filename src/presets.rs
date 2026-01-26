use clap::ValueEnum;

use crate::synthesis::{
    ChordProgression, CREATIVITY_CHORDS, FOCUS_CHORDS, RELAX_CHORDS, SLEEP_CHORDS,
};

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum BrainwaveMode {
    Focus,
    Relax,
    Sleep,
    Creativity,
}

pub struct Preset {
    pub name: &'static str,
    pub description: &'static str,
    pub carrier_frequency: f32,    // Base frequency in Hz
    pub beat_frequency: f32,       // Binaural beat frequency in Hz
    pub brainwave_type: &'static str,
    // New musical parameters
    pub chord_change_seconds: f32, // How often to change chords
    pub modulation_depth: f32,     // How much entrainment pulsing (0.0 - 1.0)
    pub default_music_level: f32,  // Default music/pad level
}

impl std::fmt::Display for BrainwaveMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BrainwaveMode::Focus => write!(f, "Focus"),
            BrainwaveMode::Relax => write!(f, "Relax"),
            BrainwaveMode::Sleep => write!(f, "Sleep"),
            BrainwaveMode::Creativity => write!(f, "Creativity"),
        }
    }
}

pub fn get_preset(mode: BrainwaveMode) -> Preset {
    match mode {
        BrainwaveMode::Focus => Preset {
            name: "Focus / Concentration",
            description: "Beta waves for alertness and productivity",
            carrier_frequency: 200.0,
            beat_frequency: 18.0, // Beta range (13-30 Hz) - optimal for focus
            brainwave_type: "Beta",
            chord_change_seconds: 20.0, // Slow changes, minimal distraction
            modulation_depth: 0.25,     // Subtle pulsing
            default_music_level: 0.3,   // Low music, focus on noise
        },
        BrainwaveMode::Relax => Preset {
            name: "Relaxation / Meditation",
            description: "Alpha waves for calm and relaxed awareness",
            carrier_frequency: 200.0,
            beat_frequency: 10.0, // Alpha range (8-12 Hz) - relaxed but alert
            brainwave_type: "Alpha",
            chord_change_seconds: 12.0, // Medium pace
            modulation_depth: 0.3,      // Moderate pulsing
            default_music_level: 0.5,   // Balanced music
        },
        BrainwaveMode::Sleep => Preset {
            name: "Deep Sleep",
            description: "Delta waves for deep restorative sleep",
            carrier_frequency: 150.0,
            beat_frequency: 2.5, // Delta range (0.5-4 Hz) - deep sleep
            brainwave_type: "Delta",
            chord_change_seconds: 30.0, // Very slow, sparse
            modulation_depth: 0.15,     // Very subtle
            default_music_level: 0.2,   // Minimal music, mostly atmosphere
        },
        BrainwaveMode::Creativity => Preset {
            name: "Creative Flow",
            description: "Theta waves for creative thinking and meditation",
            carrier_frequency: 180.0,
            beat_frequency: 6.0, // Theta range (4-7 Hz) - creativity and intuition
            brainwave_type: "Theta",
            chord_change_seconds: 8.0, // More active harmonic movement
            modulation_depth: 0.35,    // Noticeable pulsing
            default_music_level: 0.6,  // Rich harmonic content
        },
    }
}

/// Get the chord progression for a given mode
pub fn get_chord_progression(mode: BrainwaveMode) -> ChordProgression {
    let preset = get_preset(mode);

    match mode {
        BrainwaveMode::Focus => ChordProgression::new(FOCUS_CHORDS, preset.chord_change_seconds),
        BrainwaveMode::Relax => ChordProgression::new(RELAX_CHORDS, preset.chord_change_seconds),
        BrainwaveMode::Sleep => ChordProgression::new(SLEEP_CHORDS, preset.chord_change_seconds),
        BrainwaveMode::Creativity => {
            ChordProgression::new(CREATIVITY_CHORDS, preset.chord_change_seconds)
        }
    }
}

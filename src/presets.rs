use clap::ValueEnum;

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
    pub carrier_frequency: f32,  // Base frequency in Hz
    pub beat_frequency: f32,      // Binaural beat frequency in Hz
    pub brainwave_type: &'static str,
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
            beat_frequency: 18.0,  // Beta range (13-30 Hz) - optimal for focus
            brainwave_type: "Beta",
        },
        BrainwaveMode::Relax => Preset {
            name: "Relaxation / Meditation",
            description: "Alpha waves for calm and relaxed awareness",
            carrier_frequency: 200.0,
            beat_frequency: 10.0,  // Alpha range (8-12 Hz) - relaxed but alert
            brainwave_type: "Alpha",
        },
        BrainwaveMode::Sleep => Preset {
            name: "Deep Sleep",
            description: "Delta waves for deep restorative sleep",
            carrier_frequency: 150.0,
            beat_frequency: 2.5,   // Delta range (0.5-4 Hz) - deep sleep
            brainwave_type: "Delta",
        },
        BrainwaveMode::Creativity => Preset {
            name: "Creative Flow",
            description: "Theta waves for creative thinking and meditation",
            carrier_frequency: 180.0,
            beat_frequency: 6.0,   // Theta range (4-7 Hz) - creativity and intuition
            brainwave_type: "Theta",
        },
    }
}

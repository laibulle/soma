use serde::{Deserialize, Serialize, Deserializer};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scene {
    pub id: String,
    pub name: String,
    pub description: String,
    pub tags: Vec<String>,
    pub entrainment: EntrainmentConfig,
    pub atmosphere: AtmosphereConfig,
    pub musical: MusicalConfig,
    pub sparkle: SparkleConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntrainmentConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub carrier_hz: f64,
    pub beat_hz: f64,
    pub wave_type: BrainwaveType,
    pub modulation_depth: f64,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BrainwaveType {
    Delta,
    Theta,
    Alpha,
    Beta,
    Gamma,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AtmosphereConfig {
    pub enabled: bool,
    #[serde(rename = "type")]
    pub noise_type: NoiseType,
    pub filters: Vec<FilterConfig>,
    /// Optional path to an audio file (mp3) to loop as atmosphere.
    /// If provided, this takes precedence over the generated noise.
    pub file: Option<String>,
    /// Volume level for the atmosphere (0.0 to 1.0)
    #[serde(default = "default_atmosphere_level")]
    pub level: f64,
}

fn default_atmosphere_level() -> f64 {
    0.5
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NoiseType {
    Pink,
    White,
    Brown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterConfig {
    #[serde(rename = "type")]
    pub filter_type: String, // e.g., "lowpass"
    pub freq: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MusicalConfig {
    pub enabled: bool,
    pub base_level: f64,
    pub chord_interval_sec: f64,
    #[serde(deserialize_with = "deserialize_chord_progression")]
    pub progression: Vec<[f32; 4]>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SparkleConfig {
    pub enabled: bool,
    #[serde(deserialize_with = "deserialize_notes")]
    pub scale: Vec<f32>,
    pub interval_range: (f64, f64),
}

// --- Deserialization Helpers ---

fn parse_note_or_freq(s: &str) -> Result<f32, String> {
    // Try parsing as float first
    if let Ok(freq) = s.parse::<f32>() {
        return Ok(freq);
    }

    // Parse as note name (e.g., "C4", "F#3", "Bb2")
    let s = s.trim();
    if s.len() < 2 {
        return Err(format!("Invalid note format: {}", s));
    }

    let mut chars = s.chars();
    let note_char = chars.next().unwrap().to_ascii_uppercase();
    
    let mut semitone = match note_char {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return Err(format!("Invalid note name: {}", note_char)),
    };

    let mut next_char = chars.next().unwrap();
    
    // Handle Accidentals
    if next_char == '#' {
        semitone += 1;
        next_char = chars.next().ok_or("Missing octave")?;
    } else if next_char == 'b' {
        semitone -= 1;
        next_char = chars.next().ok_or("Missing octave")?;
    }

    // Parse Octave
    // Handle multi-digit octave or remaining string
    let mut octave_str = next_char.to_string();
    while let Some(c) = chars.next() {
        octave_str.push(c);
    }
    
    let octave: i32 = octave_str.parse().map_err(|_| format!("Invalid octave: {}", octave_str))?;

    let midi_note = (octave + 1) * 12 + semitone;
    let freq = 440.0 * 2.0_f32.powf((midi_note as f32 - 69.0) / 12.0);

    Ok(freq)
}

fn deserialize_notes<'de, D>(deserializer: D) -> Result<Vec<f32>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum NoteValue {
        Float(f32),
        String(String),
    }

    let values: Vec<NoteValue> = Vec::deserialize(deserializer)?;
    let mut freqs = Vec::new();

    for v in values {
        match v {
            NoteValue::Float(f) => freqs.push(f),
            NoteValue::String(s) => {
                let f = parse_note_or_freq(&s).map_err(serde::de::Error::custom)?;
                freqs.push(f);
            }
        }
    }
    Ok(freqs)
}

fn deserialize_chord_progression<'de, D>(deserializer: D) -> Result<Vec<[f32; 4]>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum ChordNote {
        Float(f32),
        String(String),
    }

    let raw_progression: Vec<Vec<ChordNote>> = Vec::deserialize(deserializer)?;
    let mut progression = Vec::new();

    for chord_raw in raw_progression {
        if chord_raw.len() != 4 {
             // For now, allow loose sizing but pad/truncate or error? 
             // Logic elsewhere expects 4. Let's error strictly or pad.
             // Given the requirements, let's try to enforce 4, or pad with 0.0 (silent) if missing, but erroring is safer.
             if chord_raw.len() < 3 {
                 return Err(serde::de::Error::custom("Chords must have at least 3 notes"));
             }
        }
        
        let mut chord_freqs = [0.0; 4];
        for (i, note) in chord_raw.iter().take(4).enumerate() {
            let f = match note {
                ChordNote::Float(val) => *val,
                ChordNote::String(s) => parse_note_or_freq(s).map_err(serde::de::Error::custom)?,
            };
            chord_freqs[i] = f;
        }
        // If only 3 notes provided, duplicate root octave for 4th
        if chord_raw.len() == 3 {
             chord_freqs[3] = chord_freqs[0] * 2.0;
        }

        progression.push(chord_freqs);
    }
    Ok(progression)
}


impl Scene {
    /// Create a default scene (Focus)
    pub fn default_focus() -> Self {
        Self {
            id: "default_focus".to_string(),
            name: "Default Focus".to_string(),
            description: "Standard beta entrainment for focus.".to_string(),
            tags: vec!["focus".to_string(), "beta".to_string()],
            entrainment: EntrainmentConfig {
                enabled: true,
                carrier_hz: 200.0,
                beat_hz: 16.0,
                wave_type: BrainwaveType::Beta,
                modulation_depth: 0.25,
            },
            atmosphere: AtmosphereConfig {
                enabled: true,
                noise_type: NoiseType::Pink,
                filters: vec![FilterConfig {
                    filter_type: "lowpass".to_string(),
                    freq: 400.0,
                }],
                file: None,
                level: 0.3,
            },
            musical: MusicalConfig {
                enabled: true,
                base_level: 0.3,
                chord_interval_sec: 20.0,
                progression: vec![
                    [65.41, 82.41, 98.00, 130.81], // C Major
                    [110.00, 130.81, 164.81, 196.00], // A Minor
                ],
            },
            sparkle: SparkleConfig {
                enabled: false,
                scale: vec![],
                interval_range: (10.0, 20.0),
            },
        }
    }
    
    pub fn from_json(json: &str) -> serde_json::Result<Self> {
        serde_json::from_str(json)
    }

    #[allow(dead_code)]
    pub fn to_json(&self) -> serde_json::Result<String> {
        serde_json::to_string_pretty(self)
    }
}

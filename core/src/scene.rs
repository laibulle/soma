use serde::{Deserialize, Serialize};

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
    pub carrier_hz: f64,
    pub beat_hz: f64,
    pub wave_type: BrainwaveType,
    pub modulation_depth: f64,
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
    pub progression: Vec<[f32; 4]>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SparkleConfig {
    pub enabled: bool,
    pub scale: Vec<f32>,
    pub interval_range: (f64, f64),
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

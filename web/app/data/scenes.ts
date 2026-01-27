export interface SceneEntrainment {
  carrier_hz: number;
  beat_hz: number;
  wave_type: string;
  modulation_depth: number;
}

export interface SceneAtmosphere {
  enabled: boolean;
  type: string;
  filters: { type: string; freq: number }[];
}

export interface SceneMusical {
  enabled: boolean;
  base_level: number;
  chord_interval_sec: number;
  progression: number[][];
}

export interface SceneSparkle {
  enabled: boolean;
  scale: number[];
  interval_range: number[];
}

export interface Scene {
  id: string;
  name: string;
  description: string;
  tags: string[];
  entrainment: SceneEntrainment;
  atmosphere: SceneAtmosphere;
  musical: SceneMusical;
  sparkle: SceneSparkle;
}

export const SCENES: Scene[] = [
  {
    "id": "creativity_flow_01",
    "name": "Creative Flow",
    "description": "Theta waves (6Hz) for insight and creative visualization.",
    "tags": ["creativity", "theta", "flow", "art"],
    "entrainment": {
      "carrier_hz": 180.0,
      "beat_hz": 6.0,
      "wave_type": "Theta",
      "modulation_depth": 0.35
    },
    "atmosphere": {
      "enabled": true,
      "type": "Pink",
      "filters": [
        { "type": "lowpass", "freq": 500.0 }
      ]
    },
    "musical": {
      "enabled": true,
      "base_level": 0.6,
      "chord_interval_sec": 8.0,
      "progression": [
        [146.83, 174.61, 220.00, 261.63],
        [98.00, 123.47, 146.83, 174.61],
        [130.81, 164.81, 196.00, 246.94],
        [87.31, 110.00, 130.81, 164.81]
      ]
    },
    "sparkle": {
      "enabled": true,
      "scale": [329.63, 392.00, 440.00, 493.88, 523.25, 659.25, 783.99],
      "interval_range": [3.0, 6.0]
    }
  },
  {
    "id": "deep_focus_01",
    "name": "Deep Focus",
    "description": "Low Beta waves (14Hz) for sustained attention and concentration.",
    "tags": ["focus", "beta", "work", "study"],
    "entrainment": {
      "carrier_hz": 200.0,
      "beat_hz": 14.0,
      "wave_type": "Beta",
      "modulation_depth": 0.3
    },
    "atmosphere": {
      "enabled": true,
      "type": "Brown",
      "filters": [
        { "type": "lowpass", "freq": 400.0 }
      ]
    },
    "musical": {
      "enabled": true,
      "base_level": 0.5,
      "chord_interval_sec": 12.0,
      "progression": [
        [130.81, 196.00, 261.63, 329.63],
        [110.00, 164.81, 220.00, 277.18],
        [174.61, 261.63, 349.23, 440.00],
        [146.83, 220.00, 293.66, 369.99]
      ]
    },
    "sparkle": {
      "enabled": false,
      "scale": [],
      "interval_range": [0, 0]
    }
  },
  {
    "id": "relaxation_01",
    "name": "Deep Relaxation",
    "description": "Alpha waves (10Hz) for calm and stress reduction.",
    "tags": ["relax", "alpha", "calm", "meditation"],
    "entrainment": {
      "carrier_hz": 150.0,
      "beat_hz": 10.0,
      "wave_type": "Alpha",
      "modulation_depth": 0.4
    },
    "atmosphere": {
      "enabled": true,
      "type": "Pink",
      "filters": [
        { "type": "lowpass", "freq": 300.0 }
      ]
    },
    "musical": {
      "enabled": true,
      "base_level": 0.7,
      "chord_interval_sec": 10.0,
      "progression": [
        [196.00, 246.94, 293.66, 392.00],
        [164.81, 207.65, 246.94, 329.63],
        [174.61, 220.00, 261.63, 349.23],
        [146.83, 185.00, 220.00, 293.66]
      ]
    },
    "sparkle": {
      "enabled": true,
      "scale": [392.00, 493.88, 587.33, 783.99],
      "interval_range": [5.0, 10.0]
    }
  }
];

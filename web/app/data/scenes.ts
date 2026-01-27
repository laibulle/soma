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
  file?: string;
  level?: number;
}

export interface SceneMusical {
  enabled: boolean;
  base_level: number;
  chord_interval_sec: number;
  progression: (number | string)[][];
}

export interface SceneSparkle {
  enabled: boolean;
  scale: (number | string)[];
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

export const SCENE_FILES = [
  "focus.json",
  "relax.json",
  "creative.json",
  "sleep.json"
];

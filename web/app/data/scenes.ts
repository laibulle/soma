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

export interface SceneMelody {
  enabled: boolean;
  instrument: string;
  scale: string;
  complexity: string;
  algorithm: string;
  volume?: number;
}

export interface Scene {
  id: string;
  name: string;
  description: string;
  tags: string[];
  entrainment: SceneEntrainment;
  atmosphere: SceneAtmosphere;
  musical: SceneMusical;
  melody: SceneMelody;
}

export const SCENE_FILES = [
  "focus.json",
  "relax.json",
  "creative.json",
  "sleep.json"
];

export interface FocusPulseConfig {
  frequency_hz: number;
  depth: number;
  floor: number;
  shape: number;
  fade_in_secs: number;
}

export interface FocusTextureConfig {
  base_gain: number;
  pulse_layer_gain: number;
  percussion_gain: number;
  harmony_gain: number;
  harmony_brightness: number;
  harmony_root_hz: number;
  harmony_change_secs: number;
  harmony_crossfade_secs: number;
  low_cut_hz: number;
  high_cut_hz: number;
  pulse: FocusPulseConfig;
}

export interface Scene {
  id: string;
  name: string;
  description: string;
  tags: string[];
  config: FocusTextureConfig;
}

export const SCENES: Scene[] = [
  {
    id: "focus",
    name: "Deep Work Flow",
    description: "Strong masked 16 Hz focus texture with slow low-tension harmony.",
    tags: ["focus", "beta", "productivity", "coding"],
    config: require("../assets/ambients/focus.json"),
  },
  {
    id: "relax",
    name: "Deep Relaxation",
    description: "Gentler 10 Hz texture for calm attention.",
    tags: ["relax", "alpha", "meditation", "calm"],
    config: require("../assets/ambients/relax.json"),
  },
  {
    id: "creative",
    name: "Creative Flow",
    description: "Soft 6 Hz movement with a slightly brighter harmonic bed.",
    tags: ["creativity", "theta", "flow", "art"],
    config: require("../assets/ambients/creative.json"),
  },
  {
    id: "sleep",
    name: "Deep Sleep",
    description: "Low, slow 2.5 Hz texture with sparse harmony.",
    tags: ["sleep", "delta", "rest", "night"],
    config: require("../assets/ambients/sleep.json"),
  },
];

"use client";

import { useEffect, useState, useRef } from "react";
import type { SomaPlayer } from "soma-wasm";

const CREATIVE_SCENE = {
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
};

export default function SomaController() {
  const [isPlaying, setIsPlaying] = useState(false);
  const [isLoading, setIsLoading] = useState(false);
  const [isReady, setIsReady] = useState(false);
  const playerRef = useRef<SomaPlayer | null>(null);

  useEffect(() => {
    // Dynamically load WASM module on client side only
    const loadWasm = async () => {
      try {
        const wasm = await import("soma-wasm");
        // Initialize the WASM module
        // wasm-pack --target web generates a module where the default export is an init function
        // that must be called before any other functions.
        await wasm.default();
        
        wasm.init_panic_hook();
        playerRef.current = new wasm.SomaPlayer();
        setIsReady(true);
        console.log("Soma WASM loaded");
      } catch (err) {
        console.error("Failed to load WASM:", err);
      }
    };
    loadWasm();

    return () => {
      if (playerRef.current) {
        playerRef.current.stop();
        playerRef.current.free();
      }
    };
  }, []);

  const togglePlay = async () => {
    if (!playerRef.current) return;

    if (isPlaying) {
      playerRef.current.stop();
      setIsPlaying(false);
    } else {
      setIsLoading(true);
      try {
        // AudioContext must be resumed/created inside a user gesture
        // The cpal backend in WASM usually handles this, 
        // but sometimes we might need explicit handling. 
        // For now, let's assume cpal does its job on the `play` call.
        
        await playerRef.current.play_scene_json(JSON.stringify(CREATIVE_SCENE));
        setIsPlaying(true);
      } catch (e) {
        console.error("Playback failed:", e);
        alert("Playback failed: " + e);
      } finally {
        setIsLoading(false);
      }
    }
  };

  return (
    <div className="flex flex-col items-center gap-6 p-8 bg-slate-900 rounded-2xl shadow-xl border border-slate-700 max-w-md w-full">
      <div className="text-center">
        <h2 className="text-2xl font-bold text-slate-100 mb-2">Soma Audio Engine</h2>
        <p className="text-slate-400 text-sm">WebAssembly Real-time Synthesis</p>
      </div>

      <div className="w-full bg-slate-800 rounded-lg p-4 mb-2">
        <div className="text-xs uppercase tracking-wider text-slate-500 mb-1">Current Scene</div>
        <div className="text-lg font-medium text-emerald-400">{CREATIVE_SCENE.name}</div>
        <div className="text-sm text-slate-400">{CREATIVE_SCENE.description}</div>
      </div>

      <button
        onClick={togglePlay}
        disabled={isLoading || !isReady}
        className={`
          w-24 h-24 rounded-full flex items-center justify-center transition-all duration-300
          ${isPlaying 
            ? "bg-rose-500 hover:bg-rose-600 shadow-[0_0_30px_rgba(244,63,94,0.4)]" 
            : "bg-indigo-500 hover:bg-indigo-600 shadow-[0_0_30px_rgba(99,102,241,0.4)]"
          }
          ${isLoading || !isReady ? "opacity-50 cursor-not-allowed" : "cursor-pointer scale-100 hover:scale-105 active:scale-95"}
        `}
      >
        {isLoading ? (
          <span className="animate-spin text-2xl">↻</span>
        ) : isPlaying ? (
          <svg className="w-8 h-8 text-white fill-current" viewBox="0 0 24 24">
            <rect x="6" y="4" width="4" height="16" rx="1" />
            <rect x="14" y="4" width="4" height="16" rx="1" />
          </svg>
        ) : (
          <svg className="w-10 h-10 text-white fill-current translate-x-1" viewBox="0 0 24 24">
            <path d="M8 5v14l11-7z" />
          </svg>
        )}
      </button>

      <div className="text-xs text-slate-600 font-mono">
        {isReady ? "Engine Ready" : "Initializing Engine..."}
      </div>
    </div>
  );
}

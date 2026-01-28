"use client";

import { useEffect, useState, useRef } from "react";
import type { SomaPlayer } from "soma-wasm";
import { SCENE_FILES, Scene } from "../data/scenes";
import { Locale, translations } from "../data/translations";
import InstallPWA from "./InstallPWA";
import ScienceExplanation from "./ScienceExplanation";
import BrainWaveVisualizer from "./BrainWaveVisualizer";

export default function SomaController({ locale }: { locale: Locale }) {
  const [isPlaying, setIsPlaying] = useState(false);
  const [isLoading, setIsLoading] = useState(false);
  const [isReady, setIsReady] = useState(false);
  const [scenes, setScenes] = useState<Scene[]>([]);
  const [selectedScene, setSelectedScene] = useState<Scene | null>(null);
  const [isMenuOpen, setIsMenuOpen] = useState(false);
  const playerRef = useRef<SomaPlayer | null>(null);
  
  const t = translations[locale];

  // Load Scenes
  useEffect(() => {
    const loadScenes = async () => {
      try {
        const loadedScenes = await Promise.all(
          SCENE_FILES.map(async (file) => {
            const res = await fetch(`/ambients/${file}`);
            if (!res.ok) throw new Error(`Failed to load ${file}`);
            return await res.json() as Scene;
          })
        );
        setScenes(loadedScenes);
        if (loadedScenes.length > 0) {
          setSelectedScene(loadedScenes[0]);
        }
      } catch (err) {
        console.error("Failed to load scenes:", err);
      }
    };
    loadScenes();
  }, []);

  // Load WASM
  useEffect(() => {
    const loadWasm = async () => {
      try {
        const wasm = await import("soma-wasm");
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
        try {
          playerRef.current.stop();
          playerRef.current.free();
        } catch (e) {
          console.error("Error cleaning up WASM:", e);
        }
      }
    };
  }, []);

  const playScene = async (scene: Scene) => {
    if (!playerRef.current) return;
    
    setIsLoading(true);
    try {
      if (isPlaying) {
        playerRef.current.stop();
      }
      
      let atmosphereData: Uint8Array | undefined = undefined;

      if (scene.atmosphere && scene.atmosphere.enabled && scene.atmosphere.file) {
           try {
               const path = scene.atmosphere.file.startsWith('/') 
                   ? scene.atmosphere.file 
                   : `/${scene.atmosphere.file}`;
                   
               const res = await fetch(path);
               if (res.ok) {
                   const buffer = await res.arrayBuffer();
                   atmosphereData = new Uint8Array(buffer);
               }
           } catch (err) {
               console.warn("Error fetching atmosphere:", err);
           }
      }

      await playerRef.current.play_scene_json(JSON.stringify(scene), atmosphereData);
      setIsPlaying(true);
    } catch (e) {
      console.error("Playback failed:", e);
      alert("Playback failed: " + e);
      setIsPlaying(false);
    } finally {
      setIsLoading(false);
    }
  };

  const stopScene = () => {
    if (!playerRef.current) return;
    playerRef.current.stop();
    setIsPlaying(false);
  };

  const handleTogglePlay = () => {
    if (isPlaying) {
      stopScene();
    } else {
      if (selectedScene) playScene(selectedScene);
    }
  };

  const handleSceneSelect = (scene: Scene) => {
    setSelectedScene(scene);
    setIsMenuOpen(false);
    if (isPlaying) {
      playScene(scene);
    }
  };

  if (!selectedScene) {
    return (
      <div className="flex items-center justify-center w-full h-64 text-slate-400">
        {t.loadingScenes}
      </div>
    );
  }

  return (
    <div className="flex flex-col md:flex-row gap-8 w-full max-w-4xl relative">
      
      <InstallPWA locale={locale} />

      {/* Mobile Menu Toggle */}
      <div className="md:hidden flex justify-end mb-4">
        <button 
          onClick={() => setIsMenuOpen(!isMenuOpen)}
          className="flex items-center gap-2 px-4 py-2 bg-slate-900 border border-slate-800 rounded-lg text-slate-300 hover:text-white transition-colors"
        >
          <svg className={`w-5 h-5 transition-transform ${isMenuOpen ? "rotate-180" : ""}`} fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 6h16M4 12h16m-7 6h7" />
          </svg>
          {isMenuOpen ? t.closeMenu : t.changeScene}
        </button>
      </div>

      {/* Scene Selector */}
      <div className={`
        ${isMenuOpen ? "fixed inset-0 z-50 bg-slate-950/95 p-6 overflow-y-auto" : "hidden"}
        md:flex md:relative md:inset-auto md:z-auto md:bg-transparent md:p-0 md:overflow-visible
        flex-1 flex flex-col gap-4
      `}>
        <div className="flex items-center justify-between md:mb-0 mb-4">
          <h3 className="text-xl font-semibold text-slate-200 px-2">{t.scenesTitle}</h3>
          <button 
            onClick={() => setIsMenuOpen(false)}
            className="md:hidden p-2 text-slate-400 hover:text-white"
          >
            <svg className="w-6 h-6" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
            </svg>
          </button>
        </div>

        <div className="grid gap-3">
          {scenes.map((scene) => (
            <button
              key={scene.id}
              onClick={() => handleSceneSelect(scene)}
              className={`
                group relative flex flex-col items-start p-4 rounded-xl border text-left transition-all duration-200
                ${selectedScene.id === scene.id 
                  ? "bg-slate-800 border-indigo-500/50 ring-1 ring-indigo-500/50 shadow-lg shadow-indigo-900/20" 
                  : "bg-slate-900/50 border-slate-800 hover:bg-slate-800 hover:border-slate-700"
                }
              `}
            >
              <div className="flex items-center justify-between w-full mb-1">
                <span className={`font-medium ${selectedScene.id === scene.id ? "text-indigo-400" : "text-slate-300 group-hover:text-slate-200"}`}>
                  {scene.name}
                </span>
                {isPlaying && selectedScene.id === scene.id && (
                  <div className="flex gap-0.5 items-end h-3">
                    <span className="w-0.5 h-full bg-indigo-500 animate-[music-bar_0.5s_ease-in-out_infinite]" />
                    <span className="w-0.5 h-2/3 bg-indigo-500 animate-[music-bar_0.6s_ease-in-out_infinite_0.1s]" />
                    <span className="w-0.5 h-1/2 bg-indigo-500 animate-[music-bar_0.4s_ease-in-out_infinite_0.2s]" />
                  </div>
                )}
              </div>
              <p className="text-sm text-slate-500 line-clamp-2">{scene.description}</p>
              
              <div className="flex flex-wrap gap-2 mt-3">
                {scene.tags.map(tag => (
                  <span key={tag} className="text-[10px] uppercase tracking-wider px-2 py-0.5 rounded-full bg-slate-950 text-slate-500">
                    {tag}
                  </span>
                ))}
              </div>
            </button>
          ))}
        </div>
      </div>

      {/* Player Control */}
      <div className="flex-1 order-first md:order-last">
        <div className="sticky top-8 flex flex-col items-center gap-6 p-8 bg-slate-900/90 backdrop-blur-sm rounded-2xl shadow-xl border border-slate-800/50 relative">
          
          <div className="absolute top-4 right-4">
            <ScienceExplanation locale={locale} iconOnly={true} />
          </div>

          <div className="text-center space-y-1">
            <h2 className="text-2xl font-bold text-slate-100">{t.engineName}</h2>
                        <p className="text-slate-500 text-xs tracking-widest uppercase">{t.engineType}</p>
                      </div>
            
                      <div className="w-full aspect-square max-w-[200px] relative flex items-center justify-center">
                                    <div className="absolute inset-0 flex items-center justify-center pointer-events-none">
                                      <BrainWaveVisualizer isPlaying={isPlaying} />
                                    </div>
                                    
                                    {/* Pulsing Outer Ring */}
                                    <div className={`
                                      absolute inset-0 rounded-full border border-indigo-500/20 transition-all duration-1000
                                      ${isPlaying ? "scale-110 opacity-100 animate-pulse-slow" : "scale-100 opacity-0"}
                                    `} />
                                    
                                    <button
                        
              onClick={handleTogglePlay}
              disabled={isLoading || !isReady}
              className={`
                relative z-10 w-24 h-24 rounded-full flex items-center justify-center transition-all duration-300
                ${isPlaying 
                  ? "bg-rose-500 hover:bg-rose-600 shadow-[0_0_40px_rgba(244,63,94,0.3)]" 
                  : "bg-indigo-500 hover:bg-indigo-600 shadow-[0_0_40px_rgba(99,102,241,0.3)]"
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
          </div>

          <div className="w-full text-center space-y-2">
            <div className="text-xs uppercase tracking-wider text-slate-500">{t.currentlySelected}</div>
            <div className="text-xl font-medium text-emerald-400">{selectedScene.name}</div>
            <div className="text-sm text-slate-400 max-w-xs mx-auto leading-relaxed">
              {selectedScene.description}
            </div>
            <div className="pt-4 grid grid-cols-2 gap-4 text-xs font-mono text-slate-500">
              <div className="bg-slate-950/50 p-2 rounded">
                <span className="block text-slate-600 mb-1">{t.waveType}</span>
                {selectedScene.entrainment.wave_type}
              </div>
              <div className="bg-slate-950/50 p-2 rounded">
                <span className="block text-slate-600 mb-1">{t.beatFreq}</span>
                {selectedScene.entrainment.beat_hz} Hz
              </div>
            </div>
          </div>

          <div className="text-xs text-slate-700 font-mono">
            {isReady ? t.engineReady : t.initializing}
          </div>
        </div>
      </div>
    </div>
  );
}

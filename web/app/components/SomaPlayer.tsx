"use client";

import { useEffect, useState, useRef, useCallback } from "react";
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
  const [isSceneMenuOpen, setIsSceneMenuOpen] = useState(false);
  const playerRef = useRef<SomaPlayer | null>(null);
  const audioRef = useRef<HTMLAudioElement | null>(null);
  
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

  const stopScene = useCallback(() => {
    if (!playerRef.current) return;
    playerRef.current.stop();
    setIsPlaying(false);

    if (audioRef.current) {
      audioRef.current.pause();
    }
    
    if ('mediaSession' in navigator) {
      navigator.mediaSession.playbackState = 'paused';
    }
  }, []);

  const playScene = useCallback(async (scene: Scene) => {
    if (!playerRef.current) return;
    
    setIsLoading(true);
    try {
      // Use the functional update or local variable to avoid stale isPlaying
      playerRef.current.stop();
      if (audioRef.current) audioRef.current.pause();
      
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
      
      // Play hidden silent audio to trigger MediaSession 'playing' state
      if (audioRef.current) {
        audioRef.current.play().catch(e => console.warn("Silent audio play failed:", e));
      }

      // Update System Media Controls
      if ('mediaSession' in navigator) {
        navigator.mediaSession.metadata = new MediaMetadata({
          title: scene.name,
          artist: 'Soma',
          album: scene.description,
          artwork: [
            { src: '/favicon/web-app-manifest-192x192.png', sizes: '192x192', type: 'image/png' },
            { src: '/favicon/web-app-manifest-512x512.png', sizes: '512x512', type: 'image/png' },
          ]
        });
        navigator.mediaSession.playbackState = 'playing';
      }
    } catch (e) {
      console.error("Playback failed:", e);
      alert("Playback failed: " + e);
      setIsPlaying(false);
    } finally {
      setIsLoading(false);
    }
  }, []);

  useEffect(() => {
    if ('mediaSession' in navigator) {
      navigator.mediaSession.setActionHandler('play', () => {
        if (selectedScene) playScene(selectedScene);
      });
      navigator.mediaSession.setActionHandler('pause', stopScene);
      navigator.mediaSession.setActionHandler('stop', stopScene);
    }
  }, [selectedScene, playScene, stopScene]);

  const handleTogglePlay = () => {
    if (isPlaying) {
      stopScene();
    } else {
      if (selectedScene) playScene(selectedScene);
    }
  };

  const handleSceneSelect = (scene: Scene) => {
    setSelectedScene(scene);
    setIsSceneMenuOpen(false);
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
    <div className="w-full max-w-lg relative px-4">
      
      <InstallPWA locale={locale} />

      {/* Hidden audio to keep MediaSession alive */}
      <audio 
        ref={audioRef} 
        loop 
        playsInline
        src="data:audio/wav;base64,UklGRigAAABXQVZFRm10IBAAAAABAAEARKwAAIhYAQACABAAZGF0YQQAAAAAAP8A/w=="
        className="hidden"
      />

      {/* Player Card */}
      <div className="relative flex flex-col items-center gap-8 p-8 md:p-10 bg-slate-900/90 backdrop-blur-sm rounded-[2.5rem] shadow-2xl border border-slate-800/50">
        
        <div className="absolute top-6 right-8">
          <ScienceExplanation locale={locale} iconOnly={true} />
        </div>

        <div className="text-center space-y-1">
          <h2 className="text-2xl font-bold text-slate-100">{t.engineName}</h2>
          <p className="text-slate-500 text-xs tracking-widest uppercase font-medium">{t.engineType}</p>
        </div>

        {/* Integrated Scene Selector Button */}
        <div className="relative w-full flex justify-center">
          <button 
            onClick={() => setIsSceneMenuOpen(!isSceneMenuOpen)}
            className="flex items-center gap-2 px-6 py-2 bg-slate-950/50 hover:bg-slate-950 border border-slate-800/50 rounded-full text-sm font-semibold text-indigo-400 transition-all active:scale-95 shadow-lg"
          >
            <span>{selectedScene.name}</span>
            <svg 
              className={`w-4 h-4 transition-transform duration-300 ${isSceneMenuOpen ? "rotate-180" : ""}`} 
              fill="none" viewBox="0 0 24 24" stroke="currentColor"
            >
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 9l-7 7-7-7" />
            </svg>
          </button>

          {/* Inline Scene Menu */}
          {isSceneMenuOpen && (
            <div className="absolute top-full mt-4 left-1/2 -translate-x-1/2 w-64 z-[100] bg-slate-900/95 backdrop-blur-xl border border-slate-700/50 rounded-2xl shadow-[0_20px_50px_rgba(0,0,0,0.5)] overflow-hidden animate-in fade-in slide-in-from-top-2 duration-200">
              <div className="p-2 grid gap-1">
                {scenes.map((scene) => (
                  <button
                    key={scene.id}
                    onClick={() => handleSceneSelect(scene)}
                    className={`
                      w-full text-left px-4 py-3 rounded-xl text-sm font-medium transition-colors
                      ${selectedScene.id === scene.id 
                        ? "bg-indigo-600/20 text-indigo-400" 
                        : "text-slate-400 hover:bg-slate-800 hover:text-white"
                      }
                    `}
                  >
                    {scene.name}
                  </button>
                ))}
              </div>
            </div>
          )}
        </div>

        <div className="w-full aspect-square max-w-[200px] relative flex items-center justify-center my-2">
          <div className="absolute inset-0 flex items-center justify-center pointer-events-none">
            <BrainWaveVisualizer isPlaying={isPlaying} />
          </div>
          
          <div className={`
            absolute inset-0 rounded-full border border-indigo-500/20 transition-all duration-1000
            ${isPlaying ? "scale-125 opacity-100 animate-pulse-slow" : "scale-100 opacity-0"}
          `} />
          
          <button
            onClick={handleTogglePlay}
            disabled={isLoading || !isReady}
            className={`
              relative z-10 w-28 h-28 rounded-full flex items-center justify-center transition-all duration-500
              ${isPlaying 
                ? "bg-rose-500 hover:bg-rose-600 shadow-[0_0_50px_rgba(244,63,94,0.3)]" 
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

        <div className="w-full text-center space-y-4">
          <div className="space-y-1">
            <div className="text-xl font-semibold text-indigo-400">{selectedScene.name}</div>
            <p className="text-sm text-slate-400 max-w-xs mx-auto leading-relaxed">
              {selectedScene.description}
            </p>
          </div>

          <div className="grid grid-cols-2 gap-3 text-[10px] font-bold tracking-tighter text-slate-500 uppercase">
            <div className="bg-slate-950/50 p-3 rounded-2xl border border-slate-800/30">
              <span className="block text-slate-600 mb-1 text-[9px]">{t.waveType}</span>
              <span className="text-slate-300">{selectedScene.entrainment.wave_type}</span>
            </div>
            <div className="bg-slate-950/50 p-3 rounded-2xl border border-slate-800/30">
              <span className="block text-slate-600 mb-1 text-[9px]">{t.beatFreq}</span>
              <span className="text-slate-300">{selectedScene.entrainment.beat_hz} Hz</span>
            </div>
          </div>
        </div>

        <div className="text-[10px] text-slate-700 font-mono tracking-widest uppercase">
          {isReady ? t.engineReady : t.initializing}
        </div>
      </div>
    </div>
  );
}

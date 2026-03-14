import { useEffect, useState, useRef, useCallback } from "react";
import { Platform } from "react-native";
import { Scene } from "@/data/scenes";

export interface AudioEngine {
  isReady: boolean;
  isPlaying: boolean;
  isLoading: boolean;
  play: (scene: Scene, volume?: number) => Promise<void>;
  stop: () => void;
}

// ---------- Android native engine ----------
function useNativeEngine(): AudioEngine {
  const [isReady, setIsReady] = useState(false);
  const [isPlaying, setIsPlaying] = useState(false);
  const [isLoading, setIsLoading] = useState(false);
  const nativeRef = useRef<any>(null);
  const volumeRef = useRef(0.8);

  useEffect(() => {
    try {
      nativeRef.current = require("@/modules/soma-native").default;
      nativeRef.current.initLogging();
      setIsReady(true);
    } catch (e) {
      console.error("Failed to init native module:", e);
    }
  }, []);

  const play = useCallback(async (scene: Scene, volume?: number) => {
    if (!nativeRef.current) return;
    const vol = volume ?? volumeRef.current;
    volumeRef.current = vol;
    setIsLoading(true);
    try {
      nativeRef.current.stop();
      await nativeRef.current.playScene(JSON.stringify(scene), vol);
      setIsPlaying(true);
    } catch (e) {
      console.error("Playback failed:", e);
    } finally {
      setIsLoading(false);
    }
  }, []);

  const stop = useCallback(() => {
    if (!nativeRef.current) return;
    nativeRef.current.stop();
    setIsPlaying(false);
  }, []);

  return { isReady, isPlaying, isLoading, play, stop };
}

// ---------- Web WASM engine ----------
function useWasmEngine(): AudioEngine {
  const [isReady, setIsReady] = useState(false);
  const [isPlaying, setIsPlaying] = useState(false);
  const [isLoading, setIsLoading] = useState(false);
  const playerRef = useRef<any>(null);
  const atmosphereCache = useRef<Map<string, Uint8Array>>(new Map());

  useEffect(() => {
    let cancelled = false;
    const loadWasm = async () => {
      try {
        const wasm = await import("soma-wasm");
        await wasm.default("/soma_wasm_bg.wasm");
        wasm.init_panic_hook();
        if (!cancelled) {
          playerRef.current = new wasm.SomaPlayer();
          setIsReady(true);
        }
      } catch (err) {
        console.error("Failed to load WASM:", err);
      }
    };
    loadWasm();
    return () => {
      cancelled = true;
      if (playerRef.current) {
        try {
          playerRef.current.stop();
          playerRef.current.free();
        } catch {}
      }
    };
  }, []);

  const fetchAtmosphere = useCallback(
    async (scene: Scene): Promise<Uint8Array | undefined> => {
      if (!scene.atmosphere?.enabled || !scene.atmosphere.file)
        return undefined;
      const file = scene.atmosphere.file;
      const cached = atmosphereCache.current.get(file);
      if (cached) return cached;
      try {
        const path = file.startsWith("/") ? file : `/${file}`;
        const res = await fetch(path);
        if (res.ok) {
          const data = new Uint8Array(await res.arrayBuffer());
          atmosphereCache.current.set(file, data);
          return data;
        }
      } catch (err) {
        console.warn("Error fetching atmosphere:", err);
      }
      return undefined;
    },
    [],
  );

  const play = useCallback(
    async (scene: Scene, volume?: number) => {
      if (!playerRef.current) return;
      setIsLoading(true);
      try {
        playerRef.current.stop();

        const atmosphereData = await fetchAtmosphere(scene);

        playerRef.current.play_scene_json(
          JSON.stringify(scene),
          atmosphereData ?? null,
          volume ?? 0.8,
        );
        setIsPlaying(true);

        // MediaSession integration
        if ("mediaSession" in navigator) {
          navigator.mediaSession.metadata = new MediaMetadata({
            title: scene.name,
            artist: "Soma26",
            album: scene.description,
          });
          navigator.mediaSession.playbackState = "playing";
        }
      } catch (e) {
        console.error("Playback failed:", e);
        setIsPlaying(false);
      } finally {
        setIsLoading(false);
      }
    },
    [fetchAtmosphere],
  );

  const stop = useCallback(() => {
    if (!playerRef.current) return;
    playerRef.current.stop();
    setIsPlaying(false);
    if ("mediaSession" in navigator) {
      navigator.mediaSession.playbackState = "paused";
    }
  }, []);

  return { isReady, isPlaying, isLoading, play, stop };
}

// ---------- Public hook ----------
export function useAudioEngine(): AudioEngine {
  if (Platform.OS === "web") {
    // eslint-disable-next-line react-hooks/rules-of-hooks
    return useWasmEngine();
  }
  // eslint-disable-next-line react-hooks/rules-of-hooks
  return useNativeEngine();
}

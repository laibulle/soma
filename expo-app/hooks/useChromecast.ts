import { useEffect, useState, useRef, useCallback } from "react";
import { Platform } from "react-native";
import { Scene } from "@/data/scenes";

const CAST_NAMESPACE = "urn:x-cast:com.soma26.audio";

// Replace with your registered Cast Application ID from
// https://cast.google.com/publish/
// During development you can use a Chrome Cast device in developer mode.
const CAST_APP_ID = "YOUR_APP_ID";

export interface ChromecastState {
  available: boolean;
  connected: boolean;
  deviceName: string | null;
  castPlay: (scene: Scene, volume: number) => void;
  castStop: () => void;
  castVolume: (scene: Scene, volume: number) => void;
}

declare global {
  interface Window {
    __onGCastApiAvailable?: (isAvailable: boolean) => void;
    chrome?: {
      cast?: any;
    };
    cast?: {
      framework?: any;
    };
  }
}

export function useChromecast(): ChromecastState {
  const [available, setAvailable] = useState(false);
  const [connected, setConnected] = useState(false);
  const [deviceName, setDeviceName] = useState<string | null>(null);
  const sessionRef = useRef<any>(null);

  useEffect(() => {
    if (Platform.OS !== "web") return;

    // Load Cast SDK if not already loaded
    if (!document.querySelector('script[src*="cast_sender"]')) {
      const script = document.createElement("script");
      script.src =
        "https://www.gstatic.com/cv/js/sender/v1/cast_sender.js?loadCastFramework=1";
      script.async = true;
      document.head.appendChild(script);
    }

    window.__onGCastApiAvailable = (isAvailable: boolean) => {
      if (!isAvailable) return;

      const castContext = window.cast!.framework.CastContext.getInstance();
      castContext.setOptions({
        receiverApplicationId: CAST_APP_ID,
        autoJoinPolicy: window.chrome!.cast.AutoJoinPolicy.ORIGIN_SCOPED,
      });

      setAvailable(true);

      castContext.addEventListener(
        window.cast!.framework.CastContextEventType.SESSION_STATE_CHANGED,
        (event: any) => {
          const state = event.sessionState;
          const SESSION_STARTED =
            window.cast!.framework.SessionState.SESSION_STARTED;
          const SESSION_RESUMED =
            window.cast!.framework.SessionState.SESSION_RESUMED;
          const SESSION_ENDED =
            window.cast!.framework.SessionState.SESSION_ENDED;

          if (state === SESSION_STARTED || state === SESSION_RESUMED) {
            const session =
              castContext.getCurrentSession();
            sessionRef.current = session;
            setConnected(true);
            setDeviceName(
              session?.getCastDevice()?.friendlyName ?? "Chromecast",
            );
          } else if (state === SESSION_ENDED) {
            sessionRef.current = null;
            setConnected(false);
            setDeviceName(null);
          }
        },
      );
    };

    // If SDK already loaded (hot reload)
    if (window.chrome?.cast && window.cast?.framework) {
      window.__onGCastApiAvailable(true);
    }
  }, []);

  const sendMessage = useCallback((message: Record<string, unknown>) => {
    const session = sessionRef.current;
    if (!session) return;
    session.sendMessage(CAST_NAMESPACE, message).catch((err: Error) => {
      console.error("[Chromecast] Send failed:", err);
    });
  }, []);

  const castPlay = useCallback(
    (scene: Scene, volume: number) => {
      sendMessage({ type: "play", scene, volume });
    },
    [sendMessage],
  );

  const castStop = useCallback(() => {
    sendMessage({ type: "stop" });
  }, [sendMessage]);

  const castVolume = useCallback(
    (scene: Scene, volume: number) => {
      sendMessage({ type: "volume", scene, volume });
    },
    [sendMessage],
  );

  return {
    available,
    connected,
    deviceName,
    castPlay,
    castStop,
    castVolume,
  };
}

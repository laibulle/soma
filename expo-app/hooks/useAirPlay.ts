/**
 * AirPlay support for Safari (macOS / iOS).
 *
 * Strategy:
 *  - Monkey-patch AudioContext BEFORE the WASM module captures it, so that
 *    every AudioContext's `destination` is replaced by a GainNode proxy that
 *    fans-out to both the real speakers and a MediaStreamDestination.
 *  - A hidden <audio> element is wired to that MediaStream.
 *  - `webkitShowPlaybackTargetPicker()` on the <audio> element opens the
 *    native AirPlay device picker; once a target is chosen Safari routes
 *    the element's audio (= our WASM output) to the AirPlay receiver.
 */

import { useEffect, useState, useRef, useCallback } from "react";
import { Platform } from "react-native";

// ── Module-level AudioContext patch ─────────────────────────────────
// Must execute before `import("soma-wasm")` so `lAudioContext` inside the
// WASM glue JS picks up the patched constructor.

let airPlayStream: MediaStream | null = null;

if (Platform.OS === "web" && typeof window !== "undefined") {
  const Orig =
    window.AudioContext ?? (window as any).webkitAudioContext ?? null;

  if (Orig) {
    const Patched = function (
      this: AudioContext,
      ...args: ConstructorParameters<typeof AudioContext>
    ) {
      // Create the real AudioContext
      const ctx: AudioContext = new (Orig as any)(...args);

      try {
        const realDest = ctx.destination;

        // GainNode that acts as a proxy "destination"
        const proxy = ctx.createGain();
        proxy.connect(realDest);

        // MediaStreamDestination – carries audio to the <audio> element
        const streamDest = ctx.createMediaStreamDestination();
        proxy.connect(streamDest);
        airPlayStream = streamDest.stream;

        // Forward properties that WASM reads from destination
        Object.defineProperty(proxy, "maxChannelCount", {
          get: () => realDest.maxChannelCount,
        });
        Object.defineProperty(proxy, "channelCount", {
          get: () => realDest.channelCount,
          set: (v: number) => {
            realDest.channelCount = v;
          },
        });
        Object.defineProperty(proxy, "channelCountMode", {
          get: () => realDest.channelCountMode,
          set: (v: ChannelCountMode) => {
            realDest.channelCountMode = v;
          },
        });

        // Replace the destination getter
        Object.defineProperty(ctx, "destination", {
          get: () => proxy,
        });
      } catch (e) {
        console.warn("[AirPlay] AudioContext patch failed:", e);
      }

      return ctx;
    } as unknown as typeof AudioContext;

    // Keep prototype chain intact so instanceof checks pass
    Patched.prototype = Orig.prototype;
    Object.setPrototypeOf(Patched, Orig);

    window.AudioContext = Patched;
    if ((window as any).webkitAudioContext) {
      (window as any).webkitAudioContext = Patched;
    }
  }
}

// ── React hook ──────────────────────────────────────────────────────

export interface AirPlayState {
  /** An AirPlay receiver is reachable on the network */
  available: boolean;
  /** Audio is currently routed to an AirPlay device */
  active: boolean;
  /** Open the native AirPlay device picker (Safari only) */
  showPicker: () => void;
}

export function useAirPlay(): AirPlayState {
  const audioRef = useRef<HTMLAudioElement | null>(null);
  const [available, setAvailable] = useState(false);
  const [active, setActive] = useState(false);

  useEffect(() => {
    if (Platform.OS !== "web") return;

    const audio = document.createElement("audio");

    // Feature-detect Safari AirPlay
    if (!("webkitShowPlaybackTargetPicker" in audio)) return;

    // On Safari, assume AirPlay is available (the picker itself will
    // show "no devices" if none are reachable).  We cannot rely on
    // webkitplaybacktargetavailabilitychanged because it only fires
    // once the <audio> element has a playing source — which only
    // happens after the WASM AudioContext is created on first play.
    setAvailable(true);

    audioRef.current = audio;
    audio.style.display = "none";
    document.body.appendChild(audio);

    // Still listen for the event to refine the state if it does fire
    const onAvailability = (e: Event) => {
      setAvailable((e as any).availability === "available");
    };
    audio.addEventListener(
      "webkitplaybacktargetavailabilitychanged",
      onAvailability,
    );

    // AirPlay active state
    const onWireless = () => {
      setActive((audio as any).webkitCurrentPlaybackTargetIsWireless === true);
    };
    audio.addEventListener(
      "webkitcurrentplaybacktargetiswirelesschanged",
      onWireless,
    );

    // Connect the captured stream once it exists
    const tryConnect = () => {
      if (airPlayStream && !audio.srcObject) {
        audio.srcObject = airPlayStream;
        audio.play().catch(() => {});
        return true;
      }
      return false;
    };

    if (!tryConnect()) {
      const iv = setInterval(() => {
        if (tryConnect()) clearInterval(iv);
      }, 300);
      const timeout = setTimeout(() => clearInterval(iv), 30_000);
      return () => {
        clearInterval(iv);
        clearTimeout(timeout);
        audio.removeEventListener(
          "webkitplaybacktargetavailabilitychanged",
          onAvailability,
        );
        audio.removeEventListener(
          "webkitcurrentplaybacktargetiswirelesschanged",
          onWireless,
        );
        audio.remove();
      };
    }

    return () => {
      audio.removeEventListener(
        "webkitplaybacktargetavailabilitychanged",
        onAvailability,
      );
      audio.removeEventListener(
        "webkitcurrentplaybacktargetiswirelesschanged",
        onWireless,
      );
      audio.remove();
    };
  }, []);

  const showPicker = useCallback(() => {
    const audio = audioRef.current as any;
    audio?.webkitShowPlaybackTargetPicker?.();
  }, []);

  return { available, active, showPicker };
}

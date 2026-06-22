import { useEffect, useState, useRef, useCallback } from "react";
import {
  View,
  Text,
  TouchableOpacity,
  StyleSheet,
  Dimensions,
  FlatList,
  Modal,
  ActivityIndicator,
  Platform,
  useWindowDimensions,
} from "react-native";
import { Scene, SCENES } from "@/data/scenes";
// AirPlay MUST be imported before useAudioEngine so the AudioContext patch
// is in place when the WASM glue JS captures the constructor.
import { useAirPlay } from "@/hooks/useAirPlay";
import { useAudioEngine } from "@/hooks/useAudioEngine";
import { useChromecast } from "@/hooks/useChromecast";

// Google Cast — native module (Android)
let CastButton: any = null;
let useRemoteMediaClient: any = () => null;
let useCastDevice: any = () => null;
let MediaStreamType: any = {};
let SomaNative: any = null;

if (Platform.OS === "android") {
  try {
    const cast = require("react-native-google-cast");
    CastButton = cast.CastButton;
    useRemoteMediaClient = cast.useRemoteMediaClient;
    useCastDevice = cast.useCastDevice;
    MediaStreamType = cast.MediaStreamType;
  } catch {}
  try {
    SomaNative = require("@/modules/soma-native").default;
  } catch {}
}

const { width: SCREEN_WIDTH } = Dimensions.get("window");

function VolumeSlider({
  value,
  onValueChange,
  onSlidingComplete,
}: {
  value: number;
  onValueChange: (v: number) => void;
  onSlidingComplete: (v: number) => void;
}) {
  const trackRef = useRef<View>(null);
  const trackLayout = useRef({ x: 0, width: 0 });
  const currentValue = useRef(value);
  const onChangeRef = useRef(onValueChange);
  const onCompleteRef = useRef(onSlidingComplete);
  onChangeRef.current = onValueChange;
  onCompleteRef.current = onSlidingComplete;

  const clamp = (v: number) => Math.min(1, Math.max(0, v));

  const measureTrack = useCallback(() => {
    trackRef.current?.measureInWindow((x, _y, width) => {
      if (x != null && width != null && width > 0) {
        trackLayout.current = { x, width };
      }
    });
  }, []);

  const handleTouch = useCallback((pageX: number) => {
    const { x, width } = trackLayout.current;
    if (width <= 0) return;
    const v = clamp((pageX - x) / width);
    currentValue.current = v;
    onChangeRef.current(v);
  }, []);

  const pct = Math.round(value * 100);

  return (
    <View style={sliderStyles.container}>
      <Text style={sliderStyles.icon}>🔈</Text>
      <View
        ref={trackRef}
        style={sliderStyles.track}
        onLayout={() => measureTrack()}
        onStartShouldSetResponder={() => true}
        onMoveShouldSetResponder={() => true}
        onResponderGrant={(e) => {
          measureTrack();
          handleTouch(e.nativeEvent.pageX);
        }}
        onResponderMove={(e) => {
          handleTouch(e.nativeEvent.pageX);
        }}
        onResponderRelease={() => {
          onCompleteRef.current(currentValue.current);
        }}
      >
        <View style={sliderStyles.trackBg} pointerEvents="none" />
        <View
          style={[sliderStyles.trackFill, { width: `${pct}%` }]}
          pointerEvents="none"
        />
        <View
          style={[sliderStyles.thumb, { left: `${pct}%`, marginLeft: -8 }]}
          pointerEvents="none"
        />
      </View>
      <Text style={sliderStyles.icon}>🔊</Text>
    </View>
  );
}

const sliderStyles = StyleSheet.create({
  container: {
    flexDirection: "row",
    alignItems: "center",
    width: "100%",
    paddingHorizontal: 4,
    marginBottom: 20,
    gap: 10,
  },
  icon: {
    fontSize: 14,
  },
  track: {
    flex: 1,
    height: 32,
    justifyContent: "center",
    position: "relative",
  },
  trackBg: {
    position: "absolute",
    left: 0,
    right: 0,
    height: 4,
    borderRadius: 2,
    backgroundColor: "rgba(30, 41, 59, 0.8)",
  },
  trackFill: {
    position: "absolute",
    left: 0,
    height: 4,
    borderRadius: 2,
    backgroundColor: "#818cf8",
  },
  thumb: {
    position: "absolute",
    width: 16,
    height: 16,
    borderRadius: 8,
    backgroundColor: "#c7d2fe",
    borderWidth: 2,
    borderColor: "#6366f1",
    elevation: 4,
    shadowColor: "#6366f1",
    shadowOffset: { width: 0, height: 0 },
    shadowOpacity: 0.4,
    shadowRadius: 4,
  },
});

export default function HomeScreen() {
  const [scenes] = useState<Scene[]>(SCENES);
  const [selectedScene, setSelectedScene] = useState<Scene>(SCENES[0]);
  const [showSceneMenu, setShowSceneMenu] = useState(false);
  const [volume, setVolume] = useState(0.8);
  const volumeRef = useRef(0.8);

  // Platform-aware audio engine
  const engine = useAudioEngine();

  // Google Cast (Android native)
  const castClient = useRemoteMediaClient();
  const castDevice = useCastDevice();
  const androidCasting = !!castClient;
  const [castLoading, setCastLoading] = useState(false);

  // Web Chromecast
  const webCast = useChromecast();

  // AirPlay (Safari)
  const airPlay = useAirPlay();

  const isCasting = androidCasting || webCast.connected;
  const [webCastPlaying, setWebCastPlaying] = useState(false);

  // Reset web cast playing state when disconnected
  useEffect(() => {
    if (!webCast.connected) setWebCastPlaying(false);
  }, [webCast.connected]);

  // Stop audio server when Android Cast disconnects
  useEffect(() => {
    if (!androidCasting && SomaNative) {
      try {
        SomaNative.stopAudioServer();
      } catch {}
    }
  }, [androidCasting]);

  const playCast = useCallback(
    async (scene: Scene, vol: number) => {
      if (!SomaNative || !castClient) return;
      setCastLoading(true);
      try {
        SomaNative.stop();
        const wavPath = await SomaNative.renderToWav(
          JSON.stringify(scene.config),
          vol,
          300,
        );
        const url = SomaNative.startAudioServer(wavPath);
        await castClient.loadMedia({
          autoplay: true,
          mediaInfo: {
            contentUrl: url,
            contentType: "audio/wav",
            streamType: MediaStreamType.BUFFERED,
            metadata: {
              type: "musicTrack",
              title: scene.name,
              artist: "Soma26",
            },
          },
        });
      } catch (e) {
        console.error("Cast playback failed:", e);
      } finally {
        setCastLoading(false);
      }
    },
    [castClient],
  );

  const handlePlay = useCallback(
    async (scene: Scene, vol?: number) => {
      const v = vol ?? volumeRef.current;
      engine.stop();
      if (webCast.connected) {
        webCast.castPlay(scene, v);
        setWebCastPlaying(true);
      } else if (androidCasting) {
        await playCast(scene, v);
      } else {
        await engine.play(scene, v);
      }
    },
    [engine, webCast, androidCasting, playCast],
  );

  const handleStop = useCallback(() => {
    engine.stop();
    if (webCast.connected) {
      webCast.castStop();
      setWebCastPlaying(false);
    }
    if (SomaNative) {
      try {
        SomaNative.stop();
      } catch {}
      try {
        SomaNative.stopAudioServer();
      } catch {}
    }
    if (castClient) {
      try {
        castClient.stop();
      } catch {}
    }
  }, [engine, webCast, castClient]);

  const handleTogglePlay = () => {
    if (engine.isPlaying || webCastPlaying) {
      handleStop();
    } else {
      handlePlay(selectedScene);
    }
  };

  const handleSceneSelect = (scene: Scene) => {
    setSelectedScene(scene);
    setShowSceneMenu(false);
    if (engine.isPlaying || webCastPlaying) {
      handlePlay(scene);
    }
  };

  const isLoading = engine.isLoading || castLoading;
  const { width: windowWidth } = useWindowDimensions();
  const isCompact = windowWidth < 640;

  return (
    <View style={[styles.container, isCompact && { padding: 0 }]}>
      {/* Player Card */}
      <View style={[styles.card, isCompact && styles.cardMobile]}>
        {/* Title + Cast Button */}
        <View style={styles.header}>
          <View style={styles.titleRow}>
            <View style={{ flex: 1 }} />
            <View style={styles.titleCenter}>
              <Text style={styles.title}>Soma26</Text>
              <Text style={styles.subtitle}>NEURAL AUDIO ENGINE</Text>
            </View>
            <View style={styles.castButtonWrapper}>
              {CastButton && (
                <CastButton style={styles.castButton} tintColor="#818cf8" />
              )}
              {Platform.OS === "web" && webCast.available && (
                <TouchableOpacity
                  onPress={() => {
                    // Clicking the google-cast-launcher custom element triggers the SDK dialog
                    const btn = document.querySelector(
                      "google-cast-launcher",
                    ) as HTMLElement | null;
                    btn?.click();
                  }}
                  style={styles.webCastButton}
                >
                  <Text
                    style={[
                      styles.webCastIcon,
                      webCast.connected && styles.webCastIconActive,
                    ]}
                  >
                    {"\u{1F4E1}"}
                  </Text>
                </TouchableOpacity>
              )}
              {Platform.OS === "web" && airPlay.available && (
                <TouchableOpacity
                  onPress={airPlay.showPicker}
                  style={styles.webCastButton}
                >
                  <Text
                    style={[
                      styles.airPlayIcon,
                      airPlay.active && styles.airPlayIconActive,
                    ]}
                  >
                    {"\u{1F4FB}"}
                  </Text>
                </TouchableOpacity>
              )}
            </View>
          </View>
          {(castDevice || webCast.connected) && (
            <View style={styles.castStatus}>
              <View style={styles.castDot} />
              <Text style={styles.castStatusText}>
                {castDevice?.friendlyName ?? webCast.deviceName ?? "Chromecast"}
              </Text>
            </View>
          )}
          {airPlay.active && (
            <View style={styles.castStatus}>
              <View style={[styles.castDot, styles.airPlayDot]} />
              <Text style={[styles.castStatusText, styles.airPlayStatusText]}>
                AirPlay
              </Text>
            </View>
          )}
        </View>

        {/* Scene Selector */}
        <TouchableOpacity
          style={styles.sceneButton}
          onPress={() => setShowSceneMenu(true)}
        >
          <Text style={styles.sceneButtonText}>{selectedScene.name}</Text>
          <Text style={styles.chevron}>▾</Text>
        </TouchableOpacity>

        {/* Play Button */}
        <View style={styles.playArea}>
          <View
            style={[
              styles.playRing,
              (engine.isPlaying || webCastPlaying) && styles.playRingActive,
            ]}
          />
          <TouchableOpacity
            style={[
              styles.playButton,
              engine.isPlaying || webCastPlaying
                ? styles.playButtonStop
                : styles.playButtonPlay,
              (!engine.isReady || isLoading) && styles.playButtonDisabled,
            ]}
            onPress={handleTogglePlay}
            disabled={!engine.isReady || isLoading}
            activeOpacity={0.8}
          >
            {isLoading ? (
              <ActivityIndicator color="#fff" size="large" />
            ) : engine.isPlaying || webCastPlaying ? (
              <View style={styles.pauseIcon}>
                <View style={styles.pauseBar} />
                <View style={styles.pauseBar} />
              </View>
            ) : (
              <View style={styles.playIcon} />
            )}
          </TouchableOpacity>
        </View>

        {/* Scene Info */}
        <View style={styles.sceneInfo}>
          <Text style={styles.sceneName}>{selectedScene.name}</Text>
          <Text style={styles.sceneDescription}>
            {selectedScene.description}
          </Text>
        </View>

        {/* Volume Control */}
        <VolumeSlider
          value={volume}
          onValueChange={(v) => {
            setVolume(v);
            volumeRef.current = v;
          }}
          onSlidingComplete={(v) => {
            if (webCast.connected && selectedScene) {
              webCast.castVolume(selectedScene, v);
            } else if (engine.isPlaying && selectedScene) {
              handlePlay(selectedScene, v);
            }
          }}
        />

        {/* Stats */}
        <View style={styles.statsRow}>
          <View style={styles.statBox}>
            <Text style={styles.statLabel}>WAVE TYPE</Text>
            <Text style={styles.statValue}>
              {selectedScene.tags[1] ?? "custom"}
            </Text>
          </View>
          <View style={styles.statBox}>
            <Text style={styles.statLabel}>BEAT FREQ</Text>
            <Text style={styles.statValue}>
              {selectedScene.config.pulse.frequency_hz} Hz
            </Text>
          </View>
        </View>

        {/* Status */}
        <Text style={styles.status}>
          {airPlay.active
            ? "AIRPLAY"
            : isCasting
              ? "CASTING"
              : engine.isReady
                ? "ENGINE READY"
                : "INITIALIZING..."}
        </Text>
      </View>

      {/* Scene Selection Modal */}
      <Modal
        visible={showSceneMenu}
        transparent
        animationType="fade"
        onRequestClose={() => setShowSceneMenu(false)}
      >
        <TouchableOpacity
          style={styles.modalOverlay}
          activeOpacity={1}
          onPress={() => setShowSceneMenu(false)}
        >
          <View style={styles.modalContent}>
            {scenes.map((scene) => (
              <TouchableOpacity
                key={scene.id}
                style={[
                  styles.modalItem,
                  selectedScene.id === scene.id && styles.modalItemActive,
                ]}
                onPress={() => handleSceneSelect(scene)}
              >
                <Text
                  style={[
                    styles.modalItemText,
                    selectedScene.id === scene.id && styles.modalItemTextActive,
                  ]}
                >
                  {scene.name}
                </Text>
                <Text style={styles.modalItemDesc}>{scene.description}</Text>
              </TouchableOpacity>
            ))}
          </View>
        </TouchableOpacity>
      </Modal>
    </View>
  );
}

const styles = StyleSheet.create({
  container: {
    flex: 1,
    backgroundColor: "#020617",
    alignItems: "center",
    justifyContent: "center",
    padding: 24,
  },
  card: {
    width: "100%",
    maxWidth: 400,
    backgroundColor: "rgba(15, 23, 42, 0.9)",
    borderRadius: 40,
    padding: 32,
    alignItems: "center",
    borderWidth: 1,
    borderColor: "rgba(30, 41, 59, 0.5)",
  },
  cardMobile: {
    maxWidth: "100%" as any,
    backgroundColor: "transparent",
    borderRadius: 0,
    borderWidth: 0,
    borderColor: "transparent",
    padding: 16,
  },
  header: {
    alignItems: "center",
    marginBottom: 24,
    width: "100%",
  },
  titleRow: {
    flexDirection: "row",
    alignItems: "center",
    width: "100%",
  },
  titleCenter: {
    alignItems: "center",
    flex: 1,
  },
  castButtonWrapper: {
    flex: 1,
    alignItems: "flex-end",
  },
  castButton: {
    width: 28,
    height: 28,
  },
  castStatus: {
    flexDirection: "row",
    alignItems: "center",
    marginTop: 8,
    paddingHorizontal: 12,
    paddingVertical: 4,
    backgroundColor: "rgba(99, 102, 241, 0.12)",
    borderRadius: 999,
  },
  castDot: {
    width: 6,
    height: 6,
    borderRadius: 3,
    backgroundColor: "#818cf8",
    marginRight: 6,
  },
  castStatusText: {
    fontSize: 11,
    fontWeight: "600",
    color: "#818cf8",
  },
  webCastButton: {
    width: 28,
    height: 28,
    alignItems: "center",
    justifyContent: "center",
  },
  webCastIcon: {
    fontSize: 18,
    opacity: 0.5,
  },
  webCastIconActive: {
    opacity: 1,
  },
  airPlayIcon: {
    fontSize: 18,
    opacity: 0.5,
  },
  airPlayIconActive: {
    opacity: 1,
  },
  airPlayDot: {
    backgroundColor: "#34d399",
  },
  airPlayStatusText: {
    color: "#34d399",
  },
  title: {
    fontSize: 28,
    fontWeight: "700",
    color: "#f1f5f9",
  },
  subtitle: {
    fontSize: 10,
    fontWeight: "600",
    color: "#64748b",
    letterSpacing: 4,
    marginTop: 4,
  },
  sceneButton: {
    flexDirection: "row",
    alignItems: "center",
    paddingHorizontal: 24,
    paddingVertical: 10,
    backgroundColor: "rgba(2, 6, 23, 0.5)",
    borderRadius: 999,
    borderWidth: 1,
    borderColor: "rgba(30, 41, 59, 0.5)",
    marginBottom: 24,
  },
  sceneButtonText: {
    fontSize: 14,
    fontWeight: "600",
    color: "#818cf8",
    marginRight: 8,
  },
  chevron: {
    fontSize: 14,
    color: "#818cf8",
  },
  playArea: {
    width: 200,
    height: 200,
    alignItems: "center",
    justifyContent: "center",
    marginBottom: 24,
  },
  playRing: {
    position: "absolute",
    width: 180,
    height: 180,
    borderRadius: 90,
    borderWidth: 1,
    borderColor: "rgba(99, 102, 241, 0.2)",
    opacity: 0,
  },
  playRingActive: {
    opacity: 1,
    transform: [{ scale: 1.25 }],
  },
  playButton: {
    width: 112,
    height: 112,
    borderRadius: 56,
    alignItems: "center",
    justifyContent: "center",
    elevation: 10,
    shadowColor: "#6366f1",
    shadowOffset: { width: 0, height: 0 },
    shadowOpacity: 0.3,
    shadowRadius: 20,
  },
  playButtonPlay: {
    backgroundColor: "#6366f1",
  },
  playButtonStop: {
    backgroundColor: "#f43f5e",
    shadowColor: "#f43f5e",
  },
  playButtonDisabled: {
    opacity: 0.5,
  },
  playIcon: {
    width: 0,
    height: 0,
    marginLeft: 8,
    borderLeftWidth: 28,
    borderTopWidth: 18,
    borderBottomWidth: 18,
    borderLeftColor: "#fff",
    borderTopColor: "transparent",
    borderBottomColor: "transparent",
  },
  pauseIcon: {
    flexDirection: "row",
    gap: 10,
  },
  pauseBar: {
    width: 10,
    height: 32,
    backgroundColor: "#fff",
    borderRadius: 3,
  },
  sceneInfo: {
    alignItems: "center",
    marginBottom: 20,
  },
  sceneName: {
    fontSize: 20,
    fontWeight: "600",
    color: "#818cf8",
    marginBottom: 6,
  },
  sceneDescription: {
    fontSize: 13,
    color: "#94a3b8",
    textAlign: "center",
    lineHeight: 20,
    maxWidth: 280,
  },
  statsRow: {
    flexDirection: "row",
    gap: 12,
    marginBottom: 20,
    width: "100%",
  },
  statBox: {
    flex: 1,
    backgroundColor: "rgba(2, 6, 23, 0.5)",
    padding: 12,
    borderRadius: 16,
    borderWidth: 1,
    borderColor: "rgba(30, 41, 59, 0.3)",
    alignItems: "center",
  },
  statLabel: {
    fontSize: 9,
    fontWeight: "700",
    color: "#475569",
    letterSpacing: 1,
    marginBottom: 4,
  },
  statValue: {
    fontSize: 12,
    fontWeight: "700",
    color: "#e2e8f0",
  },
  status: {
    fontSize: 10,
    fontWeight: "500",
    color: "#334155",
    letterSpacing: 3,
  },
  // Modal
  modalOverlay: {
    flex: 1,
    backgroundColor: "rgba(0, 0, 0, 0.85)",
    justifyContent: "center",
    alignItems: "center",
    padding: 32,
  },
  modalContent: {
    width: "100%",
    maxWidth: 320,
    backgroundColor: "rgba(15, 23, 42, 0.95)",
    borderRadius: 24,
    padding: 8,
    borderWidth: 1,
    borderColor: "rgba(51, 65, 85, 0.5)",
  },
  modalItem: {
    paddingHorizontal: 20,
    paddingVertical: 16,
    borderRadius: 16,
  },
  modalItemActive: {
    backgroundColor: "rgba(99, 102, 241, 0.15)",
  },
  modalItemText: {
    fontSize: 15,
    fontWeight: "600",
    color: "#94a3b8",
    marginBottom: 4,
  },
  modalItemTextActive: {
    color: "#818cf8",
  },
  modalItemDesc: {
    fontSize: 11,
    color: "#475569",
    lineHeight: 16,
  },
});

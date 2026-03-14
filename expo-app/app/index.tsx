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
} from "react-native";
import { Asset } from "expo-asset";
import * as FileSystem from "expo-file-system";
import { Scene, SCENES } from "@/data/scenes";
import {
  CastButton,
  useRemoteMediaClient,
  useCastDevice,
  MediaStreamType,
} from "react-native-google-cast";

// Conditionally import native module (only on Android)
let SomaNative: {
  initLogging(): void;
  playScene(json: string, volume: number): Promise<void>;
  stop(): void;
  isPlaying(): Promise<boolean>;
  renderToWav(
    json: string,
    volume: number,
    durationSecs: number,
  ): Promise<string>;
  startAudioServer(filePath: string): string;
  stopAudioServer(): void;
  getDeviceIp(): string;
} | null = null;

if (Platform.OS === "android") {
  try {
    SomaNative = require("@/modules/soma-native").default;
  } catch {
    console.warn("SomaNative module not available");
  }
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
  const [isPlaying, setIsPlaying] = useState(false);
  const [isLoading, setIsLoading] = useState(false);
  const [isReady, setIsReady] = useState(false);
  const [showSceneMenu, setShowSceneMenu] = useState(false);
  const [volume, setVolume] = useState(0.8);
  const initialized = useRef(false);
  const volumeRef = useRef(0.8);

  // Google Cast hooks
  const castClient = useRemoteMediaClient();
  const castDevice = useCastDevice();
  const isCasting = !!castClient;

  useEffect(() => {
    if (!initialized.current && SomaNative) {
      initialized.current = true;
      try {
        SomaNative.initLogging();
        setIsReady(true);
      } catch (e) {
        console.error("Failed to init native module:", e);
      }
    } else if (!SomaNative) {
      // No native module — show UI anyway for dev
      setIsReady(true);
    }
  }, []);

  // Stop local audio server when Cast disconnects
  useEffect(() => {
    if (!isCasting && SomaNative) {
      try {
        SomaNative.stopAudioServer();
      } catch {}
    }
  }, [isCasting]);

  const playCast = useCallback(
    async (scene: Scene, vol: number) => {
      if (!SomaNative || !castClient) return;
      setIsLoading(true);
      try {
        // Stop local playback first
        SomaNative.stop();
        console.log("[Cast] Rendering WAV...");
        // Render 5 minutes of audio
        const wavPath = await SomaNative.renderToWav(
          JSON.stringify(scene),
          vol,
          300,
        );
        console.log("[Cast] WAV rendered at:", wavPath);
        // Start local HTTP server to serve the file
        const url = SomaNative.startAudioServer(wavPath);
        console.log("[Cast] Audio server URL:", url);
        // Load on Cast device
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
        console.log("[Cast] loadMedia sent to Cast device");
        setIsPlaying(true);
      } catch (e) {
        console.error("Cast playback failed:", e);
      } finally {
        setIsLoading(false);
      }
    },
    [castClient],
  );

  const playLocal = useCallback(async (scene: Scene, vol?: number) => {
    if (!SomaNative) return;
    setIsLoading(true);
    try {
      SomaNative.stop();
      await SomaNative.playScene(
        JSON.stringify(scene),
        vol ?? volumeRef.current,
      );
      setIsPlaying(true);
    } catch (e) {
      console.error("Playback failed:", e);
    } finally {
      setIsLoading(false);
    }
  }, []);

  const playScene = useCallback(
    async (scene: Scene, vol?: number) => {
      const v = vol ?? volumeRef.current;
      // Always stop local playback before starting anything
      if (SomaNative) SomaNative.stop();
      if (isCasting) {
        await playCast(scene, v);
      } else {
        await playLocal(scene, v);
      }
    },
    [isCasting, playCast, playLocal],
  );

  const stopScene = useCallback(() => {
    if (!SomaNative) return;
    // Always stop both local and cast playback
    SomaNative.stop();
    try {
      SomaNative.stopAudioServer();
    } catch {}
    if (castClient) {
      try {
        castClient.stop();
      } catch {}
    }
    setIsPlaying(false);
  }, [castClient]);

  const handleTogglePlay = () => {
    if (isPlaying) {
      stopScene();
    } else {
      playScene(selectedScene);
    }
  };

  const handleSceneSelect = (scene: Scene) => {
    setSelectedScene(scene);
    setShowSceneMenu(false);
    if (isPlaying) {
      playScene(scene);
    }
  };

  return (
    <View style={styles.container}>
      {/* Player Card */}
      <View style={styles.card}>
        {/* Title + Cast Button */}
        <View style={styles.header}>
          <View style={styles.titleRow}>
            <View style={{ flex: 1 }} />
            <View style={styles.titleCenter}>
              <Text style={styles.title}>Soma26</Text>
              <Text style={styles.subtitle}>NEURAL AUDIO ENGINE</Text>
            </View>
            <View style={styles.castButtonWrapper}>
              <CastButton style={styles.castButton} tintColor="#818cf8" />
            </View>
          </View>
          {castDevice && (
            <View style={styles.castStatus}>
              <View style={styles.castDot} />
              <Text style={styles.castStatusText}>
                {castDevice.friendlyName}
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
          <View style={[styles.playRing, isPlaying && styles.playRingActive]} />
          <TouchableOpacity
            style={[
              styles.playButton,
              isPlaying ? styles.playButtonStop : styles.playButtonPlay,
              (!isReady || isLoading) && styles.playButtonDisabled,
            ]}
            onPress={handleTogglePlay}
            disabled={!isReady || isLoading}
            activeOpacity={0.8}
          >
            {isLoading ? (
              <ActivityIndicator color="#fff" size="large" />
            ) : isPlaying ? (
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
            if (isPlaying && selectedScene) {
              playScene(selectedScene, v);
            }
          }}
        />

        {/* Stats */}
        <View style={styles.statsRow}>
          <View style={styles.statBox}>
            <Text style={styles.statLabel}>WAVE TYPE</Text>
            <Text style={styles.statValue}>
              {selectedScene.entrainment.wave_type}
            </Text>
          </View>
          <View style={styles.statBox}>
            <Text style={styles.statLabel}>BEAT FREQ</Text>
            <Text style={styles.statValue}>
              {selectedScene.entrainment.beat_hz} Hz
            </Text>
          </View>
        </View>

        {/* Status */}
        <Text style={styles.status}>
          {isCasting ? "CASTING" : isReady ? "ENGINE READY" : "INITIALIZING..."}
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

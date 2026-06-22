import SomaNativeModule from "./src/SomaNativeModule";

export default {
  /**
   * Initialize Android logging (call once at startup).
   */
  initLogging(): void {
    SomaNativeModule.initLogging();
  },

  /**
   * Play a focus texture from its JSON configuration.
   */
  async playFocus(jsonConfig: string, volume: number): Promise<void> {
    return SomaNativeModule.playFocus(jsonConfig, volume);
  },

  /**
   * Stop current playback.
   */
  stop(): void {
    SomaNativeModule.stop();
  },

  /**
   * Check if currently playing.
   */
  async isPlaying(): Promise<boolean> {
    return SomaNativeModule.isPlaying();
  },

  /**
   * Render a focus texture to WAV file (offline) for Cast playback.
   * Returns the file path.
   */
  async renderToWav(
    jsonConfig: string,
    volume: number,
    durationSecs: number,
  ): Promise<string> {
    return SomaNativeModule.renderToWav(jsonConfig, volume, durationSecs);
  },

  /**
   * Start a local HTTP server to serve rendered audio.
   * Returns the URL to use for Cast.
   */
  startAudioServer(filePath: string): string {
    return SomaNativeModule.startAudioServer(filePath);
  },

  /**
   * Stop the local HTTP audio server.
   */
  stopAudioServer(): void {
    SomaNativeModule.stopAudioServer();
  },

  /**
   * Get local WiFi IP address.
   */
  getDeviceIp(): string {
    return SomaNativeModule.getDeviceIp();
  },
};

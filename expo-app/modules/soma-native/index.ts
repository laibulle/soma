import SomaNativeModule from "./src/SomaNativeModule";

export default {
  /**
   * Initialize Android logging (call once at startup).
   */
  initLogging(): void {
    SomaNativeModule.initLogging();
  },

  /**
   * Play a scene from its JSON configuration.
   */
  async playScene(jsonConfig: string, volume: number): Promise<void> {
    return SomaNativeModule.playScene(jsonConfig, volume);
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
};

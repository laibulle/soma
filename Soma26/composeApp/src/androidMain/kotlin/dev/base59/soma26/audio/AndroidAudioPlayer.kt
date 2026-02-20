package dev.base59.soma26.audio

import android.util.Log
import uniffi.soma_android.SomaPlayer
import uniffi.soma_android.initLogging

/**
 * Android implementation of AudioPlayer that wraps the Rust SomaPlayer via UniFFI.
 *
 * Build the native library with: android/build_android_kmp.sh
 */
class AndroidAudioPlayer private constructor(
    private val player: SomaPlayer,
) : AudioPlayer {

    companion object {
        private const val TAG = "AndroidAudioPlayer"

        /**
         * Try to create an AndroidAudioPlayer.
         * Returns null if the native library is not available.
         */
        fun create(): AndroidAudioPlayer? {
            return try {
                // Load native library via System.loadLibrary to trigger JNI_OnLoad
                // which initializes the Android NDK context needed by cpal/oboe.
                // This must happen BEFORE any UniFFI calls.
                System.loadLibrary("soma_android")
                Log.d(TAG, "Native library loaded via System.loadLibrary")

                // Initialize Android logging so Rust logs appear in logcat
                initLogging()
                Log.d(TAG, "Rust logging initialized")

                // Create SomaPlayer instance
                val player = SomaPlayer()
                Log.d(TAG, "SomaPlayer created")

                AndroidAudioPlayer(player)
            } catch (e: UnsatisfiedLinkError) {
                Log.w(TAG, "Native library not found: ${e.message}")
                null
            } catch (e: Exception) {
                Log.e(TAG, "Failed to initialize audio player: ${e.message}", e)
                null
            }
        }
    }

    override val isPlaying: Boolean
        get() = try {
            player.isPlaying()
        } catch (e: Exception) {
            Log.e(TAG, "isPlaying failed: ${e.message}")
            false
        }

    override fun playScene(jsonConfig: String, volume: Float) {
        try {
            player.playScene(jsonConfig, volume)
            Log.d(TAG, "Playing scene with volume: $volume")
        } catch (e: Exception) {
            Log.e(TAG, "Failed to play scene: ${e.message}", e)
            throw RuntimeException("Playback failed: ${e.message}", e)
        }
    }

    override fun stop() {
        try {
            player.stop()
            Log.d(TAG, "Playback stopped")
        } catch (e: Exception) {
            Log.e(TAG, "Stop failed: ${e.message}")
        }
    }

    override fun getMetadata(): AudioPlayer.Metadata {
        return try {
            val meta = player.getMetadata()
            AudioPlayer.Metadata(
                title = meta.title,
                artist = meta.artist,
                isPlaying = meta.isPlaying,
            )
        } catch (e: Exception) {
            Log.e(TAG, "getMetadata failed: ${e.message}")
            AudioPlayer.Metadata(title = "Soma Focus", artist = "Soma Focus", isPlaying = false)
        }
    }
}

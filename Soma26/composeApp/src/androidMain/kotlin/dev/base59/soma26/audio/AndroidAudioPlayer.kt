package dev.base59.soma26.audio

import android.util.Log

/**
 * Android implementation of AudioPlayer that wraps the Rust SomaPlayer via UniFFI.
 *
 * Build the native library with: android/build_android_kmp.sh
 * This will generate UniFFI Kotlin bindings and copy native .so files.
 *
 * The player delegates to the UniFFI-generated code via reflection
 * to allow the app to compile even before the native library is built.
 */
class AndroidAudioPlayer private constructor(
    private val playerInstance: Any,
    private val playSceneMethod: java.lang.reflect.Method,
    private val stopMethod: java.lang.reflect.Method,
    private val isPlayingMethod: java.lang.reflect.Method,
    private val getMetadataMethod: java.lang.reflect.Method,
) : AudioPlayer {

    companion object {
        private const val TAG = "AndroidAudioPlayer"

        /**
         * Try to create an AndroidAudioPlayer.
         * Returns null if the native library is not available.
         */
        fun create(): AndroidAudioPlayer? {
            return try {
                // Load native library
                System.loadLibrary("soma_android")
                Log.d(TAG, "Native library loaded")

                // Initialize Android logging via UniFFI
                val topLevel = Class.forName("uniffi.soma_android.Soma_androidKt")
                val initLogging = topLevel.getMethod("initLogging")
                initLogging.invoke(null)
                Log.d(TAG, "Rust logging initialized")

                // Create SomaPlayer instance
                val playerClass = Class.forName("uniffi.soma_android.SomaPlayer")
                val playerInstance = playerClass.getDeclaredConstructor().newInstance()

                val playSceneMethod = playerClass.getMethod("playScene", String::class.java, Float::class.javaPrimitiveType)
                val stopMethod = playerClass.getMethod("stop")
                val isPlayingMethod = playerClass.getMethod("isPlaying")
                val getMetadataMethod = playerClass.getMethod("getMetadata")

                AndroidAudioPlayer(
                    playerInstance = playerInstance,
                    playSceneMethod = playSceneMethod,
                    stopMethod = stopMethod,
                    isPlayingMethod = isPlayingMethod,
                    getMetadataMethod = getMetadataMethod,
                )
            } catch (e: UnsatisfiedLinkError) {
                Log.w(TAG, "Native library not found: ${e.message}")
                Log.w(TAG, "Run android/build_android_kmp.sh to build it")
                null
            } catch (e: ClassNotFoundException) {
                Log.w(TAG, "UniFFI bindings not found: ${e.message}")
                Log.w(TAG, "Run android/build_android_kmp.sh to generate bindings")
                null
            } catch (e: Exception) {
                Log.e(TAG, "Failed to initialize audio player: ${e.message}", e)
                null
            }
        }
    }

    override val isPlaying: Boolean
        get() = try {
            isPlayingMethod.invoke(playerInstance) as Boolean
        } catch (e: Exception) {
            Log.e(TAG, "isPlaying failed: ${e.message}")
            false
        }

    override fun playScene(jsonConfig: String, volume: Float) {
        try {
            playSceneMethod.invoke(playerInstance, jsonConfig, volume)
            Log.d(TAG, "Playing scene with volume: $volume")
        } catch (e: java.lang.reflect.InvocationTargetException) {
            val cause = e.cause ?: e
            Log.e(TAG, "Failed to play scene: ${cause.message}")
            throw RuntimeException("Playback failed: ${cause.message}", cause)
        }
    }

    override fun stop() {
        try {
            stopMethod.invoke(playerInstance)
            Log.d(TAG, "Playback stopped")
        } catch (e: Exception) {
            Log.e(TAG, "Stop failed: ${e.message}")
        }
    }

    override fun getMetadata(): AudioPlayer.Metadata {
        return try {
            val meta = getMetadataMethod.invoke(playerInstance) ?: return defaultMetadata()
            val metaClass = meta::class.java

            val title = metaClass.getMethod("getTitle").invoke(meta) as? String ?: "Soma Focus"
            val artist = metaClass.getMethod("getArtist").invoke(meta) as? String ?: "Soma Focus"
            val playing = metaClass.getMethod("getIsPlaying").invoke(meta) as? Boolean ?: false

            AudioPlayer.Metadata(title = title, artist = artist, isPlaying = playing)
        } catch (e: Exception) {
            Log.e(TAG, "getMetadata failed: ${e.message}")
            defaultMetadata()
        }
    }

    private fun defaultMetadata() = AudioPlayer.Metadata(
        title = "Soma Focus",
        artist = "Soma Focus",
        isPlaying = false,
    )
}

package dev.base59.soma26.audio

/**
 * Platform-agnostic audio player interface.
 * On Android, this wraps the Rust SomaPlayer via UniFFI.
 */
interface AudioPlayer {
    val isPlaying: Boolean

    /**
     * Play a scene from a JSON configuration string.
     * @param jsonConfig The scene JSON (matching soma-core Scene format)
     * @param volume Volume level from 0.0 to 1.0
     */
    fun playScene(jsonConfig: String, volume: Float)

    /**
     * Stop the current playback.
     */
    fun stop()

    /**
     * Get current player metadata.
     */
    fun getMetadata(): Metadata

    data class Metadata(
        val title: String,
        val artist: String,
        val isPlaying: Boolean
    )
}

@file:OptIn(ExperimentalWasmJsInterop::class)

package dev.base59.soma26.audio

import kotlin.js.ExperimentalWasmJsInterop

/**
 * Calls the global somaPlayScene(json) JavaScript function.
 * This function is defined in the HTML page's init script,
 * which loads the Rust WASM SomaPlayer and handles
 * fetching atmosphere audio data before playing.
 */
@JsFun("(json) => { if (globalThis.somaPlayScene) globalThis.somaPlayScene(json); }")
private external fun jsPlayScene(json: String)

/**
 * Calls the global somaStop() JavaScript function.
 */
@JsFun("() => { if (globalThis.somaStop) globalThis.somaStop(); }")
private external fun jsStop()

/**
 * Opens the browser audio output device picker via navigator.mediaDevices.selectAudioOutput().
 * Falls back gracefully on unsupported browsers.
 */
@JsFun("() => { if (navigator.mediaDevices && navigator.mediaDevices.selectAudioOutput) { navigator.mediaDevices.selectAudioOutput().catch(e => console.warn('Audio output selection cancelled or failed:', e)); } else { console.log('selectAudioOutput not supported in this browser'); } }")
private external fun jsSelectAudioOutput()

/**
 * AudioPlayer implementation for Kotlin/WasmJs that delegates
 * to the Rust WASM audio engine via JavaScript interop.
 *
 * The Rust WASM module (soma-wasm) is initialized in index.html
 * before the Kotlin WASM loads, so the global bridge functions
 * are available by the time this class is used.
 */
class WasmAudioPlayer : AudioPlayer {
    private var _isPlaying = false

    override val isPlaying: Boolean get() = _isPlaying

    override fun playScene(jsonConfig: String, volume: Float) {
        jsPlayScene(jsonConfig)
        _isPlaying = true
    }

    override fun stop() {
        jsStop()
        _isPlaying = false
    }

    fun selectAudioOutput() {
        jsSelectAudioOutput()
    }

    override fun getMetadata(): AudioPlayer.Metadata {
        return AudioPlayer.Metadata(
            title = "Soma",
            artist = "Soma26",
            isPlaying = _isPlaying,
        )
    }
}

package dev.base59.soma26

import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.window.ComposeViewport
import dev.base59.soma26.audio.WasmAudioPlayer

@OptIn(ExperimentalComposeUiApi::class)
fun main() {
    val audioPlayer = WasmAudioPlayer()
    ComposeViewport {
        App(
            audioPlayer = audioPlayer,
            onAudioOutputClick = { audioPlayer.selectAudioOutput() },
        )
    }
}

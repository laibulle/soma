package dev.base59.soma26

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.Composable
import androidx.compose.ui.tooling.preview.Preview
import uniffi.android_glicol.GlicolPlayer
import uniffi.android_glicol.initLogging

class MainActivity : ComponentActivity() {
    private lateinit var glicolPlayer: GlicolPlayer

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)

        // Initialize library and player
        System.loadLibrary("android_glicol")
        initLogging()
        glicolPlayer = GlicolPlayer()

        val controller = object : AudioController {
            override fun play() = glicolPlayer.play()
            override fun stop() = glicolPlayer.stop()
            override fun updateCode(code: String) = glicolPlayer.updateCode(code)
            override fun isPlaying(): Boolean = glicolPlayer.isPlaying()
        }

        setContent {
            App(controller)
        }
    }
}

@Preview
@Composable
fun AppAndroidPreview() {
    App()
}

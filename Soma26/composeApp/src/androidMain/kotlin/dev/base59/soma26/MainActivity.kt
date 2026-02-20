package dev.base59.soma26

import android.os.Bundle
import android.util.Log
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import dev.base59.soma26.audio.AndroidAudioPlayer
import dev.base59.soma26.audio.AssetExtractor

class MainActivity : ComponentActivity() {

    companion object {
        private const val TAG = "MainActivity"
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)

        // Extract sound assets from APK to internal storage (for Rust engine)
        val assetExtractor = AssetExtractor(this)
        assetExtractor.extractSoundsIfNeeded()

        // Create audio player (returns null if native library is not available)
        val audioPlayer = AndroidAudioPlayer.create()
        if (audioPlayer == null) {
            Log.w(TAG, "Running in UI-only mode (no native audio library)")
        }

        setContent {
            App(
                audioPlayer = audioPlayer,
                resolveAudioPaths = { json -> assetExtractor.resolveAudioPaths(json) },
            )
        }
    }
}

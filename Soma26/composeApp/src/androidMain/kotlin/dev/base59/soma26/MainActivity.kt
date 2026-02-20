package dev.base59.soma26

import android.content.Intent
import android.os.Bundle
import android.provider.Settings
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
        val soundsDir = assetExtractor.extractSoundsIfNeeded()
        Log.i(TAG, "Sounds extracted to: $soundsDir")

        // List extracted files for debugging
        val soundFiles = java.io.File(soundsDir).walkTopDown().filter { it.isFile }.toList()
        Log.i(TAG, "Found ${soundFiles.size} sound files")
        soundFiles.forEach { Log.d(TAG, "  Sound: ${it.absolutePath}") }

        // Create audio player (returns null if native library is not available)
        val audioPlayer = AndroidAudioPlayer.create()
        if (audioPlayer != null) {
            Log.i(TAG, "AudioPlayer created successfully")
        } else {
            Log.w(TAG, "Running in UI-only mode (no native audio library)")
        }

        setContent {
            App(
                audioPlayer = audioPlayer,
                resolveAudioPaths = { json -> assetExtractor.resolveAudioPaths(json) },
                onAudioOutputClick = { openAudioOutputPicker() },
            )
        }
    }

    private fun openAudioOutputPicker() {
        try {
            // Open the Bluetooth/connected devices settings where
            // the user can switch audio output (speaker, Bluetooth, etc.)
            val intent = Intent(Settings.ACTION_BLUETOOTH_SETTINGS)
            startActivity(intent)
        } catch (e: Exception) {
            Log.w(TAG, "Could not open audio output settings", e)
        }
    }
}

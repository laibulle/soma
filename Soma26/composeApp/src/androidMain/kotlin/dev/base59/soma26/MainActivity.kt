package dev.base59.soma26

import android.os.Bundle
import android.util.Log
import android.widget.Toast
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

        try {
            // Initialize library and player
            System.loadLibrary("android_glicol")
            initLogging()
            glicolPlayer = GlicolPlayer()
            Log.d("Soma", "GlicolPlayer initialized successfully")
        } catch (e: Exception) {
            Log.e("Soma", "Failed to initialize Glicol", e)
            Toast.makeText(this, "Audio Init Failed: ${e.message}", Toast.LENGTH_LONG).show()
        }

        val controller = object : AudioController {
            override fun play() {
                try {
                    glicolPlayer.play()
                    Log.d("Soma", "Player.play() called")
                } catch (e: Exception) {
                    Log.e("Soma", "Play failed", e)
                    Toast.makeText(this@MainActivity, "Play Error: ${e.message}", Toast.LENGTH_SHORT).show()
                }
            }
            override fun stop() {
                try {
                    glicolPlayer.stop()
                    Log.d("Soma", "Player.stop() called")
                } catch (e: Exception) {
                    Log.e("Soma", "Stop failed", e)
                }
            }
            override fun updateCode(code: String) {
                try {
                    glicolPlayer.updateCode(code)
                } catch (e: Exception) {
                    Log.e("Soma", "Update code failed", e)
                }
            }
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

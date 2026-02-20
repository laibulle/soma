package com.soma26.app.model

import android.content.Context
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.AutoStories
import androidx.compose.material.icons.filled.Brush
import androidx.compose.material.icons.filled.Eco
import androidx.compose.material.icons.filled.Psychology
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import com.soma26.app.ui.theme.CreativePurple
import com.soma26.app.ui.theme.FocusBlue
import com.soma26.app.ui.theme.RelaxCyan
import com.soma26.app.ui.theme.StudyGreen
import java.io.File

enum class FocusActivity(
    val label: String,
    val icon: ImageVector,
    val color: Color,
    val jsonFileName: String,
) {
    DEEP_WORK(
        label = "Deep Work",
        icon = Icons.Default.Psychology,
        color = FocusBlue,
        jsonFileName = "focus.json",
    ),
    CREATIVE(
        label = "Creative",
        icon = Icons.Default.Brush,
        color = CreativePurple,
        jsonFileName = "creative.json",
    ),
    STUDY(
        label = "Study",
        icon = Icons.Default.AutoStories,
        color = StudyGreen,
        jsonFileName = "sleep.json",
    ),
    RELAX(
        label = "Relax",
        icon = Icons.Default.Eco,
        color = RelaxCyan,
        jsonFileName = "relax.json",
    );

    /**
     * Load scene JSON from assets and resolve relative audio file paths
     * to absolute paths pointing at files extracted into the app's internal storage.
     */
    fun loadSceneJson(context: Context): String? {
        return try {
            val json = context.assets.open(jsonFileName).bufferedReader().readText()
            resolveAudioFilePaths(context, json)
        } catch (e: Exception) {
            e.printStackTrace()
            null
        }
    }

    /**
     * Copy bundled sound files from assets to internal storage so the Rust
     * engine can open them by absolute path.
     */
    companion object {
        fun extractSoundsIfNeeded(context: Context) {
            val soundsDir = File(context.filesDir, "sounds/nature")
            if (soundsDir.exists() && (soundsDir.listFiles()?.isNotEmpty() == true)) return
            soundsDir.mkdirs()

            context.assets.list("sounds/nature")?.forEach { filename ->
                val dest = File(soundsDir, filename)
                if (!dest.exists()) {
                    context.assets.open("sounds/nature/$filename").use { input ->
                        dest.outputStream().use { output -> input.copyTo(output) }
                    }
                }
            }
        }
    }

    private fun resolveAudioFilePaths(context: Context, json: String): String {
        // Replace relative paths like "sounds/nature/foo.mp3" with absolute paths
        val regex = Regex(""""file"\s*:\s*"([^"]+)"""")
        return regex.replace(json) { match ->
            val relativePath = match.groupValues[1]
            val absolutePath = File(context.filesDir, relativePath).absolutePath
            """"file": "$absolutePath""""
        }
    }
}

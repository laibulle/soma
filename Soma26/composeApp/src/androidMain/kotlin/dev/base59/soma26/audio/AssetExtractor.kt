package dev.base59.soma26.audio

import android.content.Context
import android.util.Log
import java.io.File
import java.io.IOException

/**
 * Extracts sound assets from the APK assets to internal storage,
 * so the Rust audio engine can access them via filesystem paths.
 */
class AssetExtractor(private val context: Context) {

    companion object {
        private const val TAG = "AssetExtractor"
        private const val SOUNDS_DIR = "sounds"
    }

    /**
     * Get the base directory for extracted sounds.
     */
    val soundsBaseDir: String
        get() = File(context.filesDir, SOUNDS_DIR).absolutePath

    /**
     * Extract sound assets from APK to internal storage if not already present.
     * Returns the base directory path.
     */
    fun extractSoundsIfNeeded(): String {
        val targetDir = File(context.filesDir, SOUNDS_DIR)
        if (targetDir.exists() && targetDir.listFiles()?.isNotEmpty() == true) {
            Log.d(TAG, "Sounds already extracted to: ${targetDir.absolutePath}")
            return targetDir.absolutePath
        }

        Log.d(TAG, "Extracting sound assets...")
        try {
            extractAssetsRecursively(SOUNDS_DIR, targetDir)
            Log.d(TAG, "Sound assets extracted to: ${targetDir.absolutePath}")
        } catch (e: IOException) {
            Log.e(TAG, "Failed to extract sound assets: ${e.message}")
        }

        return targetDir.absolutePath
    }

    private fun extractAssetsRecursively(assetPath: String, targetDir: File) {
        val assetManager = context.assets
        val entries = assetManager.list(assetPath) ?: return

        if (entries.isEmpty()) {
            // It's a file, copy it
            val targetFile = targetDir
            targetFile.parentFile?.mkdirs()

            assetManager.open(assetPath).use { input ->
                targetFile.outputStream().use { output ->
                    input.copyTo(output)
                }
            }
            Log.d(TAG, "Extracted: $assetPath -> ${targetFile.absolutePath}")
        } else {
            // It's a directory, recurse
            targetDir.mkdirs()
            for (entry in entries) {
                extractAssetsRecursively(
                    "$assetPath/$entry",
                    File(targetDir, entry)
                )
            }
        }
    }

    /**
     * Resolve relative audio file paths in a scene JSON to absolute paths
     * pointing to the extracted sounds directory.
     */
    fun resolveAudioPaths(json: String): String {
        val baseDir = soundsBaseDir
        // The parent of soundsBaseDir (filesDir) is where we need to resolve from
        // since JSON paths look like "sounds/nature/file.mp3"
        val filesDir = context.filesDir.absolutePath
        return json.replace(Regex(""""file"\s*:\s*"([^"]+)"""")) { match ->
            val relativePath = match.groupValues[1]
            val absolutePath = "$filesDir/$relativePath"
            """"file": "$absolutePath""""
        }
    }
}

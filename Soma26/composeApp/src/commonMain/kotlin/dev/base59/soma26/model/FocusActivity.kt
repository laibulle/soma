package dev.base59.soma26.model

import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.MenuBook
import androidx.compose.material.icons.filled.Brush
import androidx.compose.material.icons.filled.Psychology
import androidx.compose.material.icons.filled.Spa
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector

enum class FocusActivity(
    val displayName: String,
    val icon: ImageVector,
    val accentColor: Color,
) {
    DEEP_WORK(
        displayName = "Deep Work",
        icon = Icons.Filled.Psychology,
        accentColor = Color(0xFF2196F3),
    ),
    CREATIVE(
        displayName = "Creative",
        icon = Icons.Filled.Brush,
        accentColor = Color(0xFF9C27B0),
    ),
    STUDY(
        displayName = "Study",
        icon = Icons.AutoMirrored.Filled.MenuBook,
        accentColor = Color(0xFF4CAF50),
    ),
    RELAX(
        displayName = "Relax",
        icon = Icons.Filled.Spa,
        accentColor = Color(0xFF00BCD4),
    );

    /**
     * Returns the raw scene JSON config for this activity.
     * Audio file paths are relative and must be resolved per-platform before use.
     */
    fun getSceneJson(): String = when (this) {
        DEEP_WORK -> DEEP_WORK_JSON
        CREATIVE -> CREATIVE_JSON
        STUDY -> STUDY_JSON
        RELAX -> RELAX_JSON
    }

    companion object {
        /**
         * Resolve relative audio file paths in a scene JSON to absolute paths.
         * @param json The raw scene JSON
         * @param soundsBaseDir The absolute path to the sounds directory on the filesystem
         */
        fun resolveAudioPaths(json: String, soundsBaseDir: String): String {
            return json.replace(Regex(""""file"\s*:\s*"([^"]+)"""")) { match ->
                val relativePath = match.groupValues[1]
                val absolutePath = "$soundsBaseDir/$relativePath"
                """"file": "$absolutePath""""
            }
        }

        private val DEEP_WORK_JSON = """
{
  "id": "focus_deep_work_01",
  "name": "Deep Work Flow",
  "description": "High-beta entrainment for intense concentration with minimal melodic distraction.",
  "tags": ["focus", "beta", "productivity", "coding"],
  "entrainment": {
    "carrier_hz": 200.0,
    "beat_hz": 16.0,
    "wave_type": "Beta",
    "modulation_depth": 0.25
  },
  "atmosphere": {
    "enabled": true,
    "type": "Pink",
    "filters": [{ "type": "lowpass", "freq": 400.0 }],
    "file": "sounds/nature/white-rainy-day-in-town-with-birds-singing-194011.mp3",
    "level": 0.3
  },
  "musical": {
    "enabled": true,
    "base_level": 0.8,
    "chord_interval_sec": 20.0,
    "progression": [["C2","E2","G2","C3"], ["A2","C3","E3","G3"]]
  },
  "melody": {
    "enabled": false,
    "instrument": "marimba",
    "scale": "pentatonic_c",
    "complexity": "low",
    "algorithm": "motif_loop",
    "volume": 0.2
  }
}
        """.trimIndent()

        private val CREATIVE_JSON = """
{
  "id": "creativity_flow_01",
  "name": "Creative Flow",
  "description": "Theta waves (6Hz) for insight and creative visualization. Rich, jazzy harmonies.",
  "tags": ["creativity", "theta", "flow", "art"],
  "entrainment": {
    "carrier_hz": 180.0,
    "beat_hz": 6.0,
    "wave_type": "Theta",
    "modulation_depth": 0.35
  },
  "atmosphere": {
    "enabled": true,
    "type": "Pink",
    "filters": [{ "type": "lowpass", "freq": 500.0 }],
    "file": "sounds/nature/green-water-drop.mp3",
    "level": 0.1
  },
  "musical": {
    "enabled": true,
    "base_level": 0.8,
    "chord_interval_sec": 8.0,
    "progression": [
      ["D3","F3","A3","C4"],
      ["G2","B2","D3","F3"],
      ["C3","E3","G3","B3"],
      ["F2","A2","C3","E3"]
    ]
  },
  "melody": {
    "enabled": false,
    "instrument": "glass",
    "scale": "pentatonic_c",
    "complexity": "low",
    "algorithm": "wandering",
    "volume": 0.2
  }
}
        """.trimIndent()

        private val STUDY_JSON = """
{
  "id": "sleep_deep_01",
  "name": "Deep Sleep",
  "description": "Delta waves (2.5Hz) for restorative sleep. Minimal melodic movement and dark timbre.",
  "tags": ["sleep", "delta", "rest", "night"],
  "entrainment": {
    "carrier_hz": 150.0,
    "beat_hz": 2.5,
    "wave_type": "Delta",
    "modulation_depth": 0.3
  },
  "atmosphere": {
    "enabled": true,
    "type": "Brown",
    "filters": [{ "type": "lowpass", "freq": 200.0 }],
    "file": "sounds/nature/brown-noise-soft.mp3",
    "level": 0.03
  },
  "musical": {
    "enabled": true,
    "base_level": 0.8,
    "chord_interval_sec": 30.0,
    "progression": [["C2","E2","G2","C3"], ["E2","G2","B2","E3"]]
  },
  "melody": {
    "enabled": false,
    "instrument": "soft_sine",
    "scale": "pentatonic_c",
    "complexity": "low",
    "algorithm": "sparse_pings"
  }
}
        """.trimIndent()

        private val RELAX_JSON = """
{
  "id": "relax_meditation_01",
  "name": "Deep Relaxation",
  "description": "Alpha waves (10Hz) for calm awareness and meditation. Slower harmonic rhythm.",
  "tags": ["relax", "alpha", "meditation", "calm"],
  "entrainment": {
    "carrier_hz": 200.0,
    "beat_hz": 10.0,
    "wave_type": "Alpha",
    "modulation_depth": 0.3
  },
  "atmosphere": {
    "enabled": true,
    "type": "Pink",
    "filters": [{ "type": "lowpass", "freq": 300.0 }],
    "file": "sounds/nature/green-relaxing-rain-water.mp3",
    "level": 0.3
  },
  "musical": {
    "enabled": true,
    "base_level": 0.8,
    "chord_interval_sec": 12.0,
    "progression": [
      ["F2","A2","C3","E3"],
      ["C3","E3","G3","B3"],
      ["A2","C3","E3","G3"],
      ["G2","B2","D3","F#3"]
    ]
  },
  "melody": {
    "enabled": false,
    "instrument": "soft_sine",
    "scale": "pentatonic_c",
    "complexity": "medium",
    "algorithm": "sparse_pings",
    "volume": 0.2
  }
}
        """.trimIndent()
    }
}

package dev.base59.soma26.viewmodel

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.base59.soma26.audio.AudioPlayer
import dev.base59.soma26.model.FocusActivity
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch

class PlayerViewModel(
    private val audioPlayer: AudioPlayer? = null,
    private val resolveAudioPaths: ((String) -> String)? = null,
) : ViewModel() {

    var isPlaying by mutableStateOf(false)
        private set

    var sessionTime by mutableLongStateOf(0L)
        private set

    var selectedActivity by mutableStateOf(FocusActivity.DEEP_WORK)

    var volume by mutableFloatStateOf(0.7f)
        private set

    var showVolumeControl by mutableStateOf(false)
        private set

    private var timerJob: Job? = null

    /**
     * Start playing the currently selected focus activity.
     */
    fun playFocus() {
        var json = selectedActivity.getSceneJson()

        // Resolve audio file paths for the current platform
        resolveAudioPaths?.let { resolve ->
            json = resolve(json)
        }

        try {
            if (audioPlayer != null) {
                audioPlayer.playScene(json, volume)
            }
        } catch (e: Exception) {
            e.printStackTrace()
        }

        // Always update UI state (even if audio player is unavailable)
        isPlaying = true
        startTimer()
    }

    /**
     * Stop playback.
     */
    fun stop() {
        audioPlayer?.stop()
        isPlaying = false
        stopTimer()
    }

    /**
     * Update volume. Restarts playback with new volume if currently playing.
     */
    fun updateVolume(newVolume: Float) {
        volume = newVolume.coerceIn(0f, 1f)
        if (isPlaying) {
            // Restart with the new volume (Rust engine doesn't support live volume changes)
            val currentTime = sessionTime
            audioPlayer?.stop()

            var json = selectedActivity.getSceneJson()
            resolveAudioPaths?.let { resolve -> json = resolve(json) }

            try {
                audioPlayer?.playScene(json, volume)
                sessionTime = currentTime // Preserve session time
            } catch (e: Exception) {
                println("Error updating volume: ${e.message}")
                isPlaying = false
                stopTimer()
            }
        }
    }

    /**
     * Toggle volume control visibility.
     */
    fun toggleVolumeControl() {
        showVolumeControl = !showVolumeControl
    }

    private fun startTimer() {
        stopTimer()
        sessionTime = 0L
        timerJob = viewModelScope.launch {
            while (isActive) {
                delay(1000L)
                sessionTime++
            }
        }
    }

    private fun stopTimer() {
        timerJob?.cancel()
        timerJob = null
        sessionTime = 0L
    }

    override fun onCleared() {
        super.onCleared()
        audioPlayer?.stop()
    }
}

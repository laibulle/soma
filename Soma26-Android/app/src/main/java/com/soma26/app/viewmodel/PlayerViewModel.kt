package com.soma26.app.viewmodel

import android.app.Application
import android.util.Log
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.soma26.app.model.FocusActivity
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import uniffi.soma_android.SomaPlayer
import uniffi.soma_android.initLogging

class PlayerViewModel(application: Application) : AndroidViewModel(application) {

    companion object {
        private const val TAG = "PlayerViewModel"
    }

    // ── Rust player ────────────────────────────────────────────────
    private val player: SomaPlayer

    init {
        // Initialize Rust logging → logcat
        try {
            initLogging()
        } catch (_: Exception) { /* already initialised */ }
        player = SomaPlayer()

        // Extract sound assets on first launch
        viewModelScope.launch(Dispatchers.IO) {
            FocusActivity.extractSoundsIfNeeded(application)
        }
    }

    // ── UI state ───────────────────────────────────────────────────
    private val _isPlaying = MutableStateFlow(false)
    val isPlaying: StateFlow<Boolean> = _isPlaying.asStateFlow()

    private val _selectedActivity = MutableStateFlow(FocusActivity.DEEP_WORK)
    val selectedActivity: StateFlow<FocusActivity> = _selectedActivity.asStateFlow()

    private val _volume = MutableStateFlow(0.7f)
    val volume: StateFlow<Float> = _volume.asStateFlow()

    private val _sessionSeconds = MutableStateFlow(0L)
    val sessionSeconds: StateFlow<Long> = _sessionSeconds.asStateFlow()

    private val _showVolumeControl = MutableStateFlow(false)
    val showVolumeControl: StateFlow<Boolean> = _showVolumeControl.asStateFlow()

    private var timerJob: Job? = null

    // ── Public API ─────────────────────────────────────────────────

    fun selectActivity(activity: FocusActivity) {
        _selectedActivity.value = activity
    }

    fun play() {
        val context = getApplication<Application>()
        val activity = _selectedActivity.value
        val json = activity.loadSceneJson(context) ?: run {
            Log.e(TAG, "Could not load scene config for ${activity.label}")
            return
        }

        viewModelScope.launch(Dispatchers.IO) {
            try {
                player.playScene(json, _volume.value)
                _isPlaying.value = true
                startTimer()
                Log.i(TAG, "Playing ${activity.label}")
            } catch (e: Exception) {
                Log.e(TAG, "Playback error", e)
            }
        }
    }

    fun stop() {
        player.stop()
        _isPlaying.value = false
        stopTimer()
    }

    fun setVolume(v: Float) {
        _volume.value = v.coerceIn(0f, 1f)
        if (_isPlaying.value) {
            // Restart with new volume (matches iOS behaviour)
            val savedTime = _sessionSeconds.value
            val activity = _selectedActivity.value
            val context = getApplication<Application>()
            val json = activity.loadSceneJson(context) ?: return
            viewModelScope.launch(Dispatchers.IO) {
                try {
                    player.stop()
                    player.playScene(json, _volume.value)
                    _sessionSeconds.value = savedTime
                } catch (e: Exception) {
                    Log.e(TAG, "Volume change error", e)
                }
            }
        }
    }

    fun toggleVolumeControl() {
        _showVolumeControl.value = !_showVolumeControl.value
    }

    // ── Timer ──────────────────────────────────────────────────────
    private fun startTimer() {
        stopTimer()
        _sessionSeconds.value = 0
        timerJob = viewModelScope.launch {
            while (true) {
                delay(1_000)
                _sessionSeconds.value += 1
            }
        }
    }

    private fun stopTimer() {
        timerJob?.cancel()
        timerJob = null
        _sessionSeconds.value = 0
    }

    override fun onCleared() {
        super.onCleared()
        player.stop()
    }
}

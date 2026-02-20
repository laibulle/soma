package com.soma26.app.ui

import androidx.compose.animation.*
import androidx.compose.foundation.layout.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.viewmodel.compose.viewModel
import com.soma26.app.ui.components.*
import com.soma26.app.viewmodel.PlayerViewModel

@Composable
fun Soma26App(
    modifier: Modifier = Modifier,
    viewModel: PlayerViewModel = viewModel(),
) {
    val isPlaying by viewModel.isPlaying.collectAsState()
    val selectedActivity by viewModel.selectedActivity.collectAsState()
    val sessionSeconds by viewModel.sessionSeconds.collectAsState()
    val volume by viewModel.volume.collectAsState()
    val showVolumeControl by viewModel.showVolumeControl.collectAsState()

    Box(modifier = modifier) {
        // Animated gradient background
        AnimatedGradientBackground(isPlaying = isPlaying)

        Column(
            modifier = Modifier
                .fillMaxSize()
                .statusBarsPadding()
                .navigationBarsPadding(),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Spacer(modifier = Modifier.height(32.dp))

            // Header
            HeaderView(sessionSeconds = sessionSeconds)

            Spacer(modifier = Modifier.weight(1f))

            // Main content
            AnimatedContent(
                targetState = isPlaying,
                transitionSpec = {
                    fadeIn() + scaleIn(initialScale = 0.9f) togetherWith
                            fadeOut() + scaleOut(targetScale = 0.9f)
                },
                label = "main-content",
            ) { playing ->
                if (playing) {
                    PlayingView(activity = selectedActivity)
                } else {
                    FocusSelectionView(
                        selectedActivity = selectedActivity,
                        onSelect = viewModel::selectActivity,
                    )
                }
            }

            Spacer(modifier = Modifier.weight(1f))

            // Bottom controls
            ControlsView(
                isPlaying = isPlaying,
                volume = volume,
                showVolumeControl = showVolumeControl,
                activityColor = selectedActivity.color,
                onPlay = viewModel::play,
                onStop = viewModel::stop,
                onToggleVolume = viewModel::toggleVolumeControl,
                onVolumeChange = viewModel::setVolume,
            )

            Spacer(modifier = Modifier.height(24.dp))
        }
    }
}

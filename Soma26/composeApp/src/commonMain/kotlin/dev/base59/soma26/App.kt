package dev.base59.soma26

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.base59.soma26.audio.AudioPlayer
import dev.base59.soma26.ui.components.AnimatedGradientBackground
import dev.base59.soma26.ui.components.ControlsView
import dev.base59.soma26.ui.components.FocusSelectionView
import dev.base59.soma26.ui.components.HeaderView
import dev.base59.soma26.ui.components.PlayingView
import dev.base59.soma26.ui.theme.SomaTheme
import dev.base59.soma26.viewmodel.PlayerViewModel

@Composable
fun App(
    audioPlayer: AudioPlayer? = null,
    resolveAudioPaths: ((String) -> String)? = null,
    onAudioOutputClick: () -> Unit = {},
    showAudioOutputButton: Boolean = true,
) {
    val viewModel = remember {
        PlayerViewModel(
            audioPlayer = audioPlayer,
            resolveAudioPaths = resolveAudioPaths,
        )
    }

    SomaTheme {
        Box(modifier = Modifier.fillMaxSize()) {
            // Animated gradient background
            AnimatedGradientBackground(isPlaying = viewModel.isPlaying)

            // Main content
            Column(
                horizontalAlignment = Alignment.CenterHorizontally,
                modifier = Modifier
                    .fillMaxSize()
                    .padding(top = 60.dp)
            ) {
                // Header with session timer
                HeaderView(sessionTime = viewModel.sessionTime)

                Spacer(modifier = Modifier.weight(1f))

                // Main content area - switches between selection and playing
                AnimatedContent(
                    targetState = viewModel.isPlaying,
                    transitionSpec = {
                        (fadeIn() + scaleIn(initialScale = 0.95f))
                            .togetherWith(fadeOut() + scaleOut(targetScale = 0.95f))
                    },
                    label = "mainContent"
                ) { playing ->
                    if (playing) {
                        PlayingView(
                            selectedActivity = viewModel.selectedActivity,
                        )
                    } else {
                        FocusSelectionView(
                            selectedActivity = viewModel.selectedActivity,
                            onActivitySelected = { viewModel.selectedActivity = it },
                        )
                    }
                }

                Spacer(modifier = Modifier.weight(1f))

                // Bottom controls
                ControlsView(
                    isPlaying = viewModel.isPlaying,
                    selectedActivity = viewModel.selectedActivity,
                    volume = viewModel.volume,
                    showVolumeControl = viewModel.showVolumeControl,
                    onPlay = { viewModel.playFocus() },
                    onStop = { viewModel.stop() },
                    onVolumeChange = { viewModel.updateVolume(it) },
                    onToggleVolumeControl = { viewModel.toggleVolumeControl() },
                    onAudioOutputClick = onAudioOutputClick,
                    showAudioOutputButton = showAudioOutputButton,
                    modifier = Modifier.padding(bottom = 40.dp)
                )
            }
        }
    }
}

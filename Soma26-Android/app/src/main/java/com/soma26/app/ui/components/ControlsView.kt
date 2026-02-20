package com.soma26.app.ui.components

import androidx.compose.animation.*
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.Stop
import androidx.compose.material.icons.filled.VolumeDown
import androidx.compose.material.icons.filled.VolumeMute
import androidx.compose.material.icons.filled.VolumeOff
import androidx.compose.material.icons.filled.VolumeUp
import androidx.compose.material3.Icon
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.scale
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

@Composable
fun ControlsView(
    isPlaying: Boolean,
    volume: Float,
    showVolumeControl: Boolean,
    activityColor: Color,
    onPlay: () -> Unit,
    onStop: () -> Unit,
    onToggleVolume: () -> Unit,
    onVolumeChange: (Float) -> Unit,
) {
    Column(horizontalAlignment = Alignment.CenterHorizontally) {
        // Volume panel
        AnimatedVisibility(
            visible = showVolumeControl,
            enter = fadeIn() + expandVertically(),
            exit = fadeOut() + shrinkVertically(),
        ) {
            VolumeControl(
                volume = volume,
                activityColor = activityColor,
                onVolumeChange = onVolumeChange,
            )
            Spacer(modifier = Modifier.height(24.dp))
        }

        // Main controls row
        Row(
            horizontalArrangement = Arrangement.spacedBy(40.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            // Volume button
            GlassCircleButton(
                icon = volumeIcon(volume),
                size = 60,
                onClick = onToggleVolume,
            )

            // Play / Stop button
            if (isPlaying) {
                GlassCircleButton(
                    icon = Icons.Default.Stop,
                    size = 80,
                    accentColor = Color(0xFFE74C3C),
                    onClick = onStop,
                )
            } else {
                GlassCircleButton(
                    icon = Icons.Default.PlayArrow,
                    size = 80,
                    accentColor = activityColor,
                    onClick = onPlay,
                )
            }

            // Placeholder for symmetry (AirPlay equivalent not needed on Android)
            Spacer(modifier = Modifier.size(60.dp))
        }
    }
}

@Composable
private fun GlassCircleButton(
    icon: ImageVector,
    size: Int,
    accentColor: Color = Color.White,
    onClick: () -> Unit,
) {
    val interactionSource = remember { MutableInteractionSource() }
    val isPressed by interactionSource.collectIsPressedAsState()
    val scale by animateFloatAsState(
        targetValue = if (isPressed) 0.92f else 1f,
        animationSpec = spring(dampingRatio = 0.6f),
        label = "btn-scale",
    )

    Box(
        contentAlignment = Alignment.Center,
        modifier = Modifier
            .size(size.dp)
            .scale(scale)
            .clip(CircleShape)
            .background(
                brush = Brush.linearGradient(
                    listOf(
                        accentColor.copy(alpha = 0.15f),
                        accentColor.copy(alpha = 0.05f),
                    )
                )
            )
            .background(Color.White.copy(alpha = 0.06f))
            .border(
                width = 1.5.dp,
                brush = Brush.linearGradient(
                    listOf(
                        accentColor.copy(alpha = 0.5f),
                        accentColor.copy(alpha = 0.2f),
                    )
                ),
                shape = CircleShape,
            )
            .clickable(
                interactionSource = interactionSource,
                indication = null,
                onClick = onClick,
            ),
    ) {
        Icon(
            imageVector = icon,
            contentDescription = null,
            tint = Color.White,
            modifier = Modifier.size((size * 0.4f).dp),
        )
    }
}

@Composable
private fun VolumeControl(
    volume: Float,
    activityColor: Color,
    onVolumeChange: (Float) -> Unit,
) {
    Column(
        horizontalAlignment = Alignment.CenterHorizontally,
        modifier = Modifier
            .padding(horizontal = 32.dp)
            .clip(RoundedCornerShape(24.dp))
            .background(Color.White.copy(alpha = 0.06f))
            .border(1.dp, Color.White.copy(alpha = 0.15f), RoundedCornerShape(24.dp))
            .padding(vertical = 20.dp, horizontal = 28.dp),
    ) {
        // Label
        Text(
            text = "VOLUME",
            fontSize = 12.sp,
            fontWeight = FontWeight.SemiBold,
            color = Color.White.copy(alpha = 0.7f),
            letterSpacing = 1.5.sp,
        )

        Spacer(modifier = Modifier.height(12.dp))

        // Slider row
        Row(verticalAlignment = Alignment.CenterVertically) {
            Icon(
                imageVector = Icons.Default.VolumeDown,
                contentDescription = null,
                tint = Color.White.copy(alpha = 0.5f),
                modifier = Modifier.size(20.dp),
            )

            Slider(
                value = volume,
                onValueChange = onVolumeChange,
                modifier = Modifier
                    .weight(1f)
                    .padding(horizontal = 8.dp),
                colors = SliderDefaults.colors(
                    thumbColor = activityColor,
                    activeTrackColor = activityColor.copy(alpha = 0.8f),
                    inactiveTrackColor = Color.White.copy(alpha = 0.1f),
                ),
            )

            Icon(
                imageVector = Icons.Default.VolumeUp,
                contentDescription = null,
                tint = Color.White.copy(alpha = 0.5f),
                modifier = Modifier.size(20.dp),
            )
        }

        Spacer(modifier = Modifier.height(8.dp))

        // Percentage
        Box(
            modifier = Modifier
                .clip(RoundedCornerShape(50))
                .background(activityColor.copy(alpha = 0.1f))
                .border(1.dp, activityColor.copy(alpha = 0.2f), RoundedCornerShape(50))
                .padding(horizontal = 16.dp, vertical = 6.dp),
        ) {
            Text(
                text = "${(volume * 100).toInt()}%",
                fontSize = 14.sp,
                fontWeight = FontWeight.Medium,
                fontFamily = FontFamily.Monospace,
                color = Color.White.copy(alpha = 0.8f),
                textAlign = TextAlign.Center,
            )
        }
    }
}

private fun volumeIcon(volume: Float): ImageVector = when {
    volume == 0f -> Icons.Default.VolumeOff
    volume < 0.33f -> Icons.Default.VolumeMute
    volume < 0.66f -> Icons.Default.VolumeDown
    else -> Icons.Default.VolumeUp
}

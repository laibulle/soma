package com.soma26.app.ui.components

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.*
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import com.soma26.app.ui.theme.*

@Composable
fun AnimatedGradientBackground(isPlaying: Boolean) {
    val transition = rememberInfiniteTransition(label = "bg")

    val offset by transition.animateFloat(
        initialValue = 0f,
        targetValue = 1f,
        animationSpec = infiniteRepeatable(
            tween(8000, easing = EaseInOutSine),
            RepeatMode.Reverse,
        ),
        label = "offset",
    )

    val c1 by animateColorAsState(
        targetValue = if (isPlaying) PlayingGradientStart else IdleGradientStart,
        animationSpec = tween(1000),
        label = "c1",
    )
    val c2 by animateColorAsState(
        targetValue = if (isPlaying) PlayingGradientMid else IdleGradientMid,
        animationSpec = tween(1000),
        label = "c2",
    )
    val c3 by animateColorAsState(
        targetValue = if (isPlaying) PlayingGradientEnd else IdleGradientEnd,
        animationSpec = tween(1000),
        label = "c3",
    )

    // Interpolate start / end positions for a gentle swaying gradient
    val startX = offset
    val startY = 1f - offset
    val endX = 1f - offset
    val endY = offset

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(
                brush = Brush.linearGradient(
                    colors = listOf(c1, c2, c3),
                    start = androidx.compose.ui.geometry.Offset(startX * 400f, startY * 800f),
                    end = androidx.compose.ui.geometry.Offset(endX * 400f, endY * 800f),
                )
            ),
    )
}

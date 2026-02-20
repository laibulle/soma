package dev.base59.soma26.ui.components

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color

@Composable
fun AnimatedGradientBackground(
    isPlaying: Boolean,
    modifier: Modifier = Modifier
) {
    val transition = rememberInfiniteTransition(label = "gradient")

    val animProgress by transition.animateFloat(
        initialValue = 0f,
        targetValue = 1f,
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = 8000, easing = LinearEasing),
            repeatMode = RepeatMode.Reverse
        ),
        label = "gradientShift"
    )

    // Animate colors based on playing state
    val color1 by animateColorAsState(
        targetValue = if (isPlaying) Color(0xFF1A237E).copy(alpha = 0.5f)
        else Color(0xFF1A237E).copy(alpha = 0.6f),
        animationSpec = tween(1000),
        label = "color1"
    )
    val color2 by animateColorAsState(
        targetValue = if (isPlaying) Color(0xFF4A148C).copy(alpha = 0.6f)
        else Color(0xFF0D47A1).copy(alpha = 0.5f),
        animationSpec = tween(1000),
        label = "color2"
    )
    val color3 by animateColorAsState(
        targetValue = if (isPlaying) Color(0xFF880E4F).copy(alpha = 0.5f)
        else Color(0xFF006064).copy(alpha = 0.4f),
        animationSpec = tween(1000),
        label = "color3"
    )

    Box(
        modifier = modifier
            .fillMaxSize()
            .background(Color(0xFF0D0D1A)) // Base dark color
            .background(
                Brush.linearGradient(
                    colors = listOf(color1, color2, color3),
                    start = Offset(
                        x = animProgress * 500f,
                        y = (1f - animProgress) * 500f
                    ),
                    end = Offset(
                        x = (1f - animProgress) * 1500f,
                        y = animProgress * 2000f
                    )
                )
            )
    )
}

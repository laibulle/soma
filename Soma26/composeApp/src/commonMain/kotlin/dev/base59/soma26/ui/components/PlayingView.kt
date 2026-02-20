package dev.base59.soma26.ui.components

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.blur
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.base59.soma26.model.FocusActivity
import kotlin.math.PI
import kotlin.math.sin

@Composable
fun PlayingView(
    selectedActivity: FocusActivity,
    modifier: Modifier = Modifier
) {
    Column(
        horizontalAlignment = Alignment.CenterHorizontally,
        modifier = modifier
    ) {
        // Icon with wave background
        Box(
            contentAlignment = Alignment.Center,
            modifier = Modifier.size(200.dp)
        ) {
            // Wave animation behind the icon
            SubtleWaveBackground(
                color = selectedActivity.accentColor,
                modifier = Modifier.size(200.dp)
            )

            // Outer glow
            Box(
                modifier = Modifier
                    .size(160.dp)
                    .background(
                        Brush.radialGradient(
                            colors = listOf(
                                selectedActivity.accentColor.copy(alpha = 0.3f),
                                selectedActivity.accentColor.copy(alpha = 0.1f),
                                Color.Transparent,
                            )
                        ),
                        shape = CircleShape,
                    )
                    .blur(20.dp)
            )

            // Main glass circle
            Box(
                contentAlignment = Alignment.Center,
                modifier = Modifier
                    .size(120.dp)
                    .background(
                        Color.White.copy(alpha = 0.08f),
                        shape = CircleShape
                    )
                    .background(
                        Brush.linearGradient(
                            colors = listOf(
                                selectedActivity.accentColor.copy(alpha = 0.2f),
                                selectedActivity.accentColor.copy(alpha = 0.05f),
                            )
                        ),
                        shape = CircleShape
                    )
                    .border(
                        width = 2.dp,
                        brush = Brush.linearGradient(
                            colors = listOf(
                                selectedActivity.accentColor.copy(alpha = 0.5f),
                                selectedActivity.accentColor.copy(alpha = 0.2f),
                            )
                        ),
                        shape = CircleShape
                    )
            ) {
                Icon(
                    imageVector = selectedActivity.icon,
                    contentDescription = selectedActivity.displayName,
                    tint = selectedActivity.accentColor,
                    modifier = Modifier.size(50.dp)
                )
            }
        }

        Spacer(modifier = Modifier.height(20.dp))

        // Activity name capsule
        Text(
            text = selectedActivity.displayName,
            fontSize = 24.sp,
            fontWeight = FontWeight.SemiBold,
            color = Color.White,
            modifier = Modifier
                .background(
                    Color.White.copy(alpha = 0.08f),
                    shape = CircleShape
                )
                .border(
                    width = 1.dp,
                    color = selectedActivity.accentColor.copy(alpha = 0.3f),
                    shape = CircleShape
                )
                .padding(horizontal = 32.dp, vertical = 12.dp)
        )
    }
}

@Composable
private fun SubtleWaveBackground(
    color: Color,
    modifier: Modifier = Modifier
) {
    val transition = rememberInfiniteTransition(label = "waves")

    val phase1 by transition.animateFloat(
        initialValue = 0f,
        targetValue = (2 * PI).toFloat(),
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = 4000, easing = LinearEasing),
            repeatMode = RepeatMode.Restart
        ),
        label = "wave1"
    )

    val phase2 by transition.animateFloat(
        initialValue = 0f,
        targetValue = (2 * PI).toFloat(),
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = 3000, easing = LinearEasing),
            repeatMode = RepeatMode.Restart
        ),
        label = "wave2"
    )

    val phase3 by transition.animateFloat(
        initialValue = 0f,
        targetValue = (2 * PI).toFloat(),
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = 2500, easing = LinearEasing),
            repeatMode = RepeatMode.Restart
        ),
        label = "wave3"
    )

    Canvas(modifier = modifier) {
        val width = size.width
        val height = size.height
        val midHeight = height / 2f

        // Draw three horizontal waves with different parameters
        drawWave(width, midHeight, phase1, amplitude = 20f, frequency = 1.5f, color.copy(alpha = 0.15f), strokeWidth = 2.5f)
        drawWave(width, midHeight, phase2, amplitude = 15f, frequency = 2.0f, color.copy(alpha = 0.12f), strokeWidth = 2.0f)
        drawWave(width, midHeight, phase3, amplitude = 10f, frequency = 2.5f, color.copy(alpha = 0.10f), strokeWidth = 1.5f)
    }
}

private fun androidx.compose.ui.graphics.drawscope.DrawScope.drawWave(
    width: Float,
    midHeight: Float,
    phase: Float,
    amplitude: Float,
    frequency: Float,
    color: Color,
    strokeWidth: Float
) {
    val path = Path()
    var started = false

    var x = 0f
    while (x <= width) {
        val relativeX = x / width
        val y = midHeight + (sin((relativeX * frequency * 2 * PI).toFloat() + phase) * amplitude)
        if (!started) {
            path.moveTo(x, y)
            started = true
        } else {
            path.lineTo(x, y)
        }
        x += 2f
    }

    drawPath(
        path = path,
        color = color,
        style = Stroke(
            width = strokeWidth,
            cap = StrokeCap.Round
        )
    )
}

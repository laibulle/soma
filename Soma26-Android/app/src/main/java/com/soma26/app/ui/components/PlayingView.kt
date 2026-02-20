package com.soma26.app.ui.components

import androidx.compose.animation.core.*
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.soma26.app.model.FocusActivity
import kotlin.math.sin

@Composable
fun PlayingView(activity: FocusActivity) {
    Column(
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        Box(contentAlignment = Alignment.Center) {
            // Wave background
            WaveBackground(
                color = activity.color,
                modifier = Modifier.size(200.dp),
            )

            // Outer glow ring – pulsing
            val pulseAnim = rememberInfiniteTransition(label = "pulse")
            val pulseScale by pulseAnim.animateFloat(
                initialValue = 1f,
                targetValue = 1.08f,
                animationSpec = infiniteRepeatable(
                    tween(2000, easing = EaseInOutSine),
                    RepeatMode.Reverse,
                ),
                label = "pulseScale",
            )

            Box(
                modifier = Modifier
                    .size((130 * pulseScale).dp)
                    .clip(CircleShape)
                    .background(activity.color.copy(alpha = 0.08f))
                    .border(1.5.dp, activity.color.copy(alpha = 0.25f), CircleShape),
            )

            // Main glass circle
            Box(
                contentAlignment = Alignment.Center,
                modifier = Modifier
                    .size(120.dp)
                    .clip(CircleShape)
                    .background(Color.White.copy(alpha = 0.08f))
                    .border(2.dp, activity.color.copy(alpha = 0.5f), CircleShape),
            ) {
                Icon(
                    imageVector = activity.icon,
                    contentDescription = activity.label,
                    tint = activity.color,
                    modifier = Modifier.size(50.dp),
                )
            }
        }

        Spacer(modifier = Modifier.height(24.dp))

        // Activity label pill
        Box(
            modifier = Modifier
                .clip(RoundedCornerShape(50))
                .background(Color.White.copy(alpha = 0.08f))
                .border(1.dp, activity.color.copy(alpha = 0.3f), RoundedCornerShape(50))
                .padding(horizontal = 32.dp, vertical = 12.dp),
        ) {
            Text(
                text = activity.label,
                fontSize = 24.sp,
                fontWeight = FontWeight.SemiBold,
                color = Color.White,
            )
        }
    }
}

@Composable
private fun WaveBackground(color: Color, modifier: Modifier = Modifier) {
    val transition = rememberInfiniteTransition(label = "waves")

    val phase1 by transition.animateFloat(
        initialValue = 0f,
        targetValue = (2 * Math.PI).toFloat(),
        animationSpec = infiniteRepeatable(tween(4000, easing = LinearEasing)),
        label = "phase1",
    )
    val phase2 by transition.animateFloat(
        initialValue = 0f,
        targetValue = (2 * Math.PI).toFloat(),
        animationSpec = infiniteRepeatable(tween(3000, easing = LinearEasing)),
        label = "phase2",
    )
    val phase3 by transition.animateFloat(
        initialValue = 0f,
        targetValue = (2 * Math.PI).toFloat(),
        animationSpec = infiniteRepeatable(tween(2500, easing = LinearEasing)),
        label = "phase3",
    )

    Canvas(modifier = modifier.alpha(0.5f)) {
        val w = size.width
        val h = size.height
        val midY = h / 2f

        fun drawWave(phase: Float, amplitude: Float, freq: Float, alpha: Float, strokeW: Float) {
            val path = androidx.compose.ui.graphics.Path()
            var started = false
            for (xInt in 0..w.toInt() step 2) {
                val x = xInt.toFloat()
                val relX = x / w
                val y = midY + sin((relX * freq * 2.0 * Math.PI + phase).toFloat()) * amplitude
                if (!started) { path.moveTo(x, y); started = true }
                else path.lineTo(x, y)
            }
            drawPath(path, color.copy(alpha = alpha), style = Stroke(width = strokeW, cap = StrokeCap.Round))
        }

        drawWave(phase1, 20f, 1.5f, 0.15f, 2.5f)
        drawWave(phase2, 15f, 2.0f, 0.12f, 2.0f)
        drawWave(phase3, 10f, 2.5f, 0.10f, 1.5f)
    }
}

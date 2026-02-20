package dev.base59.soma26.ui.components

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

@Composable
fun HeaderView(
    sessionTime: Long,
    modifier: Modifier = Modifier
) {
    Column(
        horizontalAlignment = Alignment.CenterHorizontally,
        modifier = modifier
    ) {
        Text(
            text = "Soma26",
            fontSize = 32.sp,
            fontWeight = FontWeight.Black,
            color = Color.White,
        )

        Spacer(modifier = Modifier.height(8.dp))

        AnimatedVisibility(
            visible = sessionTime > 0,
            enter = fadeIn(),
            exit = fadeOut()
        ) {
            Text(
                text = formatTime(sessionTime),
                fontSize = 18.sp,
                fontWeight = FontWeight.Medium,
                fontFamily = FontFamily.Monospace,
                color = Color.White.copy(alpha = 0.7f),
                modifier = Modifier
                    .background(
                        color = Color.White.copy(alpha = 0.1f),
                        shape = CircleShape
                    )
                    .padding(horizontal = 24.dp, vertical = 8.dp)
            )
        }
    }
}

private fun formatTime(seconds: Long): String {
    val minutes = seconds / 60
    val secs = seconds % 60
    val minStr = if (minutes < 10) "0$minutes" else "$minutes"
    val secStr = if (secs < 10) "0$secs" else "$secs"
    return "$minStr:$secStr"
}

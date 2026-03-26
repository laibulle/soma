package dev.base59.soma26

import androidx.compose.animation.*
import androidx.compose.animation.core.*
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

// Simple helper for logging in common code if needed, 
// but we'll rely on the platform to handle the controller calls.

data class AmbientTheme(
    val name: String,
    val description: String,
    val colorStart: Color,
    val colorEnd: Color,
    val glicolCode: String,
    val animationSpeed: Int = 4000
)

val ambients = listOf(
    AmbientTheme(
        "Deep Work",
        "High-beta entrainment for intense concentration.",
        Color(0xFF3B1006),
        Color(0xFF140200),
        "o: sin 192 >> mul 0.05; o: sin 208 >> mul 0.05;", // Simple stereo
        3000
    ),
    AmbientTheme(
        "Relaxation",
        "Theta entrainment for stress relief and calm.",
        Color(0xFF03332D),
        Color(0xFF00120F),
        "o: sin 147 >> mul 0.05; o: sin 153 >> mul 0.05;",
        5000
    ),
    AmbientTheme(
        "Deep Sleep",
        "Delta entrainment for restorative rest.",
        Color(0xFF070B2E),
        Color(0xFF01020A),
        "o: sin 99 >> mul 0.05; o: sin 101 >> mul 0.05;",
        6000
    ),
    AmbientTheme(
        "Creative",
        "Alpha entrainment for lateral thinking.",
        Color(0xFF2E072D),
        Color(0xFF0C010C),
        "o: sin 175 >> mul 0.05; o: sin 185 >> mul 0.05;",
        4000
    )
)

@Composable
fun App(audioController: AudioController? = null) {
    var selectedIndex by remember { mutableStateOf(0) }
    var isPlaying by remember { mutableStateOf(false) }
    
    val currentTheme = ambients[selectedIndex]

    val animatedStartColor by animateColorAsState(
        targetValue = currentTheme.colorStart,
        animationSpec = tween(1500)
    )
    val animatedEndColor by animateColorAsState(
        targetValue = currentTheme.colorEnd,
        animationSpec = tween(1500)
    )

    MaterialTheme {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .background(
                    brush = Brush.verticalGradient(
                        colors = listOf(animatedStartColor, animatedEndColor)
                    )
                )
        ) {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(vertical = 48.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.SpaceBetween
            ) {
                
                Text(
                    text = "SOMA",
                    style = MaterialTheme.typography.headlineMedium.copy(
                        fontWeight = FontWeight.Light,
                        letterSpacing = 8.sp
                    ),
                    color = Color.White.copy(alpha = 0.8f)
                )

                Box(
                    modifier = Modifier.weight(1f),
                    contentAlignment = Alignment.Center
                ) {
                    BreathingVisualizer(
                        isPlaying = isPlaying, 
                        color = animatedStartColor,
                        speedMs = currentTheme.animationSpeed
                    )
                }

                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 24.dp),
                    horizontalAlignment = Alignment.CenterHorizontally
                ) {
                    AnimatedContent(
                        targetState = currentTheme,
                        transitionSpec = {
                            fadeIn(tween(500)) togetherWith fadeOut(tween(500))
                        }
                    ) { theme ->
                        Column(horizontalAlignment = Alignment.CenterHorizontally) {
                            Text(
                                text = theme.name,
                                style = MaterialTheme.typography.displaySmall.copy(fontWeight = FontWeight.Medium),
                                color = Color.White
                            )
                            Spacer(modifier = Modifier.height(8.dp))
                            Text(
                                text = theme.description,
                                style = MaterialTheme.typography.bodyMedium,
                                color = Color.White.copy(alpha = 0.6f)
                            )
                        }
                    }
                    
                    Spacer(modifier = Modifier.height(32.dp))

                    // Using a standard Button for better touch target and reliability
                    Button(
                        onClick = {
                            if (isPlaying) {
                                audioController?.stop()
                                isPlaying = false
                            } else {
                                audioController?.updateCode(currentTheme.glicolCode)
                                audioController?.play()
                                isPlaying = true
                            }
                        },
                        shape = CircleShape,
                        colors = ButtonDefaults.buttonColors(
                            containerColor = Color.White,
                            contentColor = Color.Black
                        ),
                        modifier = Modifier.size(80.dp),
                        contentPadding = PaddingValues(0.dp)
                    ) {
                        Text(
                            text = if (isPlaying) "STOP" else "PLAY",
                            style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold)
                        )
                    }

                    Spacer(modifier = Modifier.height(48.dp))

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceEvenly
                    ) {
                        ambients.forEachIndexed { index, theme ->
                            val isSelected = index == selectedIndex
                            val indicatorAlpha by animateFloatAsState(if (isSelected) 1f else 0.3f)
                            
                            Column(
                                horizontalAlignment = Alignment.CenterHorizontally,
                                modifier = Modifier
                                    .clip(RoundedCornerShape(8.dp))
                                    .clickable {
                                        selectedIndex = index
                                        if (isPlaying) {
                                            audioController?.updateCode(ambients[index].glicolCode)
                                        }
                                    }
                                    .padding(8.dp)
                            ) {
                                Box(
                                    modifier = Modifier
                                        .size(12.dp)
                                        .clip(CircleShape)
                                        .background(Color.White.copy(alpha = indicatorAlpha))
                                )
                                Spacer(modifier = Modifier.height(8.dp))
                                Text(
                                    text = theme.name.split(" ").first(),
                                    style = MaterialTheme.typography.labelSmall,
                                    color = Color.White.copy(alpha = indicatorAlpha)
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun BreathingVisualizer(isPlaying: Boolean, color: Color, speedMs: Int) {
    val infiniteTransition = rememberInfiniteTransition(label = "breathing")
    
    val baseScale = if (isPlaying) 1.2f else 0.8f
    val baseAlpha = if (isPlaying) 0.6f else 0.1f

    val scale by infiniteTransition.animateFloat(
        initialValue = 0.8f,
        targetValue = baseScale,
        animationSpec = infiniteRepeatable(
            animation = tween(speedMs, easing = LinearOutSlowInEasing),
            repeatMode = RepeatMode.Reverse
        ),
        label = "scale"
    )

    val alpha by infiniteTransition.animateFloat(
        initialValue = 0.1f,
        targetValue = baseAlpha,
        animationSpec = infiniteRepeatable(
            animation = tween(speedMs, easing = LinearOutSlowInEasing),
            repeatMode = RepeatMode.Reverse
        ),
        label = "alpha"
    )

    Canvas(modifier = Modifier.size(250.dp)) {
        val center = center
        val baseRadius = size.minDimension / 4
        
        drawCircle(
            color = Color.White.copy(alpha = alpha * 0.4f),
            radius = baseRadius * scale,
            center = center
        )

        drawCircle(
            color = color.copy(alpha = alpha),
            radius = baseRadius * 1.8f * scale,
            center = center,
            style = Stroke(width = 2.dp.toPx())
        )
    }
}

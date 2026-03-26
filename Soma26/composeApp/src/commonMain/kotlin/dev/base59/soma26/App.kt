package dev.base59.soma26

import androidx.compose.animation.*
import androidx.compose.animation.core.*
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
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

data class AmbientTheme(
    val name: String,
    val description: String,
    val colorStart: Color,
    val colorEnd: Color,
    val glicolCode: String,
    val animationSpeed: Int = 4000 // duration of breath cycle
)

val ambients = listOf(
    AmbientTheme(
        "Deep Work",
        "High-beta entrainment for intense concentration.",
        Color(0xFF3B1006),
        Color(0xFF140200),
        """~gate: speed 2.0
>> seq 60 _60 _~a 48;
~a: choose 48 48 48 72 0 0 0
~amp: ~gate >> envperc 0.001 0.1;
~pit: ~gate
>> mul ##Math.pow(2, (60-69)/12) * 440#
// mix js to get 261.63
~lead: saw ~pit >> mul ~amp >> lpf ~mod 5.0
>> meta `
    output = input.map(|x|x*0.1);
    output
` // rhai script, same as "mul 0.1"
~mod: sin 0.2 >> mul 1300 >> add 1500;
out: ~lead >> add ~drum >> plate 0.1 // optional semicolon
~drum: speed 4.0 >> seq 60 >> sp \808bd;""",
        3000
    ),
    AmbientTheme(
        "Relaxation",
        "Theta entrainment for stress relief and calm.",
        Color(0xFF03332D),
        Color(0xFF00120F),
        """~gate: speed 2.0
>> seq 60 _60 _~a 48;
~a: choose 48 48 48 72 0 0 0
~amp: ~gate >> envperc 0.001 0.1;
~pit: ~gate
>> mul ##Math.pow(2, (60-69)/12) * 440#
// mix js to get 261.63
~lead: saw ~pit >> mul ~amp >> lpf ~mod 5.0
>> meta `
    output = input.map(|x|x*0.1);
    output
` // rhai script, same as "mul 0.1"
~mod: sin 0.2 >> mul 1300 >> add 1500;
out: ~lead >> add ~drum >> plate 0.1 // optional semicolon
~drum: speed 4.0 >> seq 60 >> sp \808bd;""",
        5000
    ),
    AmbientTheme(
        "Deep Sleep",
        "Delta entrainment for restorative rest.",
        Color(0xFF070B2E),
        Color(0xFF01020A),
        """~gate: speed 2.0
>> seq 60 _60 _~a 48;
~a: choose 48 48 48 72 0 0 0
~amp: ~gate >> envperc 0.001 0.1;
~pit: ~gate
>> mul ##Math.pow(2, (60-69)/12) * 440#
// mix js to get 261.63
~lead: saw ~pit >> mul ~amp >> lpf ~mod 5.0
>> meta `
    output = input.map(|x|x*0.1);
    output
` // rhai script, same as "mul 0.1"
~mod: sin 0.2 >> mul 1300 >> add 1500;
out: ~lead >> add ~drum >> plate 0.1 // optional semicolon
~drum: speed 4.0 >> seq 60 >> sp \808bd;""",
        6000
    ),
    AmbientTheme(
        "Creative",
        "Alpha entrainment for lateral thinking.",
        Color(0xFF2E072D),
        Color(0xFF0C010C),
        """~gate: speed 2.0
>> seq 60 _60 _~a 48;
~a: choose 48 48 48 72 0 0 0
~amp: ~gate >> envperc 0.001 0.1;
~pit: ~gate
>> mul ##Math.pow(2, (60-69)/12) * 440#
// mix js to get 261.63
~lead: saw ~pit >> mul ~amp >> lpf ~mod 5.0
>> meta `
    output = input.map(|x|x*0.1);
    output
` // rhai script, same as "mul 0.1"
~mod: sin 0.2 >> mul 1300 >> add 1500;
out: ~lead >> add ~drum >> plate 0.1 // optional semicolon
~drum: speed 4.0 >> seq 60 >> sp \808bd;""",
        4000
    )
)

@Composable
fun App(audioController: AudioController? = null) {
    var selectedIndex by remember { mutableStateOf(0) }
    var isPlaying by remember { mutableStateOf(audioController?.isPlaying() ?: false) }
    
    val currentTheme = ambients[selectedIndex]

    // Animate background colors smoothly when switching themes
    val animatedStartColor by animateColorAsState(
        targetValue = currentTheme.colorStart,
        animationSpec = tween(1500)
    )
    val animatedEndColor by animateColorAsState(
        targetValue = currentTheme.colorEnd,
        animationSpec = tween(1500)
    )

    MaterialTheme(
        colorScheme = darkColorScheme(
            background = animatedEndColor,
            surface = Color.Transparent,
            onBackground = Color.White,
            onSurface = Color.White
        )
    ) {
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
                
                // Top Header
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    Text(
                        text = "SOMA",
                        style = MaterialTheme.typography.headlineMedium.copy(
                            fontWeight = FontWeight.Light,
                            letterSpacing = 8.sp
                        ),
                        color = Color.White.copy(alpha = 0.8f)
                    )
                }

                // Central Visualizer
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

                // Bottom Controls
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 24.dp),
                    horizontalAlignment = Alignment.CenterHorizontally
                ) {
                    // Title and description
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

                    // Play/Pause Button
                    Surface(
                        shape = CircleShape,
                        color = Color.White,
                        contentColor = animatedEndColor,
                        modifier = Modifier
                            .size(72.dp)
                            .clickable {
                                if (isPlaying) {
                                    audioController?.stop()
                                    isPlaying = false
                                } else {
                                    audioController?.updateCode(currentTheme.glicolCode)
                                    audioController?.play()
                                    isPlaying = true
                                }
                            }
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Text(
                                text = if (isPlaying) "PAUSE" else "PLAY",
                                style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold)
                            )
                        }
                    }

                    Spacer(modifier = Modifier.height(48.dp))

                    // Selector Carousel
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
    val infiniteTransition = rememberInfiniteTransition()
    
    // Scale animation
    val scale by infiniteTransition.animateFloat(
        initialValue = 0.8f,
        targetValue = 1.2f,
        animationSpec = infiniteRepeatable(
            animation = tween(speedMs, easing = FastOutSlowInEasing),
            repeatMode = RepeatMode.Reverse
        )
    )

    // Opacity animation
    val alpha by infiniteTransition.animateFloat(
        initialValue = 0.2f,
        targetValue = 0.6f,
        animationSpec = infiniteRepeatable(
            animation = tween(speedMs, easing = FastOutSlowInEasing),
            repeatMode = RepeatMode.Reverse
        )
    )

    val actualScale = if (isPlaying) scale else 0.8f
    val actualAlpha = if (isPlaying) alpha else 0.1f

    // Smooth return to resting state when paused
    val animatedScale by animateFloatAsState(targetValue = actualScale, animationSpec = tween(1000))
    val animatedAlpha by animateFloatAsState(targetValue = actualAlpha, animationSpec = tween(1000))

    Canvas(modifier = Modifier.size(300.dp)) {
        val center = center
        val baseRadius = size.minDimension / 4
        
        // Inner glowing core
        drawCircle(
            color = Color.White.copy(alpha = animatedAlpha * 0.5f),
            radius = baseRadius * animatedScale,
            center = center
        )

        // Middle ring
        drawCircle(
            color = Color.White.copy(alpha = animatedAlpha * 0.3f),
            radius = baseRadius * 1.5f * animatedScale,
            center = center,
            style = Stroke(width = 2.dp.toPx())
        )

        // Outer expanding ring
        drawCircle(
            color = color.copy(alpha = animatedAlpha),
            radius = baseRadius * 2f * animatedScale,
            center = center,
            style = Stroke(width = 1.dp.toPx())
        )
    }
}

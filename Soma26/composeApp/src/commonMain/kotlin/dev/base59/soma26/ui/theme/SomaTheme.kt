package dev.base59.soma26.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

private val SomaDarkColorScheme = darkColorScheme(
    primary = Color(0xFF8B9CF7),
    onPrimary = Color(0xFF1A1A2E),
    primaryContainer = Color(0xFF1A1A2E),
    onPrimaryContainer = Color(0xFFE0E0FF),
    secondary = Color(0xFF9C27B0),
    onSecondary = Color.White,
    tertiary = Color(0xFF00BCD4),
    onTertiary = Color.White,
    background = Color(0xFF0D0D1A),
    onBackground = Color(0xFFE0E0E0),
    surface = Color(0xFF1A1A2E),
    onSurface = Color(0xFFE0E0E0),
    surfaceVariant = Color(0xFF2A2A3E),
    onSurfaceVariant = Color(0xFFB0B0C0),
)

@Composable
fun SomaTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    content: @Composable () -> Unit
) {
    // Always use dark theme for this ambient audio app
    MaterialTheme(
        colorScheme = SomaDarkColorScheme,
        content = content
    )
}

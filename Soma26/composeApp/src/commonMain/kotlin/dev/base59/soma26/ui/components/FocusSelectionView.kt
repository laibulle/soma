package dev.base59.soma26.ui.components

import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.scale
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.base59.soma26.model.FocusActivity

@Composable
fun FocusSelectionView(
    selectedActivity: FocusActivity,
    onActivitySelected: (FocusActivity) -> Unit,
    modifier: Modifier = Modifier
) {
    Column(
        horizontalAlignment = Alignment.CenterHorizontally,
        modifier = modifier
    ) {
        Text(
            text = "Choose Your Focus",
            fontSize = 28.sp,
            fontWeight = FontWeight.Bold,
            color = Color.White,
        )

        Spacer(modifier = Modifier.height(32.dp))

        LazyVerticalGrid(
            columns = GridCells.Fixed(2),
            contentPadding = PaddingValues(horizontal = 32.dp),
            horizontalArrangement = Arrangement.spacedBy(24.dp),
            verticalArrangement = Arrangement.spacedBy(24.dp),
        ) {
            items(FocusActivity.entries.toList()) { activity ->
                FocusCard(
                    activity = activity,
                    isSelected = selectedActivity == activity,
                    onClick = { onActivitySelected(activity) }
                )
            }
        }
    }
}

@Composable
private fun FocusCard(
    activity: FocusActivity,
    isSelected: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    val scale by animateFloatAsState(
        targetValue = if (isSelected) 1.05f else 1.0f,
        animationSpec = spring(
            dampingRatio = Spring.DampingRatioMediumBouncy,
            stiffness = Spring.StiffnessLow
        ),
        label = "cardScale"
    )

    val cardShape = RoundedCornerShape(24.dp)
    val borderAlpha = if (isSelected) 0.6f else 0.2f
    val bgAlpha = if (isSelected) 0.15f else 0.05f

    Column(
        horizontalAlignment = Alignment.CenterHorizontally,
        modifier = modifier
            .scale(scale)
            .height(160.dp)
            .fillMaxWidth()
            .shadow(
                elevation = if (isSelected) 20.dp else 10.dp,
                shape = cardShape,
                ambientColor = if (isSelected) activity.accentColor.copy(alpha = 0.3f) else Color.Black.copy(alpha = 0.1f),
                spotColor = if (isSelected) activity.accentColor.copy(alpha = 0.3f) else Color.Black.copy(alpha = 0.1f),
            )
            .clip(cardShape)
            .background(
                Brush.linearGradient(
                    colors = listOf(
                        activity.accentColor.copy(alpha = bgAlpha),
                        activity.accentColor.copy(alpha = bgAlpha * 0.3f)
                    )
                )
            )
            .background(Color.White.copy(alpha = 0.05f))
            .border(
                width = if (isSelected) 2.dp else 1.dp,
                brush = Brush.linearGradient(
                    colors = listOf(
                        if (isSelected) activity.accentColor.copy(alpha = borderAlpha)
                        else Color.White.copy(alpha = 0.2f),
                        if (isSelected) activity.accentColor.copy(alpha = borderAlpha * 0.5f)
                        else Color.White.copy(alpha = 0.1f),
                    )
                ),
                shape = cardShape,
            )
            .clickable(onClick = onClick)
            .padding(16.dp),
    ) {
        Spacer(modifier = Modifier.weight(1f))

        // Icon with circle background
        Box(
            contentAlignment = Alignment.Center,
            modifier = Modifier
                .size(70.dp)
                .background(
                    color = activity.accentColor.copy(alpha = 0.2f),
                    shape = CircleShape
                )
                .border(
                    width = 2.dp,
                    color = activity.accentColor.copy(alpha = 0.4f),
                    shape = CircleShape
                )
        ) {
            Icon(
                imageVector = activity.icon,
                contentDescription = activity.displayName,
                tint = activity.accentColor,
                modifier = Modifier.size(32.dp)
            )
        }

        Spacer(modifier = Modifier.height(16.dp))

        Text(
            text = activity.displayName,
            fontSize = 16.sp,
            fontWeight = FontWeight.SemiBold,
            color = Color.White,
        )

        Spacer(modifier = Modifier.weight(1f))
    }
}

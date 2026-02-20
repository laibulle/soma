package com.soma26.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.ui.Modifier
import com.soma26.app.ui.Soma26App
import com.soma26.app.ui.theme.Soma26Theme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            Soma26Theme {
                Soma26App(modifier = Modifier.fillMaxSize())
            }
        }
    }
}

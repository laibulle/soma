package dev.base59.soma26

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import org.jetbrains.compose.resources.painterResource

import soma26.composeapp.generated.resources.Res
import soma26.composeapp.generated.resources.compose_multiplatform

@Composable
@Preview
fun App(audioController: AudioController? = null) {
    MaterialTheme {
        val scrollState = rememberScrollState()
        var showContent by remember { mutableStateOf(false) }
        
        val presets = mapOf(
            "Deep Work" to """// Deep Work: Beta 16Hz
~b: sin 192 | sin 208 >> mul 0.05;
~atm: pinknoise >> lpf 400 1.0 >> mul 0.1;
~pad: saw 65.4 >> lpf 200 1.0 >> mul 0.1;
o: mix ~b ~atm ~pad;""",
            
            "Deep Sleep" to """// Deep Sleep: Delta 2Hz
~b: sin 99 | sin 101 >> mul 0.05;
~atm: pinknoise >> lpf 150 1.0 >> mul 0.15;
~drone: sin 55 >> mul 0.1;
o: mix ~b ~atm ~drone;""",
            
            "Relaxation" to """// Relaxation: Theta 6Hz
~b: sin 147 | sin 153 >> mul 0.05;
~atm: pinknoise >> lpf 600 1.0 >> mul 0.08;
~pad: saw 110 >> lpf 400 1.0 >> mul 0.08;
o: mix ~b ~atm ~pad;""",
            
            "Creative" to """// Creative: Alpha 10Hz
~b: sin 175 | sin 185 >> mul 0.05;
~pad1: triangle 110 >> mul 0.05;
~pad2: triangle 164.8 >> mul 0.05;
~pad3: triangle 196 >> mul 0.05;
o: mix ~b ~pad1 ~pad2 ~pad3;"""
        )

        var glicolCode by remember { mutableStateOf(TextFieldValue(presets["Deep Work"]!!)) }
        var isPlaying by remember { mutableStateOf(audioController?.isPlaying() ?: false) }

        Column(
            modifier = Modifier
                .background(MaterialTheme.colorScheme.primaryContainer)
                .safeContentPadding()
                .fillMaxSize()
                .verticalScroll(scrollState),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Text("Soma Glicol", style = MaterialTheme.typography.headlineMedium)
            
            Spacer(modifier = Modifier.height(16.dp))

            // Preset Buttons
            Text("Ambients", style = MaterialTheme.typography.titleMedium)
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                presets.keys.forEach { name ->
                    Button(
                        onClick = {
                            glicolCode = TextFieldValue(presets[name]!!)
                            audioController?.updateCode(presets[name]!!)
                        },
                        modifier = Modifier.weight(1f),
                        contentPadding = PaddingValues(4.dp)
                    ) {
                        Text(name, style = MaterialTheme.typography.labelSmall)
                    }
                }
            }

            Spacer(modifier = Modifier.height(16.dp))

            OutlinedTextField(
                value = glicolCode,
                onValueChange = { 
                    glicolCode = it
                    audioController?.updateCode(it.text)
                },
                label = { Text("Glicol Code") },
                modifier = Modifier.fillMaxWidth().padding(16.dp),
                minLines = 5
            )

            Row(horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                Button(
                    onClick = { 
                        audioController?.play()
                        isPlaying = true
                    },
                    colors = ButtonDefaults.buttonColors(
                        containerColor = if (isPlaying) MaterialTheme.colorScheme.secondary else MaterialTheme.colorScheme.primary
                    )
                ) {
                    Text(if (isPlaying) "Playing..." else "Start")
                }
                Button(onClick = { 
                    audioController?.stop()
                    isPlaying = false
                }) {
                    Text("Stop")
                }
            }

            Spacer(modifier = Modifier.height(32.dp))

            Button(onClick = { showContent = !showContent }) {
                Text(if (showContent) "Hide Info" else "Show Info")
            }
            
            AnimatedVisibility(showContent) {
                val greeting = remember { Greeting().greet() }
                Column(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Image(painterResource(Res.drawable.compose_multiplatform), null)
                    Text("Compose: $greeting")
                }
            }
        }
    }
}

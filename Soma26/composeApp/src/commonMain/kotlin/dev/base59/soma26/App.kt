package dev.base59.soma26

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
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
        var showContent by remember { mutableStateOf(false) }
        var glicolCode by remember { mutableStateOf(TextFieldValue("o: sin 440 >> mul 0.1")) }
        var isPlaying by remember { mutableStateOf(audioController?.isPlaying() ?: false) }

        Column(
            modifier = Modifier
                .background(MaterialTheme.colorScheme.primaryContainer)
                .safeContentPadding()
                .fillMaxSize(),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Text("Glicol Experimental", style = MaterialTheme.typography.headlineMedium)
            
            Spacer(modifier = Modifier.height(16.dp))

            OutlinedTextField(
                value = glicolCode,
                onValueChange = { 
                    glicolCode = it
                    audioController?.updateCode(it.text)
                },
                label = { Text("Glicol Code") },
                modifier = Modifier.fillMaxWidth().padding(16.dp),
                minLines = 3
            )

            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = { 
                    audioController?.play()
                    isPlaying = audioController?.isPlaying() ?: true
                }) {
                    Text("Play")
                }
                Button(onClick = { 
                    audioController?.stop()
                    isPlaying = audioController?.isPlaying() ?: false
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

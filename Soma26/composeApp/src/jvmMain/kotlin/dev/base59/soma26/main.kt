package dev.base59.soma26

import androidx.compose.ui.window.Window
import androidx.compose.ui.window.application
import uniffi.native_glicol.GlicolPlayer
import uniffi.native_glicol.initLogging
import java.io.File

fun main() {
    // Determine the library extension based on OS
    val osName = System.getProperty("os.name").lowercase()
    val libName = "native_glicol"
    val libExtension = if (osName.contains("mac")) "dylib" else if (osName.contains("win")) "dll" else "so"
    
    // Attempt to load the library from resources or a known path
    try {
        // For JNA to find it in resources, it usually needs to be in the classpath
        // Or we can provide an absolute path
        val libFile = File("composeApp/src/jvmMain/resources/libnative_glicol.$libExtension")
        if (libFile.exists()) {
            System.setProperty("jna.library.path", libFile.parentFile.absolutePath)
        }
        
        initLogging()
        val glicolPlayer = GlicolPlayer()

        val controller = object : AudioController {
            override fun play() = glicolPlayer.play()
            override fun stop() = glicolPlayer.stop()
            override fun updateCode(code: String) = glicolPlayer.updateCode(code)
            override fun isPlaying(): Boolean = glicolPlayer.isPlaying()
        }

        application {
            Window(
                onCloseRequest = ::exitApplication,
                title = "Soma26",
            ) {
                App(controller)
            }
        }
    } catch (e: Exception) {
        println("Failed to initialize Glicol: ${e.message}")
        e.printStackTrace()
        
        // Fallback to no-audio app
        application {
            Window(
                onCloseRequest = ::exitApplication,
                title = "Soma26 (Audio Disabled)",
            ) {
                App(null)
            }
        }
    }
}

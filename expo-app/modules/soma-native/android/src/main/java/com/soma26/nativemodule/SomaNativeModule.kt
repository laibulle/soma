package com.soma26.nativemodule

import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition
import uniffi.soma_android.SomaPlayer
import uniffi.soma_android.initLogging
import java.io.File
import java.net.Inet4Address
import java.net.NetworkInterface

class SomaNativeModule : Module() {
    private var player: SomaPlayer? = null
    private var audioServer: AudioHttpServer? = null

    companion object {
        private const val HTTP_PORT = 38726
    }

    override fun definition() = ModuleDefinition {
        Name("SomaNative")

        // Load the native Rust library
        OnCreate {
            System.loadLibrary("soma_android")
            player = SomaPlayer()
        }

        Function("initLogging") {
            initLogging()
        }

        AsyncFunction("playFocus") { jsonConfig: String, volume: Double ->
            player?.playFocus(jsonConfig, volume.toFloat())
        }

        Function("stop") {
            player?.stop()
        }

        AsyncFunction("isPlaying") {
            player?.isPlaying() ?: false
        }

        /**
         * Render a focus texture to WAV file (offline) for Cast playback.
         * Returns the file path.
         */
        AsyncFunction("renderToWav") { jsonConfig: String, volume: Double, durationSecs: Int ->
            val cacheDir = appContext.reactContext?.cacheDir
                ?: throw Exception("No cache directory available")
            val outFile = File(cacheDir, "soma_cast_audio.wav")
            player?.renderToWav(
                jsonConfig,
                volume.toFloat(),
                durationSecs.toUInt(),
                outFile.absolutePath
            )
            outFile.absolutePath
        }

        /**
         * Start a local HTTP server serving the rendered audio file.
         * Returns the URL to use for casting (e.g., http://192.168.1.5:38726/audio.wav)
         */
        Function("startAudioServer") { filePath: String ->
            stopHttpServer()
            val server = AudioHttpServer(HTTP_PORT)
            server.audioFile = File(filePath)
            server.start()
            audioServer = server

            val ip = getLocalIpAddress()
            "http://$ip:$HTTP_PORT/audio.wav"
        }

        /**
         * Stop the local HTTP audio server.
         */
        Function("stopAudioServer") {
            stopHttpServer()
        }

        /**
         * Get the device's local WiFi IP address.
         */
        Function("getDeviceIp") {
            getLocalIpAddress()
        }

        OnDestroy {
            player?.stop()
            player = null
            stopHttpServer()
        }
    }

    private fun stopHttpServer() {
        audioServer?.stop()
        audioServer = null
    }

    private fun getLocalIpAddress(): String {
        try {
            val interfaces = NetworkInterface.getNetworkInterfaces()
            while (interfaces.hasMoreElements()) {
                val networkInterface = interfaces.nextElement()
                if (networkInterface.isLoopback || !networkInterface.isUp) continue
                val addresses = networkInterface.inetAddresses
                while (addresses.hasMoreElements()) {
                    val addr = addresses.nextElement()
                    if (addr is Inet4Address && !addr.isLoopbackAddress) {
                        return addr.hostAddress ?: "127.0.0.1"
                    }
                }
            }
        } catch (_: Exception) {}
        return "127.0.0.1"
    }
}

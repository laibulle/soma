package com.soma26.nativemodule

import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition
import uniffi.soma_android.SomaPlayer
import uniffi.soma_android.initLogging

class SomaNativeModule : Module() {
    private var player: SomaPlayer? = null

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

        AsyncFunction("playScene") { jsonConfig: String, volume: Double ->
            player?.playScene(jsonConfig, volume.toFloat())
        }

        Function("stop") {
            player?.stop()
        }

        AsyncFunction("isPlaying") {
            player?.isPlaying() ?: false
        }

        OnDestroy {
            player?.stop()
            player = null
        }
    }
}

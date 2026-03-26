package dev.base59.soma26

interface AudioController {
    fun play()
    fun stop()
    fun updateCode(code: String)
    fun isPlaying(): Boolean
}

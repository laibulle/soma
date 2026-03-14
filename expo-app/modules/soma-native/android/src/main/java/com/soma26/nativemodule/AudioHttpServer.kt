package com.soma26.nativemodule

import fi.iki.elonen.NanoHTTPD
import java.io.File
import java.io.FileInputStream

/**
 * Lightweight HTTP server that serves a WAV file for Google Cast playback.
 * Uses NanoHTTPD to avoid any external server dependency.
 */
class AudioHttpServer(port: Int) : NanoHTTPD(port) {

    @Volatile
    var audioFile: File? = null

    override fun serve(session: IHTTPSession): Response {
        val file = audioFile
        if (file == null || !file.exists()) {
            return newFixedLengthResponse(
                Response.Status.NOT_FOUND,
                MIME_PLAINTEXT,
                "No audio available"
            )
        }

        val fis = FileInputStream(file)
        val fileLen = file.length()

        return newFixedLengthResponse(
            Response.Status.OK,
            "audio/wav",
            fis,
            fileLen
        )
    }
}

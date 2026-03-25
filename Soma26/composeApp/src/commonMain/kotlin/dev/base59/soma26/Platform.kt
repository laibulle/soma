package dev.base59.soma26

interface Platform {
    val name: String
}

expect fun getPlatform(): Platform
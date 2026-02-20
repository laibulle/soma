# Soma26 Android

Native Android app built with Jetpack Compose, powered by the Soma Rust audio engine via [UniFFI](https://mozilla.github.io/uniffi-rs/).

## Architecture

```
Soma26-Android/
├── app/
│   └── src/main/
│       ├── java/com/soma26/app/
│       │   ├── MainActivity.kt          # Entry point
│       │   ├── model/FocusActivity.kt   # Activity enum + JSON loading
│       │   ├── viewmodel/PlayerViewModel.kt
│       │   ├── playback/AudioPlaybackService.kt
│       │   └── ui/
│       │       ├── Soma26App.kt         # Root composable
│       │       ├── theme/               # Colors & theme  
│       │       └── components/          # HeaderView, FocusSelectionView,
│       │                                  PlayingView, ControlsView,
│       │                                  AnimatedGradientBackground
│       ├── assets/                      # Scene JSONs + sound files
│       └── res/                         # Drawables, strings, themes
└── gradle/
```

## Prerequisites

1. **Android NDK** — install via Android Studio SDK Manager
2. **Rust Android targets**:
   ```bash
   rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
   ```
3. **cargo-ndk**:
   ```bash
   cargo install cargo-ndk
   ```

## Building the Rust library

From the repo root:

```bash
export ANDROID_NDK_HOME=$HOME/Android/Sdk/ndk/<version>

# Build the shared library for all target ABIs
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 \
    -o Soma26-Android/app/src/main/jniLibs \
    build --release -p soma-android
```

## Generating Kotlin bindings

```bash
cargo run -p soma-android --bin uniffi-bindgen generate \
    --library target/aarch64-linux-android/release/libsoma_android.so \
    --language kotlin \
    --out-dir Soma26-Android/app/src/main/java
```

This produces `uniffi/soma_android/*.kt` under the source set.

## Building the Android app

Open `Soma26-Android/` in Android Studio and build normally, or:

```bash
cd Soma26-Android
./gradlew assembleDebug
```

## Features (mirroring the iOS app)

- **4 focus activities**: Deep Work, Creative, Study, Relax
- **Animated gradient background** that shifts when playing
- **Glass-morphism UI** with wave animations
- **Volume control** with slider
- **Session timer** (MM:SS)
- **Foreground service** for background audio playback
- **Rust-powered audio engine** — binaural beats, atmosphere, musical chords

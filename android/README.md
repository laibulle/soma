# soma-android

Rust crate that exposes the Soma audio engine to Android via [UniFFI](https://mozilla.github.io/uniffi-rs/) (Kotlin bindings).

## Prerequisites

Install the Android NDK and the Rust targets you need:

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
```

Install `cargo-ndk` to simplify cross-compilation:

```bash
cargo install cargo-ndk
```

Set `ANDROID_NDK_HOME` (or `NDK_HOME`) to your NDK path, e.g.:

```bash
export ANDROID_NDK_HOME=$HOME/Android/Sdk/ndk/<version>
```

## Building the shared library

Build for the common Android ABIs:

```bash
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -o ./jniLibs build --release -p soma-android
```

This outputs `.so` files into `jniLibs/<abi>/libsoma_android.so`.

## Generating Kotlin bindings

```bash
cargo run -p soma-android --bin uniffi-bindgen generate --library target/aarch64-linux-android/release/libsoma_android.so --language kotlin --out-dir ./generated
```

Copy the generated Kotlin sources into your Android project's `src/main/java` (or `src/main/kotlin`) directory.

## Integration

1. Copy `jniLibs/` into your Android module's `src/main/`.
2. Copy the generated Kotlin bindings into your source set.
3. Use the API:

```kotlin
import uniffi.soma_android.*

// Optional: initialize logcat logging from Rust
initLogging()

val player = SomaPlayer()
player.playDefaultFocus(0.8f)

// Later…
player.stop()
```

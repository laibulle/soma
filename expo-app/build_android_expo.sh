#!/usr/bin/env bash
set -euo pipefail

# ─── Build Rust native library for Soma26 Expo (Android) ────────
#
# Builds soma-android .so files and copies them + UniFFI Kotlin
# bindings into the Expo native module structure.
#
# Prerequisites:
#   - Rust toolchain (rustup)
#   - Android NDK (set ANDROID_NDK_HOME)
#   - cargo-ndk (auto-installed if missing)
#
# Usage:
#   ./expo-app/build_android_expo.sh

ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-${HOME}/Library/Android/sdk/ndk/27.2.12479018}"

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

# Expo native module paths
MODULE_DIR="${SCRIPT_DIR}/modules/soma-native"
JNILIBS_DIR="${MODULE_DIR}/android/jniLibs"
KOTLIN_OUT_DIR="${MODULE_DIR}/android/src/main/java"

# ─── Preflight checks ───────────────────────────────────────────
if [ ! -d "$ANDROID_NDK_HOME" ]; then
    # Try common macOS path
    if [ -d "${HOME}/Library/Android/sdk/ndk" ]; then
        # Use latest NDK version found
        ANDROID_NDK_HOME=$(ls -d "${HOME}/Library/Android/sdk/ndk/"* 2>/dev/null | sort -V | tail -1)
    fi
fi

if [ ! -d "$ANDROID_NDK_HOME" ]; then
    echo "❌ ANDROID_NDK_HOME not found: $ANDROID_NDK_HOME"
    echo ""
    echo "Install the Android NDK via Android Studio:"
    echo "  SDK Manager → SDK Tools → NDK (Side by side)"
    echo ""
    echo "Or set: export ANDROID_NDK_HOME=/path/to/ndk/<version>"
    exit 1
fi

echo "📍 Using NDK: $ANDROID_NDK_HOME"

if ! command -v cargo-ndk &>/dev/null; then
    echo "📦 Installing cargo-ndk..."
    cargo install cargo-ndk
fi

# Ensure Rust targets are installed
TARGETS=(
    "aarch64-linux-android"
    "armv7-linux-androideabi"
    "x86_64-linux-android"
)
for target in "${TARGETS[@]}"; do
    rustup target add "$target" 2>/dev/null || true
done

# ─── Build native libraries ─────────────────────────────────────
echo "🔨 Building soma-android for Android targets..."

cd "$REPO_ROOT"

cargo ndk \
    -t arm64-v8a \
    -t armeabi-v7a \
    -t x86_64 \
    -o "$JNILIBS_DIR" \
    build --release -p soma-android

echo "✅ Native libraries built:"
find "$JNILIBS_DIR" -name "*.so" -exec ls -lh {} \;

# ─── Generate UniFFI Kotlin bindings ────────────────────────────
echo ""
echo "📝 Generating UniFFI Kotlin bindings..."

BINDGEN_LIB="target/aarch64-linux-android/release/libsoma_android.so"

cargo run -p soma-android --bin uniffi-bindgen generate \
    --library "$BINDGEN_LIB" \
    --language kotlin \
    --out-dir "$KOTLIN_OUT_DIR"

echo "✅ Kotlin bindings generated in: $KOTLIN_OUT_DIR/uniffi/"

# ─── Copy sound assets ──────────────────────────────────────────
echo ""
echo "📦 Copying assets..."

# Copy ambients JSON
mkdir -p "${SCRIPT_DIR}/assets/ambients"
cp "${REPO_ROOT}/ambients/"*.json "${SCRIPT_DIR}/assets/ambients/"
echo "✅ Ambient scenes copied"

# ─── Done ────────────────────────────────────────────────────────
echo ""
echo "🎉 Expo Android build complete!"
echo ""
echo "Next steps:"
echo "  cd expo-app && npx expo prebuild --platform android"
echo "  cd expo-app && npx expo run:android"

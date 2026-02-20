#!/usr/bin/env bash
set -euo pipefail

# ─── Build Rust native library for Soma26 KMP Android ───────────
#
# This script builds the Rust audio engine (soma-android) for Android
# and copies the .so files and generated UniFFI Kotlin bindings
# into the KMP project structure.
#
# Prerequisites:
#   - Rust toolchain (rustup)
#   - Android NDK (set ANDROID_NDK_HOME or install via sdkmanager)
#   - cargo-ndk (auto-installed if missing)
#
# Usage:
#   ./android/build_android_kmp.sh
#

ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-${HOME}/Android/Sdk/ndk/27.2.12479018}"

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

# KMP project paths
KMP_APP_DIR="${REPO_ROOT}/Soma26/composeApp/src/androidMain"
JNILIBS_DIR="${KMP_APP_DIR}/jniLibs"
KOTLIN_OUT_DIR="${KMP_APP_DIR}/kotlin"

# ─── Preflight checks ───────────────────────────────────────────
if [ ! -d "$ANDROID_NDK_HOME" ]; then
    echo "❌ ANDROID_NDK_HOME not found: $ANDROID_NDK_HOME"
    echo ""
    echo "Install the NDK:"
    echo "  1. Via Android Studio: SDK Manager -> SDK Tools -> NDK"
    echo "  2. Or via commandline: sdkmanager --install \"ndk;27.2.12479018\""
    echo "  3. Or set: export ANDROID_NDK_HOME=/path/to/ndk"
    exit 1
fi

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

# Use the arm64 library for binding generation (any ABI works)
BINDGEN_LIB="target/aarch64-linux-android/release/libsoma_android.so"

cargo run -p soma-android --bin uniffi-bindgen generate \
    --library "$BINDGEN_LIB" \
    --language kotlin \
    --out-dir "$KOTLIN_OUT_DIR"

echo "✅ Kotlin bindings generated in: $KOTLIN_OUT_DIR/uniffi/"

# ─── Copy sound assets into Android assets ──────────────────────
echo ""
echo "📦 Copying sound assets..."

ASSETS_DIR="${REPO_ROOT}/Soma26/composeApp/src/androidMain/assets"
mkdir -p "${ASSETS_DIR}/sounds"

if [ -d "${REPO_ROOT}/sounds" ]; then
    cp -r "${REPO_ROOT}/sounds/"* "${ASSETS_DIR}/sounds/"
    echo "✅ Sound assets copied to: ${ASSETS_DIR}/sounds/"
    find "${ASSETS_DIR}/sounds" -type f | head -20
else
    echo "⚠️ No sounds directory found at ${REPO_ROOT}/sounds"
fi

# ─── Verify output ──────────────────────────────────────────────
echo ""
echo "📁 Project structure:"
echo ""
echo "  jniLibs/"
find "$JNILIBS_DIR" -name "*.so" -printf "    %p\n" 2>/dev/null || \
    find "$JNILIBS_DIR" -name "*.so" -exec echo "    {}" \;
echo ""
echo "  Kotlin bindings:"
find "$KOTLIN_OUT_DIR/uniffi" -name "*.kt" -printf "    %p\n" 2>/dev/null || \
    find "$KOTLIN_OUT_DIR/uniffi" -name "*.kt" -exec echo "    {}" \;

# ─── Done ────────────────────────────────────────────────────────
echo ""
echo "🎉 Build complete!"
echo ""
echo "Next steps:"
echo "  1. Open Soma26/ in Android Studio"
echo "  2. Sync Gradle"
echo "  3. Run on an Android device or emulator"
echo ""
echo "Note: The UI will work without the native library,"
echo "      but audio playback requires the native .so files."

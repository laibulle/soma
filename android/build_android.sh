#!/usr/bin/env bash
set -euo pipefail

# ─── Configuration ───────────────────────────────────────────────
# Adjust these to match your setup:

# Option A: NDK installed via Android Studio on Windows
# ANDROID_NDK_HOME="/mnt/c/Users/<YourUser>/AppData/Local/Android/Sdk/ndk/<version>"

# Option B: NDK installed inside WSL (recommended — avoids path issues)
# Install: sdkmanager --install "ndk;27.2.12479018"
ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-${HOME}/Android/Sdk/ndk/27.2.12479018}"

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
ANDROID_APP_DIR="${REPO_ROOT}/Soma26-Android/app/src/main"
JNILIBS_DIR="${ANDROID_APP_DIR}/jniLibs"
KOTLIN_OUT_DIR="${ANDROID_APP_DIR}/java"

TARGETS=(
    "aarch64-linux-android"
    "armv7-linux-androideabi"
    "x86_64-linux-android"
)

ABI_MAP_aarch64_linux_android="arm64-v8a"
ABI_MAP_armv7_linux_androideabi="armeabi-v7a"
ABI_MAP_x86_64_linux_android="x86_64"

# ─── Preflight checks ───────────────────────────────────────────
if [ ! -d "$ANDROID_NDK_HOME" ]; then
    echo "❌ ANDROID_NDK_HOME not found: $ANDROID_NDK_HOME"
    echo ""
    echo "Install the NDK inside WSL:"
    echo "  1. Download command-line tools: https://developer.android.com/studio#command-tools"
    echo "  2. mkdir -p ~/Android/Sdk/cmdline-tools && unzip commandlinetools-linux-*.zip -d ~/Android/Sdk/cmdline-tools/latest"
    echo "  3. export PATH=\$PATH:~/Android/Sdk/cmdline-tools/latest/bin"
    echo "  4. sdkmanager --sdk_root=~/Android/Sdk \"ndk;27.2.12479018\""
    echo ""
    echo "Or set ANDROID_NDK_HOME to your Windows NDK path, e.g.:"
    echo "  export ANDROID_NDK_HOME=/mnt/c/Users/YOU/AppData/Local/Android/Sdk/ndk/27.2.12479018"
    exit 1
fi

if ! command -v cargo-ndk &>/dev/null; then
    echo "📦 Installing cargo-ndk..."
    cargo install cargo-ndk
fi

# Ensure Rust targets are installed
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

# ─── Generate Kotlin bindings ───────────────────────────────────
echo ""
echo "📝 Generating UniFFI Kotlin bindings..."

# Use the arm64 library for binding generation (any ABI works)
BINDGEN_LIB="target/aarch64-linux-android/release/libsoma_android.so"

cargo run -p soma-android --bin uniffi-bindgen generate \
    --library "$BINDGEN_LIB" \
    --language kotlin \
    --out-dir "$KOTLIN_OUT_DIR"

echo "✅ Kotlin bindings generated in: $KOTLIN_OUT_DIR/uniffi/"

# ─── Done ────────────────────────────────────────────────────────
echo ""
echo "🎉 Build complete!"
echo ""
echo "Open the project in Android Studio (Windows):"
echo "  \\\\wsl\$\\$(wslpath -w / | sed 's|\\\\|\\\\|g' | head -c 20)$(echo $REPO_ROOT | sed 's|/|\\\\|g')\\\\Soma26-Android"
echo ""
echo "Or copy to Windows:"
echo "  cp -r ${REPO_ROOT}/Soma26-Android /mnt/c/Users/\$(cmd.exe /c echo %USERNAME% 2>/dev/null | tr -d '\\r')/AndroidStudioProjects/"

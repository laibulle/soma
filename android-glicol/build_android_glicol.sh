#!/usr/bin/env bash
set -euo pipefail

# ─── Configuration ───────────────────────────────────────────────
# Adjust NDK version if necessary
ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-${HOME}/Library/Android/sdk/ndk/27.1.12297006}"

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

# Target the Soma26 KMP project
ANDROID_APP_DIR="${REPO_ROOT}/Soma26/composeApp/src/androidMain"
JNILIBS_DIR="${ANDROID_APP_DIR}/jniLibs"
KOTLIN_OUT_DIR="${ANDROID_APP_DIR}/kotlin"

TARGETS=(
    "aarch64-linux-android"
    "armv7-linux-androideabi"
    "x86_64-linux-android"
)

# ─── Preflight checks ───────────────────────────────────────────
if ! command -v cargo-ndk &>/dev/null; then
    echo "📦 Installing cargo-ndk..."
    cargo install cargo-ndk
fi

# Ensure Rust targets are installed
for target in "${TARGETS[@]}"; do
    rustup target add "$target" 2>/dev/null || true
done

# ─── Build native libraries ─────────────────────────────────────
echo "🔨 Building android-glicol for Android targets..."

mkdir -p "$JNILIBS_DIR"

cargo ndk \
    -t arm64-v8a \
    -t armeabi-v7a \
    -t x86_64 \
    -o "$JNILIBS_DIR" \
    build --release -p android-glicol

echo "✅ Native libraries built in $JNILIBS_DIR"

# ─── Copy libc++_shared.so from NDK ────────────────────────────
echo "📂 Copying libc++_shared.so from NDK..."

# Path structure in modern NDK: toolchains/llvm/prebuilt/darwin-x86_64/sysroot/usr/lib/<target>/libc++_shared.so
# Note: darwin-x86_64 is the host, change if on Linux/Windows
HOST_TAG="darwin-x86_64"

for abi in "arm64-v8a" "armeabi-v7a" "x86_64"; do
    case $abi in
        "arm64-v8a") target="aarch64-linux-android" ;;
        "armeabi-v7a") target="arm-linux-androideabi" ;;
        "x86_64") target="x86_64-linux-android" ;;
        *) continue ;;
    esac
    
    LIBCPP_PATH="${ANDROID_NDK_HOME}/toolchains/llvm/prebuilt/${HOST_TAG}/sysroot/usr/lib/${target}/libc++_shared.so"
    
    if [ -f "$LIBCPP_PATH" ]; then
        echo "  Copying for $abi..."
        mkdir -p "${JNILIBS_DIR}/${abi}"
        cp "$LIBCPP_PATH" "${JNILIBS_DIR}/${abi}/"
    else
        echo "  ⚠️ Warning: libc++_shared.so not found for $abi at $LIBCPP_PATH"
    fi
done

# ─── Generate Kotlin bindings ───────────────────────────────────
echo ""
echo "📝 Generating UniFFI Kotlin bindings..."

# Use the arm64 library for binding generation
BINDGEN_LIB="${REPO_ROOT}/target/aarch64-linux-android/release/libandroid_glicol.so"

if [ -f "$BINDGEN_LIB" ]; then
    mkdir -p "$KOTLIN_OUT_DIR"
    # We use the uniffi-bindgen binary from the android-glicol crate
    cargo run -p android-glicol --bin uniffi-bindgen generate \
        --library "$BINDGEN_LIB" \
        --language kotlin \
        --out-dir "$KOTLIN_OUT_DIR"
    echo "✅ Kotlin bindings generated in: $KOTLIN_OUT_DIR"
else
    echo "⚠️ Could not find $BINDGEN_LIB. Skipping binding generation."
    echo "Make sure the build succeeded for aarch64-linux-android."
fi

echo "🎉 Build complete!"

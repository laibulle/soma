#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

# Target the Soma26 KMP project JVM source set
JVM_OUT_DIR="${REPO_ROOT}/Soma26/composeApp/src/jvmMain/kotlin"
RESOURCES_DIR="${REPO_ROOT}/Soma26/composeApp/src/jvmMain/resources"

# ─── Build native libraries ─────────────────────────────────────
echo "🔨 Building native-glicol for macOS..."

cd "$SCRIPT_DIR"

# Build for both architectures if possible (fat binary or just local for now)
# Usually, we just build for the host architecture during development
cargo build --release

# Determine target path
# On macOS, it's usually target/release/libnative_glicol.dylib
LIB_NAME="libnative_glicol.dylib"
SRC_LIB="${REPO_ROOT}/target/release/${LIB_NAME}"

if [ ! -f "$SRC_LIB" ]; then
    # Fallback for different build targets
    SRC_LIB="${REPO_ROOT}/target/$(rustc -vV | sed -n 's|host: ||p')/release/${LIB_NAME}"
fi

mkdir -p "$RESOURCES_DIR"
cp "$SRC_LIB" "${RESOURCES_DIR}/${LIB_NAME}"

echo "✅ Native library copied to $RESOURCES_DIR"

# ─── Generate Kotlin bindings ───────────────────────────────────
echo ""
echo "📝 Generating UniFFI Kotlin bindings..."

cargo run --bin uniffi-bindgen generate \
    --library "$SRC_LIB" \
    --language kotlin \
    --out-dir "$JVM_OUT_DIR"

echo "✅ Kotlin bindings generated in: $JVM_OUT_DIR"
echo "🎉 Build complete!"

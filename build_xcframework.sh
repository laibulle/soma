#!/bin/bash
set -euo pipefail

# Build soma-ios for all Apple targets and package into an XCFramework
# Targets: iOS device, iOS simulator, macOS (Apple Silicon)

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
OUT_DIR="$SCRIPT_DIR/ios_dist"
XCFW_DIR="$OUT_DIR/SomaIos.xcframework"

echo "==> Building soma-ios for all Apple targets..."

# 1. Build for iOS device (arm64)
echo "  -> aarch64-apple-ios (iOS device)"
cargo build -p soma-ios --release --target aarch64-apple-ios

# 2. Build for iOS simulator (Apple Silicon)
echo "  -> aarch64-apple-ios-sim (iOS simulator)"
cargo build -p soma-ios --release --target aarch64-apple-ios-sim

# 3. Build for macOS (Apple Silicon)
echo "  -> aarch64-apple-darwin (macOS)"
cargo build -p soma-ios --release --target aarch64-apple-darwin

# 4. Generate Swift bindings from the macOS dylib
echo "==> Generating Swift bindings..."
mkdir -p "$OUT_DIR"
cargo run -p soma-ios --bin uniffi-bindgen -- generate \
  --library target/aarch64-apple-darwin/release/libsoma_ios.dylib \
  --language swift \
  --out-dir "$OUT_DIR"

# 5. Prepare headers for each slice
prepare_headers() {
  local dir="$1"
  mkdir -p "$dir/Headers"
  cp "$OUT_DIR/soma_iosFFI.h" "$dir/Headers/"
  cp "$OUT_DIR/soma_iosFFI.modulemap" "$dir/Headers/module.modulemap"
}

# 6. Clean previous XCFramework
rm -rf "$XCFW_DIR"

# 7. Stage slices in a temp directory
STAGING=$(mktemp -d)
trap "rm -rf $STAGING" EXIT

# iOS device slice
IOS_DEVICE="$STAGING/ios-arm64"
mkdir -p "$IOS_DEVICE"
cp "target/aarch64-apple-ios/release/libsoma_ios.a" "$IOS_DEVICE/"
prepare_headers "$IOS_DEVICE"

# iOS simulator slice
IOS_SIM="$STAGING/ios-arm64-simulator"
mkdir -p "$IOS_SIM"
cp "target/aarch64-apple-ios-sim/release/libsoma_ios.a" "$IOS_SIM/"
prepare_headers "$IOS_SIM"

# macOS slice
MACOS="$STAGING/macos-arm64"
mkdir -p "$MACOS"
cp "target/aarch64-apple-darwin/release/libsoma_ios.a" "$MACOS/"
prepare_headers "$MACOS"

# 8. Create XCFramework
echo "==> Creating XCFramework..."
xcodebuild -create-xcframework \
  -library "$IOS_DEVICE/libsoma_ios.a" -headers "$IOS_DEVICE/Headers" \
  -library "$IOS_SIM/libsoma_ios.a" -headers "$IOS_SIM/Headers" \
  -library "$MACOS/libsoma_ios.a" -headers "$MACOS/Headers" \
  -output "$XCFW_DIR"

echo "==> XCFramework created at $XCFW_DIR"
echo "==> Swift bindings at $OUT_DIR/soma_ios.swift"
echo ""
echo "Done! Run ./install_ios_lib.sh <project-path> to install into your Xcode project."

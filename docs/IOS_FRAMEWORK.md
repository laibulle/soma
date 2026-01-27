# iOS Framework Build & Usage Guide

This guide details how to build the `soma-ios` Rust crate as a static library, generate Swift bindings using UniFFI, and integrate them into an iOS Xcode project.

## Prerequisites

1.  **Rust Toolchain**: Ensure you have Rust installed.
2.  **Apple Targets**: Install the build targets for Rust.
    ```bash
    rustup target add aarch64-apple-ios      # For physical iOS devices
    rustup target add aarch64-apple-ios-sim  # For iOS Simulator (Apple Silicon)
    rustup target add x86_64-apple-ios       # For iOS Simulator (Intel)
    rustup target add aarch64-apple-darwin   # For macOS (Apple Silicon)
    rustup target add x86_64-apple-darwin    # For macOS (Intel)
    ```
3.  **UniFFI Bindgen**: No global installation is required. The project includes a local binary wrapper to ensure version compatibility.

## Building the Library

### All Targets (Recommended)

Use the build script to compile for iOS device, iOS simulator, and macOS, then package everything into a single XCFramework:

```bash
./build_xcframework.sh
# or
make build-xcframework
```

This builds for:
- `aarch64-apple-ios` — physical iOS devices
- `aarch64-apple-ios-sim` — iOS Simulator (Apple Silicon)
- `aarch64-apple-darwin` — macOS (Apple Silicon)

The resulting XCFramework and Swift bindings are placed in `ios_dist/`.

### Single Target (Manual)

To build only for a physical iOS device (arm64):

```bash
cargo build -p soma-ios --release --target aarch64-apple-ios
```

The resulting static library will be located at:
`target/aarch64-apple-ios/release/libsoma_ios.a`

For macOS:

```bash
cargo build -p soma-ios --release --target aarch64-apple-darwin
```

## Generating Swift Bindings

Run the local `uniffi-bindgen` binary to generate the Swift interface and the C header map.

```bash
# Create a directory for the artifacts
mkdir -p ios_dist

# Generate bindings
cargo run -p soma-ios --bin uniffi-bindgen -- generate \
  --library target/aarch64-apple-ios/release/libsoma_ios.a \
  --language swift \
  --out-dir ios_dist
```
*Note: If `uniffi-bindgen` complains about the static library format, you may need to point it to the `.dylib` version built for the host (macos) just to generate bindings, or ensure the library was built with correct metadata.*

Alternatively, you can run:
```bash
    cargo run -p uniffi-bindgen -- generate src/lib.rs --language swift --out-dir ios_dist
    ```
(If the CLI supports source direct generation, otherwise use the compiled dylib from a `cargo build` run).

## Xcode Integration

1.  **Add Files**:
    *   Copy `ios_dist/SomaIos.swift` to your Xcode project.
    *   Copy `ios_dist/soma_iosFFI.h` and `ios_dist/soma_iosFFI.modulemap` (if generated) or ensure the bridging header is set up.
    *   Add the `libsoma_ios.a` file to your project's "Frameworks, Libraries, and Embedded Content".

3.  **Required System Frameworks**:
    *   In the "Build Phases" tab of your target, under "Link Binary With Libraries", add the following Apple frameworks:
        *   `CoreAudio.framework`
        *   `AudioToolbox.framework`
        *   `AVFoundation.framework`

4.  **Bridging Header**:
    *   If using a bridging header (`ProjectName-Bridging-Header.h`), add:
        ```c
        #import "soma_iosFFI.h"
        ```

5.  **Search Paths**:
    *   Ensure "Library Search Paths" in Build Settings includes the directory containing `libsoma_ios.a`.

## Usage in Swift

```swift
import Foundation
// If you wrapped it in a module, import SomaIos

class AudioController {
    var player: SomaPlayer?

    func startAudio() {
        self.player = SomaPlayer()
        
        do {
            try self.player?.playDefaultFocus()
            print("Audio started")
        } catch {
            print("Failed to start audio: \(error)")
        }
    }

    func stopAudio() {
        self.player?.stop()
        self.player = nil
        print("Audio stopped")
    }
}
```

## Troubleshooting

*   **Undefined Symbols (AudioComponent...)**: This means you forgot to link the system frameworks. Ensure `AudioToolbox` and `CoreAudio` are added to your target's "Link Binary With Libraries" phase.
*   **Thread Safety**: The `SomaPlayer` manages its own background thread. Do not try to access internal handles across threads without going through the public API.

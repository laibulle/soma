# iOS Framework Build & Usage Guide

This guide details how to build the `soma-ios` Rust crate as a static library, generate Swift bindings using UniFFI, and integrate them into an iOS Xcode project.

## Prerequisites

1.  **Rust Toolchain**: Ensure you have Rust installed.
2.  **iOS Targets**: Install the iOS build targets for Rust.
    ```bash
    rustup target add aarch64-apple-ios      # For physical iOS devices
    rustup target add aarch64-apple-ios-sim  # For iOS Simulator (Apple Silicon)
    rustup target add x86_64-apple-ios       # For iOS Simulator (Intel)
    ```
3.  **UniFFI Bindgen**: Install the CLI tool for generating bindings.
    ```bash
    cargo install uniffi-bindgen
    ```

## Building the Library

To build the library for a physical iOS device (arm64):

```bash
    cargo build -p soma-ios --release --target aarch64-apple-ios
    ```

The resulting static library will be located at:
`target/aarch64-apple-ios/release/libsoma_ios.a`

### Universal Binary (Optional but Recommended)

For development comfort (supporting both Simulator and Device), it is recommended to create a universal binary (xcframework) or manually `lipo` libraries together. For simplicity in this guide, we will focus on the device target or a single simulator target.

## Generating Swift Bindings

Run the `uniffi-bindgen` tool to generate the Swift interface and the C header map.

```bash
    # Create a directory for the artifacts
    mkdir -p ios_dist

    # Generate bindings
    # Note: Point to the dylib (or library with metadata) to extract the UDL definitions. 
    # Usually, debug builds are faster for this step, or pointing to the src/lib.rs if supported by the cli directly 
    # (but uniffi-bindgen typically inspects the compiled library).
    # A reliable way is to build the library first (as done above).

    uniffi-bindgen generate \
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

2.  **Bridging Header**:
    *   If using a bridging header (`ProjectName-Bridging-Header.h`), add:
        ```c
        #import "soma_iosFFI.h"
        ```

3.  **Search Paths**:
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

*   **Linking Errors**: Ensure `Security.framework` and `AudioToolbox.framework` (or `CoreAudio`) are linked in your Xcode project, as `cpal` depends on them.
*   **Thread Safety**: The `SomaPlayer` manages its own background thread. Do not try to access internal handles across threads without going through the public API.

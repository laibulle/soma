# Soma Apple SDK

Target: a reusable SDK for iOS and macOS apps.

## Current SDK surface

The Apple bridge is implemented in the `soma-ios` Rust crate and exposed to Swift
through UniFFI.

Public API:

- `SomaPlayer()`
- `playFocus(jsonConfig:volume:)`
- `playDefaultFocus(volume:)`
- `stop()`
- `isPlaying()`
- `getMetadata()`
- `getAvailableDevices()` for macOS output routing
- `setOutputDevice(deviceName:)`
- `renderToWav(jsonConfig:volume:durationSecs:outputPath:)`

`jsonConfig` is a compact `FocusTextureConfig`, not the old scene format.
`renderToWav` is intentionally part of the SDK so host apps and internal QA tools
can generate deterministic WAV files from the same DSP path used by playback.

## Build

```bash
make build-xcframework
```

This creates:

- `ios_dist/SomaIos.xcframework`
- `ios_dist/soma_ios.swift`
- `ios_dist/soma_iosFFI.h`
- `ios_dist/soma_iosFFI.modulemap`

## Integration shape

The next packaging step is to wrap these artifacts as a Swift Package:

```text
SomaApple/
  Package.swift
  Sources/SomaApple/soma_ios.swift
  Artifacts/SomaIos.xcframework
```

The Swift package should expose a thin, idiomatic wrapper around the generated
UniFFI API, while keeping the generated file internal to the package.

## Host app requirements

iOS/macOS apps must link:

- `CoreAudio.framework`
- `AudioToolbox.framework`
- `AVFoundation.framework`

Apps that play in the background or over AirPlay still need their own
`AVAudioSession` and entitlement setup.

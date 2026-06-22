# iOS AirPlay & Background Audio Support

To support AirPlay and background audio playback in your iOS app, you must configure the `AVAudioSession` and enable specific capabilities in Xcode. The Rust core (`soma-ios`) is agnostic to the output route and will stream to AirPlay automatically if the session is configured correctly.

## 1. Enable Background Capabilities

1.  Open your project in **Xcode**.
2.  Select your **App Target**.
3.  Go to the **Signing & Capabilities** tab.
4.  Click **+ Capability** and add **Background Modes**.
5.  Check the box for **Audio, AirPlay, and Picture in Picture**.

## 2. Configure AVAudioSession

In your App's entry point (e.g., `App.swift` or `ContentView.swift`), configure the shared audio session on launch.

```swift
import SwiftUI
import AVFoundation

@main
struct SomaApp: App {
    init() {
        configureAudioSession()
    }
    
    var body: some Scene {
        WindowGroup {
            ContentView()
        }
    }
    
    func configureAudioSession() {
        do {
            let session = AVAudioSession.sharedInstance()
            
            // Set category to Playback (essential for background audio & AirPlay)
            // .longFormAudio is recommended for music/meditation apps to support AirPlay 2 routing
            try session.setCategory(.playback, mode: .default, policy: .longFormAudio)
            
            // Activate the session
            try session.setActive(true)
            
            print("AVAudioSession configured successfully")
        } catch {
            print("Failed to configure AVAudioSession: \(error)")
        }
    }
}
```

## 3. Handle Remote Commands (Lock Screen)

To allow users to Play/Pause from the Lock Screen or Control Center, you should configure the `MPRemoteCommandCenter`.

```swift
import MediaPlayer

func setupRemoteCommands(player: SomaPlayer) {
    let commandCenter = MPRemoteCommandCenter.shared()
    
    commandCenter.playCommand.addTarget { _ in
        // Resume playback logic
        // You might need to expose a 'resume' method in SomaPlayer or just recall playFocus
        return .success
    }
    
    commandCenter.pauseCommand.addTarget { _ in
        player.stop()
        return .success
    }
}
```

## 4. AirPlay Picker

To let users select AirPlay devices from within your app, use `AVRoutePickerView` (UIKit) wrapped in SwiftUI.

```swift
import SwiftUI
import AVKit

struct AirPlayButton: UIViewRepresentable {
    func makeUIView(context: Context) -> AVRoutePickerView {
        let picker = AVRoutePickerView()
        picker.activeTintColor = .systemBlue
        picker.tintColor = .white
        return picker
    }
    
    func updateUIView(_ uiView: AVRoutePickerView, context: Context) {}
}

// Usage in View:
// AirPlayButton().frame(width: 44, height: 44)
```

# Updating Swift for Proper App Control Support

I have updated the Rust `SomaPlayer` to natively support state tracking and metadata. This fixes the issue where the app had to "guess" the player state.

## 1. Rebuild the Library

Run the build script to regenerate the Rust library and Swift bindings:

```bash
./build_xcframework.sh
```

## 2. Update `PlayerViewModel` in `ContentView.swift`

Modify your `PlayerViewModel` to use the new source of truth from Rust.

### Remove Manual State Tracking
You can now rely on `player.isPlaying()` for the definitive state, though keeping a local `@Published` variable is still good for UI updates.

### Update `updateNowPlayingInfo`

Instead of hardcoding values, fetch them from the player:

```swift
    private func updateNowPlayingInfo() {
        // Fetch metadata directly from Rust engine
        let metadata = player.getMetadata()
        
        var nowPlayingInfo = [String: Any]()
        
        // Use Rust metadata
        nowPlayingInfo[MPMediaItemPropertyTitle] = metadata.title
        nowPlayingInfo[MPMediaItemPropertyArtist] = metadata.artist
        nowPlayingInfo[MPMediaItemPropertyAlbumTitle] = "Focus Sessions"
        
        // Set playback rate based on real engine state
        nowPlayingInfo[MPNowPlayingInfoPropertyPlaybackRate] = metadata.isPlaying ? 1.0 : 0.0
        
        // ... (rest of the artwork logic remains the same)
        
        MPNowPlayingInfoCenter.default().nowPlayingInfo = nowPlayingInfo
    }
```

### Improve Timer/State Check

In your timer, you can now verify consistency:

```swift
    private func startTimer() {
        timer = Timer.scheduledTimer(withTimeInterval: 1.0, repeats: true) { [weak self] _ in
            guard let self = self else { return }
            self.sessionTime += 1
            
            // Sync state with Rust (self-healing)
            let realState = self.player.isPlaying()
            if self.isPlaying != realState {
                print("⚠️ UI state out of sync with Engine. Correcting to: \(realState)")
                self.isPlaying = realState
                self.updateNowPlayingInfo()
            }
        }
    }
```

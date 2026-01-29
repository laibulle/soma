# Now Playing Info Fix

## Problem
When the iOS app was running in the background, music would continue playing but the system's media controls (Control Center, Lock Screen, AirPods controls, etc.) showed no information about what was playing.

## Solution
Added three key components to properly integrate with iOS's media system:

### 1. **Remote Command Center Setup**
Added `setupRemoteCommandCenter()` method that configures the app to respond to:
- Play command
- Pause command  
- Toggle play/pause command

This allows users to control playback from:
- Control Center
- Lock Screen
- AirPods/Bluetooth headphone controls
- CarPlay
- Apple Watch

### 2. **Now Playing Info Updates**
Added `updateNowPlayingInfo()` method that provides the system with:
- Track title (the selected focus activity name)
- Artist name ("Soma Focus")
- Album title ("Focus Sessions")
- Current playback rate (1.0 when playing, 0.0 when paused)
- Elapsed playback time
- Artwork (SF Symbol icon for the activity)

### 3. **Automatic Updates**
The Now Playing info is automatically updated:
- When playback starts (`playFocus()`)
- When playback stops (`stop()`)
- Every second while playing (in the timer) to keep elapsed time current

## Technical Details

### MediaPlayer Framework
The app was already importing `MediaPlayer`, so no new imports were needed. The key APIs used:

- `MPRemoteCommandCenter.shared()` - Handles remote control commands
- `MPNowPlayingInfoCenter.default()` - Displays playback information
- `MPMediaItemProperty*` - Standard metadata keys
- `MPMediaItemArtwork` - Artwork display

### Background Audio
The existing audio session configuration with `.playback` category and `.longFormAudio` policy already enabled background audio. This fix adds the missing piece: making that audio visible and controllable when the app is in the background.

## Testing
To test this fix:
1. Start playing a focus session
2. Press the home button or swipe up (app goes to background)
3. Swipe down to open Control Center
4. You should now see the focus activity name, artwork, and playback controls
5. Try pausing/resuming from Control Center
6. The elapsed time should update in real-time

## Files Modified
- `ContentView.swift` - Added Now Playing and Remote Command Center support

## Result
✅ Control Center shows full playback information
✅ Lock Screen displays artwork and controls
✅ Bluetooth devices can control playback
✅ Elapsed time updates in real-time
✅ Play/pause commands work from system controls

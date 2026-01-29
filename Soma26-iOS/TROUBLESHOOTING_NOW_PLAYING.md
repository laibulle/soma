# Troubleshooting: Now Playing Controls Not Showing

## Critical Step: Enable Background Audio in Info.plist

The most common reason Now Playing controls don't appear is missing the **audio background mode** in your Info.plist.

### ✅ How to Fix This:

1. **In Xcode, select your iOS app target** (not the macOS target)

2. **Go to the "Signing & Capabilities" tab**

3. **Click "+ Capability"** at the top

4. **Add "Background Modes"**

5. **Check the box for "Audio, AirPlay, and Picture in Picture"**

OR manually edit Info.plist:

```xml
<key>UIBackgroundModes</key>
<array>
    <string>audio</string>
</array>
```

This tells iOS that your app needs to continue audio processing in the background and should show Now Playing controls.

---

## Verification Steps

After enabling background audio, run your app and check the console logs:

### When the app starts:
```
✅ AVAudioSession configured successfully with .longFormAudio policy
✅ Remote Command Center configured
```

### When you start playback:
```
Started playing Deep Work
✅ Now Playing info updated:
   Title: Deep Work
   Playing: true
   Elapsed: 0s
   Info dict count: 6
```

### Every second while playing:
```
✅ Now Playing info updated:
   Title: Deep Work
   Playing: true
   Elapsed: 5s
   Info dict count: 6
```

If you see these logs, the code is working. If you still don't see controls, the issue is the Info.plist.

---

## Test Procedure

1. ✅ Enable "Audio" background mode in your target capabilities
2. ✅ Build and run the app on a physical device (simulator works but device is better)
3. ✅ Start playing a focus session
4. ✅ Press the home button (app goes to background)
5. ✅ Swipe down from top-right to open Control Center
6. ✅ Look for the music player widget

You should see:
- **Title**: "Deep Work" (or whatever session you selected)
- **Artist**: "Soma Focus"
- **Album**: "Focus Sessions"
- **Play/Pause button** that works
- **Elapsed time** counting up

---

## Additional Debugging

If it still doesn't work, add this debug code to check what's happening:

```swift
// Add this to playFocus() after updateNowPlayingInfo()
DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) {
    let info = MPNowPlayingInfoCenter.default().nowPlayingInfo
    print("🔍 Now Playing check:")
    print("   Dict: \(String(describing: info))")
    print("   Audio session active: \(AVAudioSession.sharedInstance().isOtherAudioPlaying)")
    print("   Audio session category: \(AVAudioSession.sharedInstance().category.rawValue)")
}
```

This will dump the actual Now Playing dictionary and audio session state.

---

## Common Issues

### 1. **Simulator vs Device**
- Simulator: Control Center works but might be harder to test
- Device: Better testing experience, especially for Lock Screen

### 2. **Other Audio Playing**
- If Music app or Spotify is playing, stop them first
- iOS will only show one Now Playing item at a time

### 3. **Audio Session Category**
- Must be `.playback` (✅ your app already has this)
- Must be activated before playback (✅ your app already does this)

### 4. **Background Mode Not Enabled**
- **This is the #1 reason it doesn't work**
- Must have UIBackgroundModes with "audio" in Info.plist

### 5. **Playback Rate**
- Must be > 0 for iOS to show as "playing"
- Set to 1.0 when playing, 0.0 when paused (✅ your code does this)

---

## Quick Checklist

- [ ] Background mode "audio" enabled in target capabilities?
- [ ] Running on iOS (not macOS)?
- [ ] Console shows "✅ Now Playing info updated" logs?
- [ ] Audio is actually playing (you can hear it)?
- [ ] No other audio apps playing?
- [ ] Tested in Control Center (swipe down from top-right)?
- [ ] Tested on Lock Screen?

If all checkboxes are ✅ and it still doesn't work, check the debug output and share it for further troubleshooting.

---

## Expected Console Output (Full Session)

```
🎵 AVAudioSession configured at app launch
   Category: AVAudioSessionCategoryPlayback
   Mode: AVAudioSessionModeDefault
   Current outputs:
     - Speaker (Speaker)

✅ AVAudioSession configured successfully with .longFormAudio policy
Current audio route:
  - Output: Speaker (Speaker)
✅ Remote Command Center configured

[User presses play]

✅ AVAudioSession configured successfully with .longFormAudio policy
Current audio route:
  - Output: Speaker (Speaker)
Started playing Deep Work
✅ Now Playing info updated:
   Title: Deep Work
   Playing: true
   Elapsed: 0s
   Info dict count: 6

✅ Now Playing info updated:
   Title: Deep Work
   Playing: true
   Elapsed: 1s
   Info dict count: 6

[... continues every second ...]
```

---

## Need More Help?

If you've completed all steps and it still doesn't work:

1. Share your console logs when starting playback
2. Confirm the Info.plist has UIBackgroundModes with "audio"
3. Try on a different device
4. Make sure you're testing the iOS target, not Mac Catalyst

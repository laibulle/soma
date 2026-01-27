# Soma29 macOS Menu Bar App

## 🎯 Overview
This is the native macOS menu bar (tray) version of Soma29. It appears as an icon in your menu bar and provides quick access to focus audio modes.

## 📁 Project Structure

### macOS-Specific Files
- **Soma26_macOSApp.swift** - Main app entry point with menu bar setup
- **MenuBarContentView.swift** - Popover UI that appears when clicking the menu bar icon
- **PlayerViewModel_macOS.swift** - macOS-specific view model (uses CoreAudio instead of AVAudioSession)

### Shared Files (from iOS target)
- **soma_ios.swift** - Rust FFI bindings for SomaPlayer
- **JSON scene files** - focus.json, creative.json, sleep.json, relax.json

## 🚀 Key Features

### Menu Bar Integration
- **Tray Icon**: Waveform icon appears in macOS menu bar
- **Click to Open**: Opens a beautiful popover with controls
- **No Dock Icon**: Pure menu bar app (uses `.accessory` activation policy)
- **Background Operation**: Continues playing even when popover is closed

### Audio Features
- **4 Focus Modes**: Deep Work, Creative, Study, Relax
- **Volume Control**: Adjust volume with slider
- **Device Switching**: Native dropdown to select audio output device
- **Auto-Restart**: Automatically restarts playback when switching devices
- **Session Timer**: Tracks how long you've been focused

### macOS-Specific Enhancements
- **CoreAudio Integration**: Direct access to macOS audio devices
- **Device Monitoring**: Automatically detects when system audio output changes
- **Native UI**: Uses AppKit for menu bar, SwiftUI for popover content

## 🛠️ Building & Running

### Requirements
- Xcode 15.0+
- macOS 14.0+ (for deployment)
- Rust toolchain (for building the audio engine)

### Build Steps
1. Open the Xcode project
2. Select the **Soma26 macOS** scheme
3. Build and run (⌘R)

### Target Configuration
Make sure your macOS target includes:
- ✅ Soma26_macOSApp.swift
- ✅ MenuBarContentView.swift
- ✅ PlayerViewModel_macOS.swift
- ✅ soma_ios.swift (FFI bindings)
- ✅ All JSON scene files (focus.json, creative.json, sleep.json, relax.json)
- ✅ Rust library (libsoma_ios.a or similar)

## 🔧 Technical Details

### AppDelegate Integration
```swift
@NSApplicationDelegateAdaptor(AppDelegate.self) var appDelegate
```
Uses AppKit's `NSApplicationDelegate` to manage the menu bar icon and popover.

### Audio Device Management
```swift
MacOSAudioDeviceManager.shared.getOutputDevices()
```
Uses CoreAudio APIs to:
- List all available output devices
- Get/set the system default output device
- Monitor device changes

### Popover Behavior
- **Size**: 360x480 pixels
- **Behavior**: Transient (closes when clicking outside)
- **Edge**: Appears below the menu bar icon

## 🎨 Customization

### Changing the Menu Bar Icon
Edit in `AppDelegate.swift`:
```swift
button.image = NSImage(systemSymbolName: "waveform.circle", ...)
```

### Adjusting Popover Size
Edit in `AppDelegate.swift`:
```swift
popover.contentSize = NSSize(width: 360, height: 480)
```

### Adding Keyboard Shortcuts
You can add global hotkeys using Carbon or other macOS frameworks.

## 🐛 Common Issues

### No Audio Output
- Check that JSON scene files are included in the target
- Verify audio device permissions in System Settings
- Check Console.app for error messages

### Menu Bar Icon Not Appearing
- Ensure `NSApp.setActivationPolicy(.accessory)` is called
- Check that the status item is created successfully

### Popover Not Showing
- Verify `MenuBarContentView` is properly initialized
- Check that view model is passed correctly

## 📝 Next Steps

### Potential Enhancements
- [ ] Launch at login functionality
- [ ] Keyboard shortcuts (e.g., ⌃⌥P to play/pause)
- [ ] Notification when session ends
- [ ] Preferences window
- [ ] Menu bar icon changes color when playing
- [ ] Right-click menu for quick controls
- [ ] Dark/light mode support
- [ ] Export session statistics

### Code Improvements
- [ ] Error handling for audio device failures
- [ ] Graceful degradation when no devices available
- [ ] User-friendly error messages
- [ ] Analytics/logging

## 📚 Resources

### Apple Documentation
- [NSStatusBar](https://developer.apple.com/documentation/appkit/nsstatusbar)
- [NSPopover](https://developer.apple.com/documentation/appkit/nspopover)
- [CoreAudio](https://developer.apple.com/documentation/coreaudio)
- [App Sandboxing](https://developer.apple.com/documentation/security/app_sandbox)

### Similar Apps
- Look at menu bar apps like:
  - Bartender
  - Alfred
  - Dato
  - Rocket

For inspiration on UX patterns and behavior.

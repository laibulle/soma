# ✅ Soma29 macOS Setup Checklist

## 🎯 Project Setup

### 1. Target Configuration
- [ ] macOS target created (Soma26 macOS)
- [ ] Minimum deployment target set to macOS 14.0+
- [ ] Bundle identifier set (e.g., com.yourcompany.soma29.macos)

### 2. Files Added to Target
**Essential Files (Must Include):**
- [ ] Soma26_macOSApp.swift
- [ ] MenuBarContentView.swift
- [ ] PlayerViewModel_macOS.swift
- [ ] soma_ios.swift (Rust FFI bindings)

**Optional Enhancement Files:**
- [ ] KeyboardShortcutManager.swift (for global shortcuts)
- [ ] LaunchAtLoginManager.swift (for launch at login)

### 3. Resources
- [ ] focus.json
- [ ] creative.json
- [ ] sleep.json
- [ ] relax.json
- [ ] Rust library (libsoma_ios.a or framework)

## 🔧 Build Settings

### Frameworks & Libraries
- [ ] SwiftUI framework
- [ ] AppKit framework
- [ ] CoreAudio framework
- [ ] Combine framework
- [ ] Link Rust library (check Build Phases → Link Binary With Libraries)

### Capabilities (if needed)
- [ ] Hardened Runtime enabled
- [ ] Audio Input (if using microphone)
- [ ] User Selected Files (if opening files)

### Info.plist Entries (Optional)
Add to Info.plist for pure menu bar app:
```xml
<key>LSUIElement</key>
<true/>
```

## 🚀 Testing Checklist

### Basic Functionality
- [ ] App launches and shows menu bar icon
- [ ] App does NOT appear in Dock
- [ ] Clicking menu bar icon opens popover
- [ ] Clicking outside popover closes it
- [ ] All 4 focus modes are selectable

### Audio Playback
- [ ] Can start playing (Deep Work mode)
- [ ] Can start playing (Creative mode)
- [ ] Can start playing (Study mode)
- [ ] Can start playing (Relax mode)
- [ ] Stop button works
- [ ] Volume slider adjusts audio
- [ ] Session timer counts up

### Audio Routing
- [ ] Audio output selector shows available devices
- [ ] Can switch between devices (speakers/headphones/etc)
- [ ] Audio continues when switching devices
- [ ] Audio plays through selected device

### UI/UX
- [ ] Menu bar icon changes when playing (filled vs outline)
- [ ] Background gradient animates
- [ ] Audio visualizer animates
- [ ] All buttons respond to clicks
- [ ] Quit button closes app

## 🐛 Common Issues & Solutions

### Issue: "Symbol not found" or linking errors
**Solution:** Ensure Rust library is properly linked
1. Check Build Phases → Link Binary With Libraries
2. Verify library search paths
3. Clean build folder (Cmd+Shift+K)

### Issue: JSON files not found
**Solution:** Add to target membership
1. Select each JSON file
2. Check "Soma26 macOS" in target membership
3. Verify in Build Phases → Copy Bundle Resources

### Issue: Menu bar icon not appearing
**Solution:** Check activation policy
```swift
NSApp.setActivationPolicy(.accessory)
```

### Issue: Audio not routing to device
**Solution:** Check permissions
1. System Settings → Privacy & Security → Microphone/Audio
2. Grant permission if requested

## 🎨 Optional Enhancements

### Already Implemented
- [x] Menu bar icon changes when playing
- [x] Audio device selection dropdown
- [x] Automatic device change detection
- [x] Session timer
- [x] Volume control

### You Can Add
- [ ] Keyboard shortcuts (Cmd+Shift+Space)
  - Uncomment line in `Soma26_macOSApp.swift`
- [ ] Launch at login
  - Use `LaunchAtLoginManager.swift`
- [ ] Right-click menu on menu bar icon
- [ ] Notifications when session ends
- [ ] Preferences window
- [ ] Export session stats
- [ ] Custom timer durations

## 📝 Next Steps

### 1. Build & Test
```bash
# In Xcode
1. Select "Soma26 macOS" scheme
2. Press Cmd+R to build and run
3. Check menu bar for waveform icon
```

### 2. Distribution (Optional)
For distributing to others:
- [ ] Set up code signing
- [ ] Archive the app (Product → Archive)
- [ ] Export for distribution
- [ ] Notarize with Apple (recommended)

### 3. Enable Keyboard Shortcuts
In `Soma26_macOSApp.swift`, uncomment:
```swift
KeyboardShortcutManager.shared.registerGlobalShortcut(viewModel: viewModel)
```

### 4. Enable Launch at Login
Add settings UI somewhere in your app:
```swift
if #available(macOS 13.0, *) {
    LaunchAtLoginToggle()
}
```

## 🎯 Quick Start

**Minimal setup to run:**
1. ✅ Add all 3 main Swift files to macOS target
2. ✅ Add soma_ios.swift to macOS target
3. ✅ Add all 4 JSON files to macOS target
4. ✅ Link Rust library
5. ✅ Build and run!

## 📚 Documentation

See `MACOS_README.md` for detailed information about:
- Architecture
- Customization options
- Technical details
- Resources

## ✨ Tips

1. **Debug in Console.app**: View detailed logs
   - Look for emoji prefixes: 🎵 🔊 📡 ⌨️ ✅ ❌

2. **Test audio switching**: 
   - Connect/disconnect headphones
   - Use System Settings to change output
   - Check if app restarts playback

3. **Performance**:
   - Check Activity Monitor for CPU/Memory usage
   - Should be minimal when idle
   - Should be low even when playing

4. **User Experience**:
   - App should feel instant
   - No lag when opening popover
   - Smooth animations

---

**Need Help?**
- Check Console.app for error messages
- Look for print statements with emoji
- Verify all files are in the target
- Clean build folder and try again

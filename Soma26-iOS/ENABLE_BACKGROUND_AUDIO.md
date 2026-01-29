# Quick Fix: Enable Background Audio (Required!)

## ⚠️ CRITICAL: This is the most common reason Now Playing controls don't show

Your iOS app **MUST** have the audio background mode enabled, or iOS will not show Now Playing controls.

---

## How to Enable (2 methods)

### Method 1: Using Xcode UI (Recommended)

1. Open your Xcode project
2. In the Project Navigator (left sidebar), select your project file (top item)
3. Select your **iOS app target** (usually named "Soma26")
4. Click the **"Signing & Capabilities"** tab
5. Click **"+ Capability"** button
6. Type "Background" and select **"Background Modes"**
7. Check the box: **"Audio, AirPlay, and Picture in Picture"**
8. Build and run

### Method 2: Manual Info.plist Edit

If you prefer to edit directly:

1. Open `Info.plist` in your iOS target
2. Add this:

```xml
<key>UIBackgroundModes</key>
<array>
    <string>audio</string>
</array>
```

Or in the property list view:
- Click **+** to add a row
- Key: `UIBackgroundModes`
- Type: Array
- Add item: `audio`

---

## Why This Is Required

iOS security model requires apps to explicitly declare background capabilities:

- ❌ **Without this**: App audio stops when backgrounded, no controls show
- ✅ **With this**: App can play audio in background, shows in Control Center/Lock Screen

This is an iOS system requirement, not a bug in your code.

---

## Verify It's Enabled

After enabling, build your app and check the compiled app:

```bash
# Check if background mode is in your compiled app
plutil -p YourApp.app/Info.plist | grep -A 2 UIBackgroundModes
```

Should show:
```
"UIBackgroundModes" => [
  0 => "audio"
]
```

---

## What Happens After Enabling?

Once enabled and you rebuild:

1. ✅ App can play audio in background
2. ✅ Control Center shows Now Playing widget
3. ✅ Lock Screen shows playback controls
4. ✅ AirPods/headphone controls work
5. ✅ CarPlay integration works
6. ✅ Apple Watch Remote app works

---

## Still Not Working?

If you've enabled this and rebuilt but still don't see controls:

1. **Clean build**: Product → Clean Build Folder (Cmd+Shift+K)
2. **Delete app from device** and reinstall
3. **Check console logs** - you should see "✅ Now Playing info updated"
4. **Verify audio is playing** - can you hear it?
5. **Check Control Center** - swipe down from top-right (iPhone X+) or bottom (older iPhones)

---

## Testing Checklist

After enabling background audio mode:

- [ ] Clean build (Cmd+Shift+K)
- [ ] Build and run on device
- [ ] Start playing a session
- [ ] Press home button
- [ ] Open Control Center
- [ ] Look for music widget with "Deep Work" / "Soma Focus"

Expected: You should see the Now Playing widget with your app's info!

---

## Pro Tip: Testing on Simulator vs Device

**Simulator**: 
- Background audio works
- Control Center works (drag from top)
- Good for quick testing

**Physical Device**:
- More realistic testing
- Test Lock Screen controls
- Test headphone buttons
- Test CarPlay (if available)

Both should work once background mode is enabled!

//
//  KeyboardShortcutManager.swift
//  Soma26 macOS
//
//  Created by Guillaume BAILLEUL on 27/01/2026.
//
//  Optional enhancement: Global keyboard shortcuts for menu bar app

import AppKit
import Carbon.HIToolbox

class KeyboardShortcutManager {
    static let shared = KeyboardShortcutManager()
    
    private var hotKeyRef: EventHotKeyRef?
    private var eventHandler: EventHandlerRef?
    weak var viewModel: PlayerViewModel?
    
    private init() {}
    
    // Setup global keyboard shortcut (e.g., Cmd+Shift+Space to toggle play/pause)
    func registerGlobalShortcut(viewModel: PlayerViewModel) {
        self.viewModel = viewModel
        
        // Register Cmd+Shift+Space (you can customize this)
        let keyCode = UInt32(kVK_Space)
        let modifiers = UInt32(cmdKey | shiftKey)
        
        var hotKeyID = EventHotKeyID()
        hotKeyID.signature = OSType(("SOMA" as NSString).fourCharCode)
        hotKeyID.id = 1
        
        var eventType = EventTypeSpec()
        eventType.eventClass = OSType(kEventClassKeyboard)
        eventType.eventKind = OSType(kEventHotKeyPressed)
        
        // Install event handler
        InstallEventHandler(
            GetApplicationEventTarget(),
            { (nextHandler, theEvent, userData) -> OSStatus in
                guard let userData = userData else { return noErr }
                let manager = Unmanaged<KeyboardShortcutManager>.fromOpaque(userData).takeUnretainedValue()
                manager.handleHotKey()
                return noErr
            },
            1,
            &eventType,
            UnsafeMutableRawPointer(Unmanaged.passUnretained(self).toOpaque()),
            &eventHandler
        )
        
        // Register hot key
        RegisterEventHotKey(
            keyCode,
            modifiers,
            hotKeyID,
            GetApplicationEventTarget(),
            0,
            &hotKeyRef
        )
        
        print("⌨️ Global shortcut registered: Cmd+Shift+Space")
    }
    
    private func handleHotKey() {
        guard let viewModel = viewModel else { return }
        
        DispatchQueue.main.async {
            if viewModel.isPlaying {
                viewModel.stop()
                print("⌨️ Stopped via keyboard shortcut")
            } else {
                viewModel.playFocus()
                print("⌨️ Started via keyboard shortcut")
            }
        }
    }
    
    func unregisterGlobalShortcut() {
        if let hotKeyRef = hotKeyRef {
            UnregisterEventHotKey(hotKeyRef)
        }
        
        if let eventHandler = eventHandler {
            RemoveEventHandler(eventHandler)
        }
        
        print("⌨️ Global shortcut unregistered")
    }
    
    deinit {
        unregisterGlobalShortcut()
    }
}

// Helper extension for FourCharCode
extension NSString {
    var fourCharCode: FourCharCode {
        assert(self.length == 4, "String must be exactly 4 characters")
        var result: FourCharCode = 0
        for i in 0..<4 {
            result = (result << 8) + FourCharCode(self.character(at: i))
        }
        return result
    }
}

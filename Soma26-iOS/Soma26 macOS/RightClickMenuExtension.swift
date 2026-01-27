//
//  RightClickMenuExtension.swift
//  Soma26 macOS
//
//  Created by Guillaume BAILLEUL on 27/01/2026.
//
//  Optional enhancement: Add right-click menu to menu bar icon

import AppKit

extension AppDelegate {
    
    /// Call this in applicationDidFinishLaunching to enable right-click menu
    func setupRightClickMenu() {
        guard let button = statusItem.button else { return }
        
        // Enable right-click
        button.sendAction(on: [NSEvent.EventTypeMask.leftMouseUp, NSEvent.EventTypeMask.rightMouseUp])
    }
    
    /// Create the context menu for right-click
    func createContextMenu() -> NSMenu {
        let menu = NSMenu()
        
        // Quick play options
        menu.addItem(NSMenuItem(title: "Quick Start", action: nil, keyEquivalent: ""))
        menu.addItem(NSMenuItem.separator())
        
        menu.addItem(withTitle: "🧠 Deep Work", action: #selector(quickPlayDeepWork), keyEquivalent: "")
        menu.addItem(withTitle: "🎨 Creative", action: #selector(quickPlayCreative), keyEquivalent: "")
        menu.addItem(withTitle: "📚 Study", action: #selector(quickPlayStudy), keyEquivalent: "")
        menu.addItem(withTitle: "🍃 Relax", action: #selector(quickPlayRelax), keyEquivalent: "")
        
        menu.addItem(NSMenuItem.separator())
        
        // Controls
        if viewModel.isPlaying {
            menu.addItem(withTitle: "Stop", action: #selector(menuStop), keyEquivalent: "s")
        } else {
            menu.addItem(withTitle: "Play", action: #selector(menuPlay), keyEquivalent: "p")
        }
        
        menu.addItem(NSMenuItem.separator())
        
        // Settings
        menu.addItem(withTitle: "Settings...", action: #selector(showSettings), keyEquivalent: ",")
        menu.addItem(withTitle: "About Soma", action: #selector(showAbout), keyEquivalent: "")
        
        menu.addItem(NSMenuItem.separator())
        
        // Quit
        menu.addItem(withTitle: "Quit Soma", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        
        return menu
    }
    
    /// Override togglePopover to handle right-click
    @objc func handleMenuBarClick(_ sender: NSStatusBarButton) {
        guard let event = NSApp.currentEvent else { return }
        
        if event.type == .rightMouseUp {
            // Show context menu on right-click
            statusItem.menu = createContextMenu()
            statusItem.button?.performClick(nil as Any?)
            
            // Clear menu after showing (so left-click works normally)
            DispatchQueue.main.async { [weak self] in
                self?.statusItem.menu = nil
            }
        } else {
            // Show popover on left-click
            togglePopover()
        }
    }
    
    // MARK: - Quick Play Actions
    
    @objc private func quickPlayDeepWork() {
        viewModel.selectedActivity = .deepWork
        viewModel.playFocus()
    }
    
    @objc private func quickPlayCreative() {
        viewModel.selectedActivity = .creative
        viewModel.playFocus()
    }
    
    @objc private func quickPlayStudy() {
        viewModel.selectedActivity = .study
        viewModel.playFocus()
    }
    
    @objc private func quickPlayRelax() {
        viewModel.selectedActivity = .relax
        viewModel.playFocus()
    }
    
    @objc private func menuPlay() {
        viewModel.playFocus()
    }
    
    @objc private func menuStop() {
        viewModel.stop()
    }
    
    @objc private func showSettings() {
        // TODO: Implement settings window
        print("Settings clicked - implement settings window")
        
        // Example:
        // let settingsWindow = NSWindow(...)
        // settingsWindow.makeKeyAndOrderFront(nil)
    }
    
    @objc private func showAbout() {
        let alert = NSAlert()
        alert.messageText = "Soma"
        alert.informativeText = """
        Version 1.0
        
        Focus audio for productive work sessions.
        
        © 2026 Your Company
        """
        alert.alertStyle = .informational
        alert.addButton(withTitle: "OK")
        alert.runModal()
    }
}

// MARK: - Usage Instructions
/*
 To enable right-click menu:
 
 1. In Soma26_macOSApp.swift, update the button setup:
 
 if let button = statusItem.button {
     button.image = NSImage(systemSymbolName: "waveform.circle", accessibilityDescription: "Soma")
     
     // Enable right-click
     button.sendAction(on: [.leftMouseUp, .rightMouseUp])
     button.action = #selector(handleMenuBarClick)
     button.target = self
     
     // ... rest of setup
 }
 
 2. The right-click menu will now show quick play options!
 */

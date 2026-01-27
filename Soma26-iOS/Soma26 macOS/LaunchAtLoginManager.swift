//
//  LaunchAtLoginManager.swift
//  Soma26 macOS
//
//  Created by Guillaume BAILLEUL on 27/01/2026.
//
//  Optional enhancement: Add "Launch at Login" functionality

import SwiftUI
import Combine
import ServiceManagement

@available(macOS 13.0, *)
class LaunchAtLoginManager: ObservableObject {
    @Published var isEnabled: Bool = false
    
    static let shared = LaunchAtLoginManager()
    
    private init() {
        // Check current status
        checkStatus()
    }
    
    func checkStatus() {
        isEnabled = SMAppService.mainApp.status == .enabled
    }
    
    func toggle() {
        do {
            if isEnabled {
                try SMAppService.mainApp.unregister()
                isEnabled = false
                print("✅ Launch at login disabled")
            } else {
                try SMAppService.mainApp.register()
                isEnabled = true
                print("✅ Launch at login enabled")
            }
        } catch {
            print("❌ Failed to toggle launch at login: \(error)")
        }
    }
}

// MARK: - Settings View (Optional)
@available(macOS 13.0, *)
struct LaunchAtLoginToggle: View {
    @ObservedObject var manager = LaunchAtLoginManager.shared
    
    var body: some View {
        Toggle("Launch at Login", isOn: Binding(
            get: { manager.isEnabled },
            set: { _ in manager.toggle() }
        ))
    }
}

// MARK: - Add to MenuBarContentView
// You can add this to your MenuBarContentView to provide a settings option:
/*
 Button {
     // Show settings popover or window
     showSettings.toggle()
 } label: {
     Label("Settings", systemImage: "gear")
 }
 
 // In settings view:
 LaunchAtLoginToggle()
 */

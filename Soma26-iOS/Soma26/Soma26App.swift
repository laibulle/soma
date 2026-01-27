//
//  Soma26App.swift
//  Soma26
//
//  Created by Guillaume BAILLEUL on 27/01/2026.
//

import SwiftUI
import AVFoundation

@main
struct Soma26App: App {
    init() {
        configureAudioSession()
    }
    
    var body: some Scene {
        WindowGroup {
            ContentView()
        }
    }
    
    private func configureAudioSession() {
        do {
            let session = AVAudioSession.sharedInstance()
            
            // Set category to Playback with longFormAudio policy
            // This is essential for background audio & AirPlay
            try session.setCategory(
                .playback,
                mode: .default,
                policy: .longFormAudio,
                options: []
            )
            
            // Activate the session
            try session.setActive(true)
            
            print("🎵 AVAudioSession configured at app launch")
            print("   Category: \(session.category.rawValue)")
            print("   Mode: \(session.mode.rawValue)")
            
            // Log current route
            let currentRoute = session.currentRoute
            print("   Current outputs:")
            for output in currentRoute.outputs {
                print("     - \(output.portName) (\(output.portType.rawValue))")
            }
        } catch {
            print("❌ Failed to configure AVAudioSession: \(error)")
        }
    }
}


//
//  PlayerViewModel_macOS.swift
//  Soma29 (macOS)
//
//  Created by Guillaume BAILLEUL on 27/01/2026.
//

import SwiftUI
import AppKit
import CoreAudio

// MARK: - View Model for macOS
@MainActor
class PlayerViewModel: ObservableObject {
    @Published var isPlaying = false
    @Published var sessionTime: TimeInterval = 0
    @Published var selectedActivity: FocusActivity = .deepWork
    @Published var volume: Double = 0.7 {
        didSet {
            updateVolume()
        }
    }
    
    let player = SomaPlayer()
    private var timer: Timer?
    
    init() {
        // Get initial system volume
        if let currentDevice = MacOSAudioDeviceManager.shared.getCurrentOutputDevice() {
            print("🔊 Current audio output: \(currentDevice.name)")
        }
        
        // Monitor audio device changes
        setupAudioDeviceMonitoring()
    }
    
    deinit {
        NotificationCenter.default.removeObserver(self)
    }
    
    private func setupAudioDeviceMonitoring() {
        // Listen for default device changes
        var propertyAddress = AudioObjectPropertyAddress(
            mSelector: kAudioHardwarePropertyDefaultOutputDevice,
            mScope: kAudioObjectPropertyScopeGlobal,
            mElement: kAudioObjectPropertyElementMain
        )
        
        let callback: AudioObjectPropertyListenerProc = { (objectID, numAddresses, addresses, clientData) in
            guard let viewModel = clientData?.assumingMemoryBound(to: PlayerViewModel.self).pointee else {
                return noErr
            }
            
            DispatchQueue.main.async {
                print("🔊 Audio device changed")
                if let device = MacOSAudioDeviceManager.shared.getCurrentOutputDevice() {
                    print("   New device: \(device.name)")
                }
                
                // Restart playback if currently playing
                if viewModel.isPlaying {
                    viewModel.manuallyRestartForRouteChange()
                }
            }
            
            return noErr
        }
        
        let selfPointer = UnsafeMutablePointer<PlayerViewModel>.allocate(capacity: 1)
        selfPointer.initialize(to: self)
        
        AudioObjectAddPropertyListener(
            AudioObjectID(kAudioObjectSystemObject),
            &propertyAddress,
            callback,
            selfPointer
        )
    }
    
    func playFocus() {
        guard let jsonConfig = selectedActivity.loadSceneJSON() else {
            print("Error: Could not load scene configuration for \(selectedActivity.rawValue)")
            return
        }
        
        do {
            // Log current audio device
            if let device = MacOSAudioDeviceManager.shared.getCurrentOutputDevice() {
                print("🎵 Playing on: \(device.name)")
            }
            
            try player.playScene(jsonConfig: jsonConfig, volume: Float(volume))
            isPlaying = true
            startTimer()
            print("Started playing \(selectedActivity.rawValue)")
        } catch {
            print("Error playing: \(error)")
        }
    }
    
    func stop() {
        player.stop()
        isPlaying = false
        stopTimer()
    }
    
    func manuallyRestartForRouteChange() {
        guard isPlaying else { return }
        
        print("🔄 Restarting playback for route change")
        let currentActivity = selectedActivity
        let currentTime = sessionTime
        
        // Stop current playback
        player.stop()
        
        // Wait for route to stabilize
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) { [weak self] in
            guard let self = self else { return }
            
            // Restart playback
            if let jsonConfig = currentActivity.loadSceneJSON() {
                do {
                    try self.player.playScene(jsonConfig: jsonConfig, volume: Float(self.volume))
                    self.sessionTime = currentTime
                    print("✅ Playback restarted")
                } catch {
                    print("❌ Failed to restart: \(error)")
                    self.isPlaying = false
                }
            }
        }
    }
    
    private func updateVolume() {
        if isPlaying {
            let currentActivity = selectedActivity
            let currentTime = sessionTime
            
            player.stop()
            
            if let jsonConfig = currentActivity.loadSceneJSON() {
                try? player.playScene(jsonConfig: jsonConfig, volume: Float(volume))
                sessionTime = currentTime
            }
        }
    }
    
    private func startTimer() {
        timer = Timer.scheduledTimer(withTimeInterval: 1.0, repeats: true) { [weak self] _ in
            self?.sessionTime += 1
        }
    }
    
    private func stopTimer() {
        timer?.invalidate()
        timer = nil
        sessionTime = 0
    }
}

// MARK: - Focus Activity Types (shared)
enum FocusActivity: String, CaseIterable {
    case deepWork = "Deep Work"
    case creative = "Creative"
    case study = "Study"
    case relax = "Relax"
    
    var icon: String {
        switch self {
        case .deepWork: return "brain.head.profile"
        case .creative: return "paintbrush.pointed"
        case .study: return "book.fill"
        case .relax: return "leaf.fill"
        }
    }
    
    var color: Color {
        switch self {
        case .deepWork: return .blue
        case .creative: return .purple
        case .study: return .green
        case .relax: return .cyan
        }
    }
    
    var jsonFileName: String {
        switch self {
        case .deepWork: return "focus"
        case .creative: return "creative"
        case .study: return "sleep"
        case .relax: return "relax"
        }
    }
    
    func loadSceneJSON() -> String? {
        guard let url = Bundle.main.url(forResource: jsonFileName, withExtension: "json"),
              let data = try? Data(contentsOf: url),
              let jsonString = String(data: data, encoding: .utf8) else {
            print("Failed to load \(jsonFileName).json")
            return nil
        }
        return jsonString
    }
}

// MARK: - Audio Visualizer (shared)
struct AudioVisualizerView: View {
    let color: Color
    @State private var phases: [CGFloat] = Array(repeating: 0, count: 5)
    
    var body: some View {
        HStack(spacing: 6) {
            ForEach(0..<5, id: \.self) { index in
                RoundedRectangle(cornerRadius: 3)
                    .fill(color.gradient)
                    .frame(width: 8)
                    .frame(height: barHeight(for: index))
                    .animation(
                        .easeInOut(duration: 0.5 + Double(index) * 0.1)
                        .repeatForever(autoreverses: true),
                        value: phases[index]
                    )
            }
        }
        .onAppear {
            for index in phases.indices {
                phases[index] = 1
            }
        }
    }
    
    private func barHeight(for index: Int) -> CGFloat {
        let baseHeight: CGFloat = 30
        let maxHeight: CGFloat = 80
        return baseHeight + (maxHeight - baseHeight) * phases[index]
    }
}

// MARK: - macOS Audio Device Manager
class MacOSAudioDeviceManager {
    static let shared = MacOSAudioDeviceManager()
    
    func listAllOutputDevices() {
        print("🔊 Available macOS output devices:")
        let devices = getOutputDevices()
        for device in devices {
            let isCurrent = device.id == getCurrentOutputDevice()?.id
            print("   \(isCurrent ? "▶️" : "  ") \(device.name) (ID: \(device.id))")
        }
    }
    
    func getOutputDevices() -> [(id: AudioDeviceID, name: String)] {
        var devices: [(AudioDeviceID, String)] = []
        
        var propertyAddress = AudioObjectPropertyAddress(
            mSelector: kAudioHardwarePropertyDevices,
            mScope: kAudioObjectPropertyScopeGlobal,
            mElement: kAudioObjectPropertyElementMain
        )
        
        var dataSize: UInt32 = 0
        var status = AudioObjectGetPropertyDataSize(
            AudioObjectID(kAudioObjectSystemObject),
            &propertyAddress,
            0,
            nil,
            &dataSize
        )
        
        guard status == kAudioHardwareNoError else { return devices }
        
        let deviceCount = Int(dataSize) / MemoryLayout<AudioDeviceID>.size
        var deviceIDs = [AudioDeviceID](repeating: 0, count: deviceCount)
        
        status = AudioObjectGetPropertyData(
            AudioObjectID(kAudioObjectSystemObject),
            &propertyAddress,
            0,
            nil,
            &dataSize,
            &deviceIDs
        )
        
        guard status == kAudioHardwareNoError else { return devices }
        
        for deviceID in deviceIDs {
            if let name = getDeviceName(deviceID), isOutputDevice(deviceID) {
                devices.append((deviceID, name))
            }
        }
        
        return devices
    }
    
    func getCurrentOutputDevice() -> (id: AudioDeviceID, name: String)? {
        var propertyAddress = AudioObjectPropertyAddress(
            mSelector: kAudioHardwarePropertyDefaultOutputDevice,
            mScope: kAudioObjectPropertyScopeGlobal,
            mElement: kAudioObjectPropertyElementMain
        )
        
        var deviceID: AudioDeviceID = 0
        var dataSize = UInt32(MemoryLayout<AudioDeviceID>.size)
        
        let status = AudioObjectGetPropertyData(
            AudioObjectID(kAudioObjectSystemObject),
            &propertyAddress,
            0,
            nil,
            &dataSize,
            &deviceID
        )
        
        guard status == kAudioHardwareNoError,
              let name = getDeviceName(deviceID) else {
            return nil
        }
        
        return (deviceID, name)
    }
    
    func setDefaultOutputDevice(_ deviceID: AudioDeviceID) -> Bool {
        var propertyAddress = AudioObjectPropertyAddress(
            mSelector: kAudioHardwarePropertyDefaultOutputDevice,
            mScope: kAudioObjectPropertyScopeGlobal,
            mElement: kAudioObjectPropertyElementMain
        )
        
        var deviceID = deviceID
        let dataSize = UInt32(MemoryLayout<AudioDeviceID>.size)
        
        let status = AudioObjectSetPropertyData(
            AudioObjectID(kAudioObjectSystemObject),
            &propertyAddress,
            0,
            nil,
            dataSize,
            &deviceID
        )
        
        return status == kAudioHardwareNoError
    }
    
    private func getDeviceName(_ deviceID: AudioDeviceID) -> String? {
        var propertyAddress = AudioObjectPropertyAddress(
            mSelector: kAudioDevicePropertyDeviceNameCFString,
            mScope: kAudioObjectPropertyScopeGlobal,
            mElement: kAudioObjectPropertyElementMain
        )
        
        var dataSize = UInt32(MemoryLayout<CFString>.size)
        var deviceName: CFString = "" as CFString
        
        let status = AudioObjectGetPropertyData(
            deviceID,
            &propertyAddress,
            0,
            nil,
            &dataSize,
            &deviceName
        )
        
        return status == kAudioHardwareNoError ? (deviceName as String) : nil
    }
    
    private func isOutputDevice(_ deviceID: AudioDeviceID) -> Bool {
        var propertyAddress = AudioObjectPropertyAddress(
            mSelector: kAudioDevicePropertyStreamConfiguration,
            mScope: kAudioDevicePropertyScopeOutput,
            mElement: 0
        )
        
        var dataSize: UInt32 = 0
        let status = AudioObjectGetPropertyDataSize(
            deviceID,
            &propertyAddress,
            0,
            nil,
            &dataSize
        )
        
        return status == kAudioHardwareNoError && dataSize > 0
    }
}

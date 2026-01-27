//
//  Soma26_macOSApp.swift
//  Soma26 macOS
//
//  Created by Guillaume BAILLEUL on 27/01/2026.
//

import SwiftUI
import AppKit
import Combine
import CoreAudio

@main
struct Soma26_macOSApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) var appDelegate
    
    var body: some Scene {
        // Empty scene - we only use menu bar
        Settings {
            EmptyView()
        }
    }
}

// MARK: - App Delegate

class AppDelegate: NSObject, NSApplicationDelegate {
    var statusItem: NSStatusItem!
    var popover: NSPopover!
    var viewModel: PlayerViewModel!
    private var cancellables = Set<AnyCancellable>()
    
    func applicationDidFinishLaunching(_ notification: Notification) {
        // Hide from Dock
        NSApp.setActivationPolicy(.accessory)
        
        // Create the view model
        viewModel = PlayerViewModel()
        
        // Create the status item (menu bar icon)
        statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        
        if let button = statusItem.button {
            // Use SF Symbol for the icon
            button.image = NSImage(systemSymbolName: "waveform.circle", accessibilityDescription: "Soma")
            button.action = #selector(togglePopover)
            button.target = self
            
            // Optional: Update icon when playing
            viewModel.objectWillChange.sink { [weak self] (_: Void) in
                DispatchQueue.main.async {
                    self?.updateMenuBarIcon()
                }
            }
            .store(in: &cancellables)
        }
        
        // Create the popover
        popover = NSPopover()
        popover.contentSize = NSSize(width: 360, height: 480)
        popover.behavior = .transient
        popover.contentViewController = NSHostingController(rootView: MenuBarContentView(viewModel: viewModel))
        
        // Optional: Register keyboard shortcuts
        // Uncomment to enable Cmd+Shift+Space to play/pause
        // KeyboardShortcutManager.shared.registerGlobalShortcut(viewModel: viewModel)
    }
    
    private func updateMenuBarIcon() {
        guard let button = statusItem.button else { return }
        
        // Change icon based on playing state
        let iconName = viewModel.isPlaying ? "waveform.circle.fill" : "waveform.circle"
        button.image = NSImage(systemSymbolName: iconName, accessibilityDescription: "Soma")
    }
    
    @objc func togglePopover() {
        if let button = statusItem.button {
            if popover.isShown {
                popover.performClose(nil)
            } else {
                popover.show(relativeTo: button.bounds, of: button, preferredEdge: .minY)
                
                // Activate app to give it focus
                NSApp.activate(ignoringOtherApps: true)
            }
        }
    }
    
    func applicationWillTerminate(_ notification: Notification) {
        // Clean up
        viewModel.stop()
    }
}

// MARK: - Player View Model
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
        if let currentDevice = MacOSAudioDeviceManager.shared.getCurrentOutputDevice() {
            print("🔊 Current audio output: \(currentDevice.name)")
        }
    }
    
    func playFocus() {
        guard let jsonConfig = selectedActivity.loadSceneJSON() else {
            print("Error: Could not load scene configuration for \(selectedActivity.rawValue)")
            return
        }
        
        do {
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
        
        player.stop()
        
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) { [weak self] in
            guard let self = self else { return }
            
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

// MARK: - Focus Activity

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
              var jsonString = String(data: data, encoding: .utf8) else {
            print("Failed to load \(jsonFileName).json")
            return nil
        }
        
        // Resolve any relative audio file paths to absolute bundle paths
        jsonString = resolveAudioFilePaths(in: jsonString)
        
        return jsonString
    }
    
    private func resolveAudioFilePaths(in jsonString: String) -> String {
        var modifiedJSON = jsonString
        
        // Find all "file": "path/to/file.mp3" patterns
        let pattern = #""file"\s*:\s*"([^"]+)""#
        
        guard let regex = try? NSRegularExpression(pattern: pattern, options: []) else {
            return jsonString
        }
        
        let matches = regex.matches(in: jsonString, options: [], range: NSRange(location: 0, length: jsonString.utf16.count))
        
        // Process matches in reverse order to maintain string positions
        for match in matches.reversed() {
            guard match.numberOfRanges >= 2 else { continue }
            
            let filePathRange = match.range(at: 1)
            guard let swiftRange = Range(filePathRange, in: jsonString) else { continue }
            
            let relativePath = String(jsonString[swiftRange])
            
            // Try to find the file in the bundle
            if let absolutePath = findAudioFileInBundle(relativePath: relativePath) {
                let fullMatchRange = match.range(at: 0)
                guard let fullSwiftRange = Range(fullMatchRange, in: modifiedJSON) else { continue }
                
                let replacement = #""file": "\#(absolutePath)""#
                modifiedJSON.replaceSubrange(fullSwiftRange, with: replacement)
                
                print("📁 Resolved audio path: \(relativePath) -> \(absolutePath)")
            } else {
                print("⚠️ Warning: Could not find audio file in bundle: \(relativePath)")
            }
        }
        
        return modifiedJSON
    }
    
    private func findAudioFileInBundle(relativePath: String) -> String? {
        // Try direct path first
        if let url = Bundle.main.url(forResource: relativePath, withExtension: nil) {
            return url.path
        }
        
        // Extract just the filename
        let filename = (relativePath as NSString).lastPathComponent
        let filenameWithoutExt = (filename as NSString).deletingPathExtension
        let ext = (filename as NSString).pathExtension
        
        // Try to find by filename only
        if let url = Bundle.main.url(forResource: filenameWithoutExt, withExtension: ext.isEmpty ? nil : ext) {
            return url.path
        }
        
        // Try to find in Resources folder with original structure
        if let resourcesURL = Bundle.main.resourceURL {
            let fullPath = resourcesURL.appendingPathComponent(relativePath)
            if FileManager.default.fileExists(atPath: fullPath.path) {
                return fullPath.path
            }
        }
        
        return nil
    }
}

// MARK: - Menu Bar Content View

struct MenuBarContentView: View {
    @ObservedObject var viewModel: PlayerViewModel
    
    var body: some View {
        ZStack {
            LinearGradient(
                colors: viewModel.isPlaying ?
                    [.blue.opacity(0.2), .purple.opacity(0.3)] :
                    [.indigo.opacity(0.3), .blue.opacity(0.2)],
                startPoint: .topLeading,
                endPoint: .bottomTrailing
            )
            .ignoresSafeArea()
            
            VStack(spacing: 0) {
                MenuBarHeaderView(sessionTime: viewModel.sessionTime)
                    .padding(.top, 20)
                
                Spacer()
                
                if viewModel.isPlaying {
                    MenuBarPlayingView(viewModel: viewModel)
                } else {
                    MenuBarFocusSelectionView(viewModel: viewModel)
                }
                
                Spacer()
                
                MenuBarControlsView(viewModel: viewModel)
                    .padding(.bottom, 20)
                
                Divider()
                    .padding(.horizontal, 16)
                
                Button {
                    NSApplication.shared.terminate(nil)
                } label: {
                    Label("Quit Soma", systemImage: "power")
                        .font(.system(size: 12, weight: .medium))
                        .foregroundStyle(.white.opacity(0.7))
                        .frame(maxWidth: .infinity)
                        .frame(height: 36)
                }
                .buttonStyle(.plain)
            }
        }
        .frame(width: 360, height: 480)
        .preferredColorScheme(.dark)
    }
}

struct MenuBarHeaderView: View {
    let sessionTime: TimeInterval
    
    var body: some View {
        VStack(spacing: 6) {
            Text("SOMA")
                .font(.system(size: 24, weight: .black, design: .rounded))
                .foregroundStyle(.white)
            
            if sessionTime > 0 {
                Text(formatTime(sessionTime))
                    .font(.system(size: 14, weight: .medium, design: .monospaced))
                    .foregroundStyle(.white.opacity(0.7))
            }
        }
    }
    
    private func formatTime(_ time: TimeInterval) -> String {
        let minutes = Int(time) / 60
        let seconds = Int(time) % 60
        return String(format: "%02d:%02d", minutes, seconds)
    }
}

struct MenuBarFocusSelectionView: View {
    @ObservedObject var viewModel: PlayerViewModel
    
    var body: some View {
        VStack(spacing: 20) {
            Text("Choose Your Focus")
                .font(.system(size: 18, weight: .semibold))
                .foregroundStyle(.white)
            
            VStack(spacing: 12) {
                ForEach(FocusActivity.allCases, id: \.self) { activity in
                    MenuBarFocusCard(
                        activity: activity,
                        isSelected: viewModel.selectedActivity == activity
                    )
                    .onTapGesture {
                        withAnimation(.spring(response: 0.3, dampingFraction: 0.7)) {
                            viewModel.selectedActivity = activity
                        }
                    }
                }
            }
            .padding(.horizontal, 20)
        }
    }
}

struct MenuBarFocusCard: View {
    let activity: FocusActivity
    let isSelected: Bool
    
    var body: some View {
        HStack(spacing: 16) {
            Image(systemName: activity.icon)
                .font(.system(size: 24))
                .foregroundStyle(activity.color)
                .frame(width: 32)
            
            Text(activity.rawValue)
                .font(.system(size: 14, weight: .semibold))
                .foregroundStyle(.white)
            
            Spacer()
            
            if isSelected {
                Image(systemName: "checkmark.circle.fill")
                    .font(.system(size: 16))
                    .foregroundStyle(activity.color)
            }
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 12)
        .background {
            RoundedRectangle(cornerRadius: 12, style: .continuous)
                .fill(.ultraThinMaterial)
                .overlay {
                    RoundedRectangle(cornerRadius: 12, style: .continuous)
                        .stroke(isSelected ? activity.color : .white.opacity(0.1), lineWidth: 1.5)
                }
        }
    }
}

struct MenuBarPlayingView: View {
    @ObservedObject var viewModel: PlayerViewModel
    
    var body: some View {
        VStack(spacing: 24) {
            VStack(spacing: 12) {
                Image(systemName: viewModel.selectedActivity.icon)
                    .font(.system(size: 48))
                    .foregroundStyle(viewModel.selectedActivity.color)
                
                Text(viewModel.selectedActivity.rawValue)
                    .font(.system(size: 18, weight: .semibold))
                    .foregroundStyle(.white)
            }
            
            AudioVisualizerView(color: viewModel.selectedActivity.color)
                .frame(height: 80)
                .padding(.horizontal, 32)
        }
    }
}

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

struct MenuBarControlsView: View {
    @ObservedObject var viewModel: PlayerViewModel
    
    var body: some View {
        VStack(spacing: 16) {
            VStack(spacing: 8) {
                HStack {
                    Image(systemName: "speaker.fill")
                        .font(.system(size: 12))
                        .foregroundStyle(.white.opacity(0.5))
                        .frame(width: 20)
                    
                    Slider(value: $viewModel.volume, in: 0...1)
                        .tint(viewModel.selectedActivity.color)
                    
                    Image(systemName: "speaker.wave.3.fill")
                        .font(.system(size: 12))
                        .foregroundStyle(.white.opacity(0.5))
                        .frame(width: 20)
                    
                    Text("\(Int(viewModel.volume * 100))%")
                        .font(.system(size: 11, weight: .medium, design: .monospaced))
                        .foregroundStyle(.white.opacity(0.6))
                        .frame(width: 40)
                }
                .padding(.horizontal, 20)
            }
            
            Button {
                withAnimation(.spring(response: 0.3, dampingFraction: 0.7)) {
                    if viewModel.isPlaying {
                        viewModel.stop()
                    } else {
                        viewModel.playFocus()
                    }
                }
            } label: {
                HStack(spacing: 8) {
                    Image(systemName: viewModel.isPlaying ? "stop.fill" : "play.fill")
                        .font(.system(size: 16, weight: .semibold))
                    
                    Text(viewModel.isPlaying ? "Stop" : "Start Focus")
                        .font(.system(size: 14, weight: .semibold))
                }
                .foregroundStyle(.white)
                .frame(maxWidth: .infinity)
                .frame(height: 44)
                .background {
                    RoundedRectangle(cornerRadius: 12, style: .continuous)
                        .fill(viewModel.isPlaying ?
                            Color.red.gradient :
                            viewModel.selectedActivity.color.gradient)
                }
            }
            .buttonStyle(.plain)
            .padding(.horizontal, 20)
        }
    }
}

// MARK: - macOS Audio Device Manager

class MacOSAudioDeviceManager {
    static let shared = MacOSAudioDeviceManager()
    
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
}



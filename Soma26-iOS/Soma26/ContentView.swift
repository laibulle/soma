import SwiftUI
import Combine
import AVFoundation
import AVKit
import MediaPlayer
#if targetEnvironment(macCatalyst) || os(macOS)
import CoreAudio
#endif

struct ContentView: View {
    @StateObject private var viewModel = PlayerViewModel()
    
    var body: some View {
        ZStack {
            // Animated gradient background
            AnimatedGradientBackground(isPlaying: viewModel.isPlaying)
                .ignoresSafeArea()
            
            VStack(spacing: 0) {
                // Header
                HeaderView(sessionTime: viewModel.sessionTime)
                    .padding(.top, 60)
                
                Spacer()
                
                // Main content
                if viewModel.isPlaying {
                    PlayingView(viewModel: viewModel)
                } else {
                    FocusSelectionView(viewModel: viewModel)
                }
                
                Spacer()
                
                // Bottom controls
                ControlsView(viewModel: viewModel)
                    .padding(.bottom, 40)
            }
        }
        .preferredColorScheme(.dark)
    }
}

// MARK: - View Model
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
    @Published var showVolumeControl = false
    
    let player = SomaPlayer() // Make player accessible
    private var timer: Timer?
    private var audioSessionKeepAliveTimer: Timer? // Keep audio session active for Rust audio
    
    init() {
        // Initialize with current system volume
        volume = Double(AVAudioSession.sharedInstance().outputVolume)
        
        // Configure audio session for AirPlay
        configureAudioSession()
        
        // Setup remote control commands
        setupRemoteCommandCenter()
    }
    
    deinit {
        NotificationCenter.default.removeObserver(self)
        audioSessionKeepAliveTimer?.invalidate()
    }
    
    private func configureAudioSession() {
        do {
            let audioSession = AVAudioSession.sharedInstance()
            
            // Configure for playback with AirPlay support
            // Using .longFormAudio policy for continuous audio apps (meditation/focus)
            try audioSession.setCategory(
                .playback,
                mode: .default,
                policy: .longFormAudio,
                options: []
            )
            
            // Activate the audio session
            try audioSession.setActive(true, options: [])
            
            // Listen for route changes
            NotificationCenter.default.addObserver(
                self,
                selector: #selector(handleRouteChange),
                name: AVAudioSession.routeChangeNotification,
                object: audioSession
            )
            
            // Listen for interruptions (important for Rust audio!)
            NotificationCenter.default.addObserver(
                self,
                selector: #selector(handleAudioInterruption),
                name: AVAudioSession.interruptionNotification,
                object: audioSession
            )
            
            print("✅ AVAudioSession configured successfully with .longFormAudio policy")
            logCurrentAudioRoute()
        } catch {
            print("❌ Failed to configure audio session: \(error)")
        }
    }
    
    @objc private func handleAudioInterruption(notification: Notification) {
        guard let userInfo = notification.userInfo,
              let typeValue = userInfo[AVAudioSessionInterruptionTypeKey] as? UInt,
              let type = AVAudioSession.InterruptionType(rawValue: typeValue) else {
            return
        }
        
        switch type {
        case .began:
            // Interruption began (phone call, etc.)
            print("🔴 Audio interrupted - pausing")
            if isPlaying {
                stop()
            }
            
        case .ended:
            // Interruption ended
            guard let optionsValue = userInfo[AVAudioSessionInterruptionOptionKey] as? UInt else { return }
            let options = AVAudioSession.InterruptionOptions(rawValue: optionsValue)
            
            if options.contains(.shouldResume) {
                print("🟢 Audio interruption ended - can resume")
                // Optionally auto-resume
                do {
                    try AVAudioSession.sharedInstance().setActive(true)
                    playFocus()
                } catch {
                    print("Failed to resume after interruption: \(error)")
                }
            }
            
        @unknown default:
            break
        }
    }
    
    private func setupRemoteCommandCenter() {
        let commandCenter = MPRemoteCommandCenter.shared()
        
        // Enable play command
        commandCenter.playCommand.isEnabled = true
        commandCenter.playCommand.addTarget { [weak self] _ in
            guard let self = self else { return .commandFailed }
            if !self.isPlaying {
                self.playFocus()
                return .success
            }
            return .commandFailed
        }
        
        // Enable pause command
        commandCenter.pauseCommand.isEnabled = true
        commandCenter.pauseCommand.addTarget { [weak self] _ in
            guard let self = self else { return .commandFailed }
            if self.isPlaying {
                self.stop()
                return .success
            }
            return .commandFailed
        }
        
        // Enable toggle play/pause command
        commandCenter.togglePlayPauseCommand.isEnabled = true
        commandCenter.togglePlayPauseCommand.addTarget { [weak self] _ in
            guard let self = self else { return .commandFailed }
            if self.isPlaying {
                self.stop()
            } else {
                self.playFocus()
            }
            return .success
        }
        
        print("✅ Remote Command Center configured")
    }
    
    private func updateNowPlayingInfo() {
        // Get metadata directly from Rust player
        let metadata = player.getMetadata()
        
        var nowPlayingInfo = [String: Any]()
        
        // Use Rust-provided metadata (single source of truth!)
        nowPlayingInfo[MPMediaItemPropertyTitle] = metadata.title
        nowPlayingInfo[MPMediaItemPropertyArtist] = metadata.artist
        nowPlayingInfo[MPMediaItemPropertyAlbumTitle] = "Focus Sessions"
        
        // Use Rust's playback state
        nowPlayingInfo[MPNowPlayingInfoPropertyPlaybackRate] = metadata.isPlaying ? 1.0 : 0.0
        
        // Set elapsed time
        nowPlayingInfo[MPNowPlayingInfoPropertyElapsedPlaybackTime] = sessionTime
        
        // Optional: Set artwork (iOS only)
        #if os(iOS)
        if let image = UIImage(systemName: selectedActivity.icon) {
            // Create a larger version for better quality
            let config = UIImage.SymbolConfiguration(pointSize: 300, weight: .regular)
            if let largeImage = image.applyingSymbolConfiguration(config) {
                let artwork = MPMediaItemArtwork(boundsSize: largeImage.size) { _ in
                    return largeImage
                }
                nowPlayingInfo[MPMediaItemPropertyArtwork] = artwork
            }
        }
        #endif
        
        // Update the Now Playing Info Center
        MPNowPlayingInfoCenter.default().nowPlayingInfo = nowPlayingInfo
        
        print("✅ Now Playing info updated (from Rust metadata):")
        print("   Title: \(metadata.title)")
        print("   Artist: \(metadata.artist)")
        print("   Playing: \(metadata.isPlaying)")
        print("   Elapsed: \(sessionTime)s")
        print("   Info dict count: \(nowPlayingInfo.count)")
    }
    
    private func clearNowPlayingInfo() {
        MPNowPlayingInfoCenter.default().nowPlayingInfo = nil
        print("✅ Now Playing info cleared")
    }
    
    @objc private func handleRouteChange(notification: Notification) {
        guard let userInfo = notification.userInfo,
              let reasonValue = userInfo[AVAudioSessionRouteChangeReasonKey] as? UInt,
              let reason = AVAudioSession.RouteChangeReason(rawValue: reasonValue) else {
            return
        }
        
        print("Audio route changed: \(reason)")
        logCurrentAudioRoute()
        
        // If route changes while playing, might need to restart playback
        if isPlaying {
            switch reason {
            case .newDeviceAvailable, .oldDeviceUnavailable:
                // Route changed, audio should automatically route to new device
                print("Route changed while playing - audio routing updated")
            default:
                break
            }
        }
    }
    
    private func logCurrentAudioRoute() {
        let session = AVAudioSession.sharedInstance()
        let currentRoute = session.currentRoute
        print("Current audio route:")
        for output in currentRoute.outputs {
            print("  - Output: \(output.portName) (\(output.portType.rawValue))")
        }
    }
    
    func playFocus() {
        // Ensure audio session is active before playing
        do {
            try AVAudioSession.sharedInstance().setActive(true)
            logCurrentAudioRoute()
        } catch {
            print("Failed to activate audio session: \(error)")
        }
        
        guard let jsonConfig = selectedActivity.loadSceneJSON() else {
            print("Error: Could not load scene configuration for \(selectedActivity.rawValue)")
            return
        }
        
        do {
            try player.playScene(jsonConfig: jsonConfig, volume: Float(volume))
            isPlaying = true
            startTimer()
            startAudioSessionKeepAlive() // CRITICAL for Rust audio!
            updateNowPlayingInfo() // Update Now Playing info when playback starts
            
            // Debug: Verify Now Playing info was set
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) {
                let info = MPNowPlayingInfoCenter.default().nowPlayingInfo
                let rustMetadata = self.player.getMetadata()
                
                print("🔍 Now Playing verification:")
                print("   Is set: \(info != nil)")
                print("   Title: \(info?[MPMediaItemPropertyTitle] as? String ?? "nil")")
                print("   Artist: \(info?[MPMediaItemPropertyArtist] as? String ?? "nil")")
                print("   Playback rate: \(info?[MPNowPlayingInfoPropertyPlaybackRate] as? Double ?? 0)")
                print("   Rust isPlaying: \(rustMetadata.isPlaying)")
                print("   Swift isPlaying: \(self.isPlaying)")
            }
            
            print("Started playing \(selectedActivity.rawValue)")
        } catch {
            print("Error playing: \(error)")
        }
    }
    
    func stop() {
        player.stop()
        isPlaying = false
        stopTimer()
        stopAudioSessionKeepAlive() // Stop keep-alive for Rust audio
        updateNowPlayingInfo() // Update to show paused state
    }
    
    func toggleVolumeControl() {
        withAnimation(.spring(response: 0.3, dampingFraction: 0.7)) {
            showVolumeControl.toggle()
        }
    }
    
    func manuallyRestartForRouteChange() {
        guard isPlaying else { return }
        
        print("🔄 Manual restart triggered")
        let currentActivity = selectedActivity
        let currentTime = sessionTime
        
        // Stop current playback
        player.stop()
        
        // Wait for route to stabilize
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) { [weak self] in
            guard let self = self else { return }
            
            print("🔄 Restarting on new route...")
            
            // Restart playback
            if let jsonConfig = currentActivity.loadSceneJSON() {
                do {
                    try self.player.playScene(jsonConfig: jsonConfig, volume: Float(self.volume))
                    self.sessionTime = currentTime
                    print("✅ Playback restarted successfully")
                } catch {
                    print("❌ Failed to restart: \(error)")
                    self.isPlaying = false
                }
            }
        }
    }
    
    private func updateVolume() {
        // If playing, restart with new volume
        if isPlaying {
            let wasPlaying = isPlaying
            let currentActivity = selectedActivity
            let currentTime = sessionTime
            
            // Stop current playback
            player.stop()
            
            // Restart with new volume
            if wasPlaying, let jsonConfig = currentActivity.loadSceneJSON() {
                try? player.playScene(jsonConfig: jsonConfig, volume: Float(volume))
                sessionTime = currentTime // Preserve session time
            }
        }
    }
    
    private func startTimer() {
        timer = Timer.scheduledTimer(withTimeInterval: 1.0, repeats: true) { [weak self] _ in
            self?.sessionTime += 1
            self?.updateNowPlayingInfo() // Update elapsed time in Now Playing
        }
    }
    
    private func stopTimer() {
        timer?.invalidate()
        timer = nil
        sessionTime = 0
    }
    
    /// Keep audio session active while Rust is playing
    /// This is critical for Now Playing controls to work with native audio backends
    private func startAudioSessionKeepAlive() {
        // Re-activate audio session periodically to ensure iOS knows we're playing
        audioSessionKeepAliveTimer = Timer.scheduledTimer(withTimeInterval: 5.0, repeats: true) { [weak self] _ in
            guard let self = self, self.isPlaying else { return }
            
            do {
                // Keep the session active - important for Rust audio!
                try AVAudioSession.sharedInstance().setActive(true, options: [])
                
                // Force update Now Playing to keep it alive
                self.updateNowPlayingInfo()
                
                print("🔄 Audio session keep-alive (for Rust audio)")
            } catch {
                print("⚠️ Failed to keep audio session active: \(error)")
            }
        }
    }
    
    private func stopAudioSessionKeepAlive() {
        audioSessionKeepAliveTimer?.invalidate()
        audioSessionKeepAliveTimer = nil
    }
}

// MARK: - Focus Activity Types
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

// MARK: - Header View
struct HeaderView: View {
    let sessionTime: TimeInterval
    
    var body: some View {
        VStack(spacing: 8) {
            Text("Soma26")
                .font(.system(size: 32, weight: .black, design: .rounded))
                .foregroundStyle(.white)
            
            if sessionTime > 0 {
                Text(formatTime(sessionTime))
                    .font(.system(size: 18, weight: .medium, design: .monospaced))
                    .foregroundStyle(.white.opacity(0.7))
                    .contentTransition(.numericText())
                    .padding(.horizontal, 24)
                    .padding(.vertical, 8)
                    .background {
                        Capsule()
                            .fill(.ultraThinMaterial)
                            .shadow(color: .black.opacity(0.2), radius: 8, y: 4)
                    }
            }
        }
    }
    
    private func formatTime(_ time: TimeInterval) -> String {
        let minutes = Int(time) / 60
        let seconds = Int(time) % 60
        return String(format: "%02d:%02d", minutes, seconds)
    }
}

// MARK: - Focus Selection View
struct FocusSelectionView: View {
    @ObservedObject var viewModel: PlayerViewModel
    
    var body: some View {
        VStack(spacing: 32) {
            Text("Choose Your Focus")
                .font(.system(size: 28, weight: .bold))
                .foregroundStyle(.white)
            
            LazyVGrid(
                columns: [
                    GridItem(.flexible(), spacing: 24),
                    GridItem(.flexible(), spacing: 24)
                ],
                spacing: 24
            ) {
                ForEach(FocusActivity.allCases, id: \.self) { activity in
                    FocusCard(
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
            .padding(.horizontal, 32)
        }
    }
}

// MARK: - Focus Card
struct FocusCard: View {
    let activity: FocusActivity
    let isSelected: Bool
    
    var body: some View {
        VStack(spacing: 16) {
            // Icon with glass effect background
            ZStack {
                Circle()
                    .fill(activity.color.opacity(0.2))
                    .frame(width: 70, height: 70)
                    .overlay {
                        Circle()
                            .stroke(activity.color.opacity(0.4), lineWidth: 2)
                    }
                    .shadow(color: activity.color.opacity(0.3), radius: 10, y: 5)
                
                Image(systemName: activity.icon)
                    .font(.system(size: 32))
                    .foregroundStyle(activity.color)
            }
            
            Text(activity.rawValue)
                .font(.system(size: 16, weight: .semibold))
                .foregroundStyle(.white)
        }
        .frame(height: 160)
        .frame(maxWidth: .infinity)
        .background {
            ZStack {
                // Layered glass effect for depth
                RoundedRectangle(cornerRadius: 24, style: .continuous)
                    .fill(.ultraThinMaterial)
                    .overlay {
                        RoundedRectangle(cornerRadius: 24, style: .continuous)
                            .fill(
                                LinearGradient(
                                    colors: [
                                        activity.color.opacity(isSelected ? 0.15 : 0.05),
                                        activity.color.opacity(isSelected ? 0.05 : 0.02)
                                    ],
                                    startPoint: .topLeading,
                                    endPoint: .bottomTrailing
                                )
                            )
                    }
                    .overlay {
                        RoundedRectangle(cornerRadius: 24, style: .continuous)
                            .stroke(
                                LinearGradient(
                                    colors: [
                                        isSelected ? activity.color.opacity(0.6) : .white.opacity(0.2),
                                        isSelected ? activity.color.opacity(0.3) : .white.opacity(0.1)
                                    ],
                                    startPoint: .topLeading,
                                    endPoint: .bottomTrailing
                                ),
                                lineWidth: isSelected ? 2 : 1
                            )
                    }
                    .shadow(color: isSelected ? activity.color.opacity(0.3) : .black.opacity(0.1), 
                           radius: isSelected ? 20 : 10, 
                           y: isSelected ? 10 : 5)
            }
        }
        .scaleEffect(isSelected ? 1.05 : 1.0)
        .animation(.spring(response: 0.3, dampingFraction: 0.7), value: isSelected)
    }
}

// MARK: - Playing View
struct PlayingView: View {
    @ObservedObject var viewModel: PlayerViewModel
    
    var body: some View {
        VStack(spacing: 40) {
            // Activity indicator with enhanced glass effect
            VStack(spacing: 20) {
                // Icon with multi-layered glass
                ZStack {
                    // Subtle wave animation behind everything
                    SubtleWaveBackground(color: viewModel.selectedActivity.color)
                        .frame(width: 200, height: 200)
                    
                    // Outer glow
                    Circle()
                        .fill(
                            RadialGradient(
                                colors: [
                                    viewModel.selectedActivity.color.opacity(0.3),
                                    viewModel.selectedActivity.color.opacity(0.1),
                                    .clear
                                ],
                                center: .center,
                                startRadius: 40,
                                endRadius: 80
                            )
                        )
                        .frame(width: 160, height: 160)
                        .blur(radius: 20)
                    
                    // Main glass container
                    Circle()
                        .fill(.ultraThinMaterial)
                        .frame(width: 120, height: 120)
                        .overlay {
                            Circle()
                                .fill(
                                    LinearGradient(
                                        colors: [
                                            viewModel.selectedActivity.color.opacity(0.2),
                                            viewModel.selectedActivity.color.opacity(0.05)
                                        ],
                                        startPoint: .topLeading,
                                        endPoint: .bottomTrailing
                                    )
                                )
                        }
                        .overlay {
                            Circle()
                                .stroke(
                                    LinearGradient(
                                        colors: [
                                            viewModel.selectedActivity.color.opacity(0.5),
                                            viewModel.selectedActivity.color.opacity(0.2)
                                        ],
                                        startPoint: .topLeading,
                                        endPoint: .bottomTrailing
                                    ),
                                    lineWidth: 2
                                )
                        }
                        .shadow(color: viewModel.selectedActivity.color.opacity(0.3), radius: 30, y: 15)
                    
                    Image(systemName: viewModel.selectedActivity.icon)
                        .font(.system(size: 50))
                        .foregroundStyle(viewModel.selectedActivity.color)
                }
                
                Text(viewModel.selectedActivity.rawValue)
                    .font(.system(size: 24, weight: .semibold))
                    .foregroundStyle(.white)
                    .padding(.horizontal, 32)
                    .padding(.vertical, 12)
                    .background {
                        Capsule()
                            .fill(.thinMaterial)
                            .overlay {
                                Capsule()
                                    .stroke(viewModel.selectedActivity.color.opacity(0.3), lineWidth: 1)
                            }
                            .shadow(color: .black.opacity(0.2), radius: 10, y: 5)
                    }
            }
        }
        .transition(.opacity.combined(with: .scale))
    }
}

// MARK: - Subtle Wave Background
struct SubtleWaveBackground: View {
    let color: Color
    @State private var phase1: CGFloat = 0
    @State private var phase2: CGFloat = 0
    @State private var phase3: CGFloat = 0
    
    var body: some View {
        ZStack {
            // First horizontal wave (slowest)
            HorizontalWave(phase: phase1, amplitude: 20, frequency: 1.5)
                .stroke(color.opacity(0.15), lineWidth: 2.5)
            
            // Second horizontal wave (medium speed)
            HorizontalWave(phase: phase2, amplitude: 15, frequency: 2.0)
                .stroke(color.opacity(0.12), lineWidth: 2.0)
            
            // Third horizontal wave (fastest)
            HorizontalWave(phase: phase3, amplitude: 10, frequency: 2.5)
                .stroke(color.opacity(0.10), lineWidth: 1.5)
        }
        .onAppear {
            // Animate waves with different timings for organic feel
            withAnimation(.linear(duration: 4.0).repeatForever(autoreverses: false)) {
                phase1 = 2.0 * .pi
            }
            
            withAnimation(.linear(duration: 3.0).repeatForever(autoreverses: false).delay(0.5)) {
                phase2 = 2.0 * .pi
            }
            
            withAnimation(.linear(duration: 2.5).repeatForever(autoreverses: false).delay(1.0)) {
                phase3 = 2.0 * .pi
            }
        }
    }
}

// MARK: - Horizontal Wave Shape
struct HorizontalWave: Shape {
    var phase: CGFloat
    let amplitude: CGFloat
    let frequency: CGFloat
    
    var animatableData: CGFloat {
        get { phase }
        set { phase = newValue }
    }
    
    func path(in rect: CGRect) -> Path {
        var path = Path()
        let width = rect.width
        let height = rect.height
        let midHeight = height / 2
        
        path.move(to: CGPoint(x: 0, y: midHeight))
        
        // Create smooth sine wave
        for x in stride(from: 0, through: width, by: 2) {
            let relativeX = x / width
            let sine = sin((relativeX * frequency * 2 * .pi) + phase)
            let y = midHeight + (sine * amplitude)
            path.addLine(to: CGPoint(x: x, y: y))
        }
        
        return path
    }
}

// MARK: - Audio Visualizer
struct AudioVisualizerView: View {
    let color: Color
    @State private var phases: [CGFloat] = Array(repeating: 0, count: 5)
    
    var body: some View {
        HStack(spacing: 8) {
            ForEach(0..<5, id: \.self) { index in
                RoundedRectangle(cornerRadius: 4)
                    .fill(color.gradient)
                    .frame(width: 12)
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
        let baseHeight: CGFloat = 40
        let maxHeight: CGFloat = 120
        return baseHeight + (maxHeight - baseHeight) * phases[index]
    }
}

// MARK: - Controls View
struct ControlsView: View {
    @ObservedObject var viewModel: PlayerViewModel
    
    var body: some View {
        VStack(spacing: 24) {
            // Volume control with enhanced glass
            if viewModel.showVolumeControl {
                VolumeControlView(viewModel: viewModel)
                    .transition(.move(edge: .bottom).combined(with: .opacity))
            }
            
            // Main controls container with glass effect
            HStack(spacing: 40) {
                // Volume button with glass
                Button {
                    viewModel.toggleVolumeControl()
                } label: {
                    ZStack {
                        Circle()
                            .fill(.ultraThinMaterial)
                            .overlay {
                                Circle()
                                    .fill(
                                        LinearGradient(
                                            colors: [
                                                .white.opacity(0.05),
                                                .white.opacity(0.02)
                                            ],
                                            startPoint: .topLeading,
                                            endPoint: .bottomTrailing
                                        )
                                    )
                            }
                            .overlay {
                                Circle()
                                    .stroke(
                                        LinearGradient(
                                            colors: [
                                                .white.opacity(0.2),
                                                .white.opacity(0.1)
                                            ],
                                            startPoint: .topLeading,
                                            endPoint: .bottomTrailing
                                        ),
                                        lineWidth: 1
                                    )
                            }
                            .shadow(color: .black.opacity(0.2), radius: 10, y: 5)
                        
                        Image(systemName: volumeIcon)
                            .font(.system(size: 24))
                            .foregroundStyle(.white)
                    }
                    .frame(width: 60, height: 60)
                }
                .buttonStyle(GlassButtonStyle())
                
                // Play/Stop button with prominent glass effect
                if viewModel.isPlaying {
                    Button {
                        withAnimation(.spring(response: 0.3, dampingFraction: 0.7)) {
                            viewModel.stop()
                        }
                    } label: {
                        ZStack {
                            // Outer glow
                            Circle()
                                .fill(
                                    RadialGradient(
                                        colors: [
                                            Color.red.opacity(0.4),
                                            Color.red.opacity(0.2),
                                            .clear
                                        ],
                                        center: .center,
                                        startRadius: 30,
                                        endRadius: 60
                                    )
                                )
                                .frame(width: 120, height: 120)
                                .blur(radius: 20)
                            
                            // Main button
                            Circle()
                                .fill(.ultraThinMaterial)
                                .overlay {
                                    Circle()
                                        .fill(
                                            RadialGradient(
                                                colors: [
                                                    Color.red.opacity(0.3),
                                                    Color.red.opacity(0.1)
                                                ],
                                                center: .center,
                                                startRadius: 0,
                                                endRadius: 40
                                            )
                                        )
                                }
                                .overlay {
                                    Circle()
                                        .stroke(
                                            LinearGradient(
                                                colors: [
                                                    Color.red.opacity(0.6),
                                                    Color.red.opacity(0.3)
                                                ],
                                                startPoint: .topLeading,
                                                endPoint: .bottomTrailing
                                            ),
                                            lineWidth: 2
                                        )
                                }
                                .shadow(color: Color.red.opacity(0.3), radius: 20, y: 10)
                            
                            Image(systemName: "stop.fill")
                                .font(.system(size: 28))
                                .foregroundStyle(.white)
                        }
                        .frame(width: 80, height: 80)
                    }
                    .buttonStyle(GlassButtonStyle())
                } else {
                    Button {
                        withAnimation(.spring(response: 0.3, dampingFraction: 0.7)) {
                            viewModel.playFocus()
                        }
                    } label: {
                        ZStack {
                            // Outer glow
                            Circle()
                                .fill(
                                    RadialGradient(
                                        colors: [
                                            viewModel.selectedActivity.color.opacity(0.4),
                                            viewModel.selectedActivity.color.opacity(0.2),
                                            .clear
                                        ],
                                        center: .center,
                                        startRadius: 30,
                                        endRadius: 60
                                    )
                                )
                                .frame(width: 120, height: 120)
                                .blur(radius: 20)
                            
                            // Main button
                            Circle()
                                .fill(.ultraThinMaterial)
                                .overlay {
                                    Circle()
                                        .fill(
                                            RadialGradient(
                                                colors: [
                                                    viewModel.selectedActivity.color.opacity(0.3),
                                                    viewModel.selectedActivity.color.opacity(0.1)
                                                ],
                                                center: .center,
                                                startRadius: 0,
                                                endRadius: 40
                                            )
                                        )
                                }
                                .overlay {
                                    Circle()
                                        .stroke(
                                            LinearGradient(
                                                colors: [
                                                    viewModel.selectedActivity.color.opacity(0.6),
                                                    viewModel.selectedActivity.color.opacity(0.3)
                                                ],
                                                startPoint: .topLeading,
                                                endPoint: .bottomTrailing
                                            ),
                                            lineWidth: 2
                                        )
                                }
                                .shadow(color: viewModel.selectedActivity.color.opacity(0.3), radius: 20, y: 10)
                            
                            Image(systemName: "play.fill")
                                .font(.system(size: 28))
                                .foregroundStyle(.white)
                                .offset(x: 2) // Optical centering
                        }
                        .frame(width: 80, height: 80)
                    }
                    .buttonStyle(GlassButtonStyle())
                }
                
                // AirPlay button with glass
                ZStack {
                    Circle()
                        .fill(.ultraThinMaterial)
                        .overlay {
                            Circle()
                                .fill(
                                    LinearGradient(
                                        colors: [
                                            .white.opacity(0.05),
                                            .white.opacity(0.02)
                                        ],
                                        startPoint: .topLeading,
                                        endPoint: .bottomTrailing
                                    )
                                )
                        }
                        .overlay {
                            Circle()
                                .stroke(
                                    LinearGradient(
                                        colors: [
                                            .white.opacity(0.2),
                                            .white.opacity(0.1)
                                        ],
                                        startPoint: .topLeading,
                                        endPoint: .bottomTrailing
                                    ),
                                    lineWidth: 1
                                )
                        }
                        .shadow(color: .black.opacity(0.2), radius: 10, y: 5)
                        .frame(width: 60, height: 60)
                    
                    AirPlayButton(viewModel: viewModel)
                        .frame(width: 44, height: 44)
                }
            }
        }
    }
    
    private var volumeIcon: String {
        if viewModel.volume == 0 {
            return "speaker.slash.fill"
        } else if viewModel.volume < 0.33 {
            return "speaker.wave.1.fill"
        } else if viewModel.volume < 0.66 {
            return "speaker.wave.2.fill"
        } else {
            return "speaker.wave.3.fill"
        }
    }
}

// MARK: - Glass Button Style
struct GlassButtonStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .scaleEffect(configuration.isPressed ? 0.95 : 1.0)
            .brightness(configuration.isPressed ? 0.1 : 0)
            .animation(.spring(response: 0.25, dampingFraction: 0.6), value: configuration.isPressed)
    }
}

// MARK: - Volume Control View
struct VolumeControlView: View {
    @ObservedObject var viewModel: PlayerViewModel
    
    var body: some View {
        VStack(spacing: 16) {
            // Title with glass pill
            Text("Volume")
                .font(.system(size: 12, weight: .semibold))
                .foregroundStyle(.white.opacity(0.7))
                .textCase(.uppercase)
                .tracking(1.5)
                .padding(.horizontal, 16)
                .padding(.vertical, 6)
                .background {
                    Capsule()
                        .fill(.thinMaterial)
                        .overlay {
                            Capsule()
                                .stroke(.white.opacity(0.1), lineWidth: 1)
                        }
                }
            
            HStack(spacing: 16) {
                Image(systemName: "speaker.fill")
                    .font(.system(size: 14))
                    .foregroundStyle(.white.opacity(0.5))
                    .frame(width: 24, height: 24)
                
                // Custom slider track with glass effect
                GeometryReader { geometry in
                    ZStack(alignment: .leading) {
                        // Track background
                        Capsule()
                            .fill(.ultraThinMaterial)
                            .frame(height: 6)
                            .overlay {
                                Capsule()
                                    .stroke(.white.opacity(0.1), lineWidth: 0.5)
                            }
                        
                        // Filled track with gradient
                        Capsule()
                            .fill(
                                LinearGradient(
                                    colors: [
                                        viewModel.selectedActivity.color.opacity(0.8),
                                        viewModel.selectedActivity.color.opacity(0.6)
                                    ],
                                    startPoint: .leading,
                                    endPoint: .trailing
                                )
                            )
                            .frame(width: geometry.size.width * viewModel.volume, height: 6)
                            .shadow(color: viewModel.selectedActivity.color.opacity(0.3), radius: 4, y: 2)
                    }
                }
                .frame(height: 6)
                .gesture(
                    DragGesture(minimumDistance: 0)
                        .onChanged { value in
                            let width = 200.0 // approximate width
                            viewModel.volume = min(max(0, value.location.x / width), 1)
                        }
                )
                
                Image(systemName: "speaker.wave.3.fill")
                    .font(.system(size: 14))
                    .foregroundStyle(.white.opacity(0.5))
                    .frame(width: 24, height: 24)
            }
            .frame(width: 200)
            
            // Volume percentage with glass background
            Text("\(Int(viewModel.volume * 100))%")
                .font(.system(size: 14, weight: .medium, design: .monospaced))
                .foregroundStyle(.white.opacity(0.8))
                .padding(.horizontal, 16)
                .padding(.vertical, 6)
                .background {
                    Capsule()
                        .fill(.thinMaterial)
                        .overlay {
                            Capsule()
                                .fill(viewModel.selectedActivity.color.opacity(0.1))
                        }
                        .overlay {
                            Capsule()
                                .stroke(viewModel.selectedActivity.color.opacity(0.2), lineWidth: 1)
                        }
                }
        }
        .padding(.vertical, 20)
        .padding(.horizontal, 28)
        .background {
            RoundedRectangle(cornerRadius: 24, style: .continuous)
                .fill(.ultraThinMaterial)
                .overlay {
                    RoundedRectangle(cornerRadius: 24, style: .continuous)
                        .fill(
                            LinearGradient(
                                colors: [
                                    viewModel.selectedActivity.color.opacity(0.08),
                                    viewModel.selectedActivity.color.opacity(0.03)
                                ],
                                startPoint: .topLeading,
                                endPoint: .bottomTrailing
                            )
                        )
                }
                .overlay {
                    RoundedRectangle(cornerRadius: 24, style: .continuous)
                        .stroke(
                            LinearGradient(
                                colors: [
                                    .white.opacity(0.2),
                                    .white.opacity(0.1)
                                ],
                                startPoint: .topLeading,
                                endPoint: .bottomTrailing
                            ),
                            lineWidth: 1
                        )
                }
                .shadow(color: .black.opacity(0.2), radius: 20, y: 10)
        }
    }
}

// MARK: - Animated Gradient Background
struct AnimatedGradientBackground: View {
    let isPlaying: Bool
    @State private var animateGradient = false
    
    var body: some View {
        LinearGradient(
            colors: isPlaying ? 
                [.blue.opacity(0.3), .purple.opacity(0.4), .pink.opacity(0.3)] :
                [.indigo.opacity(0.4), .blue.opacity(0.3), .cyan.opacity(0.2)],
            startPoint: animateGradient ? .topLeading : .bottomLeading,
            endPoint: animateGradient ? .bottomTrailing : .topTrailing
        )
        .ignoresSafeArea()
        .onAppear {
            withAnimation(.easeInOut(duration: 8.0).repeatForever(autoreverses: true)) {
                animateGradient = true
            }
        }
        .animation(.easeInOut(duration: 1.0), value: isPlaying)
    }
}

// MARK: - Button Style
struct ScaleButtonStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .scaleEffect(configuration.isPressed ? 0.9 : 1.0)
            .animation(.spring(response: 0.3, dampingFraction: 0.6), value: configuration.isPressed)
    }
}

// MARK: - AirPlay Button
struct AirPlayButton: UIViewRepresentable {
    @ObservedObject var viewModel: PlayerViewModel
    
    func makeUIView(context: Context) -> AVRoutePickerView {
        let routePickerView = AVRoutePickerView()
        routePickerView.backgroundColor = .clear
        routePickerView.activeTintColor = .white
        routePickerView.tintColor = .white.withAlphaComponent(0.8)
        
        // Set priority for AirPlay and Bluetooth
        routePickerView.prioritizesVideoDevices = false
        
        // Enable user interaction
        routePickerView.isUserInteractionEnabled = true
        
        // Set delegate
        routePickerView.delegate = context.coordinator
        
        // Customize the button appearance
        if let button = routePickerView.subviews.first(where: { $0 is UIButton }) as? UIButton {
            button.tintColor = .white
        }
        
        return routePickerView
    }
    
    func updateUIView(_ uiView: AVRoutePickerView, context: Context) {
        uiView.activeTintColor = .white
        uiView.tintColor = .white.withAlphaComponent(0.8)
    }
    
    func makeCoordinator() -> Coordinator {
        Coordinator(viewModel: viewModel)
    }
    
    class Coordinator: NSObject, AVRoutePickerViewDelegate {
        let viewModel: PlayerViewModel
        
        init(viewModel: PlayerViewModel) {
            self.viewModel = viewModel
        }
        
        func routePickerViewWillBeginPresentingRoutes(_ routePickerView: AVRoutePickerView) {
            print("📡 AirPlay picker opened")
        }
        
        func routePickerViewDidEndPresentingRoutes(_ routePickerView: AVRoutePickerView) {
            print("📡 AirPlay picker closed")
            
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) { [weak self] in
                guard let self = self else { return }
                
                // Try to use the new device selection API
                print("🎵 Checking available audio devices...")
                let availableDevices = self.viewModel.player.getAvailableDevices()
                print("🎵 Available devices from cpal: \(availableDevices)")
                
                // Runtime check for macOS/Catalyst
                #if targetEnvironment(macCatalyst) || os(macOS)
                if self.isRunningOnMacOrCatalyst() {
                    print("🖥️ Running on macOS/Catalyst (iPad app on Mac)")
                    
                    // Get the current system default device
                    if let currentDevice = MacOSAudioDeviceManager.shared.getCurrentOutputDevice() {
                        print("📡 macOS system output is now: \(currentDevice.name)")
                        
                        if availableDevices.count <= 1 {
                            print("⚠️ cpal only reports generic 'Default Device' (expected for iPad apps)")
                            print("   Audio will route through: \(currentDevice.name)")
                            print("   The system has already changed the default device for us!")
                        } else if availableDevices.contains(currentDevice.name) {
                            print("🎵 Setting cpal output to: \(currentDevice.name)")
                            self.viewModel.player.setOutputDevice(deviceName: currentDevice.name)
                        }
                        
                        // Restart playback to use new route
                        if self.viewModel.isPlaying {
                            print("📡 Restarting playback to pick up new default device...")
                            self.viewModel.manuallyRestartForRouteChange()
                        }
                    }
                    return
                }
                #endif
                
                // iOS/iPadOS - use AVAudioSession
                print("📱 Running on native iOS")
                let session = AVAudioSession.sharedInstance()
                let currentRoute = session.currentRoute
                print("📡 iOS route after picker closed:")
                for output in currentRoute.outputs {
                    print("   - \(output.portName) (\(output.portType.rawValue))")
                }
                
                // On real iOS devices, cpal should follow the AVAudioSession route
                if self.viewModel.isPlaying {
                    print("📡 Restarting playback on new iOS route...")
                    self.viewModel.manuallyRestartForRouteChange()
                }
            }
        }
        
        private func isRunningOnMacOrCatalyst() -> Bool {
            #if targetEnvironment(macCatalyst)
            return true
            #else
            // Check if running on macOS (iPad app on Mac)
            if #available(iOS 14.0, *) {
                return ProcessInfo.processInfo.isiOSAppOnMac
            }
            return false
            #endif
        }
    }
}

#Preview {
    ContentView()
}

// MARK: - macOS Audio Device Manager
#if targetEnvironment(macCatalyst) || os(macOS)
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
    
    func findDeviceByName(_ name: String) -> AudioDeviceID? {
        let devices = getOutputDevices()
        return devices.first(where: { $0.name.lowercased().contains(name.lowercased()) })?.id
    }
    
    func setOutputDeviceByName(_ name: String) -> Bool {
        guard let deviceID = findDeviceByName(name) else {
            print("❌ Could not find device named: \(name)")
            return false
        }
        
        print("🔄 Setting default output to: \(name) (ID: \(deviceID))")
        return setDefaultOutputDevice(deviceID)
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
#endif

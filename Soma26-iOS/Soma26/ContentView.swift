import SwiftUI
import Combine
import AVFoundation
import AVKit
import MediaPlayer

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
    
    private let player = SomaPlayer()
    private var timer: Timer?
    
    init() {
        // Initialize with current system volume
        volume = Double(AVAudioSession.sharedInstance().outputVolume)
        
        // Configure audio session for AirPlay
        configureAudioSession()
    }
    
    deinit {
        NotificationCenter.default.removeObserver(self)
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
            
            print("✅ AVAudioSession configured successfully with .longFormAudio policy")
            logCurrentAudioRoute()
        } catch {
            print("❌ Failed to configure audio session: \(error)")
        }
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
    
    func toggleVolumeControl() {
        withAnimation(.spring(response: 0.3, dampingFraction: 0.7)) {
            showVolumeControl.toggle()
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
        }
    }
    
    private func stopTimer() {
        timer?.invalidate()
        timer = nil
        sessionTime = 0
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
              let jsonString = String(data: data, encoding: .utf8) else {
            print("Failed to load \(jsonFileName).json")
            return nil
        }
        return jsonString
    }
}

// MARK: - Header View
struct HeaderView: View {
    let sessionTime: TimeInterval
    
    var body: some View {
        VStack(spacing: 8) {
            Text("SOMA")
                .font(.system(size: 32, weight: .black, design: .rounded))
                .foregroundStyle(.white)
            
            if sessionTime > 0 {
                Text(formatTime(sessionTime))
                    .font(.system(size: 18, weight: .medium, design: .monospaced))
                    .foregroundStyle(.white.opacity(0.7))
                    .contentTransition(.numericText())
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
            
            LazyVGrid(columns: [GridItem(.flexible()), GridItem(.flexible())], spacing: 20) {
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
            Image(systemName: activity.icon)
                .font(.system(size: 40))
                .foregroundStyle(activity.color)
            
            Text(activity.rawValue)
                .font(.system(size: 16, weight: .semibold))
                .foregroundStyle(.white)
        }
        .frame(height: 140)
        .frame(maxWidth: .infinity)
        .background {
            RoundedRectangle(cornerRadius: 24, style: .continuous)
                .fill(.ultraThinMaterial)
                .overlay {
                    RoundedRectangle(cornerRadius: 24, style: .continuous)
                        .stroke(isSelected ? activity.color : .white.opacity(0.1), lineWidth: 2)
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
            // Activity indicator
            VStack(spacing: 16) {
                Image(systemName: viewModel.selectedActivity.icon)
                    .font(.system(size: 60))
                    .foregroundStyle(viewModel.selectedActivity.color)
                
                Text(viewModel.selectedActivity.rawValue)
                    .font(.system(size: 24, weight: .semibold))
                    .foregroundStyle(.white)
            }
            
            // Audio visualizer
            AudioVisualizerView(color: viewModel.selectedActivity.color)
                .frame(height: 120)
                .padding(.horizontal, 40)
        }
        .transition(.opacity.combined(with: .scale))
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
            // Volume control
            if viewModel.showVolumeControl {
                VolumeControlView(viewModel: viewModel)
                    .transition(.move(edge: .bottom).combined(with: .opacity))
            }
            
            // Main controls
            HStack(spacing: 40) {
                // Volume button
                Button {
                    viewModel.toggleVolumeControl()
                } label: {
                    Image(systemName: volumeIcon)
                        .font(.system(size: 24))
                        .foregroundStyle(.white)
                        .frame(width: 60, height: 60)
                        .background {
                            Circle()
                                .fill(.ultraThinMaterial)
                        }
                }
                .buttonStyle(ScaleButtonStyle())
                
                // Play/Stop button
                if viewModel.isPlaying {
                    Button {
                        withAnimation(.spring(response: 0.3, dampingFraction: 0.7)) {
                            viewModel.stop()
                        }
                    } label: {
                        Image(systemName: "stop.fill")
                            .font(.system(size: 28))
                            .foregroundStyle(.white)
                            .frame(width: 80, height: 80)
                            .background {
                                Circle()
                                    .fill(.red.gradient)
                            }
                    }
                    .buttonStyle(ScaleButtonStyle())
                } else {
                    Button {
                        withAnimation(.spring(response: 0.3, dampingFraction: 0.7)) {
                            viewModel.playFocus()
                        }
                    } label: {
                        Image(systemName: "play.fill")
                            .font(.system(size: 28))
                            .foregroundStyle(.white)
                            .frame(width: 80, height: 80)
                            .background {
                                Circle()
                                    .fill(viewModel.selectedActivity.color.gradient)
                            }
                    }
                    .buttonStyle(ScaleButtonStyle())
                }
                
                // AirPlay button
                ZStack {
                    Circle()
                        .fill(.ultraThinMaterial)
                        .frame(width: 60, height: 60)
                    
                    AirPlayButton()
                        .frame(width: 44, height: 44)
                }
                .frame(width: 60, height: 60)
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

// MARK: - Volume Control View
struct VolumeControlView: View {
    @ObservedObject var viewModel: PlayerViewModel
    
    var body: some View {
        VStack(spacing: 12) {
            Text("Volume")
                .font(.system(size: 14, weight: .semibold))
                .foregroundStyle(.white.opacity(0.7))
            
            HStack(spacing: 16) {
                Image(systemName: "speaker.fill")
                    .font(.system(size: 14))
                    .foregroundStyle(.white.opacity(0.5))
                
                Slider(value: $viewModel.volume, in: 0...1)
                    .tint(viewModel.selectedActivity.color)
                    .frame(width: 200)
                
                Image(systemName: "speaker.wave.3.fill")
                    .font(.system(size: 14))
                    .foregroundStyle(.white.opacity(0.5))
            }
            
            Text("\(Int(viewModel.volume * 100))%")
                .font(.system(size: 12, weight: .medium, design: .monospaced))
                .foregroundStyle(.white.opacity(0.6))
        }
        .padding(.vertical, 16)
        .padding(.horizontal, 24)
        .background {
            RoundedRectangle(cornerRadius: 20, style: .continuous)
                .fill(.ultraThinMaterial)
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
    func makeUIView(context: Context) -> AVRoutePickerView {
        let routePickerView = AVRoutePickerView()
        routePickerView.backgroundColor = .clear
        routePickerView.activeTintColor = .white
        routePickerView.tintColor = .white.withAlphaComponent(0.8)
        
        // Set priority for AirPlay and Bluetooth
        routePickerView.prioritizesVideoDevices = false
        
        // Enable user interaction
        routePickerView.isUserInteractionEnabled = true
        
        // Customize the button appearance
        if let button = routePickerView.subviews.first(where: { $0 is UIButton }) as? UIButton {
            button.tintColor = .white
        }
        
        return routePickerView
    }
    
    func updateUIView(_ uiView: AVRoutePickerView, context: Context) {
        // Update tint colors if needed
        uiView.activeTintColor = .white
        uiView.tintColor = .white.withAlphaComponent(0.8)
    }
}

#Preview {
    ContentView()
}

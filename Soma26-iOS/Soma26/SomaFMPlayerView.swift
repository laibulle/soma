import SwiftUI
import Combine
import AVFoundation
import MediaPlayer

/// Soma FM-style player UI matching the web interface at soma.base59.dev
/// Minimal, web-inspired design with compact controls
struct SomaFMPlayerView: View {
    @StateObject private var viewModel = SomaFMViewModel()
    @State private var showStationPicker = false
    
    var body: some View {
        ZStack {
            // Gradient background inspired by web player
            LinearGradient(
                colors: [
                    Color(red: 0.1, green: 0.1, blue: 0.15),
                    Color(red: 0.05, green: 0.05, blue: 0.1)
                ],
                startPoint: .topLeading,
                endPoint: .bottomTrailing
            )
            .ignoresSafeArea()
            
            VStack(spacing: 0) {
                Spacer()
                
                // Compact player card (web-style)
                playerCard
                    .padding(.horizontal, 24)
                
                Spacer()
            }
        }
        .preferredColorScheme(.dark)
        .sheet(isPresented: $showStationPicker) {
            stationPickerSheet
        }
    }
    
    // MARK: - Player Card (Main UI)
    private var playerCard: some View {
        VStack(spacing: 0) {
            // Small logo at top
            Text("SomaFM")
                .font(.system(size: 14, weight: .bold, design: .monospaced))
                .foregroundStyle(.white.opacity(0.5))
                .padding(.top, 20)
            
            // Album artwork (smaller, web-style)
            if viewModel.isPlaying || viewModel.hasPlayedBefore {
                albumArtwork
                    .padding(.top, 20)
                    .padding(.horizontal, 60)
                    .transition(.opacity)
            }
            
            // Now playing info
            nowPlayingInfo
                .padding(.top, 24)
                .padding(.horizontal, 20)
            
            // Station selector button
            Button {
                showStationPicker = true
            } label: {
                HStack(spacing: 8) {
                    Text(viewModel.selectedStation.name)
                        .font(.system(size: 15, weight: .semibold))
                    Image(systemName: "chevron.down")
                        .font(.system(size: 12, weight: .semibold))
                }
                .foregroundStyle(.white.opacity(0.7))
                .padding(.horizontal, 20)
                .padding(.vertical, 10)
                .background {
                    Capsule()
                        .fill(.white.opacity(0.1))
                        .overlay {
                            Capsule()
                                .stroke(.white.opacity(0.2), lineWidth: 1)
                        }
                }
            }
            .padding(.top, 16)
            
            // Controls
            controls
                .padding(.top, 32)
                .padding(.bottom, 32)
        }
        .frame(maxWidth: 480)
        .background {
            RoundedRectangle(cornerRadius: 24, style: .continuous)
                .fill(.ultraThinMaterial)
                .shadow(color: .black.opacity(0.3), radius: 40, y: 20)
        }
    }
    
    // MARK: - Album Artwork
    private var albumArtwork: some View {
        ZStack {
            if let artwork = viewModel.currentTrack?.artworkImage {
                Image(uiImage: artwork)
                    .resizable()
                    .aspectRatio(contentMode: .fill)
                    .frame(width: 160, height: 160)
                    .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
                    .shadow(color: .black.opacity(0.4), radius: 15, y: 8)
            } else {
                RoundedRectangle(cornerRadius: 12, style: .continuous)
                    .fill(.white.opacity(0.08))
                    .frame(width: 160, height: 160)
                    .overlay {
                        Image(systemName: "waveform")
                            .font(.system(size: 40))
                            .foregroundStyle(.white.opacity(0.3))
                    }
                    .shadow(color: .black.opacity(0.2), radius: 10, y: 5)
            }
        }
    }
    
    // MARK: - Now Playing Info
    private var nowPlayingInfo: some View {
        VStack(spacing: 8) {
            // Track title
            Text(viewModel.currentTrack?.title ?? "Select a station to begin")
                .font(.system(size: 18, weight: .semibold))
                .foregroundStyle(.white)
                .multilineTextAlignment(.center)
                .lineLimit(2)
            
            // Artist
            Text(viewModel.currentTrack?.artist ?? "—")
                .font(.system(size: 15, weight: .regular))
                .foregroundStyle(.white.opacity(0.6))
                .lineLimit(1)
        }
    }
    
    // MARK: - Controls
    private var controls: some View {
        HStack(spacing: 32) {
            // Volume down
            Button {
                withAnimation {
                    viewModel.volume = max(0, viewModel.volume - 0.1)
                }
            } label: {
                Image(systemName: "speaker.fill")
                    .font(.system(size: 18))
                    .foregroundStyle(.white.opacity(0.6))
                    .frame(width: 44, height: 44)
            }
            
            // Play/Pause (main button)
            Button {
                withAnimation(.spring(response: 0.3, dampingFraction: 0.7)) {
                    viewModel.togglePlayback()
                }
            } label: {
                ZStack {
                    Circle()
                        .fill(.white)
                        .frame(width: 64, height: 64)
                    
                    Image(systemName: viewModel.isPlaying ? "pause.fill" : "play.fill")
                        .font(.system(size: 24, weight: .semibold))
                        .foregroundStyle(.black)
                        .offset(x: viewModel.isPlaying ? 0 : 2)
                }
            }
            .buttonStyle(ScaleButtonStyle())
            
            // Volume up
            Button {
                withAnimation {
                    viewModel.volume = min(1, viewModel.volume + 0.1)
                }
            } label: {
                Image(systemName: "speaker.wave.3.fill")
                    .font(.system(size: 18))
                    .foregroundStyle(.white.opacity(0.6))
                    .frame(width: 44, height: 44)
            }
        }
    }
    
    // MARK: - Station Picker Sheet
    private var stationPickerSheet: some View {
        NavigationView {
            List {
                ForEach(SomaStation.allCases) { station in
                    Button {
                        withAnimation {
                            viewModel.selectStation(station)
                        }
                        showStationPicker = false
                    } label: {
                        HStack {
                            VStack(alignment: .leading, spacing: 4) {
                                Text(station.name)
                                    .font(.system(size: 16, weight: .semibold))
                                    .foregroundStyle(.primary)
                                
                                Text(station.genre)
                                    .font(.system(size: 13, weight: .regular))
                                    .foregroundStyle(.secondary)
                            }
                            
                            Spacer()
                            
                            if viewModel.selectedStation == station {
                                Image(systemName: "checkmark")
                                    .font(.system(size: 16, weight: .semibold))
                                    .foregroundStyle(.blue)
                            }
                        }
                        .padding(.vertical, 8)
                    }
                }
            }
            .navigationTitle("Stations")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .topBarTrailing) {
                    Button("Done") {
                        showStationPicker = false
                    }
                }
            }
        }
    }
}

// MARK: - View Model
@MainActor
class SomaFMViewModel: ObservableObject {
    @Published var selectedStation: SomaStation = .grooveSalad
    @Published var isPlaying = false
    @Published var hasPlayedBefore = false
    @Published var currentTrack: TrackInfo?
    @Published var volume: Double = 0.7 {
        didSet {
            updateVolume()
        }
    }
    
    let player = SomaPlayer()
    private var metadataTimer: Timer?
    private var audioSessionKeepAliveTimer: Timer?
    
    init() {
        configureAudioSession()
        setupRemoteCommandCenter()
        
        // Initialize with system volume
        volume = Double(AVAudioSession.sharedInstance().outputVolume)
    }
    
    deinit {
        NotificationCenter.default.removeObserver(self)
        metadataTimer?.invalidate()
        audioSessionKeepAliveTimer?.invalidate()
    }
    
    // MARK: - Public Methods
    func selectStation(_ station: SomaStation) {
        let wasPlaying = isPlaying
        
        // Stop current playback
        if isPlaying {
            stop()
        }
        
        // Update selection
        selectedStation = station
        currentTrack = nil // Clear track info while loading
        
        // Auto-play new station if was playing
        if wasPlaying {
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) {
                self.play()
            }
        }
    }
    
    func togglePlayback() {
        if isPlaying {
            stop()
        } else {
            play()
        }
    }
    
    // MARK: - Private Methods
    private func play() {
        guard let jsonConfig = selectedStation.loadSceneJSON() else {
            print("Error: Could not load scene configuration for \(selectedStation.name)")
            return
        }
        
        do {
            // Activate audio session
            try AVAudioSession.sharedInstance().setActive(true)
            
            // Start playback
            try player.playScene(jsonConfig: jsonConfig, volume: Float(volume))
            
            isPlaying = true
            hasPlayedBefore = true
            
            // Start metadata updates
            startMetadataUpdates()
            startAudioSessionKeepAlive()
            
            // Update Now Playing
            updateNowPlayingInfo()
            
            print("Started playing \(selectedStation.name)")
        } catch {
            print("Error playing: \(error)")
        }
    }
    
    private func stop() {
        player.stop()
        isPlaying = false
        
        stopMetadataUpdates()
        stopAudioSessionKeepAlive()
        
        updateNowPlayingInfo()
    }
    
    private func updateVolume() {
        if isPlaying {
            let wasPlaying = isPlaying
            let currentStation = selectedStation
            
            player.stop()
            
            if wasPlaying, let jsonConfig = currentStation.loadSceneJSON() {
                try? player.playScene(jsonConfig: jsonConfig, volume: Float(volume))
            }
        }
    }
    
    // MARK: - Metadata Updates
    private func startMetadataUpdates() {
        // Update immediately
        updateTrackInfo()
        
        // Then update every 5 seconds
        metadataTimer = Timer.scheduledTimer(withTimeInterval: 5.0, repeats: true) { [weak self] _ in
            self?.updateTrackInfo()
        }
    }
    
    private func stopMetadataUpdates() {
        metadataTimer?.invalidate()
        metadataTimer = nil
    }
    
    private func updateTrackInfo() {
        let metadata = player.getMetadata()
        
        // Update current track info
        currentTrack = TrackInfo(
            title: metadata.title,
            artist: metadata.artist,
            artworkImage: nil // TODO: Fetch artwork if available
        )
        
        // Update Now Playing info
        updateNowPlayingInfo()
    }
    
    // MARK: - Audio Session
    private func configureAudioSession() {
        do {
            let audioSession = AVAudioSession.sharedInstance()
            
            try audioSession.setCategory(
                .playback,
                mode: .default,
                policy: .longFormAudio,
                options: []
            )
            
            try audioSession.setActive(true, options: [])
            
            // Listen for interruptions
            NotificationCenter.default.addObserver(
                self,
                selector: #selector(handleAudioInterruption),
                name: AVAudioSession.interruptionNotification,
                object: audioSession
            )
            
            print("✅ AVAudioSession configured successfully")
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
            if isPlaying {
                stop()
            }
        case .ended:
            guard let optionsValue = userInfo[AVAudioSessionInterruptionOptionKey] as? UInt else { return }
            let options = AVAudioSession.InterruptionOptions(rawValue: optionsValue)
            
            if options.contains(.shouldResume) {
                do {
                    try AVAudioSession.sharedInstance().setActive(true)
                    play()
                } catch {
                    print("Failed to resume after interruption: \(error)")
                }
            }
        @unknown default:
            break
        }
    }
    
    // MARK: - Remote Command Center
    private func setupRemoteCommandCenter() {
        let commandCenter = MPRemoteCommandCenter.shared()
        
        commandCenter.playCommand.isEnabled = true
        commandCenter.playCommand.addTarget { [weak self] _ in
            guard let self = self else { return .commandFailed }
            if !self.isPlaying {
                self.play()
                return .success
            }
            return .commandFailed
        }
        
        commandCenter.pauseCommand.isEnabled = true
        commandCenter.pauseCommand.addTarget { [weak self] _ in
            guard let self = self else { return .commandFailed }
            if self.isPlaying {
                self.stop()
                return .success
            }
            return .commandFailed
        }
        
        commandCenter.togglePlayPauseCommand.isEnabled = true
        commandCenter.togglePlayPauseCommand.addTarget { [weak self] _ in
            guard let self = self else { return .commandFailed }
            self.togglePlayback()
            return .success
        }
        
        print("✅ Remote Command Center configured")
    }
    
    // MARK: - Now Playing Info
    private func updateNowPlayingInfo() {
        let metadata = player.getMetadata()
        
        var nowPlayingInfo = [String: Any]()
        
        nowPlayingInfo[MPMediaItemPropertyTitle] = currentTrack?.title ?? metadata.title
        nowPlayingInfo[MPMediaItemPropertyArtist] = currentTrack?.artist ?? metadata.artist
        nowPlayingInfo[MPMediaItemPropertyAlbumTitle] = selectedStation.name
        nowPlayingInfo[MPNowPlayingInfoPropertyPlaybackRate] = isPlaying ? 1.0 : 0.0
        
        // Add artwork if available
        if let artwork = currentTrack?.artworkImage {
            let artworkItem = MPMediaItemArtwork(boundsSize: artwork.size) { _ in artwork }
            nowPlayingInfo[MPMediaItemPropertyArtwork] = artworkItem
        }
        
        MPNowPlayingInfoCenter.default().nowPlayingInfo = nowPlayingInfo
    }
    
    // MARK: - Audio Session Keep-Alive
    private func startAudioSessionKeepAlive() {
        audioSessionKeepAliveTimer = Timer.scheduledTimer(withTimeInterval: 5.0, repeats: true) { [weak self] _ in
            guard let self = self, self.isPlaying else { return }
            
            do {
                try AVAudioSession.sharedInstance().setActive(true, options: [])
                self.updateNowPlayingInfo()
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

// MARK: - Data Models
struct TrackInfo {
    let title: String
    let artist: String
    let artworkImage: UIImage?
}

enum SomaStation: String, CaseIterable, Identifiable {
    case grooveSalad = "Groove Salad"
    case dronezone = "Drone Zone"
    case defconRadio = "DEF CON Radio"
    case deepSpaceOne = "Deep Space One"
    case sonicUniverse = "Sonic Universe"
    case spaceStation = "Space Station"
    case secretAgent = "Secret Agent"
    case indiePop = "Indie Pop Rocks"
    case bootLiquor = "Boot Liquor"
    case suburbs = "Suburbs of Goa"
    
    var id: String { rawValue }
    
    var name: String { rawValue }
    
    var genre: String {
        switch self {
        case .grooveSalad: return "Ambient/Downtempo"
        case .dronezone: return "Ambient/Drone"
        case .defconRadio: return "Electronic"
        case .deepSpaceOne: return "Ambient/Space"
        case .sonicUniverse: return "Experimental"
        case .spaceStation: return "Space/Electronic"
        case .secretAgent: return "Lounge/Spy"
        case .indiePop: return "Indie Pop"
        case .bootLiquor: return "Alt-Country"
        case .suburbs: return "Psybient/Goa"
        }
    }
    
    var jsonFileName: String {
        switch self {
        case .grooveSalad, .dronezone, .deepSpaceOne, .sonicUniverse, .spaceStation:
            return "focus" // Use ambient focus scene
        case .defconRadio:
            return "creative" // Use creative scene
        case .secretAgent, .indiePop:
            return "relax" // Use relax scene
        case .bootLiquor, .suburbs:
            return "sleep" // Use sleep scene (chill)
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
        
        let pattern = #""file"\s*:\s*"([^"]+)""#
        
        guard let regex = try? NSRegularExpression(pattern: pattern, options: []) else {
            return jsonString
        }
        
        let matches = regex.matches(in: jsonString, options: [], range: NSRange(location: 0, length: jsonString.utf16.count))
        
        for match in matches.reversed() {
            guard match.numberOfRanges >= 2 else { continue }
            
            let filePathRange = match.range(at: 1)
            guard let swiftRange = Range(filePathRange, in: jsonString) else { continue }
            
            let relativePath = String(jsonString[swiftRange])
            
            if let absolutePath = findAudioFileInBundle(relativePath: relativePath) {
                let fullMatchRange = match.range(at: 0)
                guard let fullSwiftRange = Range(fullMatchRange, in: modifiedJSON) else { continue }
                
                let replacement = #""file": "\#(absolutePath)""#
                modifiedJSON.replaceSubrange(fullSwiftRange, with: replacement)
            }
        }
        
        return modifiedJSON
    }
    
    private func findAudioFileInBundle(relativePath: String) -> String? {
        if let url = Bundle.main.url(forResource: relativePath, withExtension: nil) {
            return url.path
        }
        
        let filename = (relativePath as NSString).lastPathComponent
        let filenameWithoutExt = (filename as NSString).deletingPathExtension
        let ext = (filename as NSString).pathExtension
        
        if let url = Bundle.main.url(forResource: filenameWithoutExt, withExtension: ext.isEmpty ? nil : ext) {
            return url.path
        }
        
        if let resourcesURL = Bundle.main.resourceURL {
            let fullPath = resourcesURL.appendingPathComponent(relativePath)
            if FileManager.default.fileExists(atPath: fullPath.path) {
                return fullPath.path
            }
        }
        
        return nil
    }
}

#Preview {
    SomaFMPlayerView()
}

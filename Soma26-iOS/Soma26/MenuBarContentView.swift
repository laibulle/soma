//
//  MenuBarContentView.swift
//  Soma29 (macOS)
//
//  Created by Guillaume BAILLEUL on 27/01/2026.
//

import SwiftUI

struct MenuBarContentView: View {
    @ObservedObject var viewModel: PlayerViewModel
    
    var body: some View {
        ZStack {
            // Background
            LinearGradient(
                colors: viewModel.isPlaying ?
                    [.blue.opacity(0.2), .purple.opacity(0.3)] :
                    [.indigo.opacity(0.3), .blue.opacity(0.2)],
                startPoint: .topLeading,
                endPoint: .bottomTrailing
            )
            .ignoresSafeArea()
            
            VStack(spacing: 0) {
                // Header
                MenuBarHeaderView(sessionTime: viewModel.sessionTime)
                    .padding(.top, 20)
                
                Spacer()
                
                // Main content
                if viewModel.isPlaying {
                    MenuBarPlayingView(viewModel: viewModel)
                } else {
                    MenuBarFocusSelectionView(viewModel: viewModel)
                }
                
                Spacer()
                
                // Controls
                MenuBarControlsView(viewModel: viewModel)
                    .padding(.bottom, 20)
                
                // Quit button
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
                .background(Color.clear)
                .contentShape(Rectangle())
            }
        }
        .frame(width: 360, height: 480)
        .preferredColorScheme(.dark)
    }
}

// MARK: - Menu Bar Header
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

// MARK: - Menu Bar Focus Selection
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

// MARK: - Menu Bar Focus Card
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

// MARK: - Menu Bar Playing View
struct MenuBarPlayingView: View {
    @ObservedObject var viewModel: PlayerViewModel
    
    var body: some View {
        VStack(spacing: 24) {
            // Activity indicator
            VStack(spacing: 12) {
                Image(systemName: viewModel.selectedActivity.icon)
                    .font(.system(size: 48))
                    .foregroundStyle(viewModel.selectedActivity.color)
                
                Text(viewModel.selectedActivity.rawValue)
                    .font(.system(size: 18, weight: .semibold))
                    .foregroundStyle(.white)
            }
            
            // Compact visualizer
            AudioVisualizerView(color: viewModel.selectedActivity.color)
                .frame(height: 80)
                .padding(.horizontal, 32)
        }
        .transition(.opacity.combined(with: .scale))
    }
}

// MARK: - Menu Bar Controls
struct MenuBarControlsView: View {
    @ObservedObject var viewModel: PlayerViewModel
    
    var body: some View {
        VStack(spacing: 16) {
            // Volume slider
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
            
            // Play/Stop button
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
            
            // Audio output selector
            MenuBarAudioOutputView(viewModel: viewModel)
                .padding(.horizontal, 20)
        }
    }
}

// MARK: - Audio Output Selector
struct MenuBarAudioOutputView: View {
    @ObservedObject var viewModel: PlayerViewModel
    @State private var availableDevices: [(id: AudioDeviceID, name: String)] = []
    @State private var currentDevice: AudioDeviceID?
    
    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Label {
                Text("Audio Output")
                    .font(.system(size: 12, weight: .medium))
                    .foregroundStyle(.white.opacity(0.7))
            } icon: {
                Image(systemName: "speaker.wave.2.circle")
                    .font(.system(size: 12))
            }
            
            Menu {
                ForEach(availableDevices, id: \.id) { device in
                    Button {
                        selectDevice(device.id)
                    } label: {
                        HStack {
                            Text(device.name)
                            if device.id == currentDevice {
                                Image(systemName: "checkmark")
                            }
                        }
                    }
                }
            } label: {
                HStack {
                    Text(currentDeviceName)
                        .font(.system(size: 13))
                        .foregroundStyle(.white)
                    
                    Spacer()
                    
                    Image(systemName: "chevron.up.chevron.down")
                        .font(.system(size: 10))
                        .foregroundStyle(.white.opacity(0.5))
                }
                .padding(.horizontal, 12)
                .padding(.vertical, 8)
                .background {
                    RoundedRectangle(cornerRadius: 8, style: .continuous)
                        .fill(.ultraThinMaterial)
                }
            }
            .buttonStyle(.plain)
        }
        .onAppear {
            refreshDevices()
        }
    }
    
    private var currentDeviceName: String {
        if let current = availableDevices.first(where: { $0.id == currentDevice }) {
            return current.name
        }
        return "System Default"
    }
    
    private func refreshDevices() {
        availableDevices = MacOSAudioDeviceManager.shared.getOutputDevices()
        currentDevice = MacOSAudioDeviceManager.shared.getCurrentOutputDevice()?.id
    }
    
    private func selectDevice(_ deviceID: AudioDeviceID) {
        if MacOSAudioDeviceManager.shared.setDefaultOutputDevice(deviceID) {
            currentDevice = deviceID
            
            // Restart playback if currently playing
            if viewModel.isPlaying {
                viewModel.manuallyRestartForRouteChange()
            }
        }
    }
}

#Preview {
    MenuBarContentView(viewModel: PlayerViewModel())
        .frame(width: 360, height: 480)
}

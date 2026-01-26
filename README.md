# SOMA - Neural Entrainment Audio Generator

A Rust CLI tool for generating real-time scientifically-backed audio to enhance focus, relaxation, sleep, and creativity using neural entrainment techniques.

## The Science Behind SOMA

SOMA uses multiple proven audio techniques to influence brainwave patterns:

### Neural Entrainment
Neural entrainment is the synchronization of brainwave frequencies with external auditory stimuli. Research shows that exposing the brain to specific frequencies can guide it into desired mental states.

### Brainwave Frequencies
- **Beta (13-30 Hz)**: Alert, focused, problem-solving
- **Alpha (8-12 Hz)**: Relaxed, calm, meditative
- **Theta (4-7 Hz)**: Creative, intuitive, deep meditation
- **Delta (0.5-4 Hz)**: Deep sleep, restoration

### Techniques Used

#### 1. Binaural Beats
When two slightly different frequencies are played in each ear, the brain perceives a third "phantom" frequency equal to the difference. For example, 200 Hz in the left ear and 210 Hz in the right creates a perceived 10 Hz beat (Alpha state).

**Research**: Studies show binaural beats can reduce anxiety, improve focus, and enhance meditation (Wahbeh et al., 2007; Lane et al., 1998).

#### 2. Isochronic Tones
Regular pulses of a single tone at specific frequencies. Unlike binaural beats, these work without headphones and may be more effective for some people.

**Research**: Shown to influence brainwave patterns and cognitive performance (Jirakittayakorn & Wongsawat, 2017).

#### 3. Ambient Noise
- **Pink Noise**: More natural than white noise, emphasizes lower frequencies. Shown to improve sleep quality and memory (Zhou et al., 2012).
- **Brown Noise**: Even deeper than pink noise, excellent for sleep and blocking distractions.
- **White Noise**: Full spectrum, useful for masking environmental sounds.

## Installation

### Prerequisites
Install Rust from [rustup.rs](https://rustup.rs/):
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Build
```bash
cd soma
cargo build --release
```

The compiled binary will be at `target/release/soma`.

## Usage

### Quick Start
```bash
# Focus mode (default)
cargo run --release

# Relaxation mode
cargo run --release -- --mode relax

# Sleep mode with brown noise
cargo run --release -- --mode sleep --noise-type brown

# Creativity mode with custom volume
cargo run --release -- --mode creativity --volume 0.5
```

### Command Line Options

```
Options:
  -m, --mode <MODE>
          Brainwave mode to use
          [default: focus]
          [possible values: focus, relax, sleep, creativity]

  -v, --volume <VOLUME>
          Volume (0.0 to 1.0)
          [default: 0.3]

  -c, --carrier <CARRIER>
          Carrier frequency in Hz (base tone)

  -b, --beat <BEAT>
          Beat frequency in Hz (binaural beat difference)

  -n, --noise <NOISE>
          Enable ambient noise layer
          [default: true]

      --noise-type <NOISE_TYPE>
          Noise type (white, pink, brown)
          [default: pink]

  -h, --help
          Print help
```

### Examples

```bash
# Deep focus session with beta waves
cargo run --release -- --mode focus --volume 0.4

# Meditation with custom alpha frequency
cargo run --release -- --mode relax --beat 9.5 --noise-type brown

# Sleep mode with delta waves and brown noise
cargo run --release -- --mode sleep --noise-type brown --volume 0.2

# Creative flow state with theta waves
cargo run --release -- --mode creativity --volume 0.35
```

## Preset Modes

### Focus (Beta - 18 Hz)
Enhances concentration, alertness, and cognitive performance. Ideal for:
- Study sessions
- Work requiring concentration
- Problem-solving tasks

### Relax (Alpha - 10 Hz)
Promotes calm, relaxed awareness. Perfect for:
- Meditation
- Stress reduction
- Light relaxation

### Sleep (Delta - 2.5 Hz)
Induces deep, restorative sleep. Use for:
- Falling asleep
- Improving sleep quality
- Power naps

### Creativity (Theta - 6 Hz)
Stimulates creative thinking and intuition. Great for:
- Creative work
- Brainstorming
- Deep meditation
- Flow states

## Best Practices

1. **Use Headphones**: Binaural beats require stereo separation to work properly
2. **Keep Volume Low**: Start at 30% and adjust as needed. The effect works at low volumes
3. **Give It Time**: Allow 15-20 minutes for entrainment effects to manifest
4. **Consistency**: Regular use (daily) shows better results than sporadic sessions
5. **Environment**: Use in a quiet space for best results
6. **Duration**: 30-60 minute sessions are optimal

## Safety Notes

- Not recommended for people with seizure disorders
- Discontinue if you experience dizziness or discomfort
- Do not use while driving or operating machinery
- Not a replacement for medical treatment

## Technical Details

### Architecture
- **Audio Engine**: Uses `cpal` for cross-platform, low-latency real-time audio
- **Generators**: Pure Rust implementations of binaural beats, isochronic tones, and noise generators
- **Real-time**: Zero-latency audio synthesis
- **Cross-platform**: Works on Windows, macOS, and Linux

### Audio Processing
- Sample rate: Uses system default (typically 44.1kHz or 48kHz)
- Bit depth: Supports multiple formats (16-bit, 24-bit, 32-bit float)
- Channels: Stereo output (binaural) with mono fallback
- Mixing: 40% binaural, 30% isochronic, 30% ambient noise

## Scientific References

1. Wahbeh, H., et al. (2007). "Binaural beat technology in humans: a pilot study to assess psychologic and physiologic effects." *Journal of Alternative and Complementary Medicine*

2. Lane, J. D., et al. (1998). "Binaural auditory beats affect vigilance performance and mood." *Physiology & Behavior*

3. Jirakittayakorn, N., & Wongsawat, Y. (2017). "Brain responses to 40-Hz binaural beat and effects on emotion and memory." *International Journal of Psychophysiology*

4. Zhou, J., et al. (2012). "Pink noise: Effect on complexity synchronization of brain activity and sleep consolidation." *Journal of Theoretical Biology*

## Contributing

Contributions are welcome! Areas for enhancement:
- Additional preset modes (e.g., power nap, deep focus)
- Real-time parameter adjustment via keyboard
- Visual frequency spectrum display
- Session timer with gradual fade-out
- Audio export to file
- EEG integration for biofeedback

## License

MIT License - feel free to use and modify for your needs.

## Disclaimer

This tool is for informational and wellness purposes. It is not medical advice and should not replace professional medical treatment. Results may vary between individuals.

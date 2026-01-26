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

## Technical Implementation

### System Architecture

SOMA uses a dual-engine architecture supporting two distinct synthesis modes:

#### 1. Classic Mode (Legacy)
Simple, proven approach for maximum compatibility:
- **Binaural Generator**: Pure sine wave synthesis at carrier ± beat_freq/2
- **Isochronic Modulation**: Carrier frequency modulated by pulse_freq
- **Noise Layers**: White, pink, or brown noise added for masking
- **Mix Ratio**: 40% binaural + 30% isochronic + 30% noise

#### 2. FunDSP Mode (Brain.fm-style)
Advanced psychoacoustic synthesis with musical intelligence:
- **Harmonic Pads**: Detuned oscillator voices playing chord progressions
- **Entrainment Modulation**: Smooth sine-based amplitude modulation at beat frequency
- **Atmospheric Layer**: Filtered noise providing textural foundation
- **Binaural Carrier**: Subtle background binaural component (6% mix level)

### Digital Signal Processing Pipeline

#### Layer 1: Atmosphere (Filtered Noise)
```
Pink/Brown/White Noise → Low-Pass Filters → Modulation
  ↓
Frequency response shaped for warmth (emphasis on 100-400 Hz)
Multiple cascaded filters (RBJ biquads) for smooth roll-off
```

**Implementation Details**:
- Pink noise generated using Voss-McCartney algorithm (6-pole cascade)
  - Combines random noise at multiple octaves: $b_i = 0.9989 \cdot b_{i-1} + \text{white} \cdot c_i$
- Brown noise created via first-order integration (random walk)
  - Current = Previous + 0.02 × Random (-1 to 1), scaled by 3.5
- Low-pass filters use RBJ Audio EQ Cookbook formulas for musical sound

#### Layer 2: Harmonic Pads (Musical Synthesis)
Four-voice polyphonic synthesizer creating rich, warm tones:

```
Chord Progression → Voice 1-4 Generators → Detune/Glide → Filters → Mix
```

**Per-Voice Architecture**:
- Center oscillator at note frequency $f_n$
- Two detuned satellites at $f_n \times 1.002$ and $f_n \times 0.998$ (±2% detune)
- Amplitude envelope: 100% + 50% + 50% per oscillator for richness
- Smooth frequency following (glide) prevents abrupt note transitions
- Individual low-pass filters at 800 Hz prevent aliasing

**Chord Progressions by Mode**:
- **Focus**: {C-Am} - minimal harmonic movement (2 chords)
- **Relax**: {F-C-Am-G} - soft jazz voicings (4 chords)
- **Sleep**: {C-Em} - sparse, open sonorities (2 chords)
- **Creativity**: {Dm-G-Cmaj7-Fmaj7} - ii-V-I-IV jazz (4 chords)

#### Layer 3: Entrainment Modulation
Subtle amplitude pulsing synchronized to the beat frequency:

$$\text{Modulator}(t) = 1.0 - \text{depth} \times (1 - \sin(2\pi f_{\text{beat}} \cdot t)) \times 0.5$$

Where:
- $\text{depth}$ ∈ [0.15, 0.35] (mode-dependent)
- Creates smooth 8-35% depth pulsing rather than harsh on/off
- Applied multiplicatively to content layers

#### Layer 4: Binaural Carrier
Stereo frequency difference creates neural entrainment:

$$\text{Left}(t) = A \cdot \sin(2\pi (f_c - f_b/2) \cdot t)$$
$$\text{Right}(t) = A \cdot \sin(2\pi (f_c + f_b/2) \cdot t)$$

Where $f_c$ = carrier (150-200 Hz) and $f_b$ = beat frequency (2.5-18 Hz)

The brain perceives: $(f_c + f_b/2) - (f_c - f_b/2) = f_b$ Hz "phantom" frequency

**Why This Works**: Subcortical structures respond to frequency differences, particularly in the inferior colliculus, generating neural oscillations at the difference frequency.

### Audio Processing Pipeline

**Signal Flow**:
```
Input Generation (Atmosphere + Pads + Binaural)
    ↓
Entrainment Modulation (× sine wave at beat freq)
    ↓
Reverb (40ms pre-delay, 3sec decay, 50% wet)
    ↓
Limiter (soft clipping, 0.1s attack/release)
    ↓
Output (normalized, gain-controlled)
```

**Technical Specifications**:
- Sample rate: System default (44.1 kHz or 48 kHz)
- Bit depth: 32-bit float (internally) → system output format
- Channels: Stereo (L/R) with phase coherence
- Buffer size: Real-time (4-256 samples depending on device)
- Latency: <5ms typical (CPAL ensures low-latency streaming)

### Real-Time Parameter Control

All parameters update smoothly without clicks or artifacts:
- **Frequency Changes**: Applied to shared parameters in FunDSP graph
- **Music Level**: Real-time volume envelope prevents discontinuities
- **Filter Sweeps**: LFO-modulated cutoff (slow sine 0.05 Hz) for dynamic texture

### Noise Algorithms

**White Noise**:
- Pure random values from -1.0 to 1.0
- Full spectrum energy (flat frequency response)
- Harsh, electric quality

**Pink Noise (1/f)**:
- Voss-McCartney algorithm with 6 cascaded poles
- Energy inversely proportional to frequency: $\text{Power} \propto 1/f$
- Natural, organic character (rain, wind, waves)

**Brown Noise (1/f²)**:
- First-order integration: $y_n = y_{n-1} + 0.02 \times \text{white}$
- Energy proportional to $1/f^2$
- Deep, rumbling, very sedating

### Detuning Strategy

Four-voice pad uses intentional detune for psychoacoustic richness:
- Voice spread: ±0.3% from center frequency
- Creates interference patterns: slow beating 0.5-3 Hz
- Adds "movement" without being distracting
- Improves perception of warmth and space

### Filter Design

**Biquad Low-Pass Filters** (RBJ Cookbook):

Coefficients computed per sample (adaptive):
$$\omega = \frac{2\pi f_c}{f_s}, \quad \alpha = \frac{\sin \omega}{2Q}$$

$$b_0 = b_2 = \frac{1 - \cos\omega}{2}, \quad b_1 = 1 - \cos\omega$$

$$a_0 = 1 + \alpha, \quad a_1 = -2\cos\omega, \quad a_2 = 1 - \alpha$$

**Q-Factor**: 0.7 (slight resonance for warmth)

### Dependencies & Libraries

| Library | Purpose | Role |
|---------|---------|------|
| `cpal` 0.15 | Cross-platform audio I/O | Real-time audio device interface |
| `fundsp` 0.20 | Functional DSP framework | High-level audio graph DSL |
| `clap` 4.5 | CLI parsing | Command-line argument handling |
| `rand` 0.8 | Random number generation | Noise synthesis |
| `anyhow` 1.0 | Error handling | Result types and context |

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

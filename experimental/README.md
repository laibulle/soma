# Experimental Generative Music Player

A real-time generative music system that uses Martin Rohrmeier's hierarchical harmonic grammar theory with fundsp audio synthesis.

## Overview

This experimental player generates intelligent chord progressions using formal music theory and plays them in real-time with smooth crossfading between chords. The system automatically regenerates new progressions over time, creating an endless stream of harmonically coherent ambient music.

## Features

- **Grammar-Based Harmony**: Uses Rohrmeier's hierarchical grammar for musically intelligent progressions
- **Real-Time Synthesis**: fundsp-powered audio engine with rich pad sounds
- **Smooth Crossfading**: Equal-power crossfading between chord changes
- **Auto-Regeneration**: Automatically generates new progressions every N bars
- **Configurable**: Control key, tempo, progression length, and more
- **Reproducible**: Seed-based generation for repeatable results

## Installation

From the SOMA workspace root:

```bash
cargo build --release -p experimental
```

## Usage

### Basic Usage

```bash
# Play in C major with default settings
cargo run --release -p experimental

# Play in D major
cargo run --release -p experimental --key D

# Custom configuration
cargo run --release -p experimental \
  --key G \
  --length 12 \
  --bpm 100 \
  --beats-per-chord 8 \
  --seventh-prob 0.8
```

### Command-Line Options

```
Options:
  -k, --key <KEY>
          Key (C, D, E, F, G, A, B) [default: C]

  -l, --length <LENGTH>
          Progression length (number of chords) [default: 8]

  -b, --bpm <BPM>
          Beats per minute [default: 80]

  -c, --beats-per-chord <BEATS_PER_CHORD>
          Beats per chord [default: 4]

  -s, --seed <SEED>
          Random seed (for reproducibility)

  -7, --seventh-prob <SEVENTH_PROB>
          Seventh chord probability (0.0-1.0) [default: 0.7]

  -r, --regenerate-bars <REGENERATE_BARS>
          Generate new progression every N bars [default: 4]

  -h, --help
          Print help
```

## Examples

### Slow Ambient
```bash
cargo run --release -p experimental --bpm 60 --beats-per-chord 8 --key C
```

### Jazz-Influenced
```bash
cargo run --release -p experimental --bpm 120 --seventh-prob 0.9 --key F
```

### Pentatonic-Feel
```bash
cargo run --release -p experimental --key D --length 4 --regenerate-bars 2
```

### Reproducible Session
```bash
# Same seed will produce same progression
cargo run --release -p experimental --seed 42 --key G
```

## How It Works

### Harmonic Generation

1. **Grammar-Based**: Uses Rohrmeier's production rules to generate hierarchical phrase structures
2. **Functional Harmony**: Follows tonic-dominant-subdominant functional relationships
3. **Validation**: Ensures all progressions follow proper voice leading and resolution rules

### Audio Synthesis

- **4-Voice Pad**: Each chord uses 4 voices with:
  - Main sawtooth wave
  - Detuned sawtooth for chorus effect (+0.3-1.2%)
  - Sub-octave sine wave for depth
- **Effects Chain**:
  - Low-pass filter (2kHz cutoff)
  - Stereo reverb (40ms, depth 3.0)
  - Stereo limiter (0.5s attack, 5.0s release)

### Crossfading

- 1-second equal-power crossfade between chords
- Prevents clicks and ensures smooth transitions
- Uses cosine/sine curves for natural blending

## Architecture

```
┌─────────────────┐
│ GenerativeState │ ← Manages progression and timing
└────────┬────────┘
         │
    ┌────▼─────┐
    │ harmonic │ ← Grammar-based generation
    │ -grammar │
    └────┬─────┘
         │
    ┌────▼────┐
    │  fundsp │ ← Real-time audio synthesis
    └────┬────┘
         │
    ┌────▼────┐
    │   cpal  │ ← Audio device output
    └─────────┘
```

## Performance

- Lightweight: < 5% CPU usage on modern machines
- Low latency: Direct to audio device via cpal
- Real-time safe: All heavy computation done outside audio thread

## Development

### Building
```bash
cargo build -p experimental
```

### Running
```bash
cargo run -p experimental -- --help
```

### Testing Different Keys
```bash
# Try all keys
for key in C D E F G A B; do
  echo "Playing in $key..."
  cargo run --release -p experimental --key $key --length 4 &
  PID=$!
  sleep 30
  kill $PID
done
```

## Troubleshooting

### No Audio Output
- Check that your audio device is properly configured
- Try running with `--bpm 120` for faster feedback
- Verify the device name in the startup output

### Clicking/Popping
- Increase crossfade duration in source code
- Check CPU usage (< 50% recommended)
- Try different buffer sizes in cpal config

### Memory Usage
- Progression regeneration creates new synths
- Normal usage: ~50MB
- If issues occur, reduce `--regenerate-bars` value

## Future Enhancements

- [ ] MIDI output support
- [ ] Custom instrument selection
- [ ] Melody generation on top of chords
- [ ] Recording/export to WAV
- [ ] GUI interface
- [ ] OSC control for live performance
- [ ] Multiple simultaneous progressions
- [ ] Modal harmony support

## License

Part of the SOMA project.



cargo run -p glicol-experimental
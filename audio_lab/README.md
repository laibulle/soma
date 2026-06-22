# Soma Audio Lab

Python lab for repeatable quality checks on Soma WAV renders.

It intentionally uses only the Python standard library so it can run on a clean
machine without NumPy/SciPy.

## Quick start

Render a test WAV:

```bash
cargo run --release -p soma-cli -- render ambients/focus.json \
  --output target/soma-focus.wav \
  --duration 60 \
  --sample-rate 44100 \
  --volume 0.5
```

Analyze it:

```bash
python3 audio_lab/analyze.py target/soma-focus.wav \
  --scene ambients/focus.json \
  --ignore-start 1 \
  --report target/soma-focus-analysis.md \
  --json target/soma-focus-analysis.json \
  --csv target/soma-focus-frames.csv
```

## What it checks

- Global level: peak, RMS, crest factor, clipping risk, DC offset.
- Focus entrainment: dominant amplitude-envelope modulation between 0.5 Hz and
  30 Hz, compared to the focus config `pulse.frequency_hz` when provided.
- Noise color: log-frequency spectrum slope, useful for checking white, pink,
  and brown noise character.
- Transitions: frame-to-frame RMS and spectral centroid jumps, useful for click
  or abrupt-change detection.
- Harmony: rough chroma energy and chord-change density from musical partials.
- Harmonic series: expected Soma notes from `harmony_root_hz`, with Fourier
  energy for each note and its first harmonics.
- Stereo: L/R balance, correlation, side/mid ratio, and mono compatibility.
- Fatigue proxy: high-band ratio, presence-band ratio, roughness-band envelope
  strength, and short-frame envelope flux.

For focus textures, analyze the masked modulation band explicitly:

```bash
python3 audio_lab/analyze.py target/soma-focus.wav \
  --scene ambients/focus.json \
  --ignore-start 5 \
  --entrainment-low-cut 250 \
  --entrainment-high-cut 1200 \
  --report target/soma-focus-band.md
```

## Compare two iterations

```bash
python3 audio_lab/compare.py target/old.wav target/new.wav \
  --scene ambients/focus.json \
  --ignore-start 5 \
  --entrainment-low-cut 250 \
  --entrainment-high-cut 1200 \
  --report target/focus-compare.md
```

The comparison report highlights deltas in pulse strength, noise slope,
transitions, harmonic note strength, stereo compatibility, and fatigue proxies.

## Harmonic series

The lab is not trying to transcribe arbitrary music. It knows Soma's focus chord
vocabulary and checks the expected notes generated from `harmony_root_hz`.

Each note reports:

- relative note energy
- strength versus the candidate-note median
- `1f`, `2f`, `3f`, ... harmonic levels

Override the root when debugging:

```bash
python3 audio_lab/analyze.py target/soma-focus.wav \
  --harmony-root 65.40639 \
  --report target/soma-focus-harmony.md
```

## Interpreting noise slope

The lab estimates power slope in dB per decade:

- white noise: around `0 dB/decade`
- pink noise: around `-10 dB/decade`
- brown noise: around `-20 dB/decade`

This is a QA approximation, not a mastering-grade measurement.

Use `--ignore-start 1` or `--ignore-start 2` when you want to ignore the render
attack and focus on steady-state quality.

## Exit codes

- `0`: all checks pass
- `1`: at least one warning
- `2`: at least one failure

This makes the lab usable in CI once thresholds stabilize.

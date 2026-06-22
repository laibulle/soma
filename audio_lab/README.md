# Soma Audio Lab

Python lab for repeatable quality checks on Soma WAV renders.

It intentionally uses only the Python standard library so it can run on a clean
machine without NumPy/SciPy.

## Quick start

Render a test WAV:

```bash
cargo run -p soma-cli -- render ambients/focus.json \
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
  30 Hz, compared to the scene `entrainment.beat_hz` when provided.
- Noise color: log-frequency spectrum slope, useful for checking white, pink,
  and brown noise character.
- Transitions: frame-to-frame RMS and spectral centroid jumps, useful for click
  or abrupt-change detection.
- Harmony: rough chroma energy and chord-change density from musical partials.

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

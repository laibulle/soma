# Soma DSP Noise Generator

This is the first standalone block of Soma's own DSP engine.

## Goals

- deterministic output from a seed
- bounded samples in `[-1.0, 1.0]`
- stereo output with decorrelated channels
- simple quality gates through `audio_lab/analyze.py`

## Noise types

- `white`: uniform bipolar noise.
- `pink`: Paul Kellet-style filtered white noise approximation.
- `brown`: leaky integrated white noise.

## Render examples

```bash
cargo run -p soma-cli -- render-noise \
  --kind brown \
  --output target/noise-brown.wav \
  --duration 30 \
  --volume 0.5 \
  --seed 26
```

Analyze:

```bash
python3 audio_lab/analyze.py target/noise-brown.wav \
  --expected-noise brown \
  --report target/noise-brown-analysis.md
```


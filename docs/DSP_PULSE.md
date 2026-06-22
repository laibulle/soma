# Soma DSP Subtle Rhythmic Pulse

This block applies a measurable rhythmic amplitude pulse to an input signal.
It is intended to become the core of the strong focus engine.

## Default focus settings

- frequency: `16 Hz`
- depth: `0.14`
- floor: `0.90`
- shape: `2.2`
- fade-in: `5s`

These defaults create a pulse that is measurable without becoming a hard
isochronic click train.

## Render example

```bash
cargo run -p soma-cli -- render-pulse \
  --kind brown \
  --frequency 16 \
  --depth 0.14 \
  --floor 0.90 \
  --shape 2.2 \
  --fade-in 5 \
  --output target/soma-focus-pulse.wav \
  --duration 30 \
  --volume 0.5 \
  --seed 26
```

Analyze:

```bash
python3 audio_lab/analyze.py target/soma-focus-pulse.wav \
  --expected-beat 16 \
  --expected-noise brown \
  --report target/soma-focus-pulse-analysis.md
```

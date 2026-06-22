# Soma DSP Focus Texture

This is the first masked focus texture built from Soma-owned DSP blocks.

Signal design:

- stable brown noise bed
- separate pink mid-band layer
- subtle 16 Hz pulse applied only to the mid-band layer
- fade-in on pulse depth
- low-gain harmonic pad driven by Harmony Memory

The goal is to keep the 16 Hz component measurable without making the whole mix
pump like a tremolo.

## Render example

```bash
cargo run -p soma-cli -- render-focus-texture \
  --output target/soma-focus-texture.wav \
  --duration 30 \
  --volume 0.5 \
  --seed 26
```

Analyze:

```bash
python3 audio_lab/analyze.py target/soma-focus-texture.wav \
  --expected-beat 16 \
  --expected-noise brown \
  --ignore-start 5 \
  --entrainment-low-cut 250 \
  --entrainment-high-cut 1200 \
  --report target/soma-focus-texture-analysis.md
```

## Real-time playback

```bash
cargo run -p soma-cli -- play-focus-texture --volume 0.35
```

This uses only Soma's custom DSP blocks, not the legacy FunDSP scene playback.

The default harmonic pad is intentionally quiet. For debugging faster chord
movement:

```bash
cargo run -p soma-cli -- play-focus-texture \
  --volume 0.35 \
  --harmony-change 12 \
  --harmony-crossfade 6 \
  --harmony-gain 0.08
```

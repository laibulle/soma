# AGENTS.md

## Development Loop

Soma audio work must be developed as an iterative lab loop, not by intuition
alone.

Every meaningful DSP, harmony, noise, pulse, or scene change should follow this
cycle:

1. State the listening hypothesis.
   Example: "Reduce fatigue by moving the 16 Hz pulse from full-band gain to a
   masked mid-band layer."

2. Implement the smallest controllable change.
   Prefer explicit DSP blocks over opaque graph changes. Keep parameters exposed
   through the CLI when useful.

3. Render a deterministic WAV in release mode.
   Use fixed seed, duration, volume, and sample rate so iterations are comparable.
   Always use `cargo run --release` for audio generation and live listening;
   debug builds can crackle and produce misleading lab/listening results.

4. Analyze with the audio lab.
   Each iteration must produce a Markdown report and, when useful, JSON/CSV
   metrics.

5. Listen after measuring.
   The lab does not replace listening. It catches regressions and verifies that
   the intended signal is actually present.

6. Compare against the previous iteration.
   Do not only ask "did it pass?" Ask what changed: modulation strength, noise
   slope, transitions, clipping, harmony density, and subjective fatigue.

7. Decide explicitly.
   Keep, tune, revert, or branch the idea. Do not silently pile changes on top of
   an unvalidated sound.

## Required Lab Checks

For focus texture work, run both full-band and targeted-band analysis.

Full-band analysis tells us whether the whole mix is pumping:

```bash
python3 audio_lab/analyze.py target/soma-focus-texture.wav \
  --expected-beat 16 \
  --expected-noise brown \
  --ignore-start 5 \
  --report target/soma-focus-texture-fullband.md \
  --json target/soma-focus-texture-fullband.json \
  --csv target/soma-focus-texture-fullband.csv
```

Band-limited analysis tells us whether the intended modulation exists in the
masked layer:

```bash
python3 audio_lab/analyze.py target/soma-focus-texture.wav \
  --expected-beat 16 \
  --expected-noise brown \
  --ignore-start 5 \
  --entrainment-low-cut 250 \
  --entrainment-high-cut 1200 \
  --report target/soma-focus-texture-band.md \
  --json target/soma-focus-texture-band.json \
  --csv target/soma-focus-texture-band.csv
```

For standalone noise:

```bash
python3 audio_lab/analyze.py target/soma-brown-noise.wav \
  --expected-noise brown \
  --report target/soma-brown-noise-analysis.md
```

## Standard Render Commands

Custom focus texture:

```bash
cargo run --release -p soma-cli -- render-focus-texture \
  --output target/soma-focus-texture.wav \
  --duration 30 \
  --sample-rate 44100 \
  --volume 0.5 \
  --seed 26
```

Live custom focus texture:

```bash
cargo run --release -p soma-cli -- play-focus-texture --volume 0.35 --seed 26
```

Accelerated harmony debug:

```bash
cargo run --release -p soma-cli -- play-focus-texture \
  --volume 0.35 \
  --harmony-change 12 \
  --harmony-crossfade 6 \
  --harmony-gain 0.08 \
  --seed 26
```

Harmony prediction debug:

```bash
cargo run --release -p soma-cli -- predict-harmony \
  --history I,Iadd9,vi \
  --steps 12 \
  --seed 26
```

## Quality Gates

Before calling an iteration good:

- `cargo check -p soma-core -p soma-cli` must pass.
- `cargo test -p soma-core` must pass for core DSP changes.
- Lab reports must be generated for the relevant rendered WAVs.
- Clipping must remain zero.
- Transitions must pass unless the change is specifically about transition
  detection.
- Focus modulation should be evaluated in the layer where it is intentionally
  placed, not only full-band.
- Subjective fatigue matters. A stronger lab signal is not automatically better.

## Design Principles

- Prefer Soma-owned DSP blocks for focus-critical behavior.
- Keep FunDSP as legacy/prototype until replaced.
- Make every important sonic parameter visible in the CLI.
- Use deterministic seeds for comparisons.
- Keep focus harmony slow, low-tension, and quiet.
- Avoid making the whole mix pulse. Prefer masked, band-limited modulation.
- Treat "pass" as a baseline, not as proof that the sound is good.

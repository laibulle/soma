# Soma CLI SDK

The `soma` CLI is the debug and analysis companion for the SDK. It plays focus
texture configs and renders them offline to WAV files for the lab.

## Play A Config

Use release mode for audio playback:

```bash
cargo run --release -p soma-cli -- play ambients/focus.json --volume 0.5
```

Read from stdin:

```bash
cat ambients/focus.json | cargo run --release -p soma-cli -- play -
```

## Render A WAV

```bash
cargo run --release -p soma-cli -- render ambients/focus.json \
  --output /tmp/soma-focus.wav \
  --duration 60 \
  --sample-rate 44100 \
  --volume 0.5
```

The output is stereo 16-bit PCM WAV. Analyze it with `audio_lab/analyze.py`.

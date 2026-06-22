# Soma CLI SDK

The `soma` CLI is the debug and analysis companion for the SDK. It can play a
scene or render it offline to a WAV file.

## Play a scene

```bash
cargo run -p soma-cli -- play ambients/focus.json --volume 0.5
```

Read from stdin:

```bash
cat ambients/focus.json | cargo run -p soma-cli -- play -
```

## Render a WAV

```bash
cargo run -p soma-cli -- render ambients/focus.json \
  --output /tmp/soma-focus.wav \
  --duration 60 \
  --sample-rate 44100 \
  --volume 0.5
```

Render only the harmonic musical layer:

```bash
cargo run -p soma-cli -- render ambients/focus.json \
  --output /tmp/soma-focus-musical.wav \
  --duration 30 \
  --musical-only
```

The output is stereo 16-bit PCM WAV.


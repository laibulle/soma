# Soma Harmony Memory

The focus harmony predictor uses explicit short-term history rather than a neural
network.

Goals:

- avoid obvious loops
- keep tension low
- return frequently to the tonal center
- remain deterministic under a seed
- output frequencies directly usable by the DSP engine

## Debug command

```bash
cargo run -p soma-cli -- predict-harmony \
  --history I,Iadd9,vi \
  --steps 12 \
  --seed 26
```

The predictor scores each candidate chord from:

- transition affinity from the previous chord
- recent repetition penalty
- tension penalty
- center pull toward `I`, `I(add9)`, and `Isus2`
- small seeded novelty

This is intentionally inspectable and tunable. A learned model can later score
or select among generated candidates, but should not own the runtime progression
yet.


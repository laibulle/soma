#!/usr/bin/env python3
"""Compare two Soma WAV renders with the same lab metrics."""

from __future__ import annotations

import argparse
import json
from pathlib import Path
from types import SimpleNamespace

import analyze as soma_analyze


METRICS = [
    ("levels.rms", "RMS", ""),
    ("levels.peak", "Peak", ""),
    ("entrainment.expected_strength", "Expected pulse strength", "x"),
    ("entrainment.detected_hz", "Detected pulse", " Hz"),
    ("noise.slope_db_per_decade", "Noise slope", " dB/dec"),
    ("transitions.p95_rms_jump_db", "Transition P95 RMS jump", " dB"),
    ("transitions.max_rms_jump_db", "Transition max RMS jump", " dB"),
    ("harmony.chord_change_rate_per_min", "Harmony change rate", "/min"),
    ("harmonic_series.detected_note_count", "Detected harmonic notes", ""),
    ("harmonic_series.average_top_strength", "Harmonic top strength", "x"),
    ("stereo.balance_db", "Stereo balance", " dB"),
    ("stereo.correlation", "Stereo correlation", ""),
    ("stereo.side_to_mid_db", "Side/Mid", " dB"),
    ("stereo.mono_loss_db", "Mono loss", " dB"),
    ("fatigue.high_band_ratio_db", "High-band ratio", " dB"),
    ("fatigue.presence_band_ratio_db", "Presence ratio", " dB"),
    ("fatigue.roughness_strength", "Roughness strength", "x"),
    ("fatigue.envelope_flux_p95_db", "Envelope flux P95", " dB"),
]


def metric(result: dict, path: str) -> float | None:
    value = result
    for part in path.split("."):
        if not isinstance(value, dict) or part not in value:
            return None
        value = value[part]
    return value if isinstance(value, (int, float)) else None


def analyze_file(path: Path, args: argparse.Namespace) -> dict:
    return soma_analyze.analyze(
        SimpleNamespace(
            wav=path,
            scene=args.scene,
            expected_beat=args.expected_beat,
            expected_noise=args.expected_noise,
            harmony_root=args.harmony_root,
            entrainment_low_cut=args.entrainment_low_cut,
            entrainment_high_cut=args.entrainment_high_cut,
            ignore_start=args.ignore_start,
            ignore_end=args.ignore_end,
            max_seconds=args.max_seconds,
            report=None,
            json=None,
            csv=None,
        )
    )


def verdict_delta(before: dict, after: dict) -> str:
    notes = []
    pulse_before = metric(before, "entrainment.expected_strength") or 0.0
    pulse_after = metric(after, "entrainment.expected_strength") or 0.0
    rough_before = metric(before, "fatigue.roughness_strength") or 0.0
    rough_after = metric(after, "fatigue.roughness_strength") or 0.0
    high_before = metric(before, "fatigue.high_band_ratio_db") or -120.0
    high_after = metric(after, "fatigue.high_band_ratio_db") or -120.0
    mono_before = metric(before, "stereo.mono_loss_db") or 0.0
    mono_after = metric(after, "stereo.mono_loss_db") or 0.0

    if pulse_after < pulse_before * 0.75:
        notes.append("focus pulse weaker")
    if rough_after > rough_before * 1.35 and rough_after > 4.0:
        notes.append("roughness increased")
    if high_after > high_before + 3.0 and high_after > -12.0:
        notes.append("brighter high band")
    if mono_after < mono_before - 2.0:
        notes.append("mono compatibility worse")

    return "watch: " + ", ".join(notes) if notes else "ok"


def render_markdown(before: dict, after: dict, args: argparse.Namespace) -> str:
    lines = [
        "# Soma A/B Comparison",
        "",
        f"- Before: `{before['wav']['path']}`",
        f"- After: `{after['wav']['path']}`",
        f"- Verdict: **{verdict_delta(before, after)}**",
        "",
        "| Metric | Before | After | Delta |",
        "| --- | ---: | ---: | ---: |",
    ]

    for path, label, unit in METRICS:
        a = metric(before, path)
        b = metric(after, path)
        if a is None or b is None:
            continue
        lines.append(f"| {label} | {a:.3f}{unit} | {b:.3f}{unit} | {b - a:+.3f}{unit} |")

    lines.extend(
        [
            "",
            "## Gate Verdicts",
            "",
            "| Gate | Before | After |",
            "| --- | --- | --- |",
        ]
    )
    for gate in [
        "levels",
        "entrainment",
        "noise",
        "transitions",
        "harmony",
        "harmonic_series",
        "stereo",
        "fatigue",
    ]:
        lines.append(
            f"| {gate} | {before[gate]['verdict'].upper()} | {after[gate]['verdict'].upper()} |"
        )

    return "\n".join(lines) + "\n"


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description="Compare two Soma WAV renders.")
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    parser.add_argument("--scene", type=Path, help="Focus texture JSON with expected pulse")
    parser.add_argument("--expected-beat", type=float)
    parser.add_argument("--expected-noise", choices=["white", "pink", "brown"])
    parser.add_argument("--harmony-root", type=float)
    parser.add_argument("--entrainment-low-cut", type=float)
    parser.add_argument("--entrainment-high-cut", type=float)
    parser.add_argument("--ignore-start", type=float, default=0.0)
    parser.add_argument("--ignore-end", type=float, default=0.0)
    parser.add_argument("--max-seconds", type=float)
    parser.add_argument("--report", type=Path)
    parser.add_argument("--json", type=Path)
    return parser


def main() -> int:
    args = build_parser().parse_args()
    before = analyze_file(args.before, args)
    after = analyze_file(args.after, args)
    comparison = {
        "before": before,
        "after": after,
        "verdict": verdict_delta(before, after),
    }
    report = render_markdown(before, after, args)
    if args.report:
        args.report.write_text(report, encoding="utf-8")
    if args.json:
        args.json.write_text(json.dumps(comparison, indent=2), encoding="utf-8")
    print(report)
    return 1 if comparison["verdict"].startswith("watch") else 0


if __name__ == "__main__":
    raise SystemExit(main())

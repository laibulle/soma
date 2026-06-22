#!/usr/bin/env python3
"""Analyze Soma WAV renders with standard-library-only DSP checks."""

from __future__ import annotations

import argparse
import csv
import json
import math
import statistics
import wave
from dataclasses import asdict, dataclass
from pathlib import Path
from typing import Iterable


@dataclass
class WavInfo:
    path: str
    sample_rate: int
    channels: int
    sample_width_bytes: int
    frames: int
    duration_secs: float


@dataclass
class LevelMetrics:
    peak: float
    rms: float
    crest_factor_db: float
    clipping_ratio: float
    dc_offset: float
    verdict: str


@dataclass
class EntrainmentMetrics:
    expected_hz: float | None
    detected_hz: float
    detected_strength: float
    expected_strength: float | None
    error_hz: float | None
    verdict: str


@dataclass
class NoiseMetrics:
    slope_db_per_decade: float
    color_guess: str
    r2: float
    verdict: str


@dataclass
class TransitionMetrics:
    max_rms_jump_db: float
    p95_rms_jump_db: float
    max_centroid_jump_hz: float
    abrupt_event_count: int
    verdict: str


@dataclass
class HarmonyMetrics:
    dominant_pitch_classes: list[str]
    chord_change_count: int
    chord_change_rate_per_min: float
    stability: float
    verdict: str


PITCH_CLASSES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]


def read_wav(path: Path) -> tuple[WavInfo, list[float]]:
    with wave.open(str(path), "rb") as wav:
        channels = wav.getnchannels()
        sample_width = wav.getsampwidth()
        sample_rate = wav.getframerate()
        frames = wav.getnframes()
        raw = wav.readframes(frames)

    if sample_width != 2:
        raise ValueError(f"Only 16-bit PCM WAV is supported, got {sample_width * 8}-bit")
    if channels < 1:
        raise ValueError("WAV must contain at least one channel")

    mono: list[float] = []
    frame_bytes = channels * sample_width
    scale = float(2**15)

    for offset in range(0, len(raw), frame_bytes):
        acc = 0.0
        for channel in range(channels):
            start = offset + channel * sample_width
            sample = int.from_bytes(raw[start : start + sample_width], "little", signed=True)
            acc += sample / scale
        mono.append(acc / channels)

    info = WavInfo(
        path=str(path),
        sample_rate=sample_rate,
        channels=channels,
        sample_width_bytes=sample_width,
        frames=frames,
        duration_secs=frames / sample_rate,
    )
    return info, mono


def load_scene_expectations(scene_path: Path | None) -> dict:
    if scene_path is None:
        return {}
    with scene_path.open("r", encoding="utf-8") as f:
        scene = json.load(f)
    beat = scene.get("entrainment", {}).get("beat_hz")
    noise_type = scene.get("atmosphere", {}).get("type")
    return {
        "beat_hz": float(beat) if beat is not None else None,
        "noise_type": str(noise_type).lower() if noise_type is not None else None,
    }


def rms(samples: Iterable[float]) -> float:
    values = list(samples)
    if not values:
        return 0.0
    return math.sqrt(sum(x * x for x in values) / len(values))


def db(value: float, floor: float = 1.0e-12) -> float:
    return 20.0 * math.log10(max(abs(value), floor))


def analyze_levels(samples: list[float]) -> LevelMetrics:
    peak = max((abs(x) for x in samples), default=0.0)
    level_rms = rms(samples)
    clipping_ratio = sum(1 for x in samples if abs(x) >= 0.999) / max(1, len(samples))
    dc_offset = sum(samples) / max(1, len(samples))
    crest = db(peak / level_rms) if level_rms > 0.0 else 0.0

    if clipping_ratio > 0.0001 or peak > 0.995:
        verdict = "fail"
    elif peak > 0.95 or abs(dc_offset) > 0.01:
        verdict = "warn"
    else:
        verdict = "pass"

    return LevelMetrics(peak, level_rms, crest, clipping_ratio, dc_offset, verdict)


def frame_rms(samples: list[float], sample_rate: int, frame_ms: float = 20.0) -> list[float]:
    size = max(1, int(sample_rate * frame_ms / 1000.0))
    return [rms(samples[i : i + size]) for i in range(0, len(samples) - size + 1, size)]


def dft_magnitude(values: list[float], sample_rate: float, freq: float) -> float:
    if not values or freq <= 0.0:
        return 0.0
    mean = sum(values) / len(values)
    real = 0.0
    imag = 0.0
    scale = 2.0 * math.pi * freq / sample_rate
    for i, value in enumerate(values):
        centered = value - mean
        angle = scale * i
        real += centered * math.cos(angle)
        imag -= centered * math.sin(angle)
    return math.sqrt(real * real + imag * imag) / len(values)


def analyze_entrainment(
    samples: list[float], sample_rate: int, expected_hz: float | None
) -> EntrainmentMetrics:
    envelope = frame_rms(samples, sample_rate, frame_ms=20.0)
    env_rate = 50.0
    if len(envelope) < env_rate * 2:
        return EntrainmentMetrics(expected_hz, 0.0, 0.0, None, None, "warn")

    candidates = [0.5 + i * 0.25 for i in range(int((30.0 - 0.5) / 0.25) + 1)]
    magnitudes = [(freq, dft_magnitude(envelope, env_rate, freq)) for freq in candidates]
    detected_hz, detected_mag = max(magnitudes, key=lambda item: item[1])
    median_mag = statistics.median(m for _, m in magnitudes) or 1.0e-12
    detected_strength = detected_mag / median_mag

    expected_strength = None
    error_hz = None
    verdict = "warn"
    if expected_hz is not None:
        expected_strength = dft_magnitude(envelope, env_rate, expected_hz) / median_mag
        error_hz = abs(detected_hz - expected_hz)
        related_error_hz = min(
            error_hz,
            abs(detected_hz * 2.0 - expected_hz),
            abs(detected_hz / 2.0 - expected_hz),
        )
        if error_hz <= 0.5 and expected_strength >= 3.0:
            verdict = "pass"
        elif related_error_hz <= 1.0 and expected_strength >= 8.0:
            verdict = "pass"
        elif error_hz <= 1.0 or expected_strength >= 2.0:
            verdict = "warn"
        else:
            verdict = "fail"
    elif detected_strength >= 3.0:
        verdict = "warn"
    else:
        verdict = "pass"

    return EntrainmentMetrics(
        expected_hz,
        detected_hz,
        detected_strength,
        expected_strength,
        error_hz,
        verdict,
    )


def one_pole_lowpass(samples: list[float], sample_rate: int, cutoff_hz: float) -> list[float]:
    dt = 1.0 / sample_rate
    rc = 1.0 / (2.0 * math.pi * max(cutoff_hz, 1.0))
    alpha = dt / (rc + dt)
    z = 0.0
    out = []
    for sample in samples:
        z += alpha * (sample - z)
        out.append(z)
    return out


def one_pole_highpass(samples: list[float], sample_rate: int, cutoff_hz: float) -> list[float]:
    dt = 1.0 / sample_rate
    rc = 1.0 / (2.0 * math.pi * max(cutoff_hz, 1.0))
    alpha = rc / (rc + dt)
    previous_input = 0.0
    previous_output = 0.0
    out = []
    for sample in samples:
        value = alpha * (previous_output + sample - previous_input)
        previous_input = sample
        previous_output = value
        out.append(value)
    return out


def bandpass(samples: list[float], sample_rate: int, low_cut: float, high_cut: float) -> list[float]:
    return one_pole_lowpass(one_pole_highpass(samples, sample_rate, low_cut), sample_rate, high_cut)


def goertzel_power(samples: list[float], sample_rate: int, freq: float) -> float:
    if not samples:
        return 0.0
    coeff = 2.0 * math.cos(2.0 * math.pi * freq / sample_rate)
    s_prev = 0.0
    s_prev2 = 0.0
    mean = sum(samples) / len(samples)
    for sample in samples:
        s = sample - mean + coeff * s_prev - s_prev2
        s_prev2 = s_prev
        s_prev = s
    power = s_prev2 * s_prev2 + s_prev * s_prev - coeff * s_prev * s_prev2
    return max(power / (len(samples) * len(samples)), 1.0e-18)


def log_spaced(start: float, stop: float, count: int) -> list[float]:
    lo = math.log10(start)
    hi = math.log10(stop)
    return [10 ** (lo + (hi - lo) * i / (count - 1)) for i in range(count)]


def linear_regression(xs: list[float], ys: list[float]) -> tuple[float, float, float]:
    n = len(xs)
    x_mean = sum(xs) / n
    y_mean = sum(ys) / n
    ss_xx = sum((x - x_mean) ** 2 for x in xs)
    ss_xy = sum((x - x_mean) * (y - y_mean) for x, y in zip(xs, ys))
    slope = ss_xy / ss_xx if ss_xx else 0.0
    intercept = y_mean - slope * x_mean
    ss_tot = sum((y - y_mean) ** 2 for y in ys)
    ss_res = sum((y - (slope * x + intercept)) ** 2 for x, y in zip(xs, ys))
    r2 = 1.0 - ss_res / ss_tot if ss_tot else 0.0
    return slope, intercept, r2


def analyze_noise(
    samples: list[float], sample_rate: int, expected_noise_type: str | None
) -> NoiseMetrics:
    window_size = min(len(samples), sample_rate * 4)
    if window_size < 2048:
        return NoiseMetrics(0.0, "unknown", 0.0, "warn")

    start = max(0, len(samples) // 2 - window_size // 2)
    window = samples[start : start + window_size]
    max_freq = min(8000.0, sample_rate / 2.5)
    freqs = log_spaced(40.0, max_freq, 32)
    powers = [goertzel_power(window, sample_rate, f) for f in freqs]
    xs = [math.log10(f) for f in freqs]
    ys = [10.0 * math.log10(p) for p in powers]
    slope, _, r2 = linear_regression(xs, ys)

    if slope > -5.0:
        color = "white-ish"
    elif slope > -15.0:
        color = "pink-ish"
    elif slope > -27.0:
        color = "brown-ish"
    else:
        color = "very-dark"

    verdict = "pass" if r2 >= 0.65 else "warn"
    if expected_noise_type in {"white", "pink", "brown"}:
        targets = {"white": 0.0, "pink": -10.0, "brown": -20.0}
        tolerance = {"white": 8.0, "pink": 8.0, "brown": 10.0}
        error = abs(slope - targets[expected_noise_type])
        if error <= tolerance[expected_noise_type] and r2 >= 0.55:
            verdict = "pass"
        elif error <= tolerance[expected_noise_type] * 1.75:
            verdict = "warn"
        else:
            verdict = "fail"
    return NoiseMetrics(slope, color, r2, verdict)


def spectral_centroid(samples: list[float], sample_rate: int) -> float:
    if not samples:
        return 0.0
    freqs = log_spaced(80.0, min(6000.0, sample_rate / 2.5), 20)
    powers = [goertzel_power(samples, sample_rate, f) for f in freqs]
    total = sum(powers)
    if total <= 0.0:
        return 0.0
    return sum(f * p for f, p in zip(freqs, powers)) / total


def analyze_transitions(samples: list[float], sample_rate: int) -> tuple[TransitionMetrics, list[dict]]:
    frame_size = max(1, int(sample_rate * 0.25))
    hop = frame_size
    frames = []
    for i in range(0, len(samples) - frame_size + 1, hop):
        chunk = samples[i : i + frame_size]
        frames.append(
            {
                "time": i / sample_rate,
                "rms": rms(chunk),
                "rms_db": db(rms(chunk)),
                "centroid_hz": spectral_centroid(chunk, sample_rate),
            }
        )

    rms_jumps = [
        abs(frames[i]["rms_db"] - frames[i - 1]["rms_db"]) for i in range(1, len(frames))
    ]
    centroid_jumps = [
        abs(frames[i]["centroid_hz"] - frames[i - 1]["centroid_hz"]) for i in range(1, len(frames))
    ]
    abrupt = sum(
        1
        for rms_jump, centroid_jump in zip(rms_jumps, centroid_jumps)
        if rms_jump > 6.0 or centroid_jump > 1500.0
    )
    p95 = percentile(rms_jumps, 95.0)
    max_rms = max(rms_jumps, default=0.0)
    max_centroid = max(centroid_jumps, default=0.0)

    if abrupt > 3 or max_rms > 12.0:
        verdict = "fail"
    elif abrupt > 0 or p95 > 4.0:
        verdict = "warn"
    else:
        verdict = "pass"

    return TransitionMetrics(max_rms, p95, max_centroid, abrupt, verdict), frames


def percentile(values: list[float], pct: float) -> float:
    if not values:
        return 0.0
    ordered = sorted(values)
    idx = int(round((pct / 100.0) * (len(ordered) - 1)))
    return ordered[max(0, min(idx, len(ordered) - 1))]


def midi_freq(note: int) -> float:
    return 440.0 * (2.0 ** ((note - 69) / 12.0))


def analyze_harmony(samples: list[float], sample_rate: int) -> HarmonyMetrics:
    window_size = min(sample_rate * 4, max(sample_rate, len(samples)))
    if len(samples) < sample_rate:
        return HarmonyMetrics([], 0, 0.0, 0.0, "warn")

    hop = max(1, sample_rate * 4)
    signatures: list[int] = []
    chroma_total = [0.0] * 12
    notes = list(range(36, 73))

    for start in range(0, max(1, len(samples) - window_size + 1), hop):
        chunk = samples[start : start + window_size]
        chroma = [0.0] * 12
        for note in notes:
            power = goertzel_power(chunk, sample_rate, midi_freq(note))
            chroma[note % 12] += power
            chroma_total[note % 12] += power
        top = sorted(range(12), key=lambda i: chroma[i], reverse=True)[:3]
        signature = sum(1 << i for i in top)
        signatures.append(signature)

    changes = sum(1 for i in range(1, len(signatures)) if signatures[i] != signatures[i - 1])
    duration_min = max(len(samples) / sample_rate / 60.0, 1.0 / 60.0)
    change_rate = changes / duration_min
    stability = 1.0 - changes / max(1, len(signatures) - 1)
    dominant = [PITCH_CLASSES[i] for i in sorted(range(12), key=lambda k: chroma_total[k], reverse=True)[:6]]

    if change_rate > 30.0:
        verdict = "warn"
    else:
        verdict = "pass"

    return HarmonyMetrics(dominant, changes, change_rate, stability, verdict)


def write_csv(path: Path, frames: list[dict]) -> None:
    if not frames:
        return
    with path.open("w", newline="", encoding="utf-8") as f:
        writer = csv.DictWriter(f, fieldnames=list(frames[0].keys()))
        writer.writeheader()
        writer.writerows(frames)


def render_markdown(result: dict) -> str:
    verdicts = [
        result["levels"]["verdict"],
        result["entrainment"]["verdict"],
        result["noise"]["verdict"],
        result["transitions"]["verdict"],
        result["harmony"]["verdict"],
    ]
    overall = "fail" if "fail" in verdicts else "warn" if "warn" in verdicts else "pass"

    return f"""# Soma Audio Analysis

Overall verdict: **{overall.upper()}**

## File

- Path: `{result["wav"]["path"]}`
- Duration: `{result["wav"]["duration_secs"]:.2f}s`
- Format: `{result["wav"]["channels"]}ch`, `{result["wav"]["sample_rate"]} Hz`, `{result["wav"]["sample_width_bytes"] * 8}-bit`

## Levels

- Verdict: **{result["levels"]["verdict"].upper()}**
- Peak: `{result["levels"]["peak"]:.4f}`
- RMS: `{result["levels"]["rms"]:.4f}`
- Crest factor: `{result["levels"]["crest_factor_db"]:.2f} dB`
- Clipping ratio: `{result["levels"]["clipping_ratio"]:.6f}`
- DC offset: `{result["levels"]["dc_offset"]:.6f}`

## Focus / Entrainment

- Verdict: **{result["entrainment"]["verdict"].upper()}**
- Analysis band: `{format_band(result["expectations"]["entrainment_band"])}`
- Expected beat: `{fmt_optional(result["entrainment"]["expected_hz"])} Hz`
- Detected envelope peak: `{result["entrainment"]["detected_hz"]:.2f} Hz`
- Detected strength: `{result["entrainment"]["detected_strength"]:.2f}x median`
- Expected strength: `{fmt_optional(result["entrainment"]["expected_strength"])}x median`
- Error: `{fmt_optional(result["entrainment"]["error_hz"])} Hz`

## Noise Color

- Verdict: **{result["noise"]["verdict"].upper()}**
- Expected: `{result["expectations"]["noise_type"] or "n/a"}`
- Slope: `{result["noise"]["slope_db_per_decade"]:.2f} dB/decade`
- Guess: `{result["noise"]["color_guess"]}`
- Fit R2: `{result["noise"]["r2"]:.3f}`

## Transitions

- Verdict: **{result["transitions"]["verdict"].upper()}**
- Max RMS jump: `{result["transitions"]["max_rms_jump_db"]:.2f} dB`
- P95 RMS jump: `{result["transitions"]["p95_rms_jump_db"]:.2f} dB`
- Max centroid jump: `{result["transitions"]["max_centroid_jump_hz"]:.1f} Hz`
- Abrupt events: `{result["transitions"]["abrupt_event_count"]}`

## Harmony

- Verdict: **{result["harmony"]["verdict"].upper()}**
- Dominant pitch classes: `{", ".join(result["harmony"]["dominant_pitch_classes"])}`
- Chord changes: `{result["harmony"]["chord_change_count"]}`
- Chord-change rate: `{result["harmony"]["chord_change_rate_per_min"]:.2f}/min`
- Stability: `{result["harmony"]["stability"]:.3f}`
"""


def fmt_optional(value: float | None) -> str:
    return "n/a" if value is None else f"{value:.2f}"


def format_band(band: dict | None) -> str:
    if not band:
        return "full-band"
    return f'{band["low_cut_hz"]:.0f}-{band["high_cut_hz"]:.0f} Hz'


def analyze(args: argparse.Namespace) -> dict:
    wav_info, samples = read_wav(args.wav)
    trim_start = int(wav_info.sample_rate * args.ignore_start)
    trim_end = int(wav_info.sample_rate * args.ignore_end)
    if trim_start or trim_end:
        end = len(samples) - trim_end if trim_end else len(samples)
        samples = samples[trim_start:max(trim_start, end)]
        wav_info = WavInfo(
            wav_info.path,
            wav_info.sample_rate,
            wav_info.channels,
            wav_info.sample_width_bytes,
            len(samples),
            len(samples) / wav_info.sample_rate,
        )
    if args.max_seconds and wav_info.duration_secs > args.max_seconds:
        samples = samples[: int(wav_info.sample_rate * args.max_seconds)]
        wav_info = WavInfo(
            wav_info.path,
            wav_info.sample_rate,
            wav_info.channels,
            wav_info.sample_width_bytes,
            len(samples),
            len(samples) / wav_info.sample_rate,
        )

    expectations = load_scene_expectations(args.scene)
    expected_beat = args.expected_beat
    if expected_beat is None:
        expected_beat = expectations.get("beat_hz")
    expected_noise_type = args.expected_noise or expectations.get("noise_type")
    entrainment_samples = samples
    entrainment_band = None
    if args.entrainment_low_cut and args.entrainment_high_cut:
        entrainment_samples = bandpass(
            samples,
            wav_info.sample_rate,
            args.entrainment_low_cut,
            args.entrainment_high_cut,
        )
        entrainment_band = {
            "low_cut_hz": args.entrainment_low_cut,
            "high_cut_hz": args.entrainment_high_cut,
        }

    transitions, frames = analyze_transitions(samples, wav_info.sample_rate)
    result = {
        "wav": asdict(wav_info),
        "trim": {"ignore_start_secs": args.ignore_start, "ignore_end_secs": args.ignore_end},
        "expectations": {
            "beat_hz": expected_beat,
            "noise_type": expected_noise_type,
            "entrainment_band": entrainment_band,
        },
        "levels": asdict(analyze_levels(samples)),
        "entrainment": asdict(
            analyze_entrainment(entrainment_samples, wav_info.sample_rate, expected_beat)
        ),
        "noise": asdict(analyze_noise(samples, wav_info.sample_rate, expected_noise_type)),
        "transitions": asdict(transitions),
        "harmony": asdict(analyze_harmony(samples, wav_info.sample_rate)),
    }

    if args.report:
        args.report.write_text(render_markdown(result), encoding="utf-8")
    if args.json:
        args.json.write_text(json.dumps(result, indent=2), encoding="utf-8")
    if args.csv:
        write_csv(args.csv, frames)

    return result


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description="Analyze Soma WAV render quality.")
    parser.add_argument("wav", type=Path, help="16-bit PCM WAV file to analyze")
    parser.add_argument("--scene", type=Path, help="Scene JSON with expected entrainment beat")
    parser.add_argument("--expected-beat", type=float, help="Expected modulation frequency in Hz")
    parser.add_argument(
        "--entrainment-low-cut",
        type=float,
        help="Analyze entrainment only above this audio frequency",
    )
    parser.add_argument(
        "--entrainment-high-cut",
        type=float,
        help="Analyze entrainment only below this audio frequency",
    )
    parser.add_argument(
        "--expected-noise",
        choices=["white", "pink", "brown"],
        help="Expected noise color for slope gate",
    )
    parser.add_argument(
        "--ignore-start",
        type=float,
        default=0.0,
        help="Drop the first N seconds before analysis",
    )
    parser.add_argument(
        "--ignore-end",
        type=float,
        default=0.0,
        help="Drop the last N seconds before analysis",
    )
    parser.add_argument("--max-seconds", type=float, help="Analyze only the first N seconds")
    parser.add_argument("--report", type=Path, help="Write Markdown report")
    parser.add_argument("--json", type=Path, help="Write JSON metrics")
    parser.add_argument("--csv", type=Path, help="Write per-frame transition CSV")
    return parser


def main() -> int:
    args = build_parser().parse_args()
    result = analyze(args)
    print(render_markdown(result))
    verdicts = [
        result["levels"]["verdict"],
        result["entrainment"]["verdict"],
        result["noise"]["verdict"],
        result["transitions"]["verdict"],
        result["harmony"]["verdict"],
    ]
    return 2 if "fail" in verdicts else 1 if "warn" in verdicts else 0


if __name__ == "__main__":
    raise SystemExit(main())

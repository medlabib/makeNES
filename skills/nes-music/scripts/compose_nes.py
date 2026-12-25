#!/usr/bin/env python3
"""Convert note names (e.g. C4, Eb4, F#3, -, .) into NTSC NES 2A03 APU period tables and ca65 .byte rows.

Usage:
  python3 compose_nes.py --table
  python3 compose_nes.py --track "G4 - A4 Bb4 C5 - Bb4 A4" --label BGM_LEAD --base 0
"""
from __future__ import annotations

import argparse
import math
import sys

NTSC_CPU_HZ = 1_789_773.0
SEMITONES = {
    "C": 0, "C#": 1, "DB": 1, "D": 2, "D#": 3, "EB": 3, "E": 4,
    "F": 5, "F#": 6, "GB": 6, "G": 7, "G#": 8, "AB": 8, "A": 9,
    "A#": 10, "BB": 10, "B": 11,
}

# Canonical 32-entry table covering C3..G5 (index 0 = rest).
# Matches asm/*.s NOTE_LO / NOTE_HI (1-indexed).
CANONICAL_NOTES = [
    "C3", "D3", "Eb3", "E3", "F3", "G3", "Ab3", "A3", "Bb3", "B3",
    "C4", "D4", "Eb4", "E4", "F4", "F#4", "G4", "Ab4", "A4", "Bb4", "B4",
    "C5", "D5", "Eb5", "E5", "F5", "G5",
]


def note_freq(name: str) -> float:
    n = name.strip()
    if len(n) < 2:
        raise ValueError(f"invalid note: {name!r}")
    if len(n) >= 3 and n[1] in "#bB":
        pitch, octave = n[:2].upper(), int(n[2:])
    else:
        pitch, octave = n[0].upper(), int(n[1:])
    if pitch not in SEMITONES:
        raise ValueError(f"unknown pitch {pitch!r} in {name!r}")
    midi = (octave + 1) * 12 + SEMITONES[pitch]
    return 440.0 * (2.0 ** ((midi - 69) / 12.0))


def pulse_period(freq_hz: float) -> int:
    """Return 11-bit NTSC APU Pulse timer period (valid range 8..2047)."""
    period = round(NTSC_CPU_HZ / (16.0 * freq_hz)) - 1
    if not (8 <= period <= 2047):
        raise ValueError(f"period {period} out of NTSC 11-bit range for {freq_hz:.2f} Hz")
    return period


def format_table(notes: list[str]) -> str:
    los = ["$00"]
    his = ["$00"]
    comments = ["rest"]
    for n in notes:
        p = pulse_period(note_freq(n))
        los.append(f"${p & 0xFF:02X}")
        his.append(f"${(p >> 8) & 0x07:02X}")
        comments.append(n)
    lines = [
        f"; NTSC APU note table (0=rest, 1..{len(notes)}: {', '.join(notes[:4])}..{notes[-1]})",
        "NOTE_LO:",
        "    .byte " + ", ".join(los[:14]),
        "    .byte " + ", ".join(los[14:]),
        "NOTE_HI:",
        "    .byte " + ", ".join(his[:14]),
        "    .byte " + ", ".join(his[14:]),
    ]
    return "\n".join(lines)


def encode_track(tokens: list[str], notes: list[str]) -> list[int]:
    lookup = {n.upper(): i + 1 for i, n in enumerate(notes)}
    out: list[int] = []
    for tok in tokens:
        if tok in ("-", ".", "R", "0"):
            out.append(0)
        else:
            key = tok.upper()
            if key not in lookup:
                raise ValueError(f"note {tok!r} not in canonical table")
            out.append(lookup[key])
    return out


def format_track(label: str, vals: list[int]) -> str:
    rows = [f"{label}:"]
    for i in range(0, len(vals), 16):
        chunk = ", ".join(f"{v:2d}" for v in vals[i:i + 16])
        rows.append(f"    .byte {chunk}")
    return "\n".join(rows)


def main() -> int:
    ap = argparse.ArgumentParser(description="Generate ca65 NTSC NES APU note tables and track rows.")
    ap.add_argument("--table", action="store_true", help="Emit canonical NOTE_LO/NOTE_HI tables")
    ap.add_argument("--track", help="Whitespace-separated notes (use - for rest)")
    ap.add_argument("--label", default="BGM_TRACK", help="ca65 label name for --track")
    args = ap.parse_args()
    if args.table:
        print(format_table(CANONICAL_NOTES))
    if args.track:
        vals = encode_track(args.track.split(), CANONICAL_NOTES)
        print(format_track(args.label, vals))
    if not args.table and not args.track:
        ap.print_help(sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

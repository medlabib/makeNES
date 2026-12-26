#!/usr/bin/env python3
"""Convert note names (e.g. C4, Eb4, F#3, -, .) into NTSC NES 2A03 APU period tables and ca65 .byte rows.

Usage:
  python3 compose_nes.py --table
  python3 compose_nes.py --track "G4 - A4 Bb4 C5 - Bb4 A4" --label BGM_LEAD
"""
from __future__ import annotations

import argparse
import json
import sys

NTSC_CPU_HZ = 1_789_773.0
SEMITONES = {
    "C": 0, "C#": 1, "DB": 1, "D": 2, "D#": 3, "EB": 3, "E": 4,
    "F": 5, "F#": 6, "GB": 6, "G": 7, "G#": 8, "AB": 8, "A": 9,
    "A#": 10, "BB": 10, "B": 11,
}

# Canonical 27-entry table covering C3..G5 (index 0 = rest).
# Matches src/music.rs NOTE_LO / NOTE_HI (1-indexed).
CANONICAL_NOTES = [
    "C3", "D3", "Eb3", "E3", "F3", "G3", "Ab3", "A3", "Bb3", "B3",
    "C4", "D4", "Eb4", "E4", "F4", "F#4", "G4", "Ab4", "A4", "Bb4", "B4",
    "C5", "D5", "Eb5", "E5", "F5", "G5",
]
ENHARMONIC = {
    "D#3": "EB3", "G#3": "AB3", "A#3": "BB3",
    "D#4": "EB4", "GB4": "F#4", "G#4": "AB4", "A#4": "BB4",
    "D#5": "EB5",
}

PRESETS = {
    "platformer": {
        "tempo": 8,
        "lead": "G4 - A4 Bb4 C5 - Bb4 A4 G4 - - G4 A4 - Bb4 - C5 - D5 C5 Bb4 - A4 G4 F4 - G4 - A4 - - -",
        "harm": "C4 G4 Eb4 G4 C4 G4 Eb4 G4 F4 C5 Ab4 C5 G4 D5 B4 D5 C4 G4 Eb4 G4 Ab4 Eb5 C5 Eb5 Bb4 F5 D5 F5 G4 D5 B4 D5",
        "bass": "C3 - C3 - C3 - C3 - F3 - F3 - G3 - G3 - C3 - C3 - Ab3 - Ab3 - Bb3 - Bb3 - G3 - G3 -",
        "drum": "K - H - S - H - K - H - S - H - K - H - S - H - K - S - H S - H",
        "win_jingle": "C4 Eb4 G4 C5 Eb5",
        "die_jingle": "G4 F4 Eb4 C4",
    },
    "shmup": {
        "tempo": 7,
        "lead": "E4 - G4 B4 D5 - C5 B4 A4 - G4 F#4 E4 - - - E4 - B4 A4 G4 - F#4 E4 D4 - E4 F#4 G4 - - -",
        "harm": "E4 B4 G4 B4 E4 B4 G4 B4 C4 G4 E4 G4 D4 A4 F#4 A4 E4 B4 G4 B4 C4 G4 E4 G4 D4 A4 F#4 A4 E4 B4 G4 B4",
        "bass": "E3 E3 - E3 E3 E3 - E3 C3 C3 - C3 D3 D3 - D3 E3 E3 - E3 C3 C3 - C3 D3 D3 - D3 E3 - - -",
        "drum": "K H S H K K S H K H S H K S S H K H S H K K S H K H S H K S S H",
        "win_jingle": "E4 G4 B4 E5 G5",
        "die_jingle": "B4 A4 G4 E4",
    },
    "top-down": {
        "tempo": 10,
        "lead": "D4 - F4 A4 C5 - B4 A4 G4 - F4 E4 F4 - - - D4 - F4 A4 D5 - C5 B4 A4 - G4 F4 E4 - - -",
        "harm": "D4 A4 F4 A4 D4 A4 F4 A4 C4 G4 E4 G4 D4 A4 F4 A4 D4 A4 F4 A4 Bb3 F4 D4 F4 C4 G4 E4 G4 A3 E4 C4 E4",
        "bass": "D3 - - - D3 - - - C3 - - - D3 - - - D3 - - - Bb3 - - - C3 - - - A3 - - -",
        "drum": "K - H - S - H - K - H - S - H - K - H - S - H - K - H S - H S -",
        "win_jingle": "D4 F4 A4 D5 F5",
        "die_jingle": "A4 G4 F4 D4",
    },
}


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
    for n in notes:
        p = pulse_period(note_freq(n))
        los.append(f"${p & 0xFF:02X}")
        his.append(f"${(p >> 8) & 0x07:02X}")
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
        up = tok.upper()
        if up in ("-", ".", "R", "0"):
            out.append(0)
        else:
            key = ENHARMONIC.get(up, up)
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


def build_music_json(args: argparse.Namespace) -> dict:
    base = dict(PRESETS[args.preset])
    tempo = args.tempo if args.tempo is not None else base["tempo"]
    if not (3 <= tempo <= 24):
        raise ValueError(f"tempo {tempo} must be in 3..=24")
    lead = (args.lead or base["lead"]).split()
    harm = (args.harm or base["harm"]).split()
    bass = (args.bass or base["bass"]).split()
    drum = (args.drum or base["drum"]).split()
    win = (args.win or base["win_jingle"]).split()
    die = (args.die or base["die_jingle"]).split()
    for name, track in (("lead", lead), ("harm", harm), ("bass", bass), ("drum", drum)):
        if len(track) not in (32, 64):
            raise ValueError(f"{name} track length must be 32 or 64, got {len(track)}")
    for tok in drum:
        if tok.upper() not in ("-", ".", "0", "K", "S", "H"):
            raise ValueError(f"unknown drum token {tok!r} (expected -, ., 0, K, S, H)")
    for track in (lead, harm, bass, win, die):
        encode_track(track, CANONICAL_NOTES)
    main_song = {"tempo": tempo, "lead": lead, "harm": harm, "bass": bass, "drum": drum}
    return {
        "main": main_song,
        "alt": main_song,
        "boss": {"tempo": max(3, tempo - 2), "lead": lead, "harm": harm, "bass": bass, "drum": drum},
        "win_jingle": win,
        "die_jingle": die,
    }


def main() -> int:
    ap = argparse.ArgumentParser(description="Generate ca65 NTSC NES APU note tables, track rows, or MusicSpec JSON.")
    ap.add_argument("--table", action="store_true", help="Emit canonical NOTE_LO/NOTE_HI tables")
    ap.add_argument("--track", help="Whitespace-separated notes (use - for rest)")
    ap.add_argument("--label", default="BGM_TRACK", help="ca65 label name for --track")
    ap.add_argument("--json", action="store_true", help="Emit a MusicSpec JSON document for nes-forge --music")
    ap.add_argument("--preset", choices=sorted(PRESETS), default="platformer", help="Base preset for --json")
    ap.add_argument("--tempo", type=int, help="Frames per step (3..24) for --json")
    ap.add_argument("--lead", help="Lead track note tokens for --json")
    ap.add_argument("--harm", help="Harmony track note tokens for --json")
    ap.add_argument("--bass", help="Bass track note tokens for --json")
    ap.add_argument("--drum", help="Drum track tokens (K/S/H/-) for --json")
    ap.add_argument("--win", help="Victory jingle note tokens for --json")
    ap.add_argument("--die", help="Defeat jingle note tokens for --json")
    ap.add_argument("--out", help="Optional output file path for --json")
    args = ap.parse_args()
    if args.json:
        payload = json.dumps(build_music_json(args), indent=2) + "\n"
        if args.out:
            with open(args.out, "w", encoding="utf-8") as fh:
                fh.write(payload)
        else:
            print(payload, end="")
    if args.table:
        print(format_table(CANONICAL_NOTES))
    if args.track:
        vals = encode_track(args.track.split(), CANONICAL_NOTES)
        print(format_track(args.label, vals))
    if not args.table and not args.track and not args.json:
        ap.print_help(sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

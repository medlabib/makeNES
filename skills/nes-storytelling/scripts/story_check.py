#!/usr/bin/env python3
"""Validate makeNES narrative text against the built-in 5x7 font and wrap dialog pages."""

import argparse
import json
import sys
from pathlib import Path

# Matches src/art.rs FONT plus space (44 valid input characters total).
ALLOWED = set(" 0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ!-.:'?,")
REPLACEMENTS = {
    ";": ".",
    '"': "'",
    "\u2018": "'",
    "\u2019": "'",
    "\u201c": "'",
    "\u201d": "'",
    "\u2013": "-",
    "\u2014": "-",
    "_": "-",
    "/": "-",
}
MAX_LINE_LEN = 28
SCREEN_COLS = 32


def check_chars(text):
    """Return list of (index, char, suggestion) for unsupported glyphs."""
    issues = []
    for idx, ch in enumerate(text):
        if ch not in ALLOWED:
            suggestion = REPLACEMENTS.get(ch)
            if suggestion is None and ch.upper() in ALLOWED:
                suggestion = ch.upper()
            issues.append((idx, ch, suggestion))
    return issues


def format_issue(idx, ch, suggestion):
    label = repr(ch)
    if suggestion:
        return f"pos {idx}: {label} (try {repr(suggestion)})"
    return f"pos {idx}: {label} (not in FONT)"


def check_single_field(name, value, required=False):
    errors = []
    if value is None:
        if required:
            errors.append(f"{name}: missing required field")
        return errors, None
    if not isinstance(value, str):
        errors.append(f"{name}: expected string")
        return errors, None
    length = len(value)
    if length == 0 or length > MAX_LINE_LEN:
        errors.append(f"{name}: length {length} outside 1..={MAX_LINE_LEN}")
    bad = check_chars(value)
    if bad:
        detail = ", ".join(format_issue(i, c, s) for i, c, s in bad)
        errors.append(f"{name}: unsupported chars: {detail}")
    pad_left = max(0, (SCREEN_COLS - length) // 2)
    preview = ("." * pad_left) + value + ("." * max(0, SCREEN_COLS - pad_left - length))
    return errors, (name, length, MAX_LINE_LEN - length, preview)


def run_spec(spec_path):
    data = json.loads(Path(spec_path).read_text(encoding="utf-8"))
    fields = [
        ("title", True),
        ("story_line", False),
        ("npc_text", False),
        ("ending_text", False),
    ]
    all_errors = []
    for name, req in fields:
        errors, info = check_single_field(name, data.get(name), required=req)
        all_errors.extend(errors)
        if info:
            fname, length, margin, preview = info
            status = "ERR" if errors else "OK "
            print(f"[{status}] {fname:<12} {length:>2}/{MAX_LINE_LEN} (margin {margin:>2}) |{preview}|")
        elif errors:
            for err in errors:
                print(f"[ERR] {err}")

    for idx, dlg in enumerate(data.get("dialogues") or []):
        if not isinstance(dlg, dict) or not isinstance(dlg.get("text"), str) or not dlg["text"]:
            all_errors.append(f"dialogues[{idx}]: expected object with non-empty string 'text'")
            continue
        bad = check_chars(dlg["text"])
        pages, oversized = wrap_text(dlg["text"], 26, 3)
        if bad:
            all_errors.append(f"dialogues[{idx}]: unsupported chars: " + ", ".join(format_issue(i, c, s) for i, c, s in bad))
        if oversized:
            all_errors.append(f"dialogues[{idx}]: words wider than 26: {', '.join(oversized)}")
        if len(dlg["text"].encode("utf-8")) + 1 > 240:
            all_errors.append(f"dialogues[{idx}]: exceeds 240-byte encoded budget")
        print(f"[{'ERR' if (bad or oversized) else 'OK '}] dialogue[{idx}] ({len(pages)}p, {len(dlg['text'])}B)")

    for idx, cut in enumerate(data.get("cutscenes") or []):
        if not isinstance(cut, dict) or not isinstance(cut.get("text"), str) or not cut["text"]:
            all_errors.append(f"cutscenes[{idx}]: expected object with non-empty string 'text'")
            continue
        spk = cut.get("speaker")
        if spk is not None:
            if not isinstance(spk, str) or not (1 <= len(spk) <= 26):
                all_errors.append(f"cutscenes[{idx}].speaker: must be 1..=26 chars")
            elif check_chars(spk):
                all_errors.append(f"cutscenes[{idx}].speaker: unsupported chars")
        after = cut.get("after_level")
        if after is not None and (not isinstance(after, int) or isinstance(after, bool) or not (0 <= after <= 16)):
            all_errors.append(f"cutscenes[{idx}].after_level: must be integer 0..=16")
        freq = cut.get("flag_req")
        if freq is not None and (type(freq) is not int or not 0 <= freq <= 63):
            all_errors.append(f"cutscenes[{idx}].flag_req: must be integer 0..=63")
        elif freq is not None and cut.get("after_level") == 0:
            all_errors.append(f"cutscenes[{idx}].flag_req: new-game intro flags start clear")
        fset = cut.get("flag_set")
        if fset is not None and (not isinstance(fset, int) or isinstance(fset, bool) or not (0 <= fset <= 63)):
            all_errors.append(f"cutscenes[{idx}].flag_set: must be integer 0..=63")
        bad = check_chars(cut["text"])
        pages, oversized = wrap_text(cut["text"], 26, 3)
        if bad:
            all_errors.append(f"cutscenes[{idx}]: unsupported chars: " + ", ".join(format_issue(i, c, s) for i, c, s in bad))
        if oversized:
            all_errors.append(f"cutscenes[{idx}]: words wider than 26: {', '.join(oversized)}")
        print(f"[{'ERR' if (bad or oversized) else 'OK '}] cutscene[{idx}] ({len(pages)}p, {len(cut['text'])}B)")

    for idx, end in enumerate(data.get("endings") or []):
        if not isinstance(end, dict):
            all_errors.append(f"endings[{idx}]: expected object")
            continue
        errs, info = check_single_field(f"endings[{idx}]", end.get("text"), required=True)
        all_errors.extend(errs)
        if info:
            fname, length, margin, preview = info
            print(f"[{'ERR' if errs else 'OK '}] {fname:<12} {length:>2}/{MAX_LINE_LEN} (margin {margin:>2}) |{preview}|")

    if all_errors:
        print("\nErrors:")
        for err in all_errors:
            print(f"  - {err}")
        return 1
    return 0


def wrap_text(text, width, lines_per_page):
    words = text.split()
    if not words:
        return [], []
    lines = []
    oversized = []
    cur = ""
    for word in words:
        if len(word) > width:
            oversized.append(word)
        if not cur:
            cur = word
        elif len(cur) + 1 + len(word) <= width:
            cur = f"{cur} {word}"
        else:
            lines.append(cur)
            cur = word
    if cur:
        lines.append(cur)
    pages = [lines[i : i + lines_per_page] for i in range(0, len(lines), lines_per_page)]
    return pages, oversized


def run_wrap(text, width, lines_per_page):
    if width < 1 or lines_per_page < 1:
        print("Error: --width and --lines must be >= 1", file=sys.stderr)
        return 1
    bad = check_chars(text)
    pages, oversized = wrap_text(text, width, lines_per_page)
    total_bytes = len(text.encode("utf-8")) + 1  # null terminator
    print(f"Pages: {len(pages)} ({width}x{lines_per_page}), raw bytes incl. NUL: {total_bytes}")
    for p_idx, page in enumerate(pages, start=1):
        print(f"--- Page {p_idx} ---")
        for line in page:
            print(f"|{line.ljust(width)}|")
    errors = []
    if bad:
        errors.append("unsupported chars: " + ", ".join(format_issue(i, c, s) for i, c, s in bad))
    if oversized:
        errors.append("words wider than box width: " + ", ".join(oversized))
    if errors:
        print("\nErrors:")
        for err in errors:
            print(f"  - {err}")
        return 1
    return 0


def run_script(script_path, width, lines_per_page):
    if width < 1 or lines_per_page < 1:
        print("Error: --width and --lines must be >= 1", file=sys.stderr)
        return 1
    data = json.loads(Path(script_path).read_text(encoding="utf-8"))
    beats = data.get("beats") if isinstance(data, dict) else None
    if not isinstance(beats, list) or not beats:
        print("Error: script JSON must contain a non-empty 'beats' list", file=sys.stderr)
        return 1
    errors = []
    total_bytes = 0
    for idx, beat in enumerate(beats):
        if not isinstance(beat, dict):
            errors.append(f"beat_{idx}: expected JSON object")
            continue
        bid = beat.get("id", f"beat_{idx}")
        speaker = beat.get("speaker")
        text = beat.get("text")
        if speaker is not None:
            if not isinstance(speaker, str) or not speaker or len(speaker) > width:
                errors.append(f"{bid}: speaker must be 1..={width} chars")
            else:
                bad_sp = check_chars(speaker)
                if bad_sp:
                    detail = ", ".join(format_issue(i, c, s) for i, c, s in bad_sp)
                    errors.append(f"{bid} speaker: unsupported chars: {detail}")
        if not isinstance(text, str) or not text:
            errors.append(f"{bid}: text must be a non-empty string")
            continue
        bad_tx = check_chars(text)
        pages, oversized = wrap_text(text, width, lines_per_page)
        total_bytes += len(text.encode("utf-8")) + 1
        print(f"[{'ERR' if (bad_tx or oversized) else 'OK '}] {bid} ({len(pages)}p, {len(text)}B)")
        if bad_tx:
            detail = ", ".join(format_issue(i, c, s) for i, c, s in bad_tx)
            errors.append(f"{bid} text: unsupported chars: {detail}")
        if oversized:
            errors.append(f"{bid} text: words wider than {width}: {', '.join(oversized)}")
    print(f"Total script bytes (incl. NUL terminators): {total_bytes}")
    if errors:
        print("\nErrors:")
        for err in errors:
            print(f"  - {err}")
        return 1
    return 0


def main():
    parser = argparse.ArgumentParser(description="Validate makeNES story text against src/art.rs FONT.")
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--spec", help="Validate title, story_line, npc_text, and ending_text in a GameSpec JSON.")
    group.add_argument("--wrap", help="Check and word-wrap a dialogue string for an NES text box.")
    group.add_argument("--script", help="Validate a multi-beat story JSON with a 'beats' array.")
    parser.add_argument("--width", type=int, default=26, help="Inner text box width for --wrap/--script (default: 26).")
    parser.add_argument("--lines", type=int, default=3, help="Lines per page for --wrap/--script (default: 3).")
    args = parser.parse_args()

    try:
        if args.spec:
            sys.exit(run_spec(args.spec))
        if args.wrap is not None:
            sys.exit(run_wrap(args.wrap, args.width, args.lines))
        sys.exit(run_script(args.script, args.width, args.lines))
    except (OSError, json.JSONDecodeError) as exc:
        print(f"Error: {exc}", file=sys.stderr)
        sys.exit(1)


if __name__ == "__main__":
    main()

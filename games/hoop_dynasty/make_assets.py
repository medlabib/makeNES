#!/usr/bin/env python3
"""Deterministic NES pixel-art asset generator for Hoop Dynasty (pure Python stdlib).

Produces crisp 3-color + transparent NES sprite sheets:
- player.png (32x16, 2 frames): Home varsity hooper in crimson + white jersey
- enemy.png  (32x16, 2 frames): Away rival defender in cyan + white jersey
- item.png   (16x16): Golden championship trophy
"""
import os
import struct
import zlib

OUT_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), "assets")


def write_png(path: str, width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> None:
    def chunk(tag: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    raw = bytearray()
    for y in range(height):
        raw.append(0)
        for r, g, b, a in pixels[y * width : (y + 1) * width]:
            raw.extend((r, g, b, a))
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
    with open(path, "wb") as f:
        f.write(png)


def concat_horiz(grids: list[list[str]], pal: dict[str, tuple[int, int, int, int]], anchor_bottom: bool = False) -> tuple[int, int, list[tuple[int, int, int, int]]]:
    norm = []
    for g in grids:
        assert len(g) == 16 and all(len(r) == 16 for r in g)
        if anchor_bottom:
            while set(g[-1]) == {"."}:
                g = ["." * 16] + g[:-1]
        norm.append(g)
    merged = ["".join(g[r] for g in norm) for r in range(16)]
    return len(merged[0]), 16, [pal[c] for row in merged for c in row]


T = (0, 0, 0, 0)
K = (0, 0, 0, 255)
W = (255, 255, 255, 255)
RED = (220, 48, 36, 255)
CYN = (36, 172, 232, 255)
GLD = (250, 196, 36, 255)

HOME_PAL = {".": T, "K": K, "W": W, "R": RED}
HOOP_0 = [
    ".....KKKKKK.....",
    "....KRRRRRRK....",
    "...KWWWWWWWWK...",
    "...KWKKWWKKWK...",
    "....KWWWWWWK....",
    ".....KKKKKK.....",
    "...KKRRRRRRKK...",
    "..KWRRWWWWRRWK..",
    "..KWRRRWWRRRWK..",
    "...KKRRRRRRKK...",
    "....KWWWWWWK....",
    "...KRRK..KRRK...",
    "...KRRK..KRRK...",
    "..KWWK....KWWK..",
    "..KKKK....KKKK..",
    "................",
]
HOOP_1 = [
    ".....KKKKKK.....",
    "....KRRRRRRK....",
    "...KWWWWWWWWK...",
    "...KWKKWWKKWK...",
    "....KWWWWWWK....",
    ".....KKKKKK.....",
    "...KKRRRRRRKK...",
    "..KWRRWWWWRRWK..",
    "...KRRRRRRRRK...",
    "....KKRRRRKK....",
    "....KWWWWWWK....",
    "....KRRKKRRK....",
    "...KRRK..KRRK...",
    "...KWWK..KWWK...",
    "...KKKK..KKKK...",
    "................",
]

AWAY_PAL = {".": T, "K": K, "W": W, "C": CYN}
DEF_0 = [
    ".....KKKKKK.....",
    "....KCCCCCCK....",
    "...KWWWWWWWWK...",
    "...KWKKWWKKWK...",
    "....KWWWWWWK....",
    ".....KKKKKK.....",
    "...KKCCCCCCKK...",
    "..KWCCWWWWCCWK..",
    "..KWCCCWWCCCWK..",
    "...KKCCCCCCKK...",
    "....KWWWWWWK....",
    "...KCCK..KCCK...",
    "...KCCK..KCCK...",
    "..KWWK....KWWK..",
    "..KKKK....KKKK..",
    "................",
]
DEF_1 = [
    ".....KKKKKK.....",
    "....KCCCCCCK....",
    "...KWWWWWWWWK...",
    "...KWKKWWKKWK...",
    "....KWWWWWWK....",
    ".....KKKKKK.....",
    "...KKCCCCCCKK...",
    "..KWCCWWWWCCWK..",
    "...KCCCCCCCCK...",
    "....KKCCCCKK....",
    "....KWWWWWWK....",
    "....KCCKKCCK....",
    "...KCCK..KCCK...",
    "...KWWK..KWWK...",
    "...KKKK..KKKK...",
    "................",
]

TROPHY_PAL = {".": T, "K": K, "G": GLD, "W": W}
TROPHY = [
    "................",
    "...KKKKKKKKKK...",
    "..KGGWWGGGGGGK..",
    ".KKGGWGGGGGGGKK.",
    ".KGGWGGGGGGGGGK.",
    "..KGGGGGGGGGGK..",
    "...KKGGGGGGKK...",
    ".....KGGGGK.....",
    "......KGGK......",
    "......KGGK......",
    ".....KGGGGK.....",
    "...KKGGGGGGKK...",
    "...KWWWWWWWWK...",
    "...KKKKKKKKKK...",
    "................",
    "................",
]


def main() -> None:
    os.makedirs(OUT_DIR, exist_ok=True)
    w, h, px = concat_horiz([HOOP_0, HOOP_1], HOME_PAL, anchor_bottom=True)
    write_png(os.path.join(OUT_DIR, "player.png"), w, h, px)
    w, h, px = concat_horiz([DEF_0, DEF_1], AWAY_PAL, anchor_bottom=True)
    write_png(os.path.join(OUT_DIR, "enemy.png"), w, h, px)
    w, h, px = concat_horiz([TROPHY], TROPHY_PAL)
    write_png(os.path.join(OUT_DIR, "item.png"), w, h, px)
    print(f"Generated Hoop Dynasty assets in {OUT_DIR}")


if __name__ == "__main__":
    main()

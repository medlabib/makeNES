#!/usr/bin/env python3
"""Deterministic NES pixel-art asset generator for Turbo Drift (pure Python stdlib).

Produces crisp 3-color + transparent NES sprite sheets:
- player.png (48x16, 3 frames): Crimson GT racer (idle, cruise, turbo flame)
- enemy.png  (32x16, 2 frames): Rival Cyan/Gold racer
- item.png   (16x16): Golden Grand Prix trophy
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


def concat_horiz(grids: list[list[str]], pal: dict[str, tuple[int, int, int, int]]) -> tuple[int, int, list[tuple[int, int, int, int]]]:
    for g in grids:
        assert len(g) == 16 and all(len(r) == 16 for r in g)
    merged = ["".join(g[r] for g in grids) for r in range(16)]
    return len(merged[0]), 16, [pal[c] for row in merged for c in row]


T = (0, 0, 0, 0)
K = (0, 0, 0, 255)
W = (255, 255, 255, 255)
RED = (199, 46, 0, 255)
CYN = (0, 180, 216, 255)
GLD = (250, 180, 0, 255)

PLAYER_PAL = {".": T, "K": K, "R": RED, "W": W}
CAR_0 = [
    "................",
    "....KKK..KKK....",
    "...KWWKKKKWWK...",
    "..KRRRRRRRRRRK..",
    ".KRRWWRRRRWWWRK.",
    ".KRRWRRRRRRWWRK.",
    ".KRRWRKKKKRWWRK.",
    ".KRRWRKWWKRWWRK.",
    ".KRRWRKWWKRWWRK.",
    ".KRRWRKKKKRWWRK.",
    ".KRRWRRRRRRWWRK.",
    ".KRRWWRRRRWWWRK.",
    "..KRRRRRRRRRRK..",
    "...KWWKKKKWWK...",
    "....KKK..KKK....",
    "................",
]
CAR_1 = [
    "................",
    "...KKK....KKK...",
    "..KWWKKKKKKWWK..",
    "..KRRRRRRRRRRK..",
    ".KRRWWRRRRWWWRK.",
    ".KRRWRRRRRRWWRK.",
    ".KRRWRKKKKRWWRK.",
    ".KRRWRKWWKRWWRK.",
    ".KRRWRKWWKRWWRK.",
    ".KRRWRKKKKRWWRK.",
    ".KRRWRRRRRRWWRK.",
    ".KRRWWRRRRWWWRK.",
    "..KRRRRRRRRRRK..",
    "..KWWKKKKKKWWK..",
    "...KKK....KKK...",
    "................",
]
CAR_TURBO = [
    "................",
    "....KKK..KKK....",
    "...KWWKKKKWWK...",
    "..KRRRRRRRRRRK..",
    ".KRRWWRRRRWWWRK.",
    "WKRRWRRRRRRWWRK.",
    "WWKRWRKKKKRWWRK.",
    "WWKRWRKWWKRWWRK.",
    "WWKRWRKWWKRWWRK.",
    "WWKRWRKKKKRWWRK.",
    "WKRRWRRRRRRWWRK.",
    ".KRRWWRRRRWWWRK.",
    "..KRRRRRRRRRRK..",
    "...KWWKKKKWWK...",
    "....KKK..KKK....",
    "................",
]

RIVAL_PAL = {".": T, "K": K, "C": CYN, "G": GLD}
RIVAL_0 = [
    "................",
    "....KKK..KKK....",
    "...KGGKKKKGGK...",
    "..KCCCCCCCCCCK..",
    ".KCCGGCCCCGGGCK.",
    ".KCCGCCCCCCGGCK.",
    ".KCCGCKKKKCGGCK.",
    ".KCCGCKGGKCGGCK.",
    ".KCCGCKGGKCGGCK.",
    ".KCCGCKKKKCGGCK.",
    ".KCCGCCCCCCGGCK.",
    ".KCCGGCCCCGGGCK.",
    "..KCCCCCCCCCCK..",
    "...KGGKKKKGGK...",
    "....KKK..KKK....",
    "................",
]
RIVAL_1 = [
    "................",
    "...KKK....KKK...",
    "..KGGKKKKKKGGK..",
    "..KCCCCCCCCCCK..",
    ".KCCGGCCCCGGGCK.",
    ".KCCGCCCCCCGGCK.",
    ".KCCGCKKKKCGGCK.",
    ".KCCGCKGGKCGGCK.",
    ".KCCGCKGGKCGGCK.",
    ".KCCGCKKKKCGGCK.",
    ".KCCGCCCCCCGGCK.",
    ".KCCGGCCCCGGGCK.",
    "..KCCCCCCCCCCK..",
    "..KGGKKKKKKGGK..",
    "...KKK....KKK...",
    "................",
]

CURB_PAL = {".": T, "K": K, "R": RED, "W": W}
CURB = [
    "KKKKKKKKKKKKKKKK",
    "KRRRRWWKKRRRRWWK",
    "KRRRRWWKKRRRRWWK",
    "KRRRRWWKKRRRRWWK",
    "KWWWWKKKKWWWWKKK",
    "KWWWRRRKKWWWRRRK",
    "KWWWRRRKKWWWRRRK",
    "KWWWRRRKKWWWRRRK",
    "KKKKKKKKKKKKKKKK",
    "KRRRRWWKKRRRRWWK",
    "KRRRRWWKKRRRRWWK",
    "KRRRRWWKKRRRRWWK",
    "KWWWWKKKKWWWWKKK",
    "KWWWRRRKKWWWRRRK",
    "KWWWRRRKKWWWRRRK",
    "KKKKKKKKKKKKKKKK",
]


def main() -> None:
    os.makedirs(OUT_DIR, exist_ok=True)
    w, h, px = concat_horiz([CAR_0, CAR_1, CAR_TURBO], PLAYER_PAL)
    write_png(os.path.join(OUT_DIR, "player.png"), w, h, px)
    w, h, px = concat_horiz([RIVAL_0, RIVAL_1], RIVAL_PAL)
    write_png(os.path.join(OUT_DIR, "enemy.png"), w, h, px)
    w, h, px = concat_horiz([CURB], CURB_PAL)
    write_png(os.path.join(OUT_DIR, "item.png"), w, h, px)
    print(f"Generated Turbo Drift assets in {OUT_DIR}")


if __name__ == "__main__":
    main()

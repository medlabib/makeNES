#!/usr/bin/env python3
"""Deterministic NES pixel-art asset generator for Gridiron Blitz (pure Python stdlib).

Produces crisp 3-color + transparent NES sprite sheets:
- player.png (32x16, 2 frames): Home quarterback/runner in royal blue + white jersey
- enemy.png  (32x16, 2 frames): Away defender in crimson + white helmet/pads
- item.png   (16x16): Golden championship star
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
BLU = (44, 96, 232, 255)
RED = (214, 52, 40, 255)
GLD = (250, 196, 36, 255)

HOME_PAL = {".": T, "K": K, "W": W, "B": BLU}
HOME_0 = [
    ".....KKKKKK.....",
    "....KWWWWWWK....",
    "...KWWBBBBWWK...",
    "...KWKKKKKKWK...",
    "....KWWWWWWK....",
    "...KKBBBBBBKK...",
    "..KBBBBWWBBBBK..",
    "..KBBWBBBBWBBK..",
    "..KBBBBBBBBBBK..",
    "...KKWWWWWWKK...",
    "....KBBBBBBK....",
    "...KWWK..KWWK...",
    "...KWWK..KWWK...",
    "..KBBK....KBBK..",
    "..KKKK....KKKK..",
    "................",
]
HOME_1 = [
    ".....KKKKKK.....",
    "....KWWWWWWK....",
    "...KWWBBBBWWK...",
    "...KWKKKKKKWK...",
    "....KWWWWWWK....",
    "...KKBBBBBBKK...",
    "..KBBBBWWBBBBK..",
    "...KBBWBBWBBK...",
    "...KBBBBBBBBK...",
    "....KKWWWWKK....",
    "....KBBBBBBK....",
    "....KWWKKWWK....",
    "...KWWK..KWWK...",
    "...KBBK..KBBK...",
    "...KKKK..KKKK...",
    "................",
]

AWAY_PAL = {".": T, "K": K, "W": W, "R": RED}
AWAY_0 = [
    ".....KKKKKK.....",
    "....KRRRRRRK....",
    "...KRRWWWWRRK...",
    "...KRKKKKKKRK...",
    "....KRRRRRRK....",
    "...KKWWWWWWKK...",
    "..KWWWWRRWWWWK..",
    "..KWWRWWWWRWWK..",
    "..KWWWWWWWWWWK..",
    "...KKRRRRRRKK...",
    "....KWWWWWWK....",
    "...KRRK..KRRK...",
    "...KRRK..KRRK...",
    "..KWWK....KWWK..",
    "..KKKK....KKKK..",
    "................",
]
AWAY_1 = [
    ".....KKKKKK.....",
    "....KRRRRRRK....",
    "...KRRWWWWRRK...",
    "...KRKKKKKKRK...",
    "....KRRRRRRK....",
    "...KKWWWWWWKK...",
    "..KWWWWRRWWWWK..",
    "...KWWRWWRWWK...",
    "...KWWWWWWWWK...",
    "....KKRRRRKK....",
    "....KWWWWWWK....",
    "....KRRKKRRK....",
    "...KRRK..KRRK...",
    "...KWWK..KWWK...",
    "...KKKK..KKKK...",
    "................",
]

STAR_PAL = {".": T, "K": K, "G": GLD, "W": W}
STAR = [
    "................",
    ".......KK.......",
    "......KGGK......",
    "......KWGK......",
    ".....KGWWGK.....",
    ".KKKKGGWWGGKKKK.",
    "..KGGWWWWWWGGK..",
    "...KGGWWWWGGK...",
    "....KGGGGGGK....",
    "...KGGK..KGGK...",
    "...KGK....KGK...",
    "..KGGK....KGGK..",
    "..KKK......KKK..",
    "................",
    "................",
    "................",
]


def main() -> None:
    os.makedirs(OUT_DIR, exist_ok=True)
    w, h, px = concat_horiz([HOME_0, HOME_1], HOME_PAL, anchor_bottom=True)
    write_png(os.path.join(OUT_DIR, "player.png"), w, h, px)
    w, h, px = concat_horiz([AWAY_0, AWAY_1], AWAY_PAL, anchor_bottom=True)
    write_png(os.path.join(OUT_DIR, "enemy.png"), w, h, px)
    w, h, px = concat_horiz([STAR], STAR_PAL)
    write_png(os.path.join(OUT_DIR, "item.png"), w, h, px)
    print(f"Generated Gridiron Blitz assets in {OUT_DIR}")

# --- SCREEN_ART_BANNERS ---
BANNER_PAL = {
    ".": (0, 0, 0, 0),
    "A": (210, 120, 20, 255),
    "Y": (250, 210, 70, 255),
    "W": (255, 255, 255, 255),
}

TITLE_ART = [
    "................................................................................................",
    "................................................................................................",
    "................................................................................................",
    "........................YWY..........................................YWY........................",
    "........................YWY..........................................YWY........................",
    "........................YWY.....................A....................YWY........................",
    "........................YWY...............AAAAAAAAAAAAA..............YWY........................",
    "........................YWY............AAAAAAAAAYAAAAAAAAA...........YWY........................",
    "........................YWY...........AAAAYYYYYYYYYYYYYAAAA..........YWY........................",
    "......WWWWWWWWWWWWWWW...YWY..........AAWYYYYYYYYYYYYYYYYYWAA.........YWY....WWWWWWWWWWWWWWW.....",
    "........................YWY.........AAYWYYYYWYWYWYWYWYYYYWYAA........YWY........................",
    "........................YWY.........AAYWYYYYWYWYWYWYWYYYYWYAA........YWY........................",
    "........................YWY........AAYYWYYYWWWWWWWWWWWYYYWYYAA.......YWY........................",
    ".........YYYYYYYYYYYY...YWY.........AAYWYYYYWYWYWYWYWYYYYWYAA........YWY....YYYYYYYYYYYY........",
    "........................YWY.........AAYWYYYYWYWYWYWYWYYYYWYAA........YWY........................",
    "........................YWY..........AAWYYYYYYYYYYYYYYYYYWAA.........YWY........................",
    "........................YWY...........AAAAYYYYYYYYYYYYYAAAA..........YWY........................",
    "............AAAAAAAAA...YWY............AAAAAAAAAYAAAAAAAAA...........YWY....AAAAAAAAA...........",
    "........................YWY...............AAAAAAAAAAAAA..............YWY........................",
    "........................YWY.....................A....................YWY........................",
    "........................YWYWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWYWY........................",
    "........................YWYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYWY........................",
    "........................YWYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYWY........................",
    "..............................................YWYY..............................................",
    "..............................................YWYY..............................................",
    "..............................................YWYY..............................................",
    "..............................................YWYY..............................................",
    "..............................................YWYY..............................................",
    "..............................................YWYY..............................................",
    "..............................................YWYY..............................................",
    "..............................................YWYY..............................................",
    "................................................................................................",
]

ENDING_ART = [
    "................................................................................................",
    "................................................................................................",
    "................................................................................................",
    "................................................A...............................................",
    "..........................................AAAAAAAAAAAAA.........................................",
    "........................................AAAAAAAAWAAAAAAAA.......................................",
    ".......................................AAAAWWWWWYWWWWWAAAA......................................",
    "..........................Y...........AAAWWYYYYYYYYYYYWWAAA...........Y.........................",
    "..........................W...........AAWWYYYYYYYYYYYYYWWAA...........W.........................",
    ".........................YWY.........AAWWYYYWWWWWWWWWYYYWWAA.........YWY........................",
    ".......................YWWWWWY........AAWWYYYYYYYYYYYYYWWAA........YWWWWWY......................",
    ".........................YWY..........AAAWWYYYYYYYYYYYWWAAA..........YWY........................",
    "..........................W............AAAAWWWWWYWWWWWAAAA............W.........................",
    "..........................Y.............AAAAAAAAWAAAAAAAA.............Y.........................",
    "..........................................AAAAAAAAAAAAA.........................................",
    "..............Y.................................A.................................Y.............",
    "..............W.............................AYYWYYYA..............................W.............",
    "............YWWWY...........................AYYWYYYA............................YWWWY...........",
    "..............W.............................AYYWYYYA..............................W.............",
    "..............Y.............................AYYWYYYA..............................Y.............",
    "............................................AYYWYYYA............................................",
    "............................................AYYWYYYA............................................",
    "............................................AYYWYYYA............................................",
    "................YYYYYYYYYYYYYYYYYYY.........AYYWYYYA..........YYYYYYYYYYYYYYYYYYY...............",
    "............................................AYYWYYYA............................................",
    "............................................AYYWYYYA............................................",
    "....................................AAWWWWWWWWWWWWWWWWWWWWAA....................................",
    "....................................AAYYYYYYYYYYYYYYYYYYYYAA....................................",
    "....................................AAAAAAAAAAAAAAAAAAAAAAAA....................................",
    "....................................AAAAAAAAAAAAAAAAAAAAAAAA....................................",
    "................................................................................................",
    "................................................................................................",
]


def _write_banners() -> None:
    for fname, rows in (("title.png", TITLE_ART), ("ending.png", ENDING_ART)):
        px = [BANNER_PAL[ch] for row in rows for ch in row]
        write_png(os.path.join(OUT_DIR, fname), len(rows[0]), len(rows), px)


if __name__ == "__main__":
    main()
    _write_banners()

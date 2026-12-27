#!/usr/bin/env python3
"""Deterministic NES pixel-art asset generator for Iron Fist Dojo (pure Python stdlib).

Produces crisp 3-color + transparent NES sprite sheets:
- player.png (48x16, 3 frames): Martial artist in white gi + crimson headband (stance, step, strike)
- enemy.png  (32x16, 2 frames): Rival Shadow Master in cyan/gold gi
- item.png   (16x16): Dragon Seal crest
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


def ground_grid(grid):
    rows = list(grid)
    while rows and set(rows[-1]) == {'.'}:
        rows = ['.' * len(rows[0])] + rows[:-1]
    return rows


def concat_horiz(grids: list[list[str]], pal: dict[str, tuple[int, int, int, int]]) -> tuple[int, int, list[tuple[int, int, int, int]]]:
    for g in grids:
        assert len(g) == 16 and all(len(r) == 16 for r in g)
    merged = ["".join(g[r] for g in grids) for r in range(16)]
    return len(merged[0]), 16, [pal[c] for row in merged for c in row]


T = (0, 0, 0, 0)
K = (0, 0, 0, 255)
W = (255, 255, 255, 255)
RED = (210, 56, 28, 255)
CYN = (44, 180, 232, 255)
GLD = (250, 180, 0, 255)

PLAYER_PAL = {".": T, "K": K, "W": W, "R": RED}
HERO_0 = [
    ".....KKKKKK.....",
    "....KRRRRRRK....",
    "...KRRWWWWWWK...",
    "....KWWKWWKWK...",
    "....KWWWWWWWK...",
    ".....KKKKKKK....",
    "...KKWWWWWWWKK..",
    "..KWWWRWWWWWWWK.",
    "..KWWWRRWWWWWWK.",
    "...KKKRRRRRKKK..",
    "....KWWWWWWWK...",
    "...KWWWK.KWWWK..",
    "..KWWWK...KWWWK.",
    "..KRRK.....KRRK.",
    "..KKKK.....KKKK.",
    "................",
]
HERO_1 = [
    ".....KKKKKK.....",
    "....KRRRRRRK....",
    "..KKRRWWWWWWK...",
    "....KWWKWWKWK...",
    "....KWWWWWWWK...",
    ".....KKKKKKK....",
    "...KKWWWWWWWKK..",
    "..KWWWRWWWWWWWK.",
    "...KKWRRWWWWWWK.",
    "....KKRRRRRKK...",
    "....KWWWWWWWK...",
    "....KWWWKWWWK...",
    "...KWWWK.KWWWK..",
    "...KRRK...KRRK..",
    "...KKKK...KKKK..",
    "................",
]
HERO_STRIKE = [
    ".....KKKKKK.....",
    "....KRRRRRRK....",
    "..KKRRWWWWWWK...",
    "....KWWKWWKWK...",
    "....KWWWWWWWK...",
    ".....KKKKKKK....",
    "...KKWWWWWWWWKK.",
    "..KWWWRWWWWWWWWK",
    "..KWWWRRWWWWWWW.",
    "...KKKRRRRRKKK..",
    "....KWWWWWWWK...",
    "...KWWWK..KWWWK.",
    "..KWWWK....KWWWK",
    "..KRRK......KRRK",
    "..KKKK......KKKK",
    "................",
]

RIVAL_PAL = {".": T, "K": K, "C": CYN, "G": GLD}
RIVAL_0 = [
    ".....KKKKKK.....",
    "....KGGGGGGK....",
    "...KGGCCCCCCK...",
    "....KCCKCCKCK...",
    "....KCCCCCCCK...",
    ".....KKKKKKK....",
    "...KKCCCCCCCKK..",
    "..KCCCGCCCCCCCK.",
    "..KCCCGGCCCCCCK.",
    "...KKKGGGGGKKK..",
    "....KCCCCCCCK...",
    "...KCCCK.KCCCK..",
    "..KCCCK...KCCCK.",
    "..KGGK.....KGGK.",
    "..KKKK.....KKKK.",
    "................",
]
RIVAL_1 = [
    ".....KKKKKK.....",
    "....KGGGGGGK....",
    "..KKGGCCCCCCK...",
    "....KCCKCCKCK...",
    "....KCCCCCCCK...",
    ".....KKKKKKK....",
    "...KKCCCCCCCKK..",
    "..KCCCGCCCCCCCK.",
    "...KKCGGCCCCCCK.",
    "....KKGGGGGKK...",
    "....KCCCCCCCK...",
    "....KCCCKCCCK...",
    "...KCCCK.KCCCK..",
    "...KGGK...KGGK..",
    "...KKKK...KKKK..",
    "................",
]

CREST_PAL = {".": T, "K": K, "G": GLD, "W": W}
CREST = [
    "................",
    ".....KKKKKK.....",
    "...KKGGGGGGKK...",
    "..KGGWWWWWWGGK..",
    ".KGGWGGGGGGWGGK.",
    ".KGGWGWWWWGWGGK.",
    ".KGGWGWGGWGWGGK.",
    ".KGGWGWGGWGWGGK.",
    ".KGGWGWWWWGWGGK.",
    ".KGGWGGGGGGWGGK.",
    "..KGGWWWWWWGGK..",
    "...KKGGGGGGKK...",
    ".....KKKKKK.....",
    "................",
    "................",
    "................",
]


def main() -> None:
    os.makedirs(OUT_DIR, exist_ok=True)
    w, h, px = concat_horiz([ground_grid(HERO_0), ground_grid(HERO_1), ground_grid(HERO_STRIKE)], PLAYER_PAL)
    write_png(os.path.join(OUT_DIR, "player.png"), w, h, px)
    w, h, px = concat_horiz([ground_grid(RIVAL_0), ground_grid(RIVAL_1)], RIVAL_PAL)
    write_png(os.path.join(OUT_DIR, "enemy.png"), w, h, px)
    w, h, px = concat_horiz([CREST], CREST_PAL)
    write_png(os.path.join(OUT_DIR, "item.png"), w, h, px)
    print(f"Generated Iron Fist Dojo assets in {OUT_DIR}")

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
    "......WWWWWWW......................................................................WWWWWWW......",
    "......WWWWWWW......................................................................WWWWWWW......",
    "......WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW......",
    "........AAYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYAA........",
    "........AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA........",
    "......................AYWA.............................................AYWA.....................",
    "......................AYWA.............................................AYWA.....................",
    "......................AYWA.............................................AYWA.....................",
    "..............AAAAAAAAAYWAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAYWAAAAAAAA..............",
    "..............AYYYYYYYAYWAYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYAYWAYYYYYYA..............",
    "..............AAAAAAAAAYWAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAYWAAAAAAAA..............",
    "......................AYWA................WW.WW.WW.WW..................AYWA.....................",
    "......................AYWA...............YWWYWWYWWYWWYY................AYWA.....................",
    "......................AYWA....WW........AAWWYWWYWWYWWYAA..........WW...AYWA.....................",
    "......................AYWA.....WWW......AAWWYWWYWWYWWYAA.......WWW.....AYWA.....................",
    "......................AYWA........WW....AAYYYYYYYYYYYYAA......WW.......AYWA.....................",
    "......................AYWA.........WWW..AAYWWWWWWWWWWYAA...WWW.........AYWA.....................",
    "......................AYWA............WWAAYWWWWWWWWWWYAA..WW...........AYWA.....................",
    "......................AYWA..............AAYWWWWWWWWWWYAA...............AYWA.....................",
    "......................AYWA..............AAYYYYYYYYYYYYAA...............AYWA.....................",
    "......................AYWA...........YY.AAYYYYYYYYYYYYAA..YY...........AYWA.....................",
    "......................AYWA.........YY...AAAAAAAAAAAAAAAA....YY.........AYWA.....................",
    "......................AYWA......YYY......YYWWWWWWWWWWYY.......YYY......AYWA.....................",
    "......................AYWA....YY...........WWWWWWWWWW............YY....AYWA.....................",
    "......................AYWA.................AAAAAAAAAA..................AYWA.....................",
    "......................AYWA.................WWWWWWWWWW..................AYWA.....................",
    "....................WWWWWWWW...............WWWWWWWWWW................WWWWWWWW...................",
    "....................WWWWWWWW.........................................WWWWWWWW...................",
    "....................WWWWWWWW.........................................WWWWWWWW...................",
    "................................................................................................",
]

ENDING_ART = [
    "................................................................................................",
    "................................................................................................",
    "................................................................................................",
    "................................................................................................",
    "................................................A...............................................",
    "...........................................AAAAAAAAAAA..........................................",
    ".........................................AAAAAAAAAAAAAAA........................................",
    "........................................AAAAAAAAYAAAAAAAA.......................................",
    ".......................................AAAAAYYYYYYYYYAAAAA......................................",
    "......................................AAAAYYYYYYYYYYYYYAAAA.....................................",
    ".....................................AAAAYYYYYYYWYYYYYYYAAAA....................................",
    "........................Y............AAAYYYYYWWWYWWWYYYYYAAA............Y.......................",
    "............AAAAAAAAAYYYYYYYAAAAAAAAAAAAYYYWWWWWAWWWWWYYYAAAAAAAAAAAAYYYYYYYAAAAAAAA............",
    "............YYYYYYYYYYYYWYYYYYYYYYYYAAAYYYWWWWWWAWWWWWWYYYAAAYYYYYYYYYYYWYYYYYYYYYYY............",
    "............AAAAAAAAYYWWWWWYYAAAAAAAAAAYYYWWWWWWAWWWWWWYYYAAAAAAAAAAYYWWWWWYYAAAAAAA............",
    "............AAAAAAAAYYWWWWWYYAAAAAAAAAAYYYWWWWWYAYWWWWWYYYAAAAAAAAAAYYWWWWWYYAAAAAAA............",
    "............AAWWWWWYYWWWWWWWYYWWWWWAAAYYYWWYAAAAAAAAAYWWYYYAAAWWWWWYYWWWWWWWYYWWWWAA............",
    "............AAAAAAAAYYWWWWWYYAAAAAAAAAAYYYWWWWWYAYWWWWWYYYAAAAAAAAAAYYWWWWWYYAAAAAAA............",
    "............AAAAAAAAYYWWWWWYYAAAAAAAAAAYYYWWWWWWAWWWWWWYYYAAAAAAAAAAYYWWWWWYYAAAAAAA............",
    "............YYYYYYYYYYYYWYYYYYYYYYYYAAAYYYWWWWWWAWWWWWWYYYAAAYYYYYYYYYYYWYYYYYYYYYYY............",
    "............AAAAAAAAAYYYYYYYAAAAAAAAAAAAYYYWWWWWAWWWWWYYYAAAAAAAAAAAAYYYYYYYAAAAAAAA............",
    "........................Y............AAAYYYYYWWWYWWWYYYYYAAA............Y.......................",
    ".....................................AAAAYYYYYYYWYYYYYYYAAAA....................................",
    "......................................AAAAYYYYYYYYYYYYYAAAA.....................................",
    ".......................................AAAAAYYYYYYYYYAAAAA......................................",
    "........................................AAAAAAAAYAAAAAAAA.......................................",
    ".........................................AAAAAAAAAAAAAAA........................................",
    "...........................................AAAAAAAAAAA..........................................",
    "................................................A...............................................",
    "................................................................................................",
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

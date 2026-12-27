#!/usr/bin/env python3
"""Deterministic NES pixel-art asset generator for Neon Horizon (pure Python stdlib).

Produces high-contrast 3-color + transparent NES sprite palettes and sheets:
- player.png (48x16, 3 frames): Neon cyan/white/red sports coupe (drives SP0 palette)
- enemy.png  (32x16, 2 frames): Golden/crimson rival interceptor (drives SP1 palette)
- item.png   (16x16): Star checkpoint badge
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
RED = (210, 48, 32, 255)
CYN = (60, 210, 255, 255)
GLD = (250, 190, 24, 255)

PLAYER_PAL = {".": T, "K": K, "R": RED, "W": W}
REAR_0 = [
    "................",
    "....KKKKKKKK....",
    "...KWWWWWWWWK...",
    "..KWKKKKKKKKWK..",
    ".KKRRRRRRRRRRKK.",
    "KRRRRRRRRRRRRRRK",
    "KRWWWRRRRRRWWWRK",
    "KRWWWRRRRRRWWWRK",
    "KRRRRRRRRRRRRRRK",
    "KKKKKKKKKKKKKKKK",
    ".KKK........KKK.",
    ".KKK........KKK.",
    "..KK........KK..",
    "................",
    "................",
    "................",
]
REAR_1 = [
    "................",
    "....KKKKKKKK....",
    "...KWWWWWWWWK...",
    "..KWKKKKKKKKWK..",
    ".KKRRRRRRRRRRKK.",
    "KRRRRRRRRRRRRRRK",
    "KRWWWRRWWWRWWWRK",
    "KRWWWRRRRRRWWWRK",
    "KRRRRRRRRRRRRRRK",
    "KKKKKKKKKKKKKKKK",
    ".KKK........KKK.",
    ".KKK........KKK.",
    "..KK........KK..",
    "................",
    "................",
    "................",
]

RIVAL_PAL = {".": T, "K": K, "C": CYN, "G": GLD}
RIV_0 = [
    "................",
    "....KKKKKKKK....",
    "...KGGGGGGGGK...",
    "..KGKKKKKKKKGK..",
    ".KKCCCCCCCCCCKK.",
    "KCCCCCCCCCCCCCCK",
    "KCGGGCCCCCGGGGCK",
    "KCGGGCCCCCGGGGCK",
    "KCCCCCCCCCCCCCCK",
    "KKKKKKKKKKKKKKKK",
    ".KKK........KKK.",
    ".KKK........KKK.",
    "..KK........KK..",
    "................",
    "................",
    "................",
]

STAR_PAL = {".": T, "K": K, "G": GLD, "W": W}
STAR = [
    "................",
    ".......KK.......",
    "......KWWK......",
    ".....KGGGGK.....",
    "..KKKKGWWGKKKK..",
    ".KGGGGWWWWGGGGK.",
    "..KGGWWGGWWGGK..",
    "...KGGGGGGGGK...",
    "...KGGWWWWGGK...",
    "..KGGGGGGGGGGK..",
    "..KGGGK..KGGGK..",
    ".KGGK......KGGK.",
    "..KK........KK..",
    "................",
    "................",
    "................",
]


def main() -> None:
    os.makedirs(OUT_DIR, exist_ok=True)
    w, h, px = concat_horiz([REAR_0, REAR_1, REAR_0], PLAYER_PAL)
    write_png(os.path.join(OUT_DIR, "player.png"), w, h, px)
    w, h, px = concat_horiz([RIV_0, RIV_0], RIVAL_PAL)
    write_png(os.path.join(OUT_DIR, "enemy.png"), w, h, px)
    w, h, px = concat_horiz([STAR], STAR_PAL)
    write_png(os.path.join(OUT_DIR, "item.png"), w, h, px)
    print(f"Generated Neon Horizon assets in {OUT_DIR}")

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
    "................................................W...............................................",
    "..........................................WWWWWWWWWWWWW.........................................",
    "........................................WWWWWWWWWWWWWWWWW.......................................",
    "..............Y.......................WWWWWWWWWWWWWWWWWWWWW.......................Y.............",
    "..............W.....................WWWWWWWWWWWWWWWWWWWWWWWWW.....................W.............",
    "............YWWWY..................YYYYYYYYYYYYYYYYYYYYYYYYYYY..................YWWWY...........",
    "..............W...................YYYYYYYYYYYYYYYYYYYYYYYYYYYYY...................W.............",
    "..............Y..................YYYYYYYYYYYYYYYYYYYYYYYYYYYYYYY..................Y.............",
    "................................................................................................",
    "................................YYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYY...............................",
    "................................YYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYY...............................",
    "................................................................................................",
    "...............................AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA..............................",
    "...............................AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA..............................",
    "................................................................................................",
    "..............................AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA.............................",
    "...............................AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA..............................",
    "....WWWWWWWWWWWWWWWWWWWWWWWWWWWWWAAWWWWWWWWWWWWWWWWWWWWWWWWWWWAAWWWWWWWWWWWWWWWWWWWWWWWWWWWW....",
    "..............................AAA........AW....YY.....WA........AAA.............................",
    "...........................AAA........AW.................WA........AAA..........................",
    "........................AAA.........AW.........YY..........WA.........AAA.......................",
    ".....................AAA.........AW...........................WA.........AAA....................",
    "..................AAA.........AW...............YY................WA.........AAA.................",
    "...............AAA..........AW.....................................WA..........AAA..............",
    "............AAA..........AW....................YY.....................WA..........AAA...........",
    ".........AAA...........AW...............................................WA...........AAA........",
    "......AAA...........AW.........................YY..........................WA...........AAA.....",
    "....AA...........AW...........................................................WA...........AA...",
    "................................................................................................",
]

ENDING_ART = [
    "................................................................................................",
    "................................................................................................",
    "................................................................................................",
    "......................................WWWWWWWWWWWWWWWWWWWWW.....................................",
    "......................................WWWWWWWWWWWWWWWWWWWWW.....................................",
    "......................................AYYYYYYYYYYYYYYYYYYYA.....................................",
    ".....................................AYAYWWWYYYYYYYYYYYYYAYA....................................",
    "....................................AY.AYWWWYYYYYYYYYYYYYA.YA...................................",
    "....................................AY..AYWWWYYYYYYYYYYYA..YA...................................",
    "......WWWWWWWWWWWWWWWWWWWWWWWWWWW...AY..AYWWWYYYYYYYYYYYA..YA...WWWWWWWWWWWWWWWWWWWWWWWWWWW.....",
    "........AAAAAAAAAAAAAAAAAAAAAAAAA...AY...AYYYYYYYYYYYYYA...YA...AAAAAAAAAAAAAAAAAAAAAAAAA.......",
    "....................................AY...AYYYYYYYYYYYYYA...YA...................................",
    ".....................................AY...AYYYYYYYYYYYA...YA....................................",
    "..........YYYYYYYYYYYYYYYYYYYYYYY.........AYYYYYYYYYYYA.........YYYYYYYYYYYYYYYYYYYYYYY.........",
    "............AAAAAAAAAAAAAAAAAAAAA..........AYYYYYYYYYA..........AAAAAAAAAAAAAAAAAAAAA...........",
    "...........................................AYYYYYYYYYA..........................................",
    "............................................AYYYYYYYA...........................................",
    "....YYYYYYYYYYYYYYYYYYYYYYYYYYYYY.............AYWYA.............YYYYYYYYYYYYYYYYYYYYYYYYYYYYY...",
    "......AAAAAAAAAAAAAAAAAAAAAAAAAAA.............AYWYA.............AAAAAAAAAAAAAAAAAAAAAAAAAAA.....",
    "..............................................AYWYA.............................................",
    "..............................................AYWYA.............................................",
    "............AAAAAAAAAAAAAAAAAAAAA.............AYWYA.............AAAAAAAAAAAAAAAAAAAAA...........",
    "..............AAAAAAAAAAAAAAAAAAA.............AYWYA.............AAAAAAAAAAAAAAAAAAA.............",
    "..............................................AYYYA.............................................",
    ".......................................YYYYYYYYYYYYYYYYYYY......................................",
    ".......................................YYYYYYYYYYYYYYYYYYY......................................",
    "....................................AAWWWWWWWWWWWWWWWWWWWWWAA...................................",
    "....................................AAYYYYYYYYYYYYYYYYYYYYYAA...................................",
    "....................................AAAAAAAAAAAAAAAAAAAAAAAAA...................................",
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

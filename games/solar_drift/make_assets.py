#!/usr/bin/env python3
"""Deterministic NES pixel-art asset generator for Solar Drift (pure Python stdlib).

Follows skills/nes-pixel-art/SKILL.md:
- High-contrast silhouettes for the $0F black space backdrop
- 3-color + transparent NES subpalettes with top-left light direction
- Animated thruster on Solar Interceptor (player.png, 32x16)
- Alternating beacon lights on Void Saucer (enemy.png, 32x16)
- Solar BG2 palette set via item.png ($30/$27/$16) for nebulae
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
        row = pixels[y * width : (y + 1) * width]
        for r, g, b, a in row:
            raw.extend((r, g, b, a))

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
    with open(path, "wb") as f:
        f.write(png)


def render_grid(rows: list[str], palette: dict[str, tuple[int, int, int, int]]) -> tuple[int, int, list[tuple[int, int, int, int]]]:
    assert len(rows) == 16 and all(len(r) == 16 for r in rows), "expected 16x16 grid"
    return 16, 16, [palette[ch] for row in rows for ch in row]


def concat_horiz(grids: list[list[str]], palette: dict[str, tuple[int, int, int, int]]) -> tuple[int, int, list[tuple[int, int, int, int]]]:
    for i, g in enumerate(grids):
        assert len(g) == 16 and all(len(r) == 16 for r in g), f"frame {i} is not 16x16"
    merged = ["".join(g[r] for g in grids) for r in range(16)]
    return len(merged[0]), 16, [palette[ch] for row in merged for ch in row]


T = (0, 0, 0, 0)
W = (255, 255, 255, 255)    # $30 pure white
M = (171, 171, 171, 255)    # $10 silver-gray (mid luminance for BG sorting)
K = (0, 0, 0, 255)          # $0F black (shadow / crater inside asteroids)

# Solar Interceptor (player.png, 32x16 -> SPR0 [$0F, $30, $2C, $16])
SHIP_PAL = {
    ".": T,
    "W": W,                   # $30 white fuselage
    "C": (44, 213, 246, 255), # $2C cyan canopy and trim
    "R": (199, 46, 0, 255),   # $16 crimson wingtips and thruster core
}
SHIP_0 = [
    "................",
    "..RR............",
    "...WR...........",
    "...WWC..........",
    "...WWWW.........",
    "....WWWWWW......",
    "..RRWWWWWWCCWW..",
    ".RWWWWWWWWCCCWW.",
    "RRWWWWWWWWWWWWWW",
    ".RWWWWWWWWWWWWR.",
    "..RRWWWWWWCCWW..",
    "....WWWWWW......",
    "...WWWW.........",
    "...WWC..........",
    "...WR...........",
    "..RR............",
]
SHIP_1 = [
    "................",
    "..RR............",
    "...WR...........",
    "...WWC..........",
    "...WWWW.........",
    "....WWWWWW......",
    ".RRRWWWWWWCCWW..",
    "RWWWWWWWWWCCCWW.",
    "RRWWWWWWWWWWWWWW",
    "RWWWWWWWWWWWWWR.",
    ".RRRWWWWWWCCWW..",
    "....WWWWWW......",
    "...WWWW.........",
    "...WWC..........",
    "...WR...........",
    "..RR............",
]

# Void Saucer (enemy.png, 32x16 -> SPR1 [$0F, $2A, $10, $16])
UFO_PAL = {
    ".": T,
    "G": (67, 246, 17, 255),  # $2A green dome and core
    "S": M,                   # $10 silver hull (contrasts with $0F space)
    "R": (199, 46, 0, 255),   # $16 crimson beacons and underside
}
UFO_0 = [
    "................",
    "................",
    "......GGGG......",
    ".....GGGGGG.....",
    "....GGGGGGGG....",
    "...SSSSSSSSSS...",
    ".SSSSSSSSSSSSSS.",
    "SRRSSGSSGSSGSSRS",
    "SRRSSGSSGSSGSSRS",
    ".SSSSSSSSSSSSSS.",
    "...SSRRSSRRSS...",
    "....SSSSSSSS....",
    ".....RR..RR.....",
    "................",
    "................",
    "................",
]
UFO_1 = [
    "................",
    "................",
    "......GGGG......",
    ".....GGGGGG.....",
    "....GGSSSSGG....",
    "...SSSSSSSSSS...",
    ".SSSSSSSSSSSSSS.",
    "SGSSRRSSRRSSRRGS",
    "SGSSRRSSRRSSRRGS",
    ".SSSSSSSSSSSSSS.",
    "...RRSSGGSSRR...",
    "....SSSSSSSS....",
    ".....GG..GG.....",
    "................",
    "................",
    "................",
]

# Solar Core (item.png, 16x16 -> sets BG2 palette to [$0F, $30, $27, $16] for nebulae)
ITEM_PAL = {
    ".": T,
    "W": W,                   # $30 white solar core
    "O": (250, 158, 0, 255),  # $27 solar orange
    "R": (199, 46, 0, 255),   # $16 deep ember red
}
SOLAR_CORE = [
    "................",
    ".......OO.......",
    "......OWWO......",
    ".....OOWWOO.....",
    "....RROWWORR....",
    "...RROOWWOORR...",
    "..RROWWWWWWORR..",
    ".OOWWWWWWWWWWOO.",
    ".OOWWWWWWWWWWOO.",
    "..RROWWWWWWORR..",
    "...RROOWWOORR...",
    "....RROWWORR....",
    ".....OOWWOO.....",
    "......OWWO......",
    ".......OO.......",
    "................",
]

# 9-metatile tiles.png (144x16): 1=brightest, 2=mid, 3=darkest
TILE_PAL = {".": T, "1": W, "2": M, "3": (84, 84, 84, 255)}

# Slot 0 (SH_STAR1, BG3): sparse deep-space stars (paired pixels to avoid 1px orphan noise)
SH_STAR1 = [
    "................",
    "..11............",
    "................",
    "................",
    "................",
    "................",
    "...........22...",
    "................",
    "................",
    "................",
    "....33..........",
    "................",
    "................",
    "..............11",
    "................",
    "................",
]

# Slot 1 (SH_STAR2, BG3): bright diamond twinkle cluster
SH_STAR2 = [
    "................",
    "................",
    "..........1.....",
    ".........111....",
    "..........1.....",
    "................",
    "................",
    "................",
    "..22............",
    "................",
    "................",
    "................",
    "............33..",
    "................",
    "................",
    "................",
]

# Slot 2 (SH_NEBULA, BG2 -> [$30, $27, $16]): nebula gas ribbon
SH_NEBULA = [
    "................",
    ".......3333.....",
    ".....33222233...",
    "....3222112223..",
    "...32211111223..",
    "..322111111223..",
    ".3222111112223..",
    ".3222211122223..",
    "..33222222233...",
    "...332222233....",
    ".....333333.....",
    "................",
    "................",
    "................",
    "................",
    "................",
]

# Slot 3 (SH_ASTEROID, BG0 -> silver rock [$10, $00, $0F]): cratered top-left lit asteroid
SH_ASTEROID = [
    "................",
    ".....222222.....",
    "...2211111122...",
    "..211133112222..",
    ".21111111112222.",
    ".21111122111222.",
    ".21111111223322.",
    ".21122211123322.",
    ".22332221111222.",
    "..222222222222..",
    "...2222222222...",
    "....22222222....",
    ".....222222.....",
    "................",
    "................",
    "................",
]

EMPTY_MT = ["." * 16 for _ in range(16)]

# Void Dreadnought Boss (boss.png, 32x16 -> SPR3)
BOSS_PAL = {
    ".": T,
    "S": M,                   # $10 armored steel hull
    "R": (199, 46, 0, 255),   # $16 crimson core & cannons
    "Y": (250, 210, 80, 255), # $28 plasma vents
}
BOSS_0 = [
    "....SSSSSSSS....",
    "..SSSRRRRRRSSS..",
    ".SSRRYYYYYYRRSS.",
    "SSSRYYYYYYYYRSSS",
    "SRRYYRRRRRRYYRRS",
    "SSSSSSSSSSSSSSSS",
    "YRRSSRRSSRRSSRR.",
    "YYRSSRRYYYYRRSS.",
    "YYRSSRRYYYYRRSS.",
    "YRRSSRRSSRRSSRR.",
    "SSSSSSSSSSSSSSSS",
    "SRRYYRRRRRRYYRRS",
    "SSSRYYYYYYYYRSSS",
    ".SSRRYYYYYYRRSS.",
    "..SSSRRRRRRSSS..",
    "....SSSSSSSS....",
]
BOSS_1 = [
    "....SSSSSSSS....",
    "..SSSRRRRRRSSS..",
    ".SSRRYYYYYYRRSS.",
    "SSSRYRRRRRRYRSSS",
    "SRRYYRRRRRRYYRRS",
    "SSSSSSSSSSSSSSSS",
    "RRRSSYYSSYYSSRR.",
    "YYRSSRRRRRRRRSS.",
    "YYRSSRRRRRRRRSS.",
    "RRRSSYYSSYYSSRR.",
    "SSSSSSSSSSSSSSSS",
    "SRRYYRRRRRRYYRRS",
    "SSSRYRRRRRRYRSSS",
    ".SSRRYYYYYYRRSS.",
    "..SSSRRRRRRSSS..",
    "....SSSSSSSS....",
]


def main() -> None:
    os.makedirs(OUT_DIR, exist_ok=True)
    w, h, px = concat_horiz([SHIP_0, SHIP_1], SHIP_PAL)
    write_png(os.path.join(OUT_DIR, "player.png"), w, h, px)

    w, h, px = concat_horiz([UFO_0, UFO_1], UFO_PAL)
    write_png(os.path.join(OUT_DIR, "enemy.png"), w, h, px)

    w, h, px = concat_horiz([BOSS_0, BOSS_1], BOSS_PAL)
    write_png(os.path.join(OUT_DIR, "boss.png"), w, h, px)

    w, h, px = render_grid(SOLAR_CORE, ITEM_PAL)
    write_png(os.path.join(OUT_DIR, "item.png"), w, h, px)

    tiles = [
        SH_STAR1,
        SH_STAR2,
        SH_NEBULA,
        SH_ASTEROID,
        EMPTY_MT,
        EMPTY_MT,
        EMPTY_MT,
        EMPTY_MT,
        EMPTY_MT,
    ]
    w, h, px = concat_horiz(tiles, TILE_PAL)
    write_png(os.path.join(OUT_DIR, "tiles.png"), w, h, px)
    print(f"Wrote Solar Drift assets to {OUT_DIR}")

# --- SCREEN_ART_BANNERS ---
BANNER_PAL = {
    ".": (0, 0, 0, 0),
    "A": (210, 120, 20, 255),
    "Y": (250, 210, 70, 255),
    "W": (255, 255, 255, 255),
}

TITLE_ART = [
    "WYAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAYW",
    "A..............................................................................................A",
    "A..............................................................................................A",
    "A.........................YYYYYYYYYYYYY........................................................A",
    "A.........................YYYYYYYYYYYYY.........A..............................................A",
    "A..........................YYYYYYYYYYYYY...AAAAAAAAAAA.........................................A",
    "A..........................YYYYYYYYYYYYYAAAAAAAAAAAAAAAAA......................................A",
    "A...........................YYYYYYYYYYYYYAAAAAAAYAAAAAAAAA.....................................A",
    "A...........................YYYYYYYYYYYYYAAYYYYYYYYYYYAAAAAA...................................A",
    "A............................YYYYYYYYYYYYYYYYYYYYYYYYYYYAAAAA..................................A",
    "A............................YYYYYYYYYYYYYAAAAAAWYYYYYYYYAAAA..................................A",
    "A.........................AA..YYYYYYYYYYYYYAAAAAAAAAAAYYYYAAAA.................................A",
    "A.......................AAAAAAWWWWWWWWWWWWWAAAAAAAAAAAAAAAAAAAA................................A",
    "A.....................YYYYYYYYYWWWWWWWWWWWWWYYYYYYYYYYYYYYYYYYYYYY.............................A",
    "A...WWWWWWWWWWWWWWWWWWWYYYYYYYYWWWWWWWWWWWWWYYYYYYYYYYYYYYYYYYYYYYYYY..........................A",
    "A.....YYYYYYYYYYYYYYYYYWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW.......YYYYYYYYYYYYY......A",
    "A.................WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW...A",
    "A.....YYYYYYYYYYYYYYYYYWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW..........................A",
    "A...WWWWWWWWWWWWWWWWWWWYYYYYYYYWWWWWWWWWWWWWYYYYYYYYYYYYYYYYYYYYYYYYY..........................A",
    "A.....................YYYYYYYYYWWWWWWWWWWWWWYYYYYYYYYYYYYYYYYYYYYY.............................A",
    "A.......................AAAAAAWWWWWWWWWWWWWAAAAAAAAAAAAAAAAAAAA................................A",
    "A.........................AA..YYYYYYYYYYYYYAAAAAAAAAAAYYYYAAAA.................................A",
    "A............................YYYYYYYYYYYYYAAAAAAWYYYYYYYYAAAA..................................A",
    "A............................YYYYYYYYYYYYYYYYYYYYYYYYYYYAAAAA..................................A",
    "A...........................YYYYYYYYYYYYYAAYYYYYYYYYYYAAAAAA...................................A",
    "A...........................YYYYYYYYYYYYYAAAAAAAYAAAAAAAAA.....................................A",
    "A..........................YYYYYYYYYYYYYAAAAAAAAAAAAAAAAA......................................A",
    "A..........................YYYYYYYYYYYYY...AAAAAAAAAAA.........................................A",
    "A.........................YYYYYYYYYYYYY.........A..............................................A",
    "A.........................YYYYYYYYYYYYY........................................................A",
    "WYAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAYW",
    "................................................................................................",
]

ENDING_ART = [
    "................................................................................................",
    "................................................................................................",
    "................................................................................................",
    "................................................Y...............................................",
    "..........Y.....................................W.....................................Y.........",
    "..........W.....................................W.....................................W.........",
    "........YWWWY...................................W...................................YWWWY.......",
    "..........W.................................AAAAWAAAA.................................W.........",
    "..........Y...............................AAAAAAWAAAAAA...............................Y.........",
    ".........................................AAAAAAAWAAAAAAA........................................",
    "........................................AAAAAYYYWYYYAAAAA.......................................",
    "......WWWWWWWWWWWWWWWWWWWWWWWWWWWWW.....AAAAYYYYWYYYYAAAA.....WWWWWWWWWWWWWWWWWWWWWWWWWWWWW.....",
    "........YYYYYYYYYYYYYYYYYYYYYYYYYYY....AAAAYYYYYWYYYYYAAAA....YYYYYYYYYYYYYYYYYYYYYYYYYYY.......",
    ".......................................AAAYYYYWWWWWYYYYAAA......................................",
    ".......................................AAAYYYWWWWWWWYYYAAA......................................",
    ".......................................AAAYYYWWYWYWWYYYAAA......................................",
    "...........YYYYYYYYYYYYYYYYYYYYYYYYYWWWWWWWWWWWWWWWWWWWWWWWWWYYYYYYYYYYYYYYYYYYYYYYYYY..........",
    ".............AAAAAAAAAAAAAAAAAAAAAA....AAAYYYWWYWYWWYYYAAA....AAAAAAAAAAAAAAAAAAAAAA............",
    ".......................................AAAYYYWWWWWWWYYYAAA......................................",
    ".......................................AAAYYYYWWWWWYYYYAAA......................................",
    ".......................................AAAAYYYYYWYYYYYAAAA......................................",
    "................AAAAAAAAAAAAAAAAAAA.....AAAAYYYYWYYYYAAAA.....AAAAAAAAAAAAAAAAAAA...............",
    "..................AAAAAAAAAAAAAAAAA.....AAAAAYYYWYYYAAAAA.....AAAAAAAAAAAAAAAAA.................",
    ".........................................AAAAAAAWAAAAAAA........................................",
    "..........................................AAAAAAWAAAAAA.........................................",
    "............................................AAAAWAAAA...........................................",
    "................................................W...............................................",
    "................................................W...............................................",
    "................................................W...............................................",
    "................................................Y...............................................",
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

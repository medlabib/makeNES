#!/usr/bin/env python3
"""Deterministic NES 2C02 pixel-art asset generator for MOONBOUND (pure Python stdlib).

Follows skills/nes-pixel-art/SKILL.md:
- 3 non-$0F colors + transparent for BG assets so nothing disappears against the space backdrop ($0F).
- Top-left light direction across all tiles and sprites.
- Grounded actors and solar relay pylon anchored flush on row 15.
- 48x16 3-frame Lunar Ranger Nova (walk 0, walk 1, jetpack plasma-plume air-jump).
- 32x16 Lunar Hopper Mech (enemy.png), Zero-G Sentinel Drone (flyer.png), Eclipse Warden (boss.png).
- 16x16 Star-Shard (item.png), 144x16 orbital tileset (tiles.png), 96x32 title.png & ending.png banners.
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


def render_grid(rows: list[str], palette: dict[str, tuple[int, int, int, int]], h_exp: int = 16, w_exp: int = 16):
    assert len(rows) == h_exp, f"expected {h_exp} rows, got {len(rows)}"
    assert all(len(r) == w_exp for r in rows), f"expected width {w_exp}, got {[len(r) for r in rows]}"
    return w_exp, h_exp, [palette[ch] for row in rows for ch in row]


def concat_horiz(grids: list[list[str]], palette: dict[str, tuple[int, int, int, int]]):
    for i, g in enumerate(grids):
        assert len(g) == 16 and all(len(r) == 16 for r in g), f"frame {i} is not 16x16"
    merged = ["".join(g[r] for g in grids) for r in range(16)]
    return len(merged[0]), 16, [palette[ch] for row in merged for ch in row]


T = (0, 0, 0, 0)
W = (255, 255, 255, 255)  # $30 pure white

# ---------------------------------------------------------------------------
# Player: Lunar Ranger Nova (48x16, 3 frames: walk 0, walk 1, jetpack boost)
# Non-black shades pop sharply over $0F space, $03 twilight, and $0F citadel.
# ---------------------------------------------------------------------------
PLAYER_PAL = {
    ".": T,
    "B": (32, 58, 160, 255),   # $12 cobalt suit trim / outline
    "C": (60, 210, 255, 255),  # $2C cyan visor / jetpack plasma
    "W": W,                    # $30 bright white spacesuit
}

NOVA_0 = [
    ".....BBBBBB.....",
    "....BWWWWWWB....",
    "...BWCCCCCCWB...",
    "...BWCCWWWWWB...",
    "...BWWCCCCWWB...",
    "....BBBBBBBB....",
    "..BBBWWWWWWBB...",
    ".BCCBWWCCWWBWB..",
    ".BCCBWWWWWWBWB..",
    "..BBBWWBBWWBB...",
    "...BWWWWWWWWB...",
    "...BWWBBBBWWB...",
    "...BWWB..BWWB...",
    "...BWWB..BWWB...",
    "...BCCB..BCCB...",
    "...BBBB..BBBB...",
]

NOVA_1 = [
    ".....BBBBBB.....",
    "....BWWWWWWB....",
    "...BWCCCCCCWB...",
    "...BWCCWWWWWB...",
    "...BWWCCCCWWB...",
    "....BBBBBBBB....",
    "..BBBWWWWWWBB...",
    ".BCCBWWCCWWBWB..",
    ".BCCBWWWWWWBWB..",
    "..BBBWWBBWWBB...",
    "...BWWWWWWWWB...",
    "..BWWBBBBBBWWB..",
    "..BWWB....BWWB..",
    "..BWWB....BWWB..",
    "..BCCB....BCCB..",
    "..BBBB....BBBB..",
]

NOVA_JUMP = [
    ".....BBBBBB.....",
    "....BWWWWWWB....",
    "...BWCCCCCCWB...",
    "...BWCCWWWWWB...",
    "...BWWCCCCWWB...",
    "..BBBBBBBBBBBB..",
    ".BCCBWWWWWWBWB..",
    ".BCCBWWCCWWBWB..",
    ".BWWBWWWWWWBWB..",
    "..C.BWWBBWWBB...",
    ".CWBWWWWWWWWB...",
    ".CC.BWWBBWWB....",
    ".WW.BCCB.BCCB...",
    "..C.BBBB..BBB...",
    "..W.............",
    "..C.............",
]

# ---------------------------------------------------------------------------
# Enemy: Lunar Hopper Mech (32x16, 2 frames, anchored flush on row 15)
# ---------------------------------------------------------------------------
ENEMY_PAL = {
    ".": T,
    "R": (168, 20, 40, 255),   # $16 crimson armor outline
    "O": (248, 120, 88, 255),  # $26 coral-orange hull
    "W": W,                    # $30 visor eye / highlight
}

HOPPER_0 = [
    "................",
    "................",
    ".....RRRRRR.....",
    "...RROOOOOORR...",
    "..ROWWWWWWWWOR..",
    "..ROOWRRRRWOOR..",
    "..ROOOOOOOOOR...",
    "..RROOOOOOORR...",
    ".ROORRRRRRRROOR.",
    ".ROOR.RRRR.ROOR.",
    ".RRR..ROOR..RRR.",
    ".....RO..OR.....",
    "....ROO..OOR....",
    "...ROOR..ROOR...",
    "...ROOR..ROOR...",
    "..RRRRR..RRRRR..",
]

HOPPER_1 = [
    "................",
    "................",
    "................",
    ".....RRRRRR.....",
    "...RROOOOOORR...",
    "..ROWWWWWWWWOR..",
    "..ROOWRRRRWOOR..",
    "..ROOOOOOOOOR...",
    "..RROOOOOOORR...",
    ".ROORRRRRRRROOR.",
    ".RRR..ROOR..RRR.",
    "....RRO..ORR....",
    "...ROOR..ROOR...",
    "..ROOR....ROOR..",
    "..ROOR....ROOR..",
    "..RRRR....RRRR..",
]

# ---------------------------------------------------------------------------
# Flyer: Zero-G Sentinel Drone (32x16, 2 frames, centered)
# ---------------------------------------------------------------------------
FLYER_PAL = {
    ".": T,
    "V": (148, 0, 132, 255),   # $14 deep violet chassis
    "M": (248, 120, 248, 255), # $24 electric magenta ring
    "W": W,                    # $30 glowing sensor core
}

DRONE_0 = [
    "................",
    "......MMMM......",
    "....VVWWWWVV....",
    "..VVMWWWWWWMMV..",
    ".VMMVVMWWVVMMMV.",
    "VMMMVWMWWMWVMMMV",
    "VMMMVWWWWWWVMMMV",
    ".VMMVVMWWVVMMMV.",
    "..VVMWWWWWWMMV..",
    "....VVMMMMVV....",
    "..V...MMMM...V..",
    ".VMV..VVVV..VMV.",
    "..V..........V..",
    "................",
    "................",
    "................",
]

DRONE_1 = [
    "................",
    "................",
    "......VVVV......",
    "....VVWWWWVV....",
    "..VVMWWWWWWMMV..",
    "VVMMVVMWWVVMMMVV",
    "VMMMVWMWWMWVMMMV",
    "VMMMVWWWWWWVMMMV",
    "VVMMVVMWWVVMMMVV",
    "..VVMWWWWWWMMV..",
    "....VVMMMMVV....",
    "......VMMV......",
    ".....VM..MV.....",
    "......V..V......",
    "................",
    "................",
]

# ---------------------------------------------------------------------------
# Boss: Eclipse Warden (32x16, 2 frames, pulsing corona wings)
# ---------------------------------------------------------------------------
BOSS_PAL = {
    ".": T,
    "R": (180, 30, 30, 255),   # $16 crimson corona
    "G": (250, 158, 0, 255),   # $27 solar gold
    "W": W,                    # $30 white corona rim / eyes
}

WARDEN_0 = [
    "..W...RRRR...W..",
    ".WGW.RGGGGR.WGW.",
    "RRGGWGGGGGGWGGRR",
    "RGGGRGWWWWGRGGGR",
    "RRGGRGWGGWGRGGRR",
    ".RGGGRGWWGRGGGR.",
    ".RGGGGRGGRGGGGR.",
    "..RRGGGGGGGGRR..",
    ".RGGGRGWWGRGGGR.",
    "RGGGRGWGGWGRGGGR",
    "RRGGRGWWWWGRGGRR",
    "..RRGGGRRGGGRR..",
    "...RGGGRRGGGR...",
    "..RGG.R..R.GGR..",
    "..RR..R..R..RR..",
    "................",
]

WARDEN_1 = [
    "....W.RRRR.W....",
    "..WWWRGGGGRWWW..",
    ".RRGGWGGGGWGGRR.",
    "RGGGRGWWWWGRGGGR",
    "RGGGRGWGGWGRGGGR",
    "RRGGGRGWWGRGGGRR",
    ".RGGGGRGGRGGGGR.",
    ".RRRGGGGGGGGRRR.",
    "RGGGRGGWWGGRGGGR",
    "RGGGRGWWWWGRGGGR",
    "RRGGRGGGGGGGRGRR",
    "..RRGGGRRGGGRR..",
    "...RGGGRRGGGR...",
    "...RGG.RR.GGR...",
    "...RRR.RR.RRR...",
    "................",
]

# ---------------------------------------------------------------------------
# Item: Glowing Star-Shard (16x16; sets BG2 subpalette — NO $0F pixels!)
# ---------------------------------------------------------------------------
ITEM_PAL = {
    ".": T,
    "A": (210, 120, 20, 255),  # $27 deep amber outline
    "Y": (250, 210, 70, 255),  # $28 lunar gold body
    "W": W,                    # $30 pure white gleam
}

STAR_SHARD = [
    "................",
    ".......AA.......",
    "......AWYA......",
    "......AWYA......",
    ".....AWYYYA.....",
    "....AWYYYYYA....",
    ".AAAWWWYYYYYAAA.",
    "AWWWYYYYWWYYYYYA",
    ".AAAWYYYYYYYAAA.",
    "....AYYYWYYA....",
    ".....AYYYYA.....",
    "......AYYA......",
    "......AYYA......",
    ".......AA.......",
    "................",
    "................",
]

# ---------------------------------------------------------------------------
# Tileset: 9 horizontal 16x16 metatiles (144x16) — NO $0F pixels!
# 0=crater top, 1=crater sub, 2=orbital brick, 3=sky-grate platform (=),
# 4=plasma spikes (^), 5=transparent (preserves item.png),
# 6=Lunar Beacon Portal (X), 7=starlight nebula cloud (c),
# 8=grounded solar relay pylon (b, flush on row 15).
# ---------------------------------------------------------------------------
TILE_PAL = {
    ".": T,
    "D": (100, 100, 100, 255), # $00 deep regolith / rivet
    "M": (180, 180, 180, 255), # $10 mid moonstone / steel
    "W": W,                    # $30 bright rim highlight
}

MT0_CRATER_TOP = [
    "WWWWWWWWWWWWWWWW",
    "WWMMWWMMMMMWWMWW",
    "MMMWWMMMMMWWMMMM",
    "MMDDMMMMMMDMMMMM",
    "DDDDDDDDDDDDDDDD",
    "MMMDMMMDMMMDDMMM",
    "MMMDMMDDMMMDDDMM",
    "MMDDDDDDMMMMDDMM",
    "MMMMMMMMDMMMMMMM",
    "DDDDDMMMMDDDDDDD",
    "MMMDMMMMMDMMMMDM",
    "MMMDMMMMMDMMMMDM",
    "MMMDMMDDDMMMMMDM",
    "MMMDMMMMMDMMMMDM",
    "DDMDMMMMDDMMMDMD",
    "DDDDDDDDDDDDDDDD",
]

MT1_CRATER_SUB = [
    "MMMMMMMMDMMMMMMM",
    "MMDDMMMMDMMMDDMM",
    "MDDDMDDDDMMMDDDM",
    "DDDDDDMMMMMMDDDD",
    "MMMDMMMMMDMMMMDM",
    "MMMDMMMWMDMMMMDM",
    "MMMDMMMMMDMMMMDM",
    "DDDDDDDDDDDDDDDD",
    "MMMDMMMMDDMMMMDM",
    "MMDDMMMMDDMMMDDM",
    "MMMDMMMMMDMMMMDM",
    "MMMDMMMDMDMMMMDM",
    "DDMDMMMDDDDMMDMD",
    "MMMDMMMMMDMMMMDM",
    "MMMDMMMMMDMMMMDM",
    "DDDDDDDDDDDDDDDD",
]

MT2_ORBITAL_BRICK = [
    "WWWWWWWWWWWWWWWW",
    "WMMMMMMMMMMMMMMD",
    "WMDMWWWWWWWMDMMD",
    "WMMMMMMMMMMMMMMD",
    "WMMMWWWMMWWWMMMD",
    "WMMMMMMMMMMMMMMD",
    "DDDDDDDDDDDDDDDD",
    "WMMMMMMMWMMMMMMD",
    "WMDMMMMMWMDMMMMD",
    "WMMMMMMMWMMMMMMD",
    "WMMMMMMMWMMMMMMD",
    "WMMMWWWMWMMWWWMD",
    "WMMMMMMMWMMMMMMD",
    "WMDMMMMMWMDMMMMD",
    "WMMMMMMMMMMMMMMD",
    "DDDDDDDDDDDDDDDD",
]

MT3_SKY_GRATE = [
    "WWWWWWWWWWWWWWWW",
    "WWMMWWMMWWMMWWMM",
    "DDDDDDDDDDDDDDDD",
    "D.W..D.W..D.W..D",
    "D.M..D.M..D.M..D",
    "DDDDDDDDDDDDDDDD",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
]

MT4_PLASMA_SPIKES = [
    "................",
    "................",
    "................",
    "................",
    "..W......W......",
    ".WM......WM.....",
    ".WMD....WMD..W..",
    ".WMD....WMD.WMD.",
    "WMMDD..WMMDDWMMD",
    "WMMDD.WMMDDDWMMD",
    "WMMDDDWMMDDDWMMD",
    "WWMMMDDWMMMDDWMM",
    "WWMMMDDWMMMDDWMM",
    "WMMMMMDWMMMMDWMM",
    "DDDDDDDDDDDDDDDD",
    "DDDDDDDDDDDDDDDD",
]

MT5_EMPTY = ["................"] * 16

MT6_BEACON_PORTAL = [
    "...WWWWWWWWWW...",
    "..WWMMMMMMMMWW..",
    ".WWMDWWWWWWDMWW.",
    ".WMDWWMMMMWWDMW.",
    "WMDWWMMWWMMWWDMW",
    "WMDWMMWWWWMMWDMW",
    "WMDWMWWWWWWMDDMW",
    "WMDWMWWWWWWMDDMW",
    "WMDWMWWWWWWMDDMW",
    "WMDWMMWWWWMMWDMW",
    "WMDWWMMWWMMWWDMW",
    "WMDWWMMMMMMWWDMW",
    "WMDWWWWWWWWWWDMW",
    "WMMMMMMMMMMMMMMW",
    "WWDDDDDDDDDDDDWW",
    "DDDDDDDDDDDDDDDD",
]

MT7_NEBULA_CLOUD = [
    "................",
    "................",
    "................",
    "....WWWW........",
    "..WWMMMMWW......",
    ".WMMMMMMMMWW....",
    "WMMWWWWMMMMMWW..",
    "WMMMMMMMMMMMMMW.",
    ".WWMMMMMMWWWWWW.",
    "...WWWWWW.......",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
]

MT8_RELAY_PYLON = [
    "................",
    "................",
    "......WWWW......",
    ".....WWMMWW.....",
    ".....WMWWMW.....",
    "......WWWW......",
    ".......MM.......",
    "....DDMMMMDD....",
    ".....DMWWMD.....",
    ".......MM.......",
    ".......MM.......",
    "......DMMD......",
    "......DMMD......",
    ".....DDMMDD.....",
    "....DMMMMMMD....",
    "...DDDDDDDDDD...",
]

# ---------------------------------------------------------------------------
# Screen Art Banners: title.png & ending.png (96x32 each, <= 48 8x8 tiles)
# Uses BG2 palette shades (W=bright, Y=mid, A=dark). NO $0F pixels!
# ---------------------------------------------------------------------------
BANNER_PAL = {
    ".": T,
    "A": (210, 120, 20, 255),  # dark -> BG2 slot 3
    "Y": (250, 210, 70, 255),  # mid  -> BG2 slot 2
    "W": W,                    # bright -> BG2 slot 1
}

TITLE_ART = [
    "................................................................................................",
    "......W...................................WWWWWWWWW.....................................W.......",
    ".....WWW................................WWWYYYYYYYYWW.................................WWWWW.....",
    "......W...............................WWWYYYYYYAA....WW................................WW.......",
    "...................W.................WWYYYYYYAA........W...............................W........",
    "..................WWW...............WWYYYYYAA...................................................",
    "...................W...............WWYYYYYAA.................W..................................",
    "..................................WWYYYYYAA.................WW........W.........................",
    "..................................WYYYYYAA.................WWWW......WWW........................",
    ".................................WWYYYYAA.................WWYYWW......W.........................",
    ".................................WWYYYYAA..................WWWW.................................",
    "..................AAAAYYYYYYYYYYWWYYYYAA..WWWWWWWWWWWW......WW..................................",
    "..............AAAAYYYYWWWWWWWWWWWWYYYYAAWWWWWWWWWWYYYYAAA.......................................",
    "..........AAAAYYYYWWWW...........WYYYYAA..........YYYYYYYAAAA...................................",
    "........AAYYYYWWWW...............WWYYYYAA.............YYYYYYYAAAA...............................",
    ".......AYYWWWW...................WWYYYYAA.................YYYYYYYAAA............................",
    "......AYWW........................WWYYYYAA....................YYYYWWAA..........................",
    ".....AYW..........................WWYYYYYAA......................WWYWAA.........................",
    ".....AW............................WWYYYYYAA......................WWYWA.........................",
    ".....AA............................WWYYYYYYAA.....................WWWAA.........................",
    "......AA............................WWWYYYYYYAAAA...............WWWWAA..........................",
    ".......AAA............................WWWYYYYYYYYAAAAAAAAYYYYYYWWWWAA...........................",
    "........AAAA............................WWWWYYYYYYYYYYYYYYYYWWWWWAA.............................",
    "..........AAAA.............................WWWWWWWWWWWWWWWWWWWAAA...............................",
    "............AAAA.................................AAAAAAA........................................",
    "...............AAAAAA...........................................................................",
    "....................AAAAAAAAAA...........................................W......................",
    ".............................AAAAAAAAAAAAAAAAAAA........................WWW.....................",
    "...............................................AAAAAAA...................W......................",
    "........W.......................................................................................",
    "................................................................................................",
    "................................................................................................",
]

ENDING_ART = [
    "................................................................................................",
    "..............................................WW................................................",
    ".............................................WWWW...............................................",
    "..................................W.........WWYYWW.........W....................................",
    "..................................WW.......WWYYYYWW.......WW....................................",
    "..................................WW..W...WWYYYYYYWW...W..WW....................................",
    "...........................WW......WW..W..WWYWWWWYWW..W..WW......WW.............................",
    "............................WW......WW..W.WWYWWWWYWW.W..WW......WW..............................",
    ".................WW..........WW......WW...WWYYYYYYWW...WW......WW..........WW...................",
    "..................WW..........WW......W....WWYYYYWW....W......WW..........WW....................",
    "........WW.........WW..........WW...........WWYYWW...........WW..........WW.........WW..........",
    ".........WWWWW......WW..........WW...........WWWW...........WW..........WW......WWWWW...........",
    ".............WWWWWWWWWWWWWWWWWWWWWWWWWWWWW...AAAA...WWWWWWWWWWWWWWWWWWWWWWWWWWWWW...............",
    ".........................................AAAAYYYYAAAA...........................................",
    ".........................................AYYYWWWWYYYA...........................................",
    "..........................................AAAYYYYAAA............................................",
    "............................................AYWWYA..............................................",
    "............................................AYYYYA..............................................",
    "...........................................AAYYYYAA.............................................",
    "...........................................AYYWWYYA.............................................",
    "...........................................AYYYYYYA.............................................",
    "..........................................AAYYYYYYAA............................................",
    "..........................................AYYYWWYYYA............................................",
    ".........................................AAYYYYYYYYAA...........................................",
    ".........................................AYYYYWWYYYYA...........................................",
    "........................................AAYYYYYYYYYYAA..........................................",
    "......................................AAAYYYWWWWWWYYYAAA........................................",
    "....................................AAYYYYYYYYYYYYYYYYYYAA......................................",
    "..................................AAYYYYYYYYYYYYYYYYYYYYYYAA....................................",
    ".................................AAAAAAAAAAAAAAAAAAAAAAAAAAAA...................................",
    "................................................................................................",
    "................................................................................................",
]


def frame_title_art(rows: list[str]) -> list[str]:
    grid = [list(r) for r in rows]
    h = len(grid)
    w = len(grid[0])
    for x in range(w):
        grid[0][x] = "A"
        grid[h - 1][x] = "A"
    for y in range(h):
        grid[y][0] = "A"
        grid[y][w - 1] = "A"
    for cy, cx in ((0, 0), (0, w - 1), (h - 1, 0), (h - 1, w - 1)):
        grid[cy][cx] = "W"
    for ty in range(0, h, 8):
        for tx in range(0, w, 8):
            if all(grid[ty + dy][tx + dx] == "." for dy in range(8) for dx in range(8)):
                grid[ty + 3][tx + 3] = "W"
                grid[ty + 3][tx + 4] = "W"
    for y in range(1, h - 1):
        for x in range(1, w - 1):
            if grid[y][x] != "." and all(grid[y + dy][x + dx] == "." for dy, dx in ((-1, 0), (1, 0), (0, -1), (0, 1))):
                grid[y][x + 1] = grid[y][x]
    return ["".join(r) for r in grid]


TITLE_ART = frame_title_art(TITLE_ART)


def main() -> None:
    os.makedirs(OUT_DIR, exist_ok=True)
    write_png(os.path.join(OUT_DIR, "player.png"), *concat_horiz([NOVA_0, NOVA_1, NOVA_JUMP], PLAYER_PAL))
    write_png(os.path.join(OUT_DIR, "enemy.png"), *concat_horiz([HOPPER_0, HOPPER_1], ENEMY_PAL))
    write_png(os.path.join(OUT_DIR, "flyer.png"), *concat_horiz([DRONE_0, DRONE_1], FLYER_PAL))
    write_png(os.path.join(OUT_DIR, "boss.png"), *concat_horiz([WARDEN_0, WARDEN_1], BOSS_PAL))
    write_png(os.path.join(OUT_DIR, "item.png"), *render_grid(STAR_SHARD, ITEM_PAL))
    tiles = [
        MT0_CRATER_TOP,
        MT1_CRATER_SUB,
        MT2_ORBITAL_BRICK,
        MT3_SKY_GRATE,
        MT4_PLASMA_SPIKES,
        MT5_EMPTY,
        MT6_BEACON_PORTAL,
        MT7_NEBULA_CLOUD,
        MT8_RELAY_PYLON,
    ]
    write_png(os.path.join(OUT_DIR, "tiles.png"), *concat_horiz(tiles, TILE_PAL))
    write_png(os.path.join(OUT_DIR, "title.png"), *render_grid(TITLE_ART, BANNER_PAL, 32, 96))
    write_png(os.path.join(OUT_DIR, "ending.png"), *render_grid(ENDING_ART, BANNER_PAL, 32, 96))
    print(f"Wrote 8 bespoke PNG assets to {OUT_DIR}")


if __name__ == "__main__":
    main()

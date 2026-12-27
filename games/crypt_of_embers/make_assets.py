#!/usr/bin/env python3
"""Deterministic NES pixel-art asset generator for Crypt of Embers (top-down UNROM 512 example game)."""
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


def render_grid(rows: list[str], palette: dict[str, tuple[int, int, int, int]]) -> tuple[int, int, list[tuple[int, int, int, int]]]:
    assert len(rows) == 16 and all(len(r) == 16 for r in rows), "expected 16x16 grid"
    return 16, 16, [palette[ch] for row in rows for ch in row]


def concat_horiz(grids: list[list[str]], palette: dict[str, tuple[int, int, int, int]]) -> tuple[int, int, list[tuple[int, int, int, int]]]:
    for i, g in enumerate(grids):
        assert len(g) == 16 and all(len(r) == 16 for r in g), f"frame {i} is not 16x16"
    merged = ["".join(g[r] for g in grids) for r in range(16)]
    return len(merged[0]), 16, [palette[ch] for row in merged for ch in row]


T = (0, 0, 0, 0)
K = (0, 0, 0, 255)          # $0F black
W = (255, 255, 255, 255)    # $30 / $20 white
M = (171, 171, 171, 255)    # $10 silver/gray

# Ember Knight (player.png, 32x16 -> bright steel + amber cape + dark outline)
HERO_PAL = {
    ".": T,
    "K": K,
    "S": (122, 198, 255, 255),  # $21/$31 cool steel armor
    "O": (250, 158, 0, 255),    # $27 ember cape & crest
}
HERO_0 = [
    ".....KKKKKK.....",
    "....KOOOOOOK....",
    "....KKSSSSKK....",
    "...KSSKSSKSSK...",
    "...KSSSSSSSSK...",
    "....KKKKKKKK....",
    "...KOOSSSSOOK...",
    "..KOOSSSSSSOOK..",
    "..KOOSKSSKSOOK..",
    "..KKOSSSSSSOKK..",
    "...KOSSSSSSOK...",
    "...KOOSSSSOOK...",
    "....KSSKKSSK....",
    "....KSS..SSK....",
    "....KSS..SSK....",
    "....KKK..KKK....",
]
HERO_1 = [
    ".....KKKKKK.....",
    "....KOOOOOOK....",
    "....KKSSSSKK....",
    "...KSSKSSKSSK...",
    "...KSSSSSSSSK...",
    "....KKKKKKKK....",
    "...KOOSSSSOOK...",
    "..KOOSSSSSSOOK..",
    "..KOOSKSSKSOOK..",
    "..KKOSSSSSSOKK..",
    "...KOSSSSSSOK...",
    "...KOOSSSSOOK...",
    "....KSSSSSSK....",
    ".....KSSKSSK....",
    "....KSS..SSK....",
    "....KKK..KKK....",
]

# Bone Stalker (enemy.png, 32x16 -> ivory skull + crimson eyes)
SKEL_PAL = {
    ".": T,
    "K": K,
    "B": W,                     # $30 bone white
    "R": (199, 46, 0, 255),     # $16 crimson eyes & belt
}
SKEL_0 = [
    ".....KKKKKK.....",
    "....KBBBBBBK....",
    "...KBBBBBBBBK...",
    "...KBKRBBRKBK...",
    "...KBBBBBBBBK...",
    "....KKBKKBKK....",
    ".....KBBBBK.....",
    "...KKBRRRRBBK...",
    "..KBBKBBBBKBBK..",
    "..KB..KBBK..BK..",
    "......KRRK......",
    ".....KBBBBK.....",
    ".....KB..BK.....",
    "....KBB..BBK....",
    "....KBB..BBK....",
    "....KKK..KKK....",
]
SKEL_1 = [
    ".....KKKKKK.....",
    "....KBBBBBBK....",
    "...KBBBBBBBBK...",
    "...KBKRBBRKBK...",
    "...KBBBBBBBBK...",
    "....KKBKKBKK....",
    ".....KBBBBK.....",
    "..KKKBRRRRBBKK..",
    "..KBBKBBBBKBBK..",
    "......KBBK......",
    "......KRRK......",
    ".....KBBBBK.....",
    "....KBB..BBK....",
    "....KBB..BBK....",
    "...KBB....BBK...",
    "...KKK....KKK...",
]

# Ember Wisp (flyer.png, 32x16 -> magenta/gold spectral chaser)
WISP_PAL = {
    ".": T,
    "K": K,
    "M": (255, 87, 255, 255),   # $24 magenta
    "Y": (232, 233, 144, 255),  # $38 bright gold eyes
}
WISP_0 = [
    "......KKKK......",
    "....KKMMMMKK....",
    "...KMMMMMMMMK...",
    "..KMMMMMMMMMMK..",
    "..KMMKYMMYKMMK..",
    "..KMMKYMMYKMMK..",
    "..KMMMMMMMMMMK..",
    "..KMMKYYYYKMMK..",
    "...KMMMMMMMMK...",
    "...KMMKMMKMMK...",
    "..KMMK.KK.KMMK..",
    "..KMK......KMK..",
    "...K........K...",
    "................",
    "................",
    "................",
]
WISP_1 = [
    "................",
    "......KKKK......",
    "....KKMMMMKK....",
    "...KMMMMMMMMK...",
    "..KMMMMMMMMMMK..",
    "..KMMKYMMYKMMK..",
    "..KMMKYMMYKMMK..",
    "..KMMMMMMMMMMK..",
    "..KMMKYYYYKMMK..",
    "...KMMMMMMMMK...",
    "....KMMKKMMK....",
    "...KMMK..KMMK...",
    "...KMK....KMK...",
    "....K......K....",
    "................",
    "................",
]

# Ember Lord Boss (boss.png, 32x16 -> crowned obsidian demon with bright eyes)
BOSS_PAL = {
    ".": T,
    "K": K,
    "R": (199, 46, 0, 255),     # $16 crimson armor/flames
    "Y": (250, 210, 80, 255),   # $28 golden crown & eyes
}
BOSS_0 = [
    "..YY..YYYY..YY..",
    ".KYYKKYYYYKKYYK.",
    ".KRRRRRRRRRRRRK.",
    "KRRKRRRRRRRRKRRK",
    "KRKYYKRRRRKYYKRK",
    "KRRRRRRRRRRRRRRK",
    "KRRRRKYYYYKRRRRK",
    ".KRRRKRRRRKRRRK.",
    "KKRRRRRRRRRRRRKK",
    "KRRKRRRRRRRRKRRK",
    "KRRKRRYYYYRRKRRK",
    "KRRKRRRRRRRRKRRK",
    ".KK.KRRKKRRK.KK.",
    "....KRR..RRK....",
    "...KRRR..RRRK...",
    "...KKKK..KKKK...",
]
BOSS_1 = [
    "..YY..YYYY..YY..",
    ".KYYKKYYYYKKYYK.",
    ".KRRRRRRRRRRRRK.",
    "KRRKRRRRRRRRKRRK",
    "KRKYYKRRRRKYYKRK",
    "KRRRRRRRRRRRRRRK",
    "KRRRRKYYYYKRRRRK",
    "KKRRRKRRRRKRRRKK",
    "KRRKRRRRRRRRKRRK",
    "KRRKRRRRRRRRKRRK",
    "KK.KRRYYYYRRK.KK",
    "...KRRRRRRRRK...",
    "...KRRK..KRRK...",
    "...KRRK..KRRK...",
    "..KRRR....RRRK..",
    "..KKKK....KKKK..",
]

# Ember Relic (item.png, 16x16 -> BG2 gold/ember/white)
ITEM_PAL = {
    ".": T,
    "K": K,
    "O": (250, 158, 0, 255),
    "W": W,
}
RELIC = [
    "................",
    "......KKKK......",
    ".....KOOOOK.....",
    "....KOOWWOOK....",
    "...KOOWWWWOOK...",
    "...KOWWWWWOWK...",
    "...KOOWWWWOOK...",
    "....KOOWWOOK....",
    ".....KOOOOK.....",
    "......KOOK......",
    "......KWWK......",
    ".....KOOOOK.....",
    ".....KKKKKK.....",
    "................",
    "................",
    "................",
]

# 9-metatile tiles.png (144x16): 1=highlight, 2=mid, 3=shadow
TILE_PAL = {".": T, "1": W, "2": M, "3": K}

TD_FLOOR_MT = ["." * 16 for _ in range(16)]
TD_WALL_MT = [
    "1111111311111113",
    "1222222312222223",
    "2222222322222223",
    "3333333333333333",
    "2223111111132223",
    "2223122222232223",
    "2223222222232223",
    "3333333333333333",
    "1111111311111113",
    "1222222312222223",
    "2222222322222223",
    "3333333333333333",
    "2223111111132223",
    "2223122222232223",
    "2223222222232223",
    "3333333333333333",
]
TD_WATER_MT = [
    "2222222222222222",
    "2111222222111222",
    "2222222222222222",
    "2222211122222222",
    "2222222222222112",
    "2211122222222222",
    "2222222221112222",
    "2222222222222222",
    "2222111222222222",
    "2222222222211122",
    "2112222222222222",
    "2222222222222222",
    "2222221112222222",
    "2222222222221112",
    "2222222222222222",
    "2222222222222222",
]
TD_DOOR_MT = [
    "3333333333333333",
    "3111111311111113",
    "3122221312222213",
    "3122221312222213",
    "3122221312222213",
    "3122221312222213",
    "3122223332222213",
    "3122223132222213",
    "3122223132222213",
    "3122223332222213",
    "3122221312222213",
    "3122221312222213",
    "3122221312222213",
    "3122221312222213",
    "3111111311111113",
    "3333333333333333",
]
TD_PILLAR_MT = [
    "..333333333333..",
    ".31111111111223.",
    ".31222222222223.",
    "..333333333333..",
    "...3111222223...",
    "...3112222223...",
    "...3112222223...",
    "...3112222223...",
    "...3112222223...",
    "...3112222223...",
    "...3112222223...",
    "...3112222223...",
    "..333333333333..",
    ".31111111111223.",
    ".32222222222223.",
    "..333333333333..",
]
TD_NPC_MT = [
    ".....333333.....",
    "....31111113....",
    "...3122222213...",
    "...3123113213...",
    "...3122222213...",
    "....33311333....",
    "...3111111113...",
    "..312111111213..",
    "..312111111213..",
    "..312111111213..",
    "...3111111113...",
    "...3111111113...",
    "...3111111113...",
    "...3222222223...",
    "...3333333333...",
    "................",
]
TD_EXIT_MT = [
    "3333333333333333",
    "3111111111111113",
    "3133333333333313",
    "3131111111111313",
    "3131333333331313",
    "3131322222231313",
    "3131323333231313",
    "3131323..3231313",
    "3131323..3231313",
    "3131323333231313",
    "3131322222231313",
    "3131333333331313",
    "3131111111111313",
    "3133333333333313",
    "3111111111111113",
    "3333333333333333",
]
TD_KEY_MT = [
    "................",
    "................",
    "....333333......",
    "...31111113.....",
    "..3113333113....",
    "..3113..3113....",
    "..3113333113....",
    "...31111113.....",
    "....331133......",
    "......3113......",
    "......311113....",
    "......311333....",
    "......311113....",
    "......311333....",
    "......3333......",
    "................",
]
TD_DECOR_MT = [
    "................",
    "................",
    "......3333......",
    ".....311113.....",
    ".....312213.....",
    "......3333......",
    ".....322223.....",
    "....32222223....",
    "....32211223....",
    "....32222223....",
    "....32222223....",
    ".....322223.....",
    "......3333......",
    "................",
    "................",
    "................",
]


def main() -> None:
    os.makedirs(OUT_DIR, exist_ok=True)
    w, h, px = concat_horiz([HERO_0, HERO_1], HERO_PAL)
    write_png(os.path.join(OUT_DIR, "player.png"), w, h, px)
    w, h, px = concat_horiz([SKEL_0, SKEL_1], SKEL_PAL)
    write_png(os.path.join(OUT_DIR, "enemy.png"), w, h, px)
    w, h, px = concat_horiz([WISP_0, WISP_1], WISP_PAL)
    write_png(os.path.join(OUT_DIR, "flyer.png"), w, h, px)
    w, h, px = concat_horiz([BOSS_0, BOSS_1], BOSS_PAL)
    write_png(os.path.join(OUT_DIR, "boss.png"), w, h, px)
    w, h, px = render_grid(RELIC, ITEM_PAL)
    write_png(os.path.join(OUT_DIR, "item.png"), w, h, px)
    tiles = [
        TD_WALL_MT,
        TD_WATER_MT,
        TD_DOOR_MT,
        TD_PILLAR_MT,
        TD_NPC_MT,
        RELIC,
        TD_EXIT_MT,
        TD_KEY_MT,
        TD_DECOR_MT,
    ]
    tiles[5] = [
        "................",
        "......3333......",
        ".....311113.....",
        "....31122113....",
        "....31211213....",
        "....31211213....",
        "....31122113....",
        ".....311113.....",
        "......3113......",
        "......3113......",
        ".....311113.....",
        ".....333333.....",
        "................",
        "................",
        "................",
        "................",
    ]
    w, h, px = concat_horiz(tiles, TILE_PAL)
    write_png(os.path.join(OUT_DIR, "tiles.png"), w, h, px)
    print(f"Wrote Crypt of Embers assets to {OUT_DIR}")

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
    "A..............................................WWW.............................................A",
    "A............AAA...............................WWW..............................AAA............A",
    "A............AAA...................AAYYYYYYYYYYWWWYYYYYYYYYYAA..................AAA............A",
    "A...........AAAAA..................AAYYYYYYYYYYWWWYYYYYYYYYYAA.................AAAAA...........A",
    "A...........YYYYY..................AAYYYYYYYYYYWWWYYYYYYYYYYAA.................YYYYY...........A",
    "A..........YYYYYYY.................AAYY........WWW........YYAA................YYYYYYY..........A",
    "A..........YYYYYYY.................AAYY........WWW........YYAA................YYYYYYY..........A",
    "A.........WWWWWWWWW................AAYY........WWW........YYAA...............WWWWWWWWW.........A",
    "A.........WWWWWWWWW................AAYY..WWWWWWWWWWWWWWW..YYAA...............WWWWWWWWW.........A",
    "A........WWWWWWWWWWW...............AAYY..WYYYYYYYYYYYYYW..YYAA..............WWWWWWWWWWW........A",
    "A.......WWWWWWWWWWWWW..............AAYY..WWWWWWWWWWWWWWW..YYAA.............WWWWWWWWWWWWW.......A",
    "A.......WWWWWWWWWWWWW..............AAYY........WWW........YYAA.............WWWWWWWWWWWWW.......A",
    "A.......WWWWWWWWWWWWW.YY.YY.YY.YY..AAYY........WWW........YYAA.YY.YY.YY.YY.WWWWWWWWWWWWW.......A",
    "A.........AYYWYYYYA...YY.YY.YY.YY..AAYY........WWW........YYAA.YY.YY.YY.YY...AYYWYYYYA.........A",
    "A.........AYYWYYYYA.................AAYY.......WWW.......YYAA................AYYWYYYYA.........A",
    "A.........AYYWYYYYA..................AAYY......WWW......YYAA.................AYYWYYYYA.........A",
    "A.........AYYWYYYYA...................AAYY.....WWW.....YYAA..................AYYWYYYYA.........A",
    "A.........AYYWYYYYA....................AAYY....WWW....YYAA...................AYYWYYYYA.........A",
    "A.........AYYWYYYYA.....................AAYY...WWW...YYAA....................AYYWYYYYA.........A",
    "A.........AYYWYYYYA......................AAYY..WWW..YYAA.....................AYYWYYYYA.........A",
    "A.........AYYWYYYYA.......................AAYY.WWW.YYAA......................AYYWYYYYA.........A",
    "A.........AYYWYYYYA........................AAYYWWWYYAA.......................AYYWYYYYA.........A",
    "A.........AYYWYYYYA.........................AAYYYYYAA........................AYYWYYYYA.........A",
    "A.........AYYWYYYYA...........................AAAAA..........................AYYWYYYYA.........A",
    "A.........AYYWYYYYA..........................................................AYYWYYYYA.........A",
    "A.........AYYWYYYYA..........................................................AYYWYYYYA.........A",
    "A.........AAAAAAAAA..........................................................AAAAAAAAA.........A",
    "A..............................................................................................A",
    "WYAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAYW",
]

ENDING_ART = [
    "................................................Y...............................................",
    "...............................................YYY..............................................",
    "..............................................WWWWW.............................................",
    ".............................................WWWWWWW............................................",
    "............WW................................WWWWW................................WW...........",
    "..............WWWW.............................YYY.............................WWWW.............",
    "................Y.WWWW................WWWWWWWWWWYWWWWWWWWWW................WWWW.Y...............",
    "................W.....WWW.............WWWWWWWWWWWWWWWWWWWWW.............WWW.....W...............",
    "..............YWWWY......WWWW.........AYYYYYYYYYYYYYYYYYYYA.........WWWW......YWWWY.............",
    "................W............WWWW....AYAYWWWYYYYYYYYYYYYYAYA....WWWW............W...............",
    "................Y................WW.AY.AYWWWYYYYYYYYYYYYYA.YA.WW................Y...............",
    "....................................AY..AYWWWYYYYYYYYYYYA..YA...................................",
    "....................................AY..AYWWWYYYYYYYYYYYA..YA...................................",
    "....................................AY...AYYYYYYYYYYYYYA...YA...................................",
    "........YYYYYYY.....................AY...AYYYYYYYYYYYYYA...YA.....................YYYYYYY.......",
    "...............YYYYYYYYYYYY..........AY...AYYYYYYYYYYYA...YA..........YYYYYYYYYYYY..............",
    "...........................YYYYYYY........AYYYYYYYYYYYA........YYYYYYY..........................",
    "...........................................AYYYYYYYYYA..........................................",
    "...........................................AYYYYYYYYYA..........................................",
    "............................................AYYYYYYYA...........................................",
    "..............................................AYWYA.............................................",
    "..............................................AYWYA.............................................",
    "...............................AAAA...........AYWYA...........AAAA..............................",
    ".........................AAAAAA...............AYWYA...............AAAAAA........................",
    "..................AAAAAAA.....................AYWYA.....................AAAAAAA.................",
    "..............AAAA............................AYWYA............................AAAA.............",
    "..............................................AYYYA.............................................",
    ".......................................YYYYYYYYYYYYYYYYYYY......................................",
    ".......................................YYYYYYYYYYYYYYYYYYY......................................",
    "....................................AAWWWWWWWWWWWWWWWWWWWWWAA...................................",
    "....................................AAYYYYYYYYYYYYYYYYYYYYYAA...................................",
    "....................................AAAAAAAAAAAAAAAAAAAAAAAAA...................................",
]


def _write_banners() -> None:
    for fname, rows in (("title.png", TITLE_ART), ("ending.png", ENDING_ART)):
        px = [BANNER_PAL[ch] for row in rows for ch in row]
        write_png(os.path.join(OUT_DIR, fname), len(rows[0]), len(rows), px)


if __name__ == "__main__":
    main()
    _write_banners()

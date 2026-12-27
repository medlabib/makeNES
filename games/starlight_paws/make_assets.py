#!/usr/bin/env python3
"""Deterministic NES pixel-art asset generator for Starlight Paws (pure Python stdlib).

Follows skills/nes-pixel-art/SKILL.md:
- 3-color + transparent NES subpalettes with crisp $0F outer outlines
- Top-left light direction across all tiles and sprites
- Grounded actors and standing lantern post anchored flush to row 15
- 48x16 3-frame Wizard Cat (walk 0, walk 1, soaring jump/cast)
- 32x16 Shadow Imp ground walker (distinct crimson silhouette) + 32x16 Moon Bat flyer (magenta wings)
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
    h = len(rows)
    w = len(rows[0])
    assert h == 16 and w == 16, f"expected 16x16 grid, got {w}x{h}"
    assert all(len(r) == w for r in rows), f"ragged grid: {[len(r) for r in rows]}"
    px = [palette[ch] for row in rows for ch in row]
    return w, h, px


def concat_horiz(grids: list[list[str]], palette: dict[str, tuple[int, int, int, int]]) -> tuple[int, int, list[tuple[int, int, int, int]]]:
    for i, g in enumerate(grids):
        assert len(g) == 16 and all(len(r) == 16 for r in g), f"frame {i} is not 16x16"
    merged = ["".join(g[r] for g in grids) for r in range(16)]
    w = len(merged[0])
    px = [palette[ch] for row in merged for ch in row]
    return w, 16, px


# Shared colors (none collide with castle $01, twilight $03, snow $22)
T = (0, 0, 0, 0)
K = (0, 0, 0, 255)           # $0F outline black
W = (255, 255, 255, 255)     # $20 / $30 pure white
M = (171, 171, 171, 255)     # $10 mid luminance (for 16x16 BG tiles)

# Wizard Cat (player.png, 48x16, 3 frames: walk 0, walk 1, soaring jump/cast)
PLAYER_PAL = {
    ".": T,
    "K": K,
    "G": (250, 158, 0, 255),  # $27 golden fur & wizard hat
    "W": W,                   # $20 hat band, eyes, muzzle, paws
}
WIZARD_CAT_0 = [
    "....KKK.........",
    "...KGGGK........",
    "....KKGGKK......",
    ".....KGGGGK.....",
    ".....KWWWWK.....",
    "..KKKGGGGGGKKK..",
    "...KKKKKKKKKK...",
    "...KGKGWWKGKGK..",
    ".K.KGGGGGGGGGK..",
    "KGGKKGGWWGGKK...",
    ".KGGGGGGGGGGK...",
    "..KKGGGGWWGGK...",
    "...KGGGGGGGGK...",
    "...KGGK..KGGK...",
    "...KWWK..KWWK...",
    "...KKKK..KKKK...",
]
WIZARD_CAT_1 = [
    "....KKK.........",
    "...KGGGK........",
    "....KKGGKK......",
    ".....KGGGGK.....",
    ".....KWWWWK.....",
    "..KKKGGGGGGKKK..",
    "...KKKKKKKKKK...",
    "...KGKGWWKGKGK..",
    "KK.KGGGGGGGGGK..",
    "KGGKKGGWWGGKK...",
    ".KGGGGGGGGGGK...",
    "..KKGGGGWWGGK...",
    "...KGGGGGGGGK...",
    "....KGGKKGGK....",
    "....KWWKKWWK....",
    "....KKKKKKKK....",
]
WIZARD_CAT_JUMP = [
    "...KKK..........",
    "..KGGGK.........",
    "...KKGGKK.......",
    "....KGGGGK......",
    "....KWWWWK......",
    ".KKKGGGGGGKKK...",
    "..KKKKKKKKKK....",
    "..KGKGWWKGKGK...",
    "KKKGGGGGGGGGWK..",
    "GGKGGGGWWGGGGWK.",
    ".KKGGGGGGGGGGKK.",
    "..KGGGGWWGGKK...",
    ".KGGK.KKKKK.....",
    "KGGK............",
    "KWWK............",
    "KKKK............",
]

# Shadow Imp (enemy.png, 32x16, ground walker anchored flush on row 15)
ENEMY_PAL = {
    ".": T,
    "K": K,
    "R": (199, 46, 0, 255),   # $16 crimson cloak/body (distinct from magenta bat and gold cat)
    "W": W,                   # $30 horns, eyes, fangs
}
SHADOW_IMP_0 = [
    "................",
    "................",
    "..KK........KK..",
    ".KWWK.KKKK.KWWK.",
    ".KWRKKRRRRKKRWK.",
    "..KRRRRRRRRRRK..",
    "..KKKRRRRRRKKK..",
    "..KRRKWRRWKRRK..",
    "..KRRWWRRWWRRK..",
    "..KRRRRRRRRRRK..",
    "...KRKWWWWKRK...",
    "...KRRRRRRRRK...",
    "...KRRRRRRRRK...",
    "...KRRK..KRRK...",
    "...KRRK..KRRK...",
    "...KKKK..KKKK...",
]
SHADOW_IMP_1 = [
    "................",
    "................",
    "................",
    "..KK..KKKK..KK..",
    ".KWWKKRRRRKKWWK.",
    ".KWRRRRRRRRRRWK.",
    "..KKKRRRRRRKKK..",
    "..KRRKWRRWKRRK..",
    "..KRRWWRRWWRRK..",
    "..KRRRRRRRRRRK..",
    "...KRKWWWWKRK...",
    "...KRRRRRRRRK...",
    "..KRRRRRRRRRRK..",
    "..KRRK....KRRK..",
    "..KRRK....KRRK..",
    "..KKKK....KKKK..",
]

# Moon Bat (flyer.png, 32x16, SPR3 high-contrast magenta wings + pale gold eyes)
FLYER_PAL = {
    ".": T,
    "K": K,
    "M": (255, 87, 255, 255),   # $24 magenta
    "Y": (232, 233, 144, 255),  # $38 pale gold eyes
}
MOON_BAT_0 = [
    "................",
    ".KK..........KK.",
    "KMMK..KKKK..KMMK",
    "KMMMKMMMMMMKMMMK",
    "KMMMMMMMMMMMMMMK",
    "KMMMKYKMMKYKMMMK",
    ".KMMKYKMMKYKMMK.",
    "..KMMMMMMMMMMK..",
    "...KMMKYYKMMK...",
    "...KMMMMMMMMK...",
    "....KMMKKMMK....",
    "....KMK..KMK....",
    ".....KK..KK.....",
    "................",
    "................",
    "................",
]
MOON_BAT_1 = [
    "................",
    "................",
    "......KKKK......",
    "....KKMMMMKK....",
    "..KKMMMMMMMMKK..",
    ".KMMKYKMMKYKMMK.",
    "KMMMKYKMMKYKMMMK",
    "KMMMMMMMMMMMMMMK",
    "KMMMKMKYYKMKMMMK",
    "KMMKKMMMMMMKKMMK",
    "KMK..KMMMMK..KMK",
    ".K...KMK.KMK..K.",
    "......K...K.....",
    "................",
    "................",
    "................",
]

# Glowing Star Shard (item.png, 16x16 -> BG2 [$bg, $20, $28, $0F])
ITEM_PAL = {
    ".": T,
    "K": K,
    "Y": (189, 199, 0, 255),  # $28 warm gold
    "W": W,                   # $20 bright white starlight core
}
STAR_SHARD = [
    ".......KK.......",
    "......KWWK......",
    "......KWWK......",
    ".....KYYYYK.....",
    ".KKKKYYWWYYKKKK.",
    "KWWWWYWWWWYWWWWK",
    ".KYYYYWWWWYYYYK.",
    "..KYYWWWWWWYYK..",
    "...KYYWWWWYYK...",
    "...KYYYYYYYYK...",
    "..KYYYKYYKYYYK..",
    "..KYYK.KK.KYYK..",
    ".KYYK......KYYK.",
    ".KKK........KKK.",
    "................",
    "................",
]

# 9-metatile tiles.png (144x16): 1=brightest highlight, 2=mid tone, 3=dark shadow/mortar
TILE_PAL = {".": T, "1": W, "2": M, "3": K}

# Slot 0 (MT_GRASS, BG0): Moonlit battlement parapet stone (top-left lit lip)
MT_PARAPET = [
    "1111111311111113",
    "1111111311111113",
    "1222222312222223",
    "3333333333333333",
    "2111112321111123",
    "2122222321222223",
    "2222222322222223",
    "3333333333333333",
    "2223211111222321",
    "2223212222222321",
    "2223222222222322",
    "3333333333333333",
    "2111112321111123",
    "2122222321222223",
    "2222222322222223",
    "3333333333333333",
]

# Slot 1 (MT_DIRT, BG0): Carved castle ashlar masonry (top-left bevel bricks)
MT_MASONRY = [
    "2111112321111123",
    "2122222321222223",
    "2222222322222223",
    "3333333333333333",
    "2223211111222321",
    "2223212222222321",
    "2223222222222322",
    "3333333333333333",
    "2111112321111123",
    "2122222321222223",
    "2222222322222223",
    "3333333333333333",
    "2223211111222321",
    "2223212222222321",
    "2223222222222322",
    "3333333333333333",
]

# Slot 2 (MT_BRICK, BG1): rune stone block
MT_RUNE_BRICK = [
    "3333333333333333",
    "3111111111111123",
    "3122222222222223",
    "3122221111222223",
    "3122212222122223",
    "3122122112212223",
    "3121221221221223",
    "3121221221221223",
    "3121221221221223",
    "3122122112212223",
    "3122212222122223",
    "3122221111222223",
    "3122222222222223",
    "3122222222222223",
    "3222222222222223",
    "3333333333333333",
]

# Slot 3 (MT_PLATFORM, BG1): Riveted iron & timber walkway with brackets
MT_WALKWAY = [
    "1111111111111111",
    "1311111313111131",
    "2222222222222222",
    "3333333333333333",
    ".3123......3123.",
    ".3223......3223.",
    "..33........33..",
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

# Slot 4 (MT_SPIKES, BG1): Faceted crystal spikes (left-lit specular edge)
MT_CRYSTALS = [
    "................",
    "................",
    "................",
    "................",
    "...3........3...",
    "..313......313..",
    "..313......313..",
    ".3123......3123.",
    ".31223.33.31223.",
    ".31223313331223.",
    "3112233123311223",
    "3122233123312223",
    "3122222222222223",
    "3222222222222223",
    "3333333333333333",
    "3333333333333333",
]

# Slot 5 (MT_ITEM, BG2): transparent so item.png (Star Shard) stays active
MT_KEEP_ITEM = ["." * 16 for _ in range(16)]

# Slot 6 (MT_EXIT, BG2): starlight archway portal
MT_PORTAL = [
    "...3333333333...",
    "..311111111113..",
    ".31222211222213.",
    ".31222111122213.",
    ".31221122112213.",
    ".31221211212213.",
    ".31211111111213.",
    ".31221211212213.",
    ".31221122112213.",
    ".31222111122213.",
    ".31222211222213.",
    ".31222211222213.",
    ".31222222222213.",
    ".31222222222213.",
    "3222222222222223",
    "3333333333333333",
]

# Slot 7 (MT_CLOUD, BG3): Crescent moon & starlight wisp (no orphan pixels)
MT_MOON = [
    "................",
    "......1111......",
    "....11122.......",
    "...1112.....11..",
    "...112.....111..",
    "..1112......11..",
    "..1112..........",
    "...112..........",
    "...1112.........",
    "....11122.......",
    "......1111222...",
    "..222221111222..",
    ".33222222222233.",
    "................",
    "................",
    "................",
]

# Slot 8 (MT_BUSH, BG2): Golden wrought-iron castle lantern post flush on row 15
MT_LANTERN = [
    "................",
    ".......33.......",
    "......3223......",
    ".....321123.....",
    "....32111123....",
    "....32111123....",
    ".....321123.....",
    "......3333......",
    ".......32.......",
    ".......32.......",
    ".......32.......",
    ".......32.......",
    "......3223......",
    "......3223......",
    ".....322223.....",
    ".....333333.....",
]


# Star Tyrant Boss (boss.png, 32x16 -> SPR3)
BOSS_PAL = {
    ".": T,
    "K": K,
    "M": (255, 87, 255, 255),   # $24 royal magenta armor
    "Y": (232, 233, 144, 255),  # $38 golden crown and eyes
}
BOSS_0 = [
    "................",
    ".KK..YY..YY..KK.",
    "KMMKYYYYYYYYKMMK",
    "KMMMMMMMMMMMMMMK",
    "KMMKMMMMMMMMKMMK",
    "KMKYKMMMMMMKYKMK",
    ".KMMKKKKKKKKMMK.",
    ".KMMMMYYYYMMMMK.",
    "KMMMMMMMMMMMMMMK",
    "KMMKMMMMMMMMKMMK",
    "KMMKMMYYYYMMKMMK",
    "KMMKMMMMMMMMKMMK",
    ".KK.KMMKKMMK.KK.",
    "....KMM..MMK....",
    "...KMMM..MMMK...",
    "...KKKK..KKKK...",
]
BOSS_1 = [
    ".KK..YY..YY..KK.",
    "KMMKYYYYYYYYKMMK",
    "KMMMMMMMMMMMMMMK",
    "KMMKMMMMMMMMKMMK",
    "KMKYKMMMMMMKYKMK",
    ".KMMKKKKKKKKMMK.",
    "KKMMMMYYYYMMMMKK",
    "KMMMMMMMMMMMMMMK",
    "KMMKMMMMMMMMKMMK",
    "KMMKMMMMMMMMKMMK",
    ".KK.KMMYYYYK.KK.",
    "....KMMMMMMK....",
    "...KMMK..KMMK...",
    "...KMMK..KMMK...",
    "..KMMM....MMMK..",
    "..KKKK....KKKK..",
]


def main() -> None:
    os.makedirs(OUT_DIR, exist_ok=True)
    w, h, px = concat_horiz([WIZARD_CAT_0, WIZARD_CAT_1, WIZARD_CAT_JUMP], PLAYER_PAL)
    write_png(os.path.join(OUT_DIR, "player.png"), w, h, px)

    w, h, px = concat_horiz([SHADOW_IMP_0, SHADOW_IMP_1], ENEMY_PAL)
    write_png(os.path.join(OUT_DIR, "enemy.png"), w, h, px)

    w, h, px = concat_horiz([MOON_BAT_0, MOON_BAT_1], FLYER_PAL)
    write_png(os.path.join(OUT_DIR, "flyer.png"), w, h, px)

    w, h, px = concat_horiz([BOSS_0, BOSS_1], BOSS_PAL)
    write_png(os.path.join(OUT_DIR, "boss.png"), w, h, px)

    w, h, px = render_grid(STAR_SHARD, ITEM_PAL)
    write_png(os.path.join(OUT_DIR, "item.png"), w, h, px)

    tiles = [
        MT_PARAPET,
        MT_MASONRY,
        MT_RUNE_BRICK,
        MT_WALKWAY,
        MT_CRYSTALS,
        MT_KEEP_ITEM,
        MT_PORTAL,
        MT_MOON,
        MT_LANTERN,
    ]
    w, h, px = concat_horiz(tiles, TILE_PAL)
    write_png(os.path.join(OUT_DIR, "tiles.png"), w, h, px)
    print(f"Wrote upgraded Starlight Paws assets to {OUT_DIR}")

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
    "A..............................................................................................A",
    "A...............................W..............................................................A",
    "A...........................WWWWWW.............................................................A",
    "A.........................WWWWWA...................................................Y...........A",
    "A..........Y............WWWWYAA....................................................W...........A",
    "A..........W...........WWWYYYA..........................Y........................YWWWY.........A",
    "A........YWWWY........WWWYYYAA..........................W..........................W...........A",
    "A..........W..........WWYYYYA...........................W..........................Y...........A",
    "A..........Y.........WWWYYYAA......WW......WW...........W......................................A",
    "A....................WWWYYYA............................Y..........WWWYYYYYYYYY................A",
    "A...................WWWWYYYA..........................YYW.YY.....WWYYYYYYYYYAAAYA..............A",
    "A...................WWWWYYYA...........................YWY.....WWYY............AAAAA...........A",
    "A...................WWWWYYYA.....................YWWWYWWWWWYWWWYY................AAAAAAA.......A",
    "A...................WWWWYYYA...........................YWY..YYY.....................AAAA.......A",
    "A...................WWWWYYYA..........................YYW.YYA.A.......................A........A",
    "A...................WWWWYYYAA...........................Y.......AAA...............AAA..........A",
    "A..........WW.......WWWWYYYYA......WW......WW...........W...........AAA.AAA.AAA.AA.............A",
    "A....................WWWYYYYAA..........................W......................................A",
    "A....................WWWYYYYYA..........................W......................................A",
    "A.....................WWYYYYYAA.........................Y.................Y....................A",
    "A.....................WWWYYYYYAA..........................................W....................A",
    "A......................WWWYYYYYYAA......................................YWWWY..................A",
    "A.......................WWWWYYYYYAAAAW.WW.................................W....................A",
    "A.........................WWWWWYYYWWWWW...................................Y....................A",
    "A...........................WWWWWWWWW..........................................................A",
    "A...............................W..............................................................A",
    "A..............................................................................................A",
    "A..............................................................................................A",
    "WYAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAYW",
]

ENDING_ART = [
    "................................................W...............................................",
    "...............................................YWY..............................................",
    ".............................................YWWWWWY............................................",
    "...............................................YWY..............................................",
    ".......................................Y.......AWA.......Y......................................",
    ".......................................W.......AYA.......W......................................",
    "........Y............................YWWWY.....AYA.....YWWWY............................Y.......",
    "........W.............................AWA......AYA......AWA.............................W.......",
    "......YWWWY...................Y.......AYA.....AYYYA.....AYA.......Y...................YWWWY.....",
    "........W.....................W.......AYA.....AYYYA.....AYA.......W.....................W.......",
    "........Y...................YWWWY.....AYA.....AYYYA.....AYA.....YWWWY...................Y.......",
    "......YY.....................AWA......AYA....AYYYYYA....AYA......AWA.....................YY.....",
    "........YY...................AYA.....AYYYA...AYYYYYA...AYYYA.....AYA...................YY.......",
    "..........YYY................AYA.....AYYYA...AYYYYYA...AYYYA.....AYA................YYY.........",
    ".............YY..............AYA.....AYYYA..AYYYYYYYA..AYYYA.....AYA..............YY............",
    "...............YYY...........AYA....AYYYYYA.AYYYYYYYA.AYYYYYA....AYA...........YYY..............",
    "..................YY........AYYYA...AYYYYYA.AYYYYYYYA.AYYYYYA...AYYYA........YY.................",
    "....................YYY.....AYYYA...AYYYYYAAYYYYYYYYYAAYYYYYA...AYYYA.....YYY...................",
    "..........AAA..........YY...AYYYA..AYYYYYYYAYYYYYYYYYAYYYYYYYA..AYYYA...YY..........AAA.........",
    ".............AAA.........YYAYYYYYA.AYYYYYYYAYYYYYYYYYAYYYYYYYA.AYYYYYAYY.........AAA............",
    "................AAAAA......AYYYYYA.AYYYYYYAYYYYYYYYYYAYYYYYYYA.AYYYYYA......AAAAA...............",
    ".....................AAA...AYYYYYAAYYYYYYYAYYYYYYYYYAYYYYYYYYYAAYYYYYA...AAA....................",
    "........................AAA.AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA.AAA.......................",
    "............................YWWWYWWWYWWWYWWWYWWWYWWWYWWWYWWWYWWWYWWWY...........................",
    "............................YYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYY...........................",
    "............................AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA...........................",
    "................................................................................................",
    "................................................................................................",
    "................................................................................................",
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

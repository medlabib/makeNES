#!/usr/bin/env python3
"""Deterministic PNG asset generator for Starlight Paws (pure Python stdlib)."""
import os
import struct
import zlib

OUT_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), "assets")


def write_png(path: str, width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> None:
    def chunk(tag: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    raw = bytearray()
    for y in range(height):
        raw.append(0)  # filter type None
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
    assert all(len(r) == w for r in rows), f"ragged grid: {[len(r) for r in rows]}"
    px = [palette[ch] for row in rows for ch in row]
    return w, h, px


def concat_horiz(grids: list[list[str]], palette: dict[str, tuple[int, int, int, int]]) -> tuple[int, int, list[tuple[int, int, int, int]]]:
    h = len(grids[0])
    merged = ["".join(g[r] for g in grids) for r in range(h)]
    return render_grid(merged, palette)


# Shared colors (none quantize to night backdrop $01 = (0, 31, 178))
T = (0, 0, 0, 0)
K = (0, 0, 0, 255)          # $0F black outline
W = (255, 255, 255, 255)    # $20 / $30 pure white
M = (171, 171, 171, 255)    # $10 mid luminance (for 16x16 BG metatile luminance sorting)

# Wizard Cat (player.png, 32x16 RGBA, sprite mode keeps black outline $0F)
PLAYER_PAL = {
    ".": T,
    "K": K,
    "G": (250, 158, 0, 255),  # $27 golden fur
    "W": W,                   # $20 wizard hat / eyes / belly trim
}
WIZARD_CAT_0 = [
    "......KK........",
    ".....KWWK.......",
    "....KWKKWK......",
    "...KWWWWWWK.....",
    "..KGGGGGGGGK....",
    "..KGKGGGGKGK....",
    "..KGWGGGGWGK....",
    "..KGGKGGKGGK.K..",
    "...KKGGGGKK.KGWK",
    "...KGWGGWGK..KGK",
    "..KGGGGGGGGKKGK.",
    "..KGGGGGGGGGGK..",
    "...KGGGGGGGGK...",
    "...KGGK..KGGK...",
    "...KKK....KKK...",
    "................",
]
WIZARD_CAT_1 = [
    "......KK........",
    ".....KWWK.......",
    "....KWKKWK......",
    "...KWWWWWWK.....",
    "..KGGGGGGGGK....",
    "..KGKGGGGKGK....",
    "..KGWGGGGWGK....",
    "..KGGKGGKGGK..K.",
    "...KKGGGGKK..KGK",
    "...KGWGGWGK.KGWK",
    "..KGGGGGGGGKKGK.",
    "..KGGGGGGGGGGK..",
    "...KGGGGGGGGK...",
    "..KGGK....KGGK..",
    "..KKK......KKK..",
    "................",
]

# Moon Imp / Shadow Bat (enemy.png, 32x16 RGBA, high contrast magenta + starlight eyes + black outline)
ENEMY_PAL = {
    ".": T,
    "K": K,
    "M": (255, 87, 255, 255),   # $24 bright magenta
    "Y": (232, 233, 144, 255),  # $38 glowing pale gold
}
MOON_IMP_0 = [
    "................",
    ".KK..........KK.",
    "KMMK..KKKK..KMMK",
    "KMMMKMMMMMMKMMMK",
    "KMMMMMMMMMMMMMMK",
    ".KMMKYKMMKYKMMK.",
    "..KMMMMMMMMMMK..",
    "...KMMKYYKMMK...",
    "...KMMMMMMMMK...",
    "....KMMKKMMK....",
    "....KMK..KMK....",
    ".....K....K.....",
    "................",
    "................",
    "................",
    "................",
]
MOON_IMP_1 = [
    "................",
    "................",
    "......KKKK......",
    "....KKMMMMKK....",
    "..KKMMMMMMMMKK..",
    ".KMMKYKMMKYKMMK.",
    "KMMMMMMMMMMMMMMK",
    "KMMMKMKKKKMKMMMK",
    "KMMKMMKYYKMMKMMK",
    ".KK..KMMMMK..KK.",
    ".....KMK.KMK....",
    "......K...K.....",
    "................",
    "................",
    "................",
    "................",
]

# Glowing Star Shard (item.png, 16x16 RGBA -> BG2 palette [$01, $20, $28, $0F])
ITEM_PAL = {
    ".": T,
    "K": K,
    "Y": (189, 199, 0, 255),  # $28 gold
    "W": W,                   # $20 white starlight core
}
STAR_SHARD = [
    ".......KK.......",
    "......KWWK......",
    "......KYYK......",
    ".....KYYYYK.....",
    ".KKKKYYWWYYKKKK.",
    "KYYYYYWWWWYYYYYK",
    ".KYYYYWWWWYYYYK.",
    "..KYYWWWWWYYYK..",
    "...KYYWWWWYYK...",
    "...KYYYYYYYYK...",
    "..KYYYKYYKYYYK..",
    "..KYYK.KK.KYYK..",
    ".KYYK......KYYK.",
    ".KKK........KKK.",
    "................",
    "................",
]

# 9-metatile tiles.png (144x16 RGBA): 1=brightest, 2=mid, 3=darkest after luminance sort
TILE_PAL = {".": T, "1": W, "2": M, "3": K}

# Slot 0 (MT_GRASS, BG0): Moonlit mossy parapet stone
MT_PARAPET = [
    "1111113111111131",
    "1111113111111131",
    "1211112111211121",
    "2222222222222222",
    "3333333333333333",
    "2222222322222223",
    "2122222321222223",
    "2222222322222223",
    "3333333333333333",
    "2223222222232222",
    "2223212222232122",
    "2223222222232222",
    "3333333333333333",
    "2222222322222223",
    "2222222322222223",
    "3333333333333333",
]

# Slot 1 (MT_DIRT, BG0): Carved castle masonry
MT_MASONRY = [
    "2222222322222223",
    "2122222321222223",
    "2222222322222223",
    "3333333333333333",
    "2223222222232222",
    "2223212222232222",
    "2223222222232222",
    "3333333333333333",
    "2222222322222223",
    "2122222321222223",
    "2222222322222223",
    "3333333333333333",
    "2223222222232222",
    "2223222222232122",
    "2223222222232222",
    "3333333333333333",
]

# Slot 2 (MT_BRICK, BG1): Ornate rune brick block
MT_RUNE_BRICK = [
    "3333333333333333",
    "3111111111111113",
    "3122222222222213",
    "3122211111122213",
    "3122122222212213",
    "3121221111221213",
    "3121212222121213",
    "3121212112121213",
    "3121212112121213",
    "3121212222121213",
    "3121221111221213",
    "3122122222212213",
    "3122211111122213",
    "3122222222222213",
    "3133333333333313",
    "3333333333333333",
]

# Slot 3 (MT_PLATFORM, BG1): Timber & iron walkway
MT_WALKWAY = [
    "1111111111111111",
    "1311111313111131",
    "2222222222222222",
    "3333333333333333",
    ".3223......3223.",
    ".3..3......3..3.",
    ".3..3......3..3.",
    ".3333......3333.",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
]

# Slot 4 (MT_SPIKES, BG1): Faceted crystal spikes
MT_CRYSTALS = [
    "................",
    "................",
    "................",
    "................",
    "...3........3...",
    "...3........3...",
    "..313......313..",
    "..313......313..",
    ".31213....31213.",
    ".31223.33.31223.",
    ".31223311331223.",
    "3112233123311223",
    "3122223123312223",
    "3222222222222223",
    "3333333333333333",
    "3333333333333333",
]

# Slot 5 (MT_ITEM, BG2): fully transparent so item.png (Star Shard) stays active
MT_KEEP_ITEM = ["." * 16 for _ in range(16)]

# Slot 6 (MT_EXIT, BG2): Glowing starlight portal banner
MT_PORTAL = [
    "...3333333333...",
    "..322222222223..",
    ".32111111111123.",
    ".32122211222123.",
    ".32122111122123.",
    ".32121111112123.",
    ".32111111111123.",
    ".32121111112123.",
    ".32122111122123.",
    ".32122211222123.",
    ".32111111111123.",
    ".32111111111123.",
    ".32222222222223.",
    ".32211111111223.",
    "3222222222222223",
    "3333333333333333",
]

# Slot 7 (MT_CLOUD, BG3): Crescent moon & wispy night clouds
MT_MOON = [
    "................",
    "......1111......",
    "....11122.......",
    "...1112.........",
    "...112......1...",
    "..1112.....111..",
    "..1112......1...",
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

# Slot 8 (MT_BUSH, BG0): Glowing castle lantern post
MT_LANTERN = [
    "................",
    "................",
    "......3333......",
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


def main() -> None:
    os.makedirs(OUT_DIR, exist_ok=True)
    w, h, px = concat_horiz([WIZARD_CAT_0, WIZARD_CAT_1], PLAYER_PAL)
    write_png(os.path.join(OUT_DIR, "player.png"), w, h, px)

    w, h, px = concat_horiz([MOON_IMP_0, MOON_IMP_1], ENEMY_PAL)
    write_png(os.path.join(OUT_DIR, "enemy.png"), w, h, px)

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
    print(f"Wrote assets to {OUT_DIR}")


if __name__ == "__main__":
    main()

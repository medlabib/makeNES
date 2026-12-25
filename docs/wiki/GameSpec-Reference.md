# GameSpec Reference

A `GameSpec` JSON describes the title, genre, mapper, cast, palettes, and budgets for a **makeNES** ROM build.

## Example

```json
{
  "title": "STARLIGHT PAWS",
  "genre": "platformer",
  "theme": "castle",
  "level_themes": ["castle", "twilight", "cave", "snow", "citadel"],
  "mt_palettes": [0, 0, 0, 1, 1, 1, 2, 2, 3, 2],
  "player": {
    "sprite": "cat",
    "abilities": ["run", "jump", "stomp", "collect"]
  },
  "enemies": ["slime"],
  "collectibles": ["gem"],
  "levels": 5,
  "screens": 4,
  "mapper": "unrom512",
  "mirroring": "vertical",
  "seed": 2026,
  "tile_budget": 256,
  "sprite_budget": 64
}
```

## Field Summary

| Field | Type | Constraints / Values |
|-------|------|----------------------|
| `title` | `string` | 1..=28 chars using built-in font glyphs (`A-Z`, `0-9`, `!`, `-`, `.`, `:`, `'`, space) |
| `genre` | `string` | `"platformer"`, `"top-down"`, `"shmup"` |
| `theme` | `string` | `"grass"`, `"cave"`, `"snow"`, `"night"`, `"space"`, `"castle"`, `"twilight"`, `"citadel"` |
| `level_themes` | `string[]` | Optional per-level theme overrides (used by all 3 engines via `LVL_PAL_LO/HI`) |
| `mt_palettes` | `u8[]` (10..=13) | Optional BG palette bank (`0..=3`) per metatile slot `0..=12` |
| `story_line` | `string` | Optional 1..=28 char font-safe hook shown on title screen |
| `npc_text` | `string` | Optional 1..=28 char font-safe line shown in `top-down` NPC dialog box (`ST_DIALOG`) |
| `ending_text` | `string` | Optional 1..=28 char font-safe epilogue shown on victory screen (`ST_END`) |
| `room_cols` | `u8` | Optional `1..=4` column count for 2D `top-down` room grids (`room_cols × N` rooms) |
| `music` | `MusicSpec` | Optional data-driven 3-song (`main`, `alt`, `boss`) 64-step soundtrack + jingles |
| `player.sprite` | `string` | `"cat"`, `"robot"`, `"frog"`, `"knight"`, `"ship"` (or override via `player.png`) |
| `enemies` | `string[]` | Up to 3 entries from `"slime"`, `"beetle"`, `"ghost"`, `"ufo"` (override via `enemy.png`, `flyer.png`, `boss.png`) |
| `collectibles` | `string[]` | 1 item: `"fish"`, `"coin"`, `"gem"`, `"key"` (also sets BG2 palette; override via `item.png`) |
| `levels` | `u8` | `1..=16` (max `4` on `nrom`, up to `16` on `unrom512`) |
| `screens` | `u8` | `2..=8` screens per generated level |
| `mapper` | `string` | `"nrom"` (iNES 1.0, Mapper 0) or `"unrom512"` (NES 2.0, Mapper 30, CHR-RAM) |
| `mirroring` | `string` | `"vertical"` (required for scrolling genres) or `"horizontal"` (`top-down` allowed) |
| `seed` | `u64` | Deterministic PRNG seed |
| `tile_budget` | `u16` | Max BG CHR tiles (`<= 256`) |
| `sprite_budget` | `u8` | Hardware OAM budget (default `64`) |

# GameSpec Reference

A `GameSpec` JSON sets the title, genre, mapper, cast, palettes, and budgets for a makeNES ROM build.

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
|---|---|---|
| `title` | `string` | 1..=28 chars using built-in 43-glyph font (`A-Z`, `0-9`, `!`, `?`, `,`, `-`, `.`, `:`, `'`, space) |
| `genre` | `string` | `"platformer"`, `"top-down"`, `"shmup"`, `"racing"`, `"fighting"`, `"pseudo3d"`, `"football"`, `"basketball"` |
| `theme` | `string` | `"grass"`, `"cave"`, `"snow"`, `"night"`, `"space"`, `"castle"`, `"twilight"`, `"citadel"` |
| `level_themes` | `string[]` | Optional per-level theme overrides across all engines via `LVL_PAL_LO/HI` |
| `mt_palettes` | `u8[]` (10..=13) | Optional BG palette bank (`0..=3`) per metatile slot `0..=12` |
| `story_line` | `string` | Optional 1..=28 char font-safe hook shown on title screen |
| `npc_text` | `string` | Optional 1..=28 char fallback line shown in `top-down` NPC dialog box (`ST_DIALOG`) |
| `ending_text` | `string` | Optional 1..=28 char fallback epilogue shown on victory screen (`ST_END`) |
| `dialogues` | `DialogueEntry[]` | Optional up to 16 multi-page wrapped (`26x3`) NPC scripts (`room`, `flag_req`, `flag_set`, `text`) |
| `cutscenes` | `CutsceneBeat[]` | Optional, up to 16 opening intro (`after_level: 0`) & between-level `ST_CUTSCENE` beats (`after_level` `0..=16`, `speaker`, `song`, `flag_set`, `text`) |
| `endings` | `EndingVariant[]` | Optional, up to 8 conditional endings (`min_score_thousands`, `flag_req`, `text`) |
| `rules` | `GameRules` | Optional physics, difficulty, pacing, and scoring knobs compiled into `config.inc` (`difficulty`, `lives`, `player_hp`, `win_score_thousands`, `gravity`, `jump_power`, `coyote_frames`, `jump_buffer_frames`, `speed_preset`, `fire_cooldown`, `total_laps`, `top_speed`, `fighter_hp`, `round_seconds`, `ai_skill`, `shot_clock`, `td_points`, `match_points`) |
| `room_cols` | `u8` | Optional `1..=4` column count for 2D `top-down` room grids (`room_cols x N` rooms) |
| `music` | `MusicSpec` | Optional 3-song (`main`, `alt`, `boss`) 64-step soundtrack + jingles |
| `player.sprite` | `string` | `"cat"`, `"robot"`, `"frog"`, `"knight"`, `"ship"`, `"car"`, `"fighter"`, `"footballer"`, `"hooper"` (or override via `player.png`) |
| `enemies` | `string[]` | Up to 3 entries from `"slime"`, `"beetle"`, `"ghost"`, `"ufo"` (override via `enemy.png`, `flyer.png`, `boss.png`) |
| `collectibles` | `string[]` | 1 item: `"fish"`, `"coin"`, `"gem"`, `"key"` (also sets BG2 palette; override via `item.png`) |
| `levels` | `u8` | `1..=16` (max `4` on `nrom`, up to `16` on `unrom512` and `mmc3`) |
| `screens` | `u8` | `2..=8` screens per generated level |
| `mapper` | `string` | `"nrom"` (iNES 1.0, Mapper 0), `"unrom512"` (NES 2.0, Mapper 30, CHR-RAM), or `"mmc3"` (Mapper 4 / TxROM; required by `pseudo3d`) |
| `mirroring` | `string` | `"vertical"` (required for scrolling genres) or `"horizontal"` (allowed for `top-down`, `racing`, and `fighting`) |
| `seed` | `u64` | Deterministic PRNG seed |
| `tile_budget` | `u16` | Max BG CHR tiles (`1..=256`) |
| `sprite_budget` | `u8` | Peak visible OAM entries measured during emulator validation (`1..=64`, default `64`) |

`player.abilities` is descriptive metadata for the agent. Actual moves are determined by the selected genre engine and `rules`. The first `enemies` entry selects basic enemy artwork and the first `collectibles` entry selects item artwork. Level symbols and the genre engine determine enemy behavior and placement.

## Sports match objectives

Set `rules.match_points` to the target for either team. A team wins when its score reaches or exceeds the target. Basketball defaults to 10 and accepts 1 through 97. Football defaults to 14 and accepts 1 through `100 - td_points` (93 with seven-point touchdowns). These bounds keep the last scoring play within two HUD digits. Other genres reject this field.

For a short football game decided by two six-point touchdowns, use `"rules": {"td_points": 6, "match_points": 12}`. The target is a compile-time constant. Existing JSON specs can omit it.

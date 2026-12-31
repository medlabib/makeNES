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

## Machine-readable contracts

Use [GameSpec v1](../game-spec.schema.json), [rules](../rules.schema.json), [mechanics](../mechanics.schema.json), [music](../music.schema.json), [levels](../level.schema.json), and [replays](../replay.schema.json) for editor and agent validation. GameSpec fields omitted in JSON use the compiler's existing defaults. Unknown property names (including nested story, rule and music properties) are errors. The Rust compiler is authoritative for genre/mapper compatibility, the NES font, cross-field constraints, physics, and resource budgets.

Rule fields are accepted only for engines that consume them:

| Rules | Engines |
|---|---|
| difficulty | platformer, top-down, shmup, fighting |
| lives | platformer, top-down, shmup |
| player_hp, gravity, jump_power, coyote_frames, jump_buffer_frames | platformer |
| speed_preset | top-down, shmup |
| fire_cooldown | shmup |
| total_laps | racing, pseudo3d |
| top_speed | racing |
| fighter_hp, round_seconds, ai_skill | fighting |
| shot_clock | basketball |
| td_points | football |
| match_points | football, basketball |
| win_score_thousands | all |

For example, `rules.jump_power` on a racing spec is now an error, not a no-op. Informational fields (such as `player.abilities`) are not generic scripting. The build reports compiled level widths/count and advisory notes when authored levels override the requested count, or when some hints are unused. Existing valid specs retain their ROM output.

## Field Summary

| Field | Type | Constraints / Values |
|---|---|---|
| `title` | `string` | 1..=28 chars using built-in 43-glyph font (`A-Z`, `0-9`, `!`, `?`, `,`, `-`, `.`, `:`, `'`, space) |
| `genre` | `string` | `"platformer"`, `"top-down"`, `"shmup"`, `"racing"`, `"fighting"`, `"pseudo3d"`, `"football"`, `"basketball"` |
| `theme` | `string` | `"grass"`, `"cave"`, `"snow"`, `"night"`, `"space"`, `"castle"`, `"twilight"`, `"citadel"` |
| `level_themes` | `string[]` | Optional per-level theme overrides across all engines via `LVL_PAL_LO/HI` |
| `stage_overrides` | `StageOverride[]` (0..=16) | Optional [stage-level creative direction](#stage-level-creative-direction): palette, song, enemy behavior, pickup goals and projectile pacing |
| `mt_palettes` | `u8[]` (10..=13) | Optional BG palette bank (`0..=3`) per metatile slot `0..=12` |
| `story_line` | `string` | Optional 1..=28 char font-safe hook shown on title screen |
| `npc_text` | `string` | Optional 1..=28 char fallback line shown in `top-down` NPC dialog box (`ST_DIALOG`) |
| `ending_text` | `string` | Optional 1..=28 char fallback epilogue shown on victory screen (`ST_END`) |
| `dialogues` | `DialogueEntry[]` | Optional up to 16 multi-page wrapped (`26x3`) NPC scripts (`room`, `flag_req`, `flag_set`, `text`) |
| `cutscenes` | `CutsceneBeat[]` | Optional, up to 16 opening intro (`after_level: 0`) & between-level `ST_CUTSCENE` beats (`after_level` `0..=16`, `speaker`, `song`, `flag_req`, `flag_set`, `text`) |
| `endings` | `EndingVariant[]` | Optional, up to 8 conditional endings (`min_score_thousands`, `flag_req`, `text`) |
| `rules` | `GameRules` | Optional physics, difficulty, pacing, and scoring knobs compiled into `config.inc` (`difficulty`, `lives`, `player_hp`, `win_score_thousands`, `gravity`, `jump_power`, `coyote_frames`, `jump_buffer_frames`, `speed_preset`, `fire_cooldown`, `total_laps`, `top_speed`, `fighter_hp`, `round_seconds`, `ai_skill`, `shot_clock`, `td_points`, `match_points`) |
| `mechanics` | `Mechanics` | Optional [native mechanics](#native-mechanics) selected per genre. See the [JSON Schema](../mechanics.schema.json). |
| `room_cols` | `u8` | Optional `1..=4` column count for 2D `top-down` room grids (`room_cols x N` rooms) |
| `music` | `MusicSpec` | Optional three-song (`main`, `alt`, `boss`) soundtrack with 8-, 16-, 32- or 64-step channel patterns + jingles |
| `player.sprite` | `string` | `"cat"`, `"robot"`, `"frog"`, `"knight"`, `"ship"`, `"car"`, `"fighter"`, `"footballer"`, `"hooper"` (or override via `player.png`) |
| `enemies` | `string[]` | Up to 3 entries from `"slime"`, `"beetle"`, `"ghost"`, `"ufo"` (override via `enemy.png`, `flyer.png`, `boss.png`) |
| `collectibles` | `string[]` | At least one entry; the first selects art: `"fish"`, `"coin"`, `"gem"`, `"key"` (also sets BG2 palette; override via `item.png`) |
| `levels` | `u8` | `1..=16` (max `4` on `nrom`, up to `16` on `uxrom`, `unrom512` and `mmc3`) |
| `screens` | `u8` | `2..=8` screens per generated level |
| `mapper` | `string` | `"nrom"` (iNES 1.0, Mapper 0), `"uxrom"` (iNES 1.0, Mapper 2, 128 KiB PRG, 8 KiB CHR-RAM), `"unrom512"` (NES 2.0, Mapper 30, CHR-RAM), or `"mmc3"` (Mapper 4 / TxROM; required by `pseudo3d`) |
| `mirroring` | `string` | `"vertical"` (required for scrolling genres) or `"horizontal"` (allowed for `top-down`, `racing`, and `fighting`) |
| `seed` | `u64` | Deterministic PRNG seed |
| `tile_budget` | `u16` | Max BG CHR tiles (`1..=256`) |
| `sprite_budget` | `u8` | Peak visible OAM entries measured during emulator validation (`1..=64`, default `64`) |

`player.abilities` is descriptive metadata for the agent. The selected engine, `rules` and `mechanics` determine the actual moves. The first `enemies` entry selects basic enemy artwork and the first `collectibles` entry selects item artwork. Level symbols place enemies. An optional behavior changes ordinary `E` spawns.

## Stage-level creative direction

Use the optional ordered `stage_overrides` array to make stages feel distinct without changing the engine, art slots or mapper. Index 0 is the first stage; `{}` inherits everything. Omitted trailing entries inherit too. The array must fit the actual compiled campaign (including authored level files), and has at most 16 entries. Audit without a level file uses `GameSpec.levels`.

```json
{
  "stage_overrides": [
    {},
    {
      "palette": {
        "backdrop": 15,
        "bg": [[9,25,41], [6,22,38], [8,24,40], [1,17,33]],
        "sprites": [[16,32,48], [6,22,38], [48,22,15], [2,18,34]]
      },
      "song": "alt",
      "enemy_behavior": "flyer",
      "collect_goal": 3
    }
  ]
}
```

- **Palette:** each of the four background and four sprite banks has exactly three NES color indices (decimal 0–63 except 13 / `$0D`). The shared backdrop fills the mirrored universal-color slots. Bank order is BG0–BG3 and SPR0–SPR3. This replaces the selected stage's theme and PNG-derived palette colors, not the CHR pixels or metatile attributes. Maintain the intended color-index roles, including HUD, title and ending artwork. The first stage's palette is also used at boot.
- **Song:** select `main`, `alt`, or `boss` from the embedded or default MusicSpec. If omitted, the genre's original stage song selection is unchanged. Automatic boss encounters override this cue; top-down room changes return to the stage cue outside the boss room. The optional lookup table adds one ROM byte per compiled stage and no RAM or NMI work.
- **Enemy behavior:** replace the global ordinary `E` spawn behavior for that stage. Platformer: `flyer` or `jumper`; top-down: `wisp` or `guard`; shmup: `diver` or `cruiser`. Other genres reject this field. Explicit `F`, `J`, `G`, `M` tags retain their native meaning where supported. Leave the global behavior unset to keep ordinary E spawns on stages with no override. No new entity slots are allocated. Lint with the same spec as build.

The music compiler also accepts independent 8-, 16-, 32- and 64-step `lead`, `harm`, `bass` and `drum` arrays. It repeats shorter patterns up to exactly 64 steps; the tempo, note and drum token rules and native APU driver are unchanged. This is source-level reuse, not an increase in song memory or a new music format. See the [music schema](../music.schema.json).

For platformers and top-down games, `collect_goal: 1..99` locks that stage's X exit until the player collects the specified number of ordinary map pickups. Stages without a quota use their original exit behavior and do not display the quota HUD. Each quota stage requires enough pickups, an X exit and no boss. A separate final boss stage can use the campaign-wide `defeat_boss` objective. Stage quotas cannot be combined with the campaign-wide collection objective or an early score win. They use one extra zero-page byte and a byte per compiled stage, allocated only when any quota is authored.

For shmups, `enemy_fire_interval: 24..180` selects the repeat-fire cooldown of non-boss enemies for that stage, measured in gameplay updates. The first shot retains its initial 40-tick delay. Cruisers retain their two-projectile pattern, other enemies retain their single shot, and bosses retain their independent attack phases. When omitted, the ordinary 90-tick and cruiser 70-tick defaults remain. A campaign can move from longer cooldowns to tighter encounters without allocating extra RAM.

Cutscenes after a completed stage may have a `flag_req` (0–63). At each stage boundary the engine plays the first matching variant in the authored order; put conditional variants before the unconditional fallback. If none matches, normal stage progression continues. The same boundary cannot trigger a chain of scenes. Opening scenes cannot require flags because a new game clears them. Story lint checks impossible earlier requirements and shadowed variants; it remains a conservative analysis, so verify each intended branch in a controller replay.

## Native mechanics

Add a top-level `mechanics` object to a GameSpec. Every member is optional. Omit it or use `{}` to keep the engine defaults. The compiler accepts a fixed set of choices, emits ca65 constants and spawn data, and rejects unknown mechanics and incompatible genre combinations. No script interpreter or network service runs during a build.

Try [Sky Steps](../../examples/sky-steps.json) with [its level](../../examples/sky-steps.txt). Walk right past the locked exit, pick up both coins and enter the second exit. Press A a second time while airborne to reach the upper platforms.

```sh
cargo run -q -- level --spec examples/sky-steps.json --lint examples/sky-steps.txt
cargo run -q -- build --spec examples/sky-steps.json --levels examples/sky-steps.txt -o sky.nes
```

| Genre | `ability` | `enemy_behavior` | `interaction` | `objective` |
|---|---|---|---|---|
| platformer | `"air_jump"` | `"flyer"`, `"jumper"` | `"heal_on_pickup"` | `{"collect":2}`, `"defeat_boss"` |
| top-down | `"wide_slash"`, `"vehicle"` | `"wisp"`, `"guard"` | `"heal_on_pickup"` | `{"collect":2}`, `"defeat_boss"` |
| shmup | `"start_shield"` | `"diver"`, `"cruiser"` | `"drop_on_kill"` | `"defeat_boss"` |
| racing | — | — | `{"boost_frames":50}` | — |
| pseudo3d | — | — | `"traffic_stop"` | — |
| football | — | — | `{"tackle_radius":8}` | — |
| basketball | — | — | `{"contest_radius":24}` | — |
| fighting | — | — | — | `{"round_wins":3}` |

- `air_jump` grants one extra jump per landing on a fresh A press. The platformer linter estimates reach with the extra jump. `wide_slash` expands the hit test around the slash from 18 to 26 pixels on each axis. `vehicle` spawns a parked getaway car (drawn from frame 3 of `player.png` at `$9C`) in `top-down`: press B near the car to enter (faster speed, ram non-boss enemies) and B again to exit on foot, leaving the car parked in that room. `start_shield` grants one shield at stage start.
- Behavior choices map ordinary `E` spawns to the engine's flying or heavy enemy. Explicit `F`, `J`, `G` and `M` keep their original behavior.
- An ordinary `o` pickup restores one HP up to initial HP in platformers or one life up to five (or initial lives when higher) in dungeons. `drop_on_kill` requests a power-up on every kill if the single drop slot is free.
- Boost duration accepts 1–90 ticks. Traffic collisions set road speed to zero. Tackle and shot contest distances use inclusive pixels on both axes, 4–20 for tackles and 4–32 for contests. Fighting matches end at 1–3 round wins.
- `collect` requires 1–99 ordinary pickups per stage attempt. The HUD shows the remaining count as C and two digits. Exits unlock at zero. The compiler requires an `X` and enough pickups on each map. It rejects bosses, whose deaths would bypass the quota. Check playability with a replay since the count alone cannot prove reachability.
- `defeat_boss` requires a final-stage `G`. Final platformer and dungeon exits stay locked until the boss dies and clears the stage. Shooters already hold the camera for a boss. Explicit objectives conflict with `rules.win_score_thousands`.

For platformer games, optional `drop_through: true` lets players press Down+A on a one-way platform to descend to the route below. Solid ground and moving platforms retain their existing collision; the ordinary jump remains available. This uses the existing one-way crossing rule without extra RAM.

For top-down games, optional `solid_chasers: true` gives chasing wisps and guardians the same solid wall, door and chest collision classes as the player. They can continue moving along a free axis when the other axis is blocked. This is local pursuit without a pathfinding queue, and does not change projectile behavior. Omit it or set false to retain the existing ghost-like movement.

Platformer, top-down and shmup also support the following fields inside `mechanics`.

```json
{
  "animation": {"player_ticks": 4, "enemy_ticks": 8},
  "boss_phases": [{"hp": 6, "attack_ticks": 48}, {"hp": 3, "attack_ticks": 16}]
}
```

Both animation values are required together. Each selects a frame-counter bit (2, 4, 8, 16 or 32 ticks per pose) for existing two-frame sprites. Movement and invulnerability timing are independent.

Use up to three phases in strictly descending HP order. The first sets initial HP (1–6, or 1–8 for shmup) and the first attack delay. Every reload uses the phase for current HP. In the example, the next cooldown is 16 ticks at 3 HP or below. Delays accept 12–120 boss updates. Dungeon enemies update on alternate gameplay frames in the current room. Phases require a boss somewhere in the campaign. With phases or a boss objective, each stage can have at most one boss. A platformer boss takes the last non-platform entity slot if all six are occupied.

CLI and MCP builds with mechanics report `mechanics_usage`. The additional zero-page cost is one byte each for air jump and collection. Collection uses three HUD sprites. The cooldown table takes one ROM byte per initial HP, up to eight. `linked_segment_bytes` reports whole linked segment sizes from ld65, including the generated engine code. Use the linker and emulator checks for final fit, lag and sprites per scanline. The [schema](../mechanics.schema.json) describes the object shape and numeric limits. The compiler also validates genre, rules, phase order and level contents.

## Sports match objectives

Set `rules.match_points` to the target for either team. A team wins when its score reaches or exceeds the target. Basketball defaults to 10 and accepts 1 through 97. Football defaults to 14 and accepts 1 through `100 - td_points` (93 with seven-point touchdowns). These bounds keep the last scoring play within two HUD digits. Other genres reject this field.

For a short football game decided by two six-point touchdowns, use `"rules": {"td_points": 6, "match_points": 12}`. The target is a compile-time constant. Existing JSON specs can omit it.

### UxROM cartridge choice

Select `mapper: "uxrom"` or pass `--mapper uxrom` for an explicit classic UNROM-style board target. It holds up to 16 stages with fixed 128 KiB PRG, 8 KiB CHR-RAM and header-selected mirroring. It supports seven genres including sports (without MMC3-only DMC samples, CHR swaps or battery saves). Pseudo3d still requires MMC3. The planner recognizes `uxrom`, `mapper2` and `mapper 2`; existing automatic mapper selection is unchanged.


### Single-hero turn-based encounter engine (P20)

Select `genre: "jrpg"` explicitly. It uses the top-down 16-column room
format, but compiles a distinct encounter runtime: D-pad exploration,
contact to enter a battle, A attack, B tonic, Select guard. Defeating foes
earns experience and tonics. Clear the enemies and reach X to advance.
Experience increases attack strength after three wins in the current session.
Real-time abilities, `defeat_boss` objectives and `boss_phases` are rejected;
use the room exit and the clear-foes rule instead. This is a single-hero,
not party-based, RPG. The in-development [Moonwell example](../../examples/moonwell/)
has a controller-only acceptance replay.

### Single-unit grid tactics (P21)

Select `genre: "tactics"`. Each stage is a 16-column, 15-row grid.
Tap the D-pad to advance a tile, A to attack an adjacent foe, B to defend
and charge the next strike. Enemy actions happen only after player actions.
The exit remains sealed until the foes are defeated. `room_cols`, when set,
must be 1. `screens` does not widen a tactical map, and speed presets and
real-time combat mechanics are rejected. See the in-development
[Iron Causeway example](../../examples/iron_causeway/).

### Overhead run-and-gun (P22)

Select `genre: "run-and-gun"`. Select on the title enables simultaneous
two-controller play. Each player uses the D-pad, A to fire, B to switch
between rifle and short-range cannon. The first player leads room transitions;
the second regroups in the same room, with independent input, shots and health.
Defeat foes before reaching X. Real-time slash/vehicle abilities and the
`defeat_boss` objective are not supported because the engine uses its own
projectile combat and clear-foes rule. See [Signal Patrol](../../examples/signal_patrol/).

### Side-view scrolling brawler (P23)

Select `genre: "brawler"`. A jumps, B executes short-range melee attacks,
Down guards contact while grounded. The third timely swing delivers extra
damage. The platform geometry and scrolling renderer are shared, but
stomps and ranged B attacks are disabled. Clear all foes before reaching X.
The stage must have a continuous solid bottom floor and at most six total
entities, and it cannot use `drop_through` or `defeat_boss`.
See [Brass Ward](../../examples/brass_ward/).

### Encounter and melee balance controls

`rules.enemy_hp` (1–6) overrides ordinary enemy HP in the JRPG, tactics,
run-and-gun and brawler engines. Without it, difficulty changes ordinary HP:
JRPG/tactics use 1/2/3 on easy/normal/hard; run-and-gun/brawler use 1/1/2.
Explicit guards and bosses retain their native HP. `rules.starting_tonics`
(0–9, default 2) controls the JRPG's opening and continue stock.
Other genres reject these fields. The starter room generator progressively
adds encounters by stage for JRPG and run-and-gun. Authored maps remain
the preferred way to create individual campaigns.

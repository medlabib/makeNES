# Level Format

Supply levels as ASCII `.txt` files (separate multiple levels with a line containing `---`) or JSON `.json` files (single object or array).

- Height: up to `15` rows of 16x16 metatiles (`15 x 16 = 240` px NTSC height).
- Width: `16..=128` columns (`32..=128` for `shmup`, `football`, and `basketball`).
- Entities: max `64` spawns per level; comment lines starting with `;` are ignored in `.txt` files.
- `pseudo3d`: generates road curves procedurally; `parse_for_genre` accepts the `racing` legend if a level file is supplied.

## Shared format checks

The [level v1 schema](../level.schema.json) describes JSON objects or arrays. The compiler checks the actual row/column dimensions. ASCII permits a single explicit player start; platformer, top-down and racing/pseudo3d need an exit (or racing finish) in both formats. Top-down maps must contain whole 16-column rooms. Short ASCII stages are padded to the genre minimum; JSON must supply at least that minimum itself. JSON coordinates refer to the final 15-row padded map, not the unpadded input.

Top-down reachability counts each key once and each opened door costs one key. The search considers alternate door choices and configured north/south room links. It is bounded to 64 modeled doors and 1024 distinct opened-door sets. An exit not established within the bound yields `reachability_unknown`; `unreachable_exit` is reserved for an exhausted static search. Chests can be opened without a key. This analysis does not model combat, exact controller inputs, or frame timing, and is not a substitute for a replay.

## ASCII Legends

| Char | `platformer` | `top-down` | `shmup` | `racing` | `fighting` |
|---|---|---|---|---|---|
| `.` / space | Empty | Floor | Deep space | Asphalt road | Open air |
| `P` | Player start (required) | Player start (required) | Player start (optional) | P1 car start | P1 fighter start |
| `X` | Exit portal (required) | Exit stairs (required) | Optional | Finish / start line (same as `F`) | — |
| `E` | Ground walker enemy | Enemy spawn | Enemy wave spawn | P2 / CPU rival car | P2 / CPU opponent |
| `F` | Flying enemy (Moon Bat) | Chaser wisp | Dive-bomber enemy | Finish / start line | — |
| `J` | Jumper enemy (2 HP) | Armored guard (3 HP) | Heavy cruiser (3 HP, drop) | — | — |
| `G` | Stage boss (6 HP) | Dungeon Guardian Boss (6 HP) | Void Dreadnought Boss (8 HP) | — | — |
| `M` | Moving platform | — | — | — | — |
| `?` / `U` | Question / used block | — | — | — | — |
| `C` | Checkpoint flag | Treasure chest (solid) | — | Track curb | — |
| `#` | Ground (top row becomes grass/parapet) | Solid wall | — | Grass (slow off-road) | Arena floor |
| `W` | — | — | — | Solid track wall | — |
| `>` | — | — | — | Speed boost pad | — |
| `O` | — | — | — | Oil slick (spin/slow) | — |
| `B` | Brick block (breakable) | — | — | — | Arena pillar / brick |
| `=` | One-way platform | — | — | — | Arena trim / platform |
| `^` | Spikes hazard | — | — | — | — |
| `o` | Collectible item | Collectible item | — | — | — |
| `c` | Sky/cloud/moon decor | — | — | — | — |
| `b` | Ground decor/lantern | Floor decor | — | — | — |
| `~` | — | Water barrier | — | — | — |
| `D` | — | Locked door | — | — | — |
| `T` | — | Tree/pillar obstacle | — | — | — |
| `N` | — | NPC (opens `ST_DIALOG`) | — | — | — |
| `K` | — | Key | — | — | — |
| `*` / `+` | — | — | Star layer 1 / 2 | — | — |
| `n` | — | — | Nebula metatile | — | — |
| `A` | — | — | Asteroid (collidable and destructible) | — | — |

### Sports Legends (`football` & `basketball`, 32x15)

Omit `P` and `E` on sports grids so empty field/court tiles stay textured turf/hardwood (engines spawn 5v5 and 3v3 actors directly and default `start` to `(8, 7)` / `(6, 8)`).

| Char | `football` | `basketball` |
|---|---|---|
| `.` / space | Turf | Hardwood court |
| `|` | Yard line | Half-court / 3pt line |
| `-` | Hash mark | — |
| `Z` / `X` | Endzone (marks exit) | `X` = Hoop (marks exit) |
| `G` | Goalpost | — |
| `M` | Midfield crest | — |
| `W` | Sideline wall | Wall / baseline trim |
| `#` | Sideline wall | Crowd bleachers |
| `K` | — | Painted key |
| `H` | — | Hoop (marks exit) |


## JSON Format

A minimal platformer map with one enemy and an exit. The two supplied rows become rows 13 and 14 of the padded map.

```json
{
  "width": 16,
  "height": 2,
  "grid": [
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]
  ],
  "entities": [
    { "col": 8, "row": 13, "kind": 0 }
  ],
  "start": { "col": 1, "row": 13 }
}
```

- Metatile IDs `0..=12` are valid (slots `10..=12` map to `?`/`U`/`C` in `platformer` and chest/alt floor/switch in `top-down`).
- `kind: 0` = basic (`E`, `0x00`), `kind: 1` = flyer/wisp/dive-bomber (`F`, `0x80`), `kind: 2` = jumper/armored/cruiser (`J`, `0x40`), `kind: 3` = boss (`G`, `0x20`), `kind: 4` = moving platform (`M`, `0x60`). Values outside `0..=4`, `start.kind != 0`, `entity.col >= width`, and `entity.row >= 15` return an error.

A `shmup` stage can have four enemies on screen at a time. Space waves so ordinary enemies have a free slot when their column scrolls in. If all four slots are occupied, the engine skips ordinary spawns. At a boss (`G`), scrolling pauses and combat continues until a slot opens.

## Static Level Linter (`level_lint`)

The compiler lints each stage during builds; `--validate` includes lint results in the validation report. For platformers, the linter searches possible jumps:

- `spawn_pit`: player starts over a pit or with an open pit immediately left of col `0..=2`
- `edge_exit`: exit sits on the final column without a courtyard margin
- `enemy_over_pit`: ground walker spawns with no solid/platform support below (flyers, jumpers, bosses, and moving platforms exempt)
- `floating_decor`: `b` decor tile floats with no support below
- `unreachable_exit`: no valid jump path from `P` to `X`
- `unreachable_platform`: one-way platform run cannot be reached from `P`

For top-down games, the linter models keys, doors and room connections. It blocks horizontal wraps across room-grid rows and links open north/south doorways:

- `entity_limit` flags the ninth enemy in a stage. All rooms share eight persistent enemy slots, including bosses. Builds reject excess enemies even without `--validate`.
- `spawn_blocked`: player starts on a solid wall, water, tree, NPC, chest, or locked door
- `unreachable_exit`: no walkable path from `P` to `X` (doors unlock only if a `K` key is reachable first)

Other genre checks (also available through `makenes level --lint`):

- `racing` / `pseudo3d`: `spawn_on_wall`, `missing_finish` (`F`/`X`); procedural `generate_racing` rotates across 4 circuit templates (`(seed + idx) % 4`)
- `fighting`: `missing_floor` (solid tiles on row `13` or `14`)
- `shmup`: `narrow_stage` (width `< 32` columns)
- `football`: `missing_endzone` (`Z`/`X`)
- `basketball`: `missing_hoop` (`H`/`X`)

Use `makenes level --genre <G> --levels <N> --format txt|json` to generate paced campaign stages (`?` blocks, `C` checkpoints, chests, flyers, heavy enemies, and final bosses) or `--lint <file>` to check existing files.

## Platformer jump checks

Use `makenes level --spec game.json --lint levels.txt` to check a level with the same rules, mechanics and stage enemy overrides used by the build. The equivalent MCP call takes the GameSpec as the `spec` object and a workspace-relative `lint` path. Without a spec, the level tool uses the default rules.

The linter integrates held-jump velocity in 8.8 fixed point, applies the four-pixel fall-speed cap and estimates how far a sprinting player can travel before landing at each height. A clear result still needs a controller replay. The estimate assumes a running start and approximates moving platforms, clearances and timing.



## Generated adventure pacing

Platformer generators cap the per-segment pit probability at 45% and from stage 7 onward limit pit columns to one third of the variable interior. The starting and ending flats remain intact and gaps remain at most three tiles wide. Later stages have more usable ground for exploration, combat and recovery. Generated top-down rooms rotate between three layouts with different pool, tree and pickup positions while preserving the doorway corridor and enemy spawn locations. Both generators are deterministic for a given seed and stage index. Authored levels are unchanged.

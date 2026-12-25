# Level Format

Levels can be supplied as **ASCII `.txt`** files (multiple levels separated by a line containing `---`) or **JSON `.json`** files (single object or array).

- **Height:** up to `15` rows of 16×16 metatiles (`15 × 16 = 240` px NTSC height).
- **Width:** `16..=128` columns (`32..=128` for `shmup`).
- **Entities:** max `64` spawns per level; comment lines starting with `;` are ignored in `.txt` files.

## ASCII Legends

| Char | `platformer` | `top-down` | `shmup` |
|------|--------------|------------|---------|
| `.` / space | Empty | Floor | Deep space |
| `P` | Player start (required) | Player start (required) | Player start (optional) |
| `X` | Exit portal (required) | Exit stairs (required) | Optional |
| `E` | Ground walker enemy | Enemy spawn | Enemy wave spawn |
| `F` | Flying enemy (Moon Bat) | — | — |
| `#` | Ground (top row becomes grass/parapet) | Solid wall | — |
| `B` | Brick block | — | — |
| `=` | One-way platform | — | — |
| `^` | Spikes hazard | — | — |
| `o` | Collectible item | Collectible item | — |
| `c` | Sky/cloud/moon decor | — | — |
| `b` | Ground decor/lantern | Floor decor | — |
| `~` | — | Water barrier | — |
| `D` | — | Locked door | — |
| `T` | — | Tree obstacle | — |
| `N` | — | NPC | — |
| `K` | — | Key | — |
| `*` / `+` | — | — | Star layer 1 / 2 |
| `n` | — | — | Nebula metatile |
| `A` | — | — | Asteroid metatile |

## JSON Format

```json
{
  "width": 32,
  "height": 15,
  "grid": [[0, 0, "..."]],
  "entities": [
    { "col": 10, "row": 11, "kind": 0 },
    { "col": 18, "row": 7, "kind": 1 }
  ],
  "start": { "col": 2, "row": 11 }
}
```

- `kind: 0` = ground walker (`E`), `kind: 1` = flying enemy (`F`, sets bit `0x80`). Values outside `0..=1`, `start.kind != 0`, `entity.col >= width`, and `entity.row >= 15` are rejected with an error.

## Static Level Linter (`level_lint`)

When building a `platformer` with `--validate`, **makeNES** checks every level using jump-envelope BFS physics:

- `spawn_pit` — player starts over a pit or with an open pit immediately left of col `0..=2`
- `edge_exit` — exit sits on the final column without a courtyard margin
- `enemy_over_pit` — ground walker spawns with no solid/platform support below (flyers exempt)
- `floating_decor` — `b` decor tile floats with no support below
- `unreachable_exit` — no valid jump path from `P` to `X`
- `unreachable_platform` — one-way platform run cannot be reached from `P`

When building a `top-down` level with `--validate`, **makeNES** checks key/door reachability and softlocks:

- `spawn_blocked` — player starts on a solid wall, water, tree, NPC, or locked door
- `unreachable_exit` — no walkable path from `P` to `X` (doors unlock only if a `K` key is reachable first)

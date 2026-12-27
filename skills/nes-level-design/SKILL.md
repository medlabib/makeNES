---
name: nes-level-design
description: Design readable, fair NES levels for all 8 makeNES genres using ASCII/JSON formats, campaign generation, jump-envelope math, softlock avoidance, and static level_lint.
---

# NES Level Design and Pacing

Use this skill when generating, editing, reviewing, or linting levels in `levels.txt` or `.json` across all 8 genres. For arcade rules and controls, see `skills/nes-arcade-genres/SKILL.md`.

## 1. Generating and Linting with `makenes level`

Generate paced multi-stage campaigns (`?` reward blocks, `C` checkpoints, chests, flyers, heavy enemies, and final bosses) in ASCII or JSON:

```bash
makenes level --genre platformer --levels 3 --screens 4 --seed 42 --format txt -o levels.txt
makenes level --genre top-down --levels 2 --screens 4 --format json -o levels.json
makenes level --genre racing --levels 4 --lint levels.txt
```

`lint_levels_for_genre` runs automatically during `makenes build --validate` and `makenes level --lint` for all 8 genres.

## 2. Visual Layering and Readability

The `platformer`, `top-down`, and `shmup` engines fill empty metatile cells (`0`) with 16 low-contrast backdrop tiles (`$E0..=$EF`) on attribute bank `BG3`:
- Platformer: starry sky, clouds, mountain peaks, castle battlements and lit windows, and hills across rows `0..=11`. Rows `12..=14` stay open sky so pits read as drops.
- Top-down: stone flagstones with cracks and pebbles in muted `BG3` shading so walls (`BG1`), collectibles/keys/doors (`BG2`), and actors (`SPR0/1`) stand out.
- Shmup: framing girders (rows `0` and `14`), nebula bands, multi-depth stars, and a ringed gas giant.

Keep `"mt_palettes"[0] = 3` in custom `spec.json` files so backdrop tiles use the muted `BG3` sky palette instead of bright terrain colors.

## 3. Platformer Rules (`level_lint` Checked)

- Jump envelope: max safe vertical rise is `3` metatiles (`48 px`); max horizontal gap is `3` tiles going up `2-3` rows, `4` tiles flat or up `1`, and `5-6` tiles dropping down.
- Pit fairness: never place a pit directly under `P` or immediately left of `col 0..=2`. Keep exit `X` at least `1-2` columns from the final wall.
- Campaign pacing: `generate_campaign_level` upgrades an overhead brick to a `?` reward block, places a mid-stage checkpoint (`C`) on supported ground (`cols >= 48`), adds flyers (`F`), and spawns a boss (`G`) near the end of the final stage.
- Enemy placement: ground walkers (`E`) need solid or platform support below (they reverse at ledges and walls). Place flyers (`F`) in mid-air bands (`row 5..=10`) with headroom to stomp or duck under.
- Sightlines and reward arcs: trace jump arcs over pits with collectibles (`o`) and mark optional bonus ledges (`=`). Only place `b` ground decor over solid support.
- Stage enemy defaults: `stage_overrides[i].enemy_behavior` changes ordinary `E` spawns only; explicit enemy and boss tags keep their behavior. Lint with `makenes level --spec spec.json --lint levels.txt` to check the same resolved spawns as build.
- Biome progression: pair growing level widths (`64 -> 80 -> 96` cols) with `level_themes` (`castle`, `twilight`, `cave`, `snow`, `citadel`).

## 4. Top-Down Dungeon Rules (`lint_topdown_with_rooms` Checked)

- Each room is `16` columns x `15` rows (`256x240` px); connect rooms through aligned doorway gaps (usually `row 7` horizontally or matched columns vertically when `room_cols > 1`).
- No key-behind-door softlocks: every locked door (`D`) blocking the exit (`X`) needs a reachable key (`K`) first.
- Put an NPC (`N`) or clear landmark in Room 0 to orient players, and keep corridors at least `3` tiles wide so combat feels fair.
- Campaign generation adds a chest (`C`) in Room 0, chaser wisps (`F`), guards (`J`), and a final-stage boss (`G`).

## 5. Shmup, Racing, Fighting, and Sports Rules

- `shmup`: width must be `32..=128` columns (`narrow_stage` check). Alternate calm beats with staggered formations (`E`, `F`, `J`, `G`).
- `racing` / `pseudo3d`: `generate_racing` rotates across 4 distinct infield circuit templates (`(seed + idx) % 4`) while keeping waypoint lanes clear. Linter checks `spawn_on_wall` and `missing_finish` (`F`/`X`).
- `fighting`: linter checks `missing_floor` (solid tiles on row `13` or `14`).
- `football`: linter checks `missing_endzone` (`Z`/`X`).
- `basketball`: linter checks `missing_hoop` (`H`/`X`).
- Run `makenes build ... --validate` so reachability, CRT checks, scanline sprite limits (`<= 8`), and black-box visual checks pass.


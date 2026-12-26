---
name: nes-level-design
description: Design readable, fair NES levels for makeNES (platformer, top-down, shmup) using ASCII/JSON formats, jump-envelope math, softlock avoidance, and static level_lint.
---

# NES Level Design and Pacing

Use this skill when designing, reviewing, or balancing levels in `levels.txt` or `.json` for `platformer`, `top-down`, and `shmup`. For `racing`, `fighting`, `football`, and `basketball` legends (`pseudo3d` roads are procedural), see `docs/wiki/Level-Format.md` and `skills/nes-arcade-genres/SKILL.md`.

## 1. Visual Layering and Readability

The `platformer`, `top-down`, and `shmup` engines fill empty metatile cells (`0`) with 16 low-contrast backdrop tiles (`$E0..=$EF`) on attribute bank `BG3`:
- Platformer: starry sky, clouds, mountain peaks, castle battlements and lit windows, and hills across rows `0..=11`. Rows `12..=14` stay open sky so pits read as drops.
- Top-down: stone flagstones with cracks and pebbles in muted `BG3` shading so walls (`BG1`), collectibles/keys/doors (`BG2`), and actors (`SPR0/1`) stand out.
- Shmup: framing girders (rows `0` and `14`), nebula bands, multi-depth stars, and a ringed gas giant.

Keep `"mt_palettes"[0] = 3` in custom `spec.json` files so backdrop tiles use the muted `BG3` sky palette instead of bright terrain colors.

## 2. Platformer Rules (`level_lint` Checked)

- Jump envelope: max safe vertical rise is `3` metatiles (`48 px`); max horizontal gap is `3` tiles going up `2-3` rows, `4` tiles flat or up `1`, and `5-6` tiles dropping down.
- Pit fairness: never place a pit directly under `P` or immediately left of `col 0..=2`. Keep exit `X` at least `1-2` columns from the final wall.
- Enemy placement: ground walkers (`E`) need solid or platform support below (they reverse at ledges and walls). Place flyers (`F`) in mid-air bands (`row 5..=10`) with headroom to stomp or duck under.
- Sightlines and reward arcs: trace jump arcs over pits with collectibles (`o`) and mark optional bonus ledges (`=`). Only place `b` ground decor over solid support.
- Biome progression: pair growing level widths (`64 -> 80 -> 96` cols) with `level_themes` (`castle`, `twilight`, `cave`, `snow`, `citadel`).

## 3. Top-Down Dungeon Rules (`lint_topdown_with_rooms` Checked)

- Each room is `16` columns x `15` rows (`256x240` px); connect rooms through aligned doorway gaps (usually `row 7` horizontally or matched columns vertically when `room_cols > 1`).
- No key-behind-door softlocks: every locked door (`D`) blocking the exit (`X`) needs a reachable key (`K`) first.
- Put an NPC (`N`) or clear landmark in Room 0 to orient players, and keep corridors at least `3` tiles wide so combat feels fair.

## 4. Shmup Wave Pacing

- Width must be `32..=128` columns (`2..=8` screens). Use stars (`*`, `+`), nebulae (`n`), and asteroid clusters (`A`) for speed reference.
- Alternate calm beats with staggered enemy formations (`E`, `F`, `J`, `G`), ramping density across Stages 1, 2, and 3 without creating undodgeable walls.
- Run `nes-forge build ... --validate` so reachability, CRT checks, scanline sprite limits (`<= 8`), and black-box visual checks pass.

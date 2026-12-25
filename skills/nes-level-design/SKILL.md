---
name: nes-level-design
description: Design readable, fair, richly layered NES levels for makeNES (platformer, top-down, shmup) using ASCII/JSON formats, jump-envelope math, softlock avoidance, and static level_lint.
---

# NES Level Design & Pacing Workflow

Use this skill when designing, reviewing, or balancing levels in `levels.txt` or `.json` across **platformer**, **top-down**, and **shmup**.

## 1. Visual Layering & Readability

Every **makeNES** engine automatically fills empty metatile cells (`0`) with 16 low-contrast backdrop tiles (`$E0..=$EF`) using attribute bank **BG3**:
- **Platformer:** starry sky, drifting wisps, mountain peaks, castle battlements/lit windows, and rolling hills across rows `0..=11`. Rows `12..=14` stay open sky so pits read unmistakably as lethal drops.
- **Top-down:** carved stone flagstones with crack/pebble variation and BG3 muted shading so walls (`BG1`), collectibles/keys/doors (`BG2`), and actors (`SPR0/1`) pop cleanly.
- **Shmup:** orbital station framing girders (rows `0` and `14`), cosmic nebula ribbons, multi-depth stars, and a repeating ringed gas giant.

Keep `"mt_palettes"[0] = 3` in custom `spec.json` files so backdrop tiles always render in the atmospheric `BG3` sky palette instead of bright terrain colors.

## 2. Platformer Rules (`level_lint` Enforced)

- **Jump envelope:** max safe vertical rise is `3` metatiles (`48 px`); max horizontal gap is `3` tiles going up `2–3` rows, `4` tiles flat or up `1`, and `5–6` tiles dropping down.
- **Pit fairness:** never place a pit directly under `P` or immediately left of `col 0..=2`. Keep exit `X` at least `1–2` columns from the final wall.
- **Enemy placement:** ground walkers (`E`) must sit on solid/platform support (they turn at ledges and walls). Place flying enemies (`F`) in mid-air bands (`row 5..=10`) with enough headroom to stomp or duck beneath.
- **Sightlines & reward arcs:** place collectible trails (`o`) tracing jump arcs over pits and marking high-value bonus platforms (`=`). Use `b` ground decor only with solid support directly beneath.
- **Biome progression:** pair level length (`64 -> 80 -> 96` cols) with `level_themes` (`castle`, `twilight`, `cave`, `snow`, `citadel`) so each stage feels distinct.

## 3. Top-Down Dungeon Rules (`lint_topdown` Enforced)

- Each room is `16` columns × `15` rows (`256×240` px); connect rooms through aligned doorway gaps (typically `row 7`).
- **No key-behind-door softlocks:** every locked door (`D`) blocking the exit (`X`) must have a reachable key (`K`) before the door.
- Place an NPC (`N`) or visual landmark in Room 0 to orient players immediately, and keep patrol corridors wide enough (`>= 3` tiles) to dodge or melee enemies comfortably.

## 4. Shmup Wave Pacing

- Width must be `32..=128` columns (`2..=8` screens). Frame stages with stars (`*`, `+`), nebulae (`n`), and asteroid clusters (`A`) for visual speed cues.
- Alternate calm telegraph beats with staggered enemy formations (`E`), ramping density smoothly across Stages 1 → 2 → 3 without boxing the ship into un-dodgeable walls of orbs.
- Always run `nes-forge build ... --validate` so static reachability, CRT safety, sprite scanline limits (`<= 8`), and black-box visual checks pass before shipping.

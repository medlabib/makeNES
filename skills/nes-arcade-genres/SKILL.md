---
name: nes-arcade-genres
description: 6502, PPU, OAM, APU, and MMC3 design notes for the NES football, basketball, racing (top-down and pseudo-3D), and 1v1 fighting engines in makeNES.
---

# NES Arcade and Sports Genres

This skill documents the five arcade and sports engines built into makeNES: top-down racing (`asm/racing.s`), pseudo-3D highway racing (`asm/pseudo3d.s`), 1v1 fighting (`asm/fighting.s`), football (`asm/football.s`), and basketball (`asm/basketball.s`). See `docs/GENRE_AND_STORY_ANALYSIS.md` for the original gap analysis and `docs/wiki/Genre-and-Story-Roadmap.md` for shipped Stage A/B/C milestones.

## 1. Shared Engine Primitives (`asm/stage_a_common.inc`)

- Simultaneous 2-player input: poll `JOY1` (`$4016`) and `JOY2` (`$4017`) every frame into `joy1_cur`/`joy1_new` and `joy2_cur`/`joy2_new`.
- Variable metasprite renderer: ROM tables of `(dx, dy, tile, attr)` tuples terminated by `$80`, replacing fixed 16x16 `draw16` calls.
- OAM priority rotation: advance the starting entity draw slot (`ent_rot`) every frame so crowded scanlines flicker evenly.
- Split HUD: keep counters on BG nametable rows 0 to 2 (0 sprites) or split with Sprite 0 hit (NROM / UNROM 512 / MMC3) or MMC3 scanline IRQ.
- BCD counters: keep scores, timers, yards, and laps in decimal/BCD bytes so NMI HUD updates skip binary-to-decimal division.

## 2. Football (`asm/football.s`)

- Mirroring and camera: vertical mirroring with a 2-screen horizontal field (NT0/NT1) and yard lines on BG tiles.
- Entity budget: 5v5 actors on staggered Y lanes plus 1 ball (`ball_x`, `ball_y`, `ball_z`, `ball_vx`, `ball_vy`, `ball_vz`) with OAM rotation every frame.
- Ball physics: draw a shadow at `(x, y)` and the ball at `(x, y - z)` so players read height and depth separately.
- Phase loop: `PH_PLAYCALL` -> `PH_LIVE` -> `PH_WHISTLE` -> `PH_TD`.
- Controls: D-pad moves, `A`/`B` snap on play-call; `A` sprints (or passes when holding ball on pass plays), `B` throws/switches.
- Saves and audio: MMC3 builds save season progress to battery PRG-RAM (`$6000-$7FFF`) and play whistle/crowd APU DMC samples (`$4010-$4013`).

## 3. Basketball (`asm/basketball.s`)

- Mirroring and camera: vertical mirroring with a 2-screen oblique court (NT0/NT1).
- Oblique 2.5D projection: screen Y encodes depth across the court; `z` lifts jumpers and shots above `(x, y)` while the shadow stays on the floor.
- Possession and passing: `bb_owner` tracks the active player; pressing `B` passes to the next offense teammate.
- Shooting: holding `A` charges `bb_shot_meter`; releasing launches a parabolic 2pt/3pt shot (or dunk inside the paint at `x >= 416`) with a 24s shot clock.
- Flash and SFX: MMC3 swaps to Bank 15 on scores and plays DMC samples on dunks and whistles.

## 4. Racing

### A. Top-Down (`asm/racing.s`)

- Movement: 16-angle heading index (`0..15`) driving signed 8-bit fixed-point lookup tables (`COS_16`, `SIN_16` in `[-127..127]`).
- Surface classes:
  - `0`: asphalt (normal grip and top speed)
  - `1`: grass (drag and lower speed cap)
  - `2`: wall (bounce and speed cut)
  - `3`: boost pad (temporary speed cap raise)
  - `4`: oil slick (spin-out timer with cooldown)
  - `5`: finish line
- Lap validation and AI: ordered waypoints `(WP_X, WP_Y)` prevent reverse-lap exploits and guide CPU steering. Only P1 (`car_idx == 0`) finishing lap 3 advances the level; if P2/CPU finishes first, the stage shows a retry message.

### B. Pseudo-3D (`asm/pseudo3d.s`, requires `mmc3`)

- Road bending: rewrites `PPUSCROLL` X across 12 bands using MMC3 scanline IRQs (`$C000-$E001`).
- Forward speed illusion: cycles road-stripe and grass palette bytes inside NMI.
- Scaled sprites: selects from 3 pre-drawn CHR tiers in Bank 1 (far 8x8, mid 16x16, near 32x16) based on depth `z`.

## 5. 1v1 Fighting (`asm/fighting.s`)

### Scanline Sprite Budget

The NES draws at most 8 sprites per scanline. Compact 16x32 fighters use 2 tiles wide per row = 4 sprites/scanline total, leaving 4 sprites/scanline for fireballs and hit sparks.

### Combat Systems

- CHR banking (MMC3): swaps 1 KB/2 KB CHR-ROM banks (`mmc3_chr_spr_lo`) to show attack pose frames without crowding the static sheet.
- ROM frame-data tables: each move defines `startup`, `active`, `recovery`, `damage`, `hitstun`, `blockstun`, `guard_level` (mid/low), and hitbox offsets/sizes.
- Separate AABBs: pushbox prevents fighter overlap; hurtbox covers the body; hitbox turns on only during active frames.
- Input ring buffer: 8-frame circular buffer records inputs for quarter-circle special fireballs (`D, F + A` or `A + B`).
- HUD and round loop: BG nametable life bars and 99s BCD timer use 0 sprites on the arena during best-of-3 rounds. CPU fighters hold away from P1 to block mid attacks when in range.

## 6. Mapper Support

| Genre | Supported Mappers | Recommended | Notes |
|---|---|---|---|
| Football | `nrom`, `unrom512`, `mmc3` | `mmc3` | Battery PRG-RAM, Bank 15 flash, DMC SFX |
| Basketball | `nrom`, `unrom512`, `mmc3` | `mmc3` | Bank 15 celebration flash, DMC SFX |
| Top-down racing | `nrom`, `unrom512`, `mmc3` | `unrom512` | Fits circuits and LUT math; up to 16 tracks |
| Pseudo-3D racing | `mmc3` only | `mmc3` | Requires scanline IRQs for road bending |
| 1v1 fighting | `nrom`, `unrom512`, `mmc3` | `mmc3` | 1 KB CHR pose swaps, DMC SFX, SRAM |

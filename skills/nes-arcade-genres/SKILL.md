---
name: nes-arcade-genres
description: Design 6502, PPU, OAM, APU, and MMC3 architectures for classic NES football, basketball, racing (top-down and pseudo-3D), and 1v1 fighting games when extending makeNES.
---

# NES Arcade and Sports Genres

This skill covers five classic NES arcade and sports genres built into makeNES: Racing (`asm/racing.s`, `asm/pseudo3d.s`), 1v1 Fighting (`asm/fighting.s`), Football (`asm/football.s`), and Basketball (`asm/basketball.s`). See `docs/GENRE_AND_STORY_ANALYSIS.md` for the original gap analysis and `docs/wiki/Genre-and-Story-Roadmap.md` for completed Stage A/B/C milestones.

---

## 1. Shared Engine Prerequisites

Before writing any of these four genres on makeNES:

- **Simultaneous 2-player input:** Poll both `JOY1` (`$4016`) and `JOY2` (`$4017`) every frame and maintain separate `joy1_cur/joy1_new` and `joy2_cur/joy2_new` bytes.
- **Variable metasprite renderer:** Replace fixed 16x16 `draw16` calls with ROM tables of `(dx, dy, tile, attr)` tuples terminated by `$80`.
- **OAM priority rotation:** Advance the starting entity draw slot (`ent_rot`) every frame so crowded scanlines flicker evenly instead of hiding the same player.
- **Split HUD:** Keep HUD counters on BG nametable rows 0 to 2 (0 sprites) or split a bottom bar with Sprite 0 hit (UNROM 512) or MMC3 scanline IRQ (Mapper 4).
- **BCD counters:** Store scores, timers, yards, and laps in BCD bytes so NMI HUD updates avoid binary-to-decimal division.

---

## 2. Football (*Tecmo Bowl*, *Tecmo Super Bowl*, *10-Yard Fight*)

- **Mirroring and camera:** Vertical mirroring with a horizontally scrolling field (2 to 4 nametable widths with yard stripes drawn on BG tiles).
- **Entity budget:** 10 to 14 player slots plus 1 ball (`bx, by, bz, bvx, bvy, bvz`). Offset scrimmage line actors by a few Y pixels and rotate OAM order every frame.
- **Ball physics:** Separate ground projection `(bx, by)` from height `bz`. Draw a small shadow sprite at `(bx, by)` and the ball at `(bx, by - bz)`.
- **State machine:** `ST_PLAYCALL` -> `ST_SNAP` -> `ST_LIVE` -> `ST_WHISTLE` -> `ST_SCORE` -> `ST_HALFTIME` -> `ST_FINAL`.
- **Controls:**
  - Offense: `A` pass / dive, `B` cycle target / juke.
  - Defense: `A` switch nearest defender, `B` tackle / dive.
- **AI:** Assign per-position route scripts on offense and simple man/zone/rush targets on defense.
- **Saves:** Season standings require battery PRG-RAM (`$6000-$7FFF`).

---

## 3. Basketball (*Double Dribble*, *Arch Rivals*, *Tecmo NBA*)

- **Mirroring and camera:** Vertical mirroring, 2-screen horizontal court.
- **Oblique 2.5D projection:** Screen Y encodes depth toward the sidelines; `z` lifts jumpers and shots above `(x, y)`. Keep the shadow on `(x, y)` so players can read court alignment for blocks and rebounds.
- **Possession and passing:** Store `ball_owner` (`$FF` when loose or airborne). On pass input, pick the open teammate closest to the held D-pad vector.
- **Shooting:** Show a small BG or sprite timing bar; distance from the release target offsets shot accuracy. Resolve rim collisions with simple bounce vectors back into the paint.
- **Cutscenes and SFX:** Dunk animations fit best with MMC3 CHR-ROM bank swaps. Use APU DMC (`$4010-$4013`) for short whistle, buzzer, and crowd samples.

---

## 4. Racing

### A. Top-Down (*R.C. Pro-Am*, *Micro Machines*): Fits UNROM 512

- **Movement:** 16-angle heading index (`0..15`) driving signed 8-bit fixed-point lookup tables (`COS_16`, `SIN_16` in `[-127..127]`).
- **Surface classes:** Encode each track metatile with a physics byte:
  - `0`: asphalt (normal grip and top speed)
  - `1`: dirt / grass (high drag + dust puff)
  - `2`: wall / barrier (bounce + speed cut)
  - `3`: boost pad (temporary speed cap raise)
  - `4`: oil slick (spin-out timer)
  - `5`: checkpoint / finish line
- **Lap validation and AI:** Ordered waypoint array `(wx, wy)` prevents reverse-lap exploits and drives AI steering plus mild rubber-banding.

### B. Pseudo-3D (*Rad Racer*, *OutRun*): Prefers MMC3 (Mapper 4)

- **Road bending:** Rewrite `PPUSCROLL` X per scanline or 2-scanline band from a curve table using MMC3 scanline IRQs (`$C000-$E001`).
- **Forward speed illusion:** Cycle 2 to 4 road-stripe and grass palette indices inside NMI every frame (low CPU cost).
- **Scaled sprites:** Store 3 pre-drawn CHR tiers per car/prop (far 8x8, mid 16x16, near 32x16) and select tier from fixed-point distance `z`.

---

## 5. 1v1 Fighting, Mortal Kombat Style (*Joy Mech Fight*, *TMNT: Tournament Fighters*)

### Scanline Sprite Budget

The NES draws at most 8 sprites per scanline. Two wide fighters (`24x32` or `32x40`) burn 6 to 8 sprites per row before fireballs or hit sparks. Pick one layout early:

1. **Compact 16x32 fighters (UNROM 512 friendly):** 2 tiles wide x 4 tall each = 4 sprites/scanline total, leaving 4 sprites/scanline for projectiles and hit sparks.
2. **One BG-rendered fighter:** Zero sprite cost for one body, high complexity for nametable redraws.
3. **Disconnected limbs (*Joy Mech Fight*):** Small floating torso/fist/foot metasprites keep horizontal overlap low.

### Core Combat Systems

- **CHR banking (MMC3):** Use 1 KB/2 KB CHR-ROM bank swaps so each fighter can hold 20+ poses (idle, walk, crouch, jump, block, light/heavy punch/kick, special, hitstun, knocked down).
- **ROM frame-data table:** Every move specifies:
  `startup, active, recovery, damage, hitstun, blockstun, pushback, guard_level (high/mid/low), hx_off, hy_off, hw, hh`
- **Separate AABBs:**
  - `pushbox`: keeps fighters from overlapping horizontally
  - `hurtbox`: vulnerable body region (shrinks on crouch)
  - `hitbox`: enabled only during `active` frames; resolve double-hits deterministically
- **Input ring buffer:** Keep an 8 to 16 frame circular buffer of `(dir_mask, btn_new)` bytes to match motion specials (e.g. `D, DF, F + A`), double-taps, and post-KO finisher codes.
- **Zero-sprite HUD and round loop:** Draw life bars, names, round pips, and the 99s BCD timer on BG rows 1 to 3. Run `ST_INTRO` -> `ST_FIGHT` -> `ST_KO` (6 to 12 frames hitstop) -> `ST_FINISH` -> `ST_VICTORY`.

---

## 6. Target Mapper Recommendation

| Genre | Minimum Mapper | Recommended Mapper | Reason |
|---|---|---|---|
| Football | UNROM 512 (Mapper 30) | MMC3 (Mapper 4) | Bottom HUD split + battery PRG-RAM for season stats |
| Basketball | UNROM 512 (Mapper 30) | MMC3 (Mapper 4) | CHR swaps for dunk cutscenes + DMC SFX |
| Top-down racing | UNROM 512 (Mapper 30) | UNROM 512 (Mapper 30) | Fits 4-way/single-screen tracks and LUT math |
| Pseudo-3D racing | MMC3 (Mapper 4) | MMC3 (Mapper 4) | Scanline IRQs for road bending |
| 1v1 Fighting (compact 16x32) | UNROM 512 (Mapper 30) | MMC3 (Mapper 4) | CHR bank swaps hold full 20+ pose sheets |

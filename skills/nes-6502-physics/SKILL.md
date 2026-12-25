---
name: nes-6502-physics
description: Engineer responsive, bug-free 6502 NES physics and collision in makeNES (8.8 fixed-point motion, corner correction, pit-wrap safety, diagonal normalization, vblank budgets, and Mapper 30 banking).
---

# NES 6502 Physics & Hardware Engineering

Use this skill when modifying `asm/platformer.s`, `asm/topdown.s`, `asm/shmup.s`, or diagnosing movement, collision, camera, or flicker bugs.

## 1. Fixed-Point & Carry/Wrap Invariants

- Store subpixel positions and velocities as **8.8 fixed-point** (`px_sub`/`px_lo`/`px_hi`, `vx_lo`/`vx_hi`). Always sign-extend negative `vx_hi` (`$FF`) during 16-bit integration.
- **Pit-wrap guard:** when falling (`vy_hi >= 0`), test **carry-out** (`bcs @pit_die`) right after `adc vy_hi` in addition to `cmp #240 / bcs @pit_die`. Without `bcs`, `py = 238 + 4` wraps to `2` and teleports the player to the top of the screen!
- **Left-edge borrow guard:** after any `sbc` snapping against a wall or scrolling left, clamp `px_lo/px_hi` to `0` on borrow (`bpl`).
- **Enemy X-wrap guard (`topdown`):** guard `e_xlo + 16` with `bcs @turn` and `e_xlo - 1` with `bcc @turn` so patrolling enemies never teleport across room edges.

## 2. Game-Feel Essentials

- **Platformer:** `6`-frame coyote time, `6`-frame jump buffer, variable jump height (`GRAV_HOLD = $28` while holding `A` ascending vs `GRAV = $50`), snappy turnaround accel (`$58` vs `$38`), B-sprint + directional Star Bolt spawn (`px+12` right, `px+0` left).
- **Ceiling corner nudge:** when ascending into a ceiling tile where only one inset head corner (`px+4` or `px+11`) clips, test `2px` inward (`px+6` or `px+9`) and nudge horizontally instead of killing jump momentum.
- **One-way platforms:** test `tile_top >= old_feet` only while falling (`vy_hi >= 0`), so jumping up through platforms never snaps.
- **Diagonal normalization:**
  - `top-down`: `$0180` (`1.5 px/f`) cardinal, `$0100` (`1.0 px/axis -> 1.41 px/f`) diagonal. Keep step in a dedicated ZP byte (`spd_sub`) so `class_at` cannot clobber it between X and Y passes.
  - `shmup`: `$0200` (`2.0 px/f`) cardinal, `$016A` (`1.41 px/axis`) diagonal.
- **Hitbox fairness:** inset spike hazards (`px+5..10`), forgiving stomp window (falling/apex + player feet above enemy midline), post-hit `invuln` blink frames, and subtract `1` from NES OAM sprite Y (`sbc #1`) so rendered graphics align exactly with collision coordinates.

## 3. PPU, Sprite & Mapper 30 Safety

- **Zero lag frames (`emu_lag_frames == 0`):** keep nametable column streaming buffered into `col_l`/`col_r`/`attr_buf` and flushed inside NMI vblank only.
- **8 sprites/scanline limit (`emu_sprite_limit <= 8`):** rotate entity draw order each frame (`ent_rot`) and keep HUD counters on separate scanlines (`y=11` score/lives, `y=21` stage indicator).
- **Register & branch safety:** check `ca65` branch distances (`Range error` -> trampoline `jmp`), preserve `X`/`Y` across `jsr play_sfx` / `jsr add_score`, and check `.dbg` segment sizes against fixed bank limits (`16 KB` on Mapper 30 `$C000..$FFFF`).
- **Bus-conflict safety (UNROM 512):** switch banks exclusively via `sta BANK_TABLE,x`.

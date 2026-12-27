---
name: nes-6502-physics
description: Write reliable 6502 NES physics and collision in makeNES (8.8 fixed-point motion, corner correction, pit-wrap safety, diagonal normalization, vblank budgets, and Mapper 2/30 banking).
---

# NES 6502 Physics and Hardware Rules

Use this skill when editing any engine in `asm/*.s` (`platformer.s`, `topdown.s`, `shmup.s`, `racing.s`, `fighting.s`, `pseudo3d.s`, `football.s`, `basketball.s`) or tracking down movement, collision, camera, IRQ, or flicker bugs.

## 1. Fixed-Point and Carry/Wrap Guards

- Store subpixel positions and velocities as 8.8 fixed-point (`px_sub`/`px_lo`/`px_hi`, `vx_lo`/`vx_hi`). Sign-extend negative `vx_hi` (`$FF`) during 16-bit integration.
- Pit-wrap guard: when falling (`vy_hi >= 0`), test carry-out (`bcs @pit_die`) right after `adc vy_hi` in addition to `cmp #240 / bcs @pit_die`. Without `bcs`, `py = 238 + 4` wraps to `2` and warps the player to the top of the screen.
- Left-edge borrow guard: after any `sbc` snapping against a wall or scrolling left, clamp `px_lo/px_hi` to `0` on borrow (`bpl` or `bcs`).
- Enemy X-wrap guard (`topdown`): guard `e_xlo + 16` with `bcs @turn` and `e_xlo - 1` with `bcc @turn` so patrollers never wrap across room edges.

## 2. Controls and Game Feel

- Platformer: `6`-frame coyote time, `6`-frame jump buffer, variable jump height (`GRAV_HOLD = $28` while holding `A` rising vs `GRAV = $50`), faster turnaround accel (`$58` vs `$38`), B-sprint, and directional Star Bolt spawn (`px+12` right, `px+0` left).
- Ceiling corner nudge: when rising into a ceiling tile where only one inset head corner (`px+4` or `px+11`) clips, test `2 px` inward (`px+6` or `px+9`) and nudge sideways instead of cancelling the jump.
- One-way platforms: test `tile_top >= old_feet` only while falling (`vy_hi >= 0`) so jumping upward never snaps.
- Diagonal normalization:
  - `top-down`: `$0180` (`1.5 px/f`) cardinal, `$0100` (`1.0 px/axis -> 1.41 px/f`) diagonal. Keep step in a dedicated ZP byte (`spd_sub`) so `class_at` cannot overwrite it between X and Y passes.
  - `shmup`: `$0200` (`2.0 px/f`) cardinal, `$016A` (`1.41 px/axis`) diagonal.
- Hitbox fairness: inset spike hazards (`px+5..10`), forgiving stomp window (falling/apex with feet above enemy midline), post-hit `invuln` blink frames, and subtract `1` from OAM sprite Y (`sbc #1`) so rendered sprites align with collision boxes.

## 3. PPU, Sprite, and Mapper Safety

- Zero lag frames (`emu_lag_frames == 0`): buffer nametable column streaming and HUD rebuilds outside NMI; flush only VRAM writes inside NMI vblank.
- 8 sprites/scanline limit (`emu_sprite_limit <= 8`): rotate entity draw order each frame (`ent_rot`) and place HUD rows on separate scanlines (`y=11` score/lives, `y=21` stage indicator; or BG row 1 with Sprite 0 split).
- Register and branch safety: watch `ca65` branch distances (`Range error` -> trampoline `jmp`), save `X`/`Y` across `jsr play_sfx` and `jsr add_score`, and check `.dbg` segment sizes against fixed-bank space (`16 KB` on Mappers 2 and 30 `$C000..$FFFF`).
- Bus-conflict safety (UNROM 512): switch banks only via `sta BANK_TABLE,x`.
- MMC3 (Mapper 4) safety: keep BG at `$0000` and sprites at `$1000` for PA12 IRQ clocking; never call `cli` inside NMI helpers such as `mmc3_arm_irq`; validate magic header and checksum on battery PRG-RAM (`$6000-$7FFF`) loads.

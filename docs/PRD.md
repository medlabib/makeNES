# makeNES: Technical Product Requirements Document

Version: 0.3 (reconciled with Stages A/B/C implementation)
Status: Implemented
Date: 2026-12-26

> Historical specification through Stages A/B/C. For the current compiler contracts, mapper targets and verification boundaries, see the [wiki](wiki/Home.md), [P0–P7 roadmap](ROADMAP.md) and [hardware guide](HARDWARE.md). Physical console compatibility remains unverified.

---

## 1. Overview

makeNES (`makenes`) generates playable Nintendo Entertainment System ROM images from a short idea or `GameSpec` JSON, with optional PNG assets, music, and level inputs. Output is a valid iNES or NES 2.0 `.nes` file that boots in emulators and on NES/Famicom hardware via flash cartridge.

It is a constrained compilation pipeline with binary verification, not a general-purpose game engine.

### 1.1 Goals

- Accept a one-line idea (or `GameSpec` JSON) and produce a bootable, controllable NES ROM.
- Stay inside real NES hardware limits (tiles, palettes, sprites, RAM, vblank budget).
- Accept optional user-supplied PNG assets, chiptune music JSON, and ASCII/JSON level definitions.
- Emit standard iNES 1.0 (NROM-256, mapper 0), NES 2.0 (UNROM 512, mapper 30, 32 KB CHR-RAM), or iNES MMC3 (mapper 4 / TxROM) ROMs.
- Keep builds deterministic: identical `GameSpec`, assets, seed, and pinned `cc65` version produce a byte-identical ROM.
- Expose the pipeline over CLI and a sandboxed stdio MCP server so coding agents can invoke it safely.

### 1.2 Non-Goals

- 3D or high-resolution graphics.
- Arbitrary programming languages as user input.
- Online multiplayer.
- Full commercial-scale narrative scripts.
- Supporting every NES mapper.

---

## 2. Hardware Target

### 2.1 Platform Constraints

| Component | Specification | Enforcement |
|---|---|---|
| CPU | Ricoh 2A03 (6502-compatible, no decimal mode), 1.7897725 MHz (NTSC) | `ca65` target |
| Work RAM | 2 KB at `$0000-$07FF` (zero-page allocation, `$0300` SoA entities, `$0400` level RAM) | `ld65` segments |
| Pattern tables | 2 x 256 tiles (8 KB CHR; 16 KB CHR-ROM on MMC3) | Tile budget checker (<= 256) |
| Nametable | 32 x 30 tiles (256 x 240) | Metatile column streaming |
| Sprites | `oam_budget` (<= 64 OAM entries, <= 8 per scanline) and `sprite_tile_budget` (<= 256 sprite tiles) | Sprite placer and Mesen 2 scanline check |
| Palettes | 4 BG + 4 sprite (3 colors each + shared backdrop); no `$0D` ("blacker than black") | Palette quantizer and static/runtime checks |
| Attribute blocks | 16 x 16 pixels share one BG palette | Metatile alignment |
| Frame rate | ~60.1 Hz (NTSC, ~29,780 cycles/frame, ~2,273 cycles vblank) | Fixed-timestep main loop and lag-frame counter |

### 2.2 Supported Mappers

Primary: NROM-256 (iNES 1.0, mapper 0)
- PRG: 32 KB (`$8000-$FFFF`, fixed)
- CHR: 8 KB CHR-ROM
- No bank switching
- Supports 1 to 4 levels

Secondary: UNROM 512 (NES 2.0, mapper 30)
- PRG: 64 to 512 KB (4, 8, 16, or 32 x 16 KB banks; switchable at `$8000-$BFFF`, last bank fixed at `$C000-$FFFF`)
- Bus-conflict-safe switching via identity `BANK_TABLE`
- CHR-RAM: 32 KB (`header[11] = $09`, `header[5] = 0`); initial 8 KB tile data uploaded from `BANK0` at boot
- NES 2.0 signature in byte 7 (`$18`)
- Supports 1 to 16 levels

MMC3 (iNES 1.0, mapper 4 / TxROM)
- PRG: 64 KB (switchable 8 KB banks at `$8000-$9FFF`, fixed `$C000-$FFFF` with DMC samples at `$FC00`)
- CHR: 16 KB CHR-ROM (2 KB BG / 1 KB SPR live bank switching)
- Scanline IRQ counter (`$C000-$E001`) and 8 KB battery-backed PRG-RAM (`$6000-$7FFF`)
- Required for `pseudo3d`; supported across all 8 genres (up to 16 levels)

### 2.3 ROM Format

Standard 16-byte iNES 1.0 (NROM, MMC3) or NES 2.0 (UNROM 512) header with no trainer:

```text
Offset  Size  Description
0-3     4     "NES" + $1A
4       1     PRG size in 16 KB units (NROM: 2; MMC3: 4; UNROM 512: power of 2 in 4..=32)
5       1     CHR size in 8 KB units (NROM: 1; MMC3: 2; UNROM 512: 0 = CHR-RAM)
6       1     Flags 6 (bit 0 = mirroring; bit 1 = battery SRAM on MMC3; bits 4-7 = mapper low)
7       1     Flags 7 (bits 4-7 = mapper high; bits 2-3 = $08 for NES 2.0 on mapper 30)
8-10    3     Zero
11      1     NES 2.0 CHR-RAM shift count ($09 = 32 KB on mapper 30; 0 otherwise)
12-15   4     Zero
16+     ...   PRG-ROM
...     ...   CHR-ROM (NROM and MMC3 only)
```

---

## 3. System Architecture

### 3.1 Pipeline

```text
Idea + optional PNGs + optional ASCII/JSON levels + optional music JSON
  -> Planner (deterministic FNV-1a keyword rules -> GameSpec JSON)
  -> Asset Pipeline (built-in library + PNG quantizer/importer -> 8 KB CHR or 16 KB MMC3 CHR)
  -> Level Pipeline (ASCII/JSON parser or seeded generator -> 1 KB column-major metatile data)
  -> Music Compiler (optional 3-song 4-channel JSON -> 6502 tables)
  -> Assembly Engine (8 genres in asm/*.s, ca65-only)
  -> Assembler / Linker (ca65 + ld65 -> .nes + .dbg)
  -> Validator (static checks + CRT checks + headless Mesen 2 Lua harness)
  -> Output (.nes + .dbg + optional source, screenshot, GIF/strip preview, report)
```

### 3.2 Components

#### 3.2.1 Planner

- Deterministic keyword/rule planner outputting a `GameSpec` JSON (the cacheable determinism boundary).
- Derives `mirroring` from scroll axis: horizontal scrolling (`platformer`, `shmup`) uses `"vertical"` (bit 0 = 1); discrete rooms (`top-down`) default to `"horizontal"` (bit 0 = 0).
- Validates `title` (1 to 28 font characters), optional story strings, genre, mapper, mirroring, level count (`1..=4` NROM, `1..=16` UNROM 512), screen/room count (`2..=8`), and built-in cast/theme names.

#### 3.2.2 Asset Pipeline

- Built-in 16x16 ASCII sprite/tile library (`cat`, `robot`, `frog`, `knight`, `ship`, `car`, `fighter`, `footballer`, `hooper`; `slime`, `beetle`, `ghost`, `ufo`; `fish`, `coin`, `gem`, `key`; themes `grass`, `cave`, `snow`, `night`, `space`, `castle`, `twilight`, `citadel`).
- PNG importer (`player.png`, `enemy.png`, `flyer.png`, `boss.png`, `item.png`, `tiles.png`, max 2048x2048 before allocation):
  - Sprite mode (`backdrop = None`): keeps opaque black outlines on dark themes (`cave`, `night`, `space`).
  - Background/item mode (`backdrop = Some(bg)`): maps matching backdrop pixels to index 0 and luminance-sorts colors (`1`=brightest, `2`=mid, `3`=darkest) to match theme BG palettes.
  - 16x16-aligned `tiles.png` overrides metatiles directly (transparent 16x16 slots keep built-in art); `item.png` overrides slot 6 (`MT_ITEM`) on `platformer` and `top-down`.
- 2bpp CHR packer with 43-glyph 5x7 font (including `?` and `,`), tile deduplication, and <= 256 BG tile budget enforcement.

#### 3.2.3 Level Format

- Stored as 16x16 metatile columns, nibble-packed (8 bytes/column, 1024 bytes/level max, 15 rows x 16 to 128 columns).
- Collision and palette attributes come from metatile ROM tables (`MT_COL`, `MT_PAL`).
- ASCII (`.txt`, multi-level separator `---`):
  - Platformer: `#` ground, `B` brick, `=` one-way platform, `^` spikes, `o` item, `E` enemy, `F` flyer, `J` jumper, `G` boss, `M` moving platform, `?` question block, `U` used block, `C` checkpoint, `P` start, `X` exit, `c` cloud, `b` bush.
  - Top-down: `#` wall, `~` water, `D` locked door, `T` tree, `N` NPC, `C` chest, `o` item, `K` key, `E` enemy, `F` wisp, `J` guard, `G` boss, `P` start, `X` exit, `b` decor.
  - Shmup (min 32 cols): `*` star1, `+` star2, `n` nebula, `A` asteroid, `E` enemy spawn, `F` dive-bomber, `J` cruiser, `G` boss, optional `P`/`X`.
  - Racing / pseudo3d / fighting / football / basketball: see `docs/wiki/Level-Format.md` (`pseudo3d` generates road curves procedurally).
- JSON (`.json`): single `LevelJson` object or array (`width`, `height`, `grid`, `entities`, `start`).

#### 3.2.4 Code Generator and Assembler

- Self-contained `ca65` assembly templates (`asm/platformer.s`, `asm/topdown.s`, `asm/shmup.s`, `asm/racing.s`, `asm/fighting.s`, `asm/pseudo3d.s`, `asm/football.s`, `asm/basketball.s`) supporting NROM, `-D MAPPER_30=1`, and `-D MAPPER_4=1`.
- Emits strings as hex bytes (no string interpolation, preventing `ca65` injection).
- `ld65` configs keep `CHR` as a separate PPU output region, using `nrom.cfg`, dynamically generated UNROM 512 bank configs (4/8/16/32 banks), or `mmc3.cfg`.
- Uses exclusive private (`0700`) temp directories with OS-seeded entropy.

#### 3.2.5 Validator

- Static checks: iNES 1.0 / NES 2.0 / MMC3 header, power-of-2 PRG banks (>= 2 for mapper 30), mirroring vs. `GameSpec`, fixed-bank vectors, `.dbg`-located ROM palette bytes (`$0D` / `>$3F`), CRT contrast/overscan, BG tile budget, and level linting.
- Dynamic checks (Mesen 2 `--testrunner`): runs in an isolated temp `XDG_CONFIG_HOME` with Lua path escaping. Checks `main_loop`, `ST_PLAY`, genre inputs (Port 1 + Port 2), optional `--replay` timelines, APU/DMC writes, MMC3 scanline IRQs, lag frames, <= 8 sprites/scanline, and palette RAM validity.

---

## 4. Genre Modules

- Platformer: left/right, sprint, variable jump, coyote time, jump buffer, projectile, moving platforms, `?` blocks, checkpoints, walkers/flyers/jumpers/boss, horizontal column-streaming scroll, sprite HUD, 4-channel 3-song music, SFX.
- Top-down: 4/8-way movement, 2D multi-room transitions (`room_cols`), walls/water/keys/locked doors/chests, multi-page NPC dialog (`dialogues[]`, `story_flags`), sword slash, chaser wisps/guards/boss, sprite HUD, 4-channel 3-song music, SFX.
- Shmup: 8-way bounded movement, horizontal scroll backdrop (min 32 cols), weapon upgrades/shields, destructible asteroids, dive-bombers/cruisers/boss, invulnerability blink, sprite HUD, 4-channel 3-song music, SFX.
- Racing: top-down circuits, 2P / CPU AI, Sprite 0 HUD, 16-angle steering/drift, 6 surfaces, waypoints, 3-lap races.
- Fighting: 1v1 combat, 2P / CPU AI, 16x32 metasprites, frame data, 8-frame motion buffer, BG life bars + 99s timer, best-of-3 rounds, MMC3 CHR swaps + DMC.
- Pseudo-3D (`mmc3` required): 12-band scanline IRQ curve bending, palette cycling, 3 depth-scaled car tiers, DMC SFX, battery PRG-RAM.
- Football: 2-screen 5v5 gridiron, Sprite 0 HUD, play-calling loop, 2.5D ball Z-arc + shadow, 2P / CPU AI, DMC SFX, Bank 15 flash, battery PRG-RAM.
- Basketball: 2-screen 3v3 oblique court, Sprite 0 HUD, dribble/pass/shot meter, 2pt/3pt/dunk arc + Bank 15 flash, 24s shot clock, 2P / CPU AI, DMC SFX, battery PRG-RAM.

---

## 5. Interfaces

### 5.1 CLI (`makenes`)

- `plan --idea <text> [--seed <n>] [-o <spec.json>]`
- `build (--idea <text> | --spec <spec.json>) [--assets <path>] [--levels <path>] [--music <music.json>] [-o <out.nes>] [--dbg <out.dbg>] [--genre <g>] [--mapper <m>] [--seed <n>] [--source <dir>] [--validate] [--replay <replay.json>] [--screenshot <png>] [--report <json|md>] [--commit <sha>]`
- `validate <rom.nes> [--dbg <file.dbg>] [--genre <g>] [--replay <replay.json>] [--screenshot <png>] [--report <json|md>] [--commit <sha>]`
- `art <input.png> [-o <out.png>] [--width <w>] [--height <h>] [--frames <n>] [--strip-bg] [--anchor bottom|center|full] [--palette <hex,...>] [--backdrop <hex>] [--dither] [--preview <png>] [--scale <n>] [--audit-only]`
- `preview <rom.nes> -o <out.png|gif> [--format png|gif|strip] [--genre <g>] [--replay <replay.json>] [--frames <n>]`
- `flash <rom.nes> [--target everdrive|inlretro|powerpak|nesmaker] [--dbg <file.dbg>] [--json]`
- `mcp [--root <dir>]` (sandboxes file R/W inside `--root`, defaulting to CWD; caps line, text, and ROM sizes)

### 5.2 MCP Server

JSON-RPC 2.0 over stdio exposing `makenes_plan`, `makenes_build`, `makenes_validate`, and `makenes_preview`, path-sandboxed to `--root` with symlink checks and bounded reads.

---

## 6. Runtime Engine and Frame Budget

- Hardware-safe reset: `sei`, `cld`, disable frame IRQ (`$4017=$40`) and DMC IRQ (`$4010=0`), wait 2 vblanks, clear RAM, hide OAM sprites (`Y=$FF`), upload CHR-RAM on mapper 30, load palettes and nametable, enable NMI.
- NMI / Main split: NMI runs OAM DMA (513 cycles), flushes the bounded VRAM update buffer, sets scroll (keeping NMI off when `mask_sh == 0`), and clears the frame flag, staying under the ~2,273-cycle NTSC vblank limit. Main loop handles input, physics, AI, music tick, OAM fill, and column streaming inside the ~27,000-cycle active frame budget; overruns increment `lag_count`.
- Audio and HUD: 4-channel 3-song APU music plus SFX with channel ducking; sprite HUD inside the CRT title-safe overscan area (`y=11`, `x=16..=218`).

---

## 7. Dependencies and Verification

- Rust (`clap`, `serde`, `serde_json`, `png`, `gif`): single binary with pure-Rust SHA-256 and Base64.
- `cc65` (`ca65` / `ld65`): assembler and linker.
- Mesen 2.1.1 (SHA-256 pinned in `scripts/setup.sh`): headless validator and PNG/GIF capture.
- CI gate (`.github/workflows/ci.yml`): `cargo clippy --all-targets -- -D warnings`, `cargo test`, and 100.00% Rust line and function coverage via `llvm-cov`.

---

## 8. Resolved Design Decisions (formerly §12 Open Questions)

1. Orchestration language: Rust (single binary, static typing, no runtime interpreter needed).
2. Primary headless validator: Mesen 2 (`--testrunner` with isolated `XDG_CONFIG_HOME`).
3. Code templates: `ca65` assembly only (no C/`cc65` dual path).
4. NMI cycle budget: fixed NMI/main split with bounded column/patch VRAM buffer (~1,000 cycles/frame).
5. CHR-RAM animation: deferred; animation swaps sprite tile indices and BG metatiles.
6. Asset generation: built-in library plus PNG importer (model-assisted art enters as PNG).


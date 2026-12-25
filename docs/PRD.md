# NES Forge — Technical Product Requirements Document

**Version:** 0.2 (Reconciled with implementation & review)  
**Status:** Implemented  
**Date:** 2026-12-25  

---

## 1. Overview

NES Forge is an agent-native tool that generates playable Nintendo Entertainment System ROM images from a short natural-language idea, with optional asset and level inputs. The output is a valid iNES / NES 2.0 `.nes` file that boots in standard emulators and on real NES/Famicom hardware (via flash cartridge).

The system is designed as a lightweight domain engine: a constrained pipeline that produces binary-verifiable output rather than a general game engine.

### 1.1 Goals

- Accept a one-line idea (or `GameSpec` JSON) and produce a bootable, controllable NES ROM.
- Stay inside authentic NES hardware limits (tiles, palettes, sprites, RAM, vblank budget).
- Support optional user-supplied PNG assets and ASCII/JSON level definitions.
- Emit a standard iNES 1.0 ROM (NROM-256, mapper 0) or NES 2.0 ROM (UNROM 512, mapper 30, 32 KB CHR-RAM).
- Provide a deterministic build path: same `GameSpec` + assets + seed + pinned `cc65` version → byte-identical ROM.
- Expose the pipeline via CLI and sandboxed stdio MCP server so coding agents can call it safely.

### 1.2 Non-Goals

- Modern 3D or high-resolution graphics.
- Arbitrary programming languages as user input.
- Online multiplayer.
- Full commercial-quality level design or narrative systems.
- Supporting every NES mapper.

---

## 2. Hardware Target

### 2.1 Platform Constraints

| Component | Specification | Enforcement |
|-----------|---------------|-------------|
| CPU | Ricoh 2A03 (6502-compatible, no decimal mode), 1.7897725 MHz (NTSC) | `ca65` target |
| Work RAM | 2 KB at `$0000–$07FF` (dynamic zero-page allocation + `$0300` SoA entities + `$0400` level RAM) | `ld65` segments |
| Pattern tables | 2 × 256 tiles (8 KB CHR) | Tile budget checker (≤ 256) |
| Nametable | 32 × 30 tiles (256 × 240) | Metatile column streaming |
| Sprites | `oam_budget` (≤ 64 OAM entries, ≤ 8 per scanline) & `sprite_tile_budget` (≤ 256 sprite tiles) | Sprite placer + Mesen 2 scanline check |
| Palettes | 4 BG + 4 sprite (3 colors each + shared backdrop); no `$0D` ("blacker than black") | Palette quantizer + static/runtime checks |
| Attribute blocks | 16 × 16 pixels share one BG palette | Metatile alignment |
| Frame rate | ~60.1 Hz (NTSC, ~29,780 cycles/frame, ~2,273 cycles vblank) | Fixed-timestep main loop + lag-frame counter |

### 2.2 Supported Mappers

**Primary: NROM-256 (iNES 1.0 mapper 0)**  
- PRG: 32 KB (`$8000–$FFFF`, fixed)  
- CHR: 8 KB CHR-ROM  
- No bank switching  
- Supports 1–4 levels

**Secondary: UNROM 512 (NES 2.0 mapper 30)**  
- PRG: 64–512 KB (4, 8, 16, or 32 × 16 KB banks; switchable at `$8000–$BFFF`, last bank fixed at `$C000–$FFFF`)  
- Bus-conflict-safe switching via identity `BANK_TABLE`  
- CHR-RAM: 32 KB (`header[11] = $09`, `header[5] = 0`); initial 8 KB tile data uploaded from `BANK0` at boot  
- NES 2.0 signature in byte 7 (`$18`)  
- Supports 1–16 levels

### 2.3 ROM Format

Standard 16-byte iNES 1.0 (NROM) or NES 2.0 (UNROM 512) header with no trainer:

```
Offset  Size  Description
0–3     4     "NES" + $1A
4       1     PRG size in 16 KB units (NROM: 2; UNROM 512: power of 2 in 4..=32)
5       1     CHR size in 8 KB units (NROM: 1; UNROM 512: 0 = CHR-RAM)
6       1     Flags 6 (bit 0 = mirroring: 1 vertical for H-scroll, 0 horizontal; bits 4–7 = mapper low)
7       1     Flags 7 (bits 4–7 = mapper high; bits 2–3 = $08 for NES 2.0 on mapper 30)
8–10    3     Zero
11      1     NES 2.0 CHR-RAM shift count ($09 = 32 KB on mapper 30; 0 on NROM)
12–15   4     Zero
16+     …     PRG-ROM
…       …     CHR-ROM (NROM only)
```

---

## 3. System Architecture

### 3.1 Pipeline

```
Idea + optional PNGs + optional ASCII/JSON levels
  → Planner (deterministic FNV-1a keyword rules → GameSpec JSON)
  → Asset Pipeline (built-in library + PNG quantizer/importer → 8 KB CHR + palettes)
  → Level Pipeline (ASCII/JSON parser or seeded generator → 1 KB column-major metatile data)
  → Assembly Engine (platformer / top-down / shmup, ca65-only)
  → Assembler / Linker (ca65 + ld65 → .nes + .dbg)
  → Validator (static checks + CRT checks + headless Mesen 2 Lua harness)
  → Output (.nes + .dbg + optional source, screenshot, GIF preview, report)
```

### 3.2 Components

#### 3.2.1 Planner

- Deterministic keyword/rule planner outputting a `GameSpec` JSON (the cacheable determinism boundary).
- Derives `mirroring` from scroll axis: horizontal scrolling (`platformer`, `shmup`) → `"vertical"` (bit 0 = 1); discrete rooms (`top-down`) → `"horizontal"` (bit 0 = 0).
- Validates `title` (1–28 font characters), genre, mapper, mirroring, level count (`1..=4` NROM, `1..=16` UNROM 512), screen/room count (`2..=8`), and built-in cast/theme names.

#### 3.2.2 Asset Pipeline

- Built-in tagged 16×16 ASCII sprite/tile library (`cat`, `robot`, `frog`, `knight`, `ship`; `slime`, `beetle`, `ghost`, `ufo`; `fish`, `coin`, `gem`, `key`; themes `grass`, `cave`, `snow`, `night`, `space`).
- PNG importer (`player.png`, `enemy.png`, `item.png`, `tiles.png`, max 1024×1024 before allocation):
  - **Sprite mode** (`backdrop = None`): preserves opaque black outlines on dark themes (`cave`, `night`, `space`).
  - **Background/item mode** (`backdrop = Some(bg)`): maps matching backdrop pixels to index 0 and luminance-sorts colors (`1`=brightest, `2`=mid, `3`=darkest) to match theme BG palettes.
  - 16×16-aligned `tiles.png` overrides metatiles `1..=9` directly (transparent 16×16 slots keep built-in art); `item.png` takes precedence for slot 6 (`MT_ITEM`).
- 2bpp CHR packer with 5×7 font, tile deduplication, and ≤ 256 BG tile budget enforcement.

#### 3.2.3 Level Format

- Stored as **16×16 metatile columns**, nibble-packed (8 bytes/column, 1024 bytes/level max, 15 rows × 16–128 columns).
- Collision and palette attributes are looked up from metatile ROM tables (`MT_COL`, `MT_PAL`).
- **ASCII** (`.txt`, multi-level separator `---`):
  - Platformer: `#` ground, `B` brick, `=` one-way platform, `^` spikes, `o` item, `E` enemy, `P` start, `X` exit, `c` cloud, `b` bush.
  - Top-down: `#` wall, `~` water, `D` locked door, `T` tree, `N` NPC, `o` item, `K` key, `E` enemy, `P` start, `X` exit, `b` decor.
  - Shmup (min 32 cols): `*` star1, `+` star2, `n` nebula, `A` asteroid, `E` enemy spawn, optional `P`/`X`.
- **JSON** (`.json`): single `LevelJson` object or array (`width`, `height`, `grid`, `entities`, `start`).

#### 3.2.4 Code Generator & Assembler

- Self-contained `ca65` assembly templates (`asm/platformer.s`, `asm/topdown.s`, `asm/shmup.s`) supporting both NROM and `-D MAPPER_30=1`.
- Emits `TITLE_STR` as hex bytes (no string interpolation, preventing `ca65` injection).
- `ld65` configs keep `CHR` as a separate PPU output region (not CPU address space), using `nrom.cfg` or dynamically generated UNROM 512 bank configs (4/8/16/32 banks).
- Uses exclusive private (`0700`) temp directories with OS-seeded entropy.

#### 3.2.5 Validator

- **Static checks**: iNES 1.0 / NES 2.0 header, power-of-2 PRG banks (≥ 2 for mapper 30), mirroring vs. `GameSpec`, fixed-bank vectors, `.dbg`-located ROM palette bytes (`$0D` / `>$3F`), CRT contrast/overscan, BG tile budget.
- **Dynamic checks (Mesen 2 `--testrunner`)**: runs in an isolated temporary `XDG_CONFIG_HOME` with Lua path escaping. Verifies `main_loop`, `ST_PLAY`, genre-specific inputs (platformer: right/jump/left; top-down: right/down/left/up/interact; shmup: scroll/fire), lag frames, ≤ 8 sprites/scanline, and palette RAM validity.

---

## 4. Genre Modules

- **Platformer**: left/right, variable jump, gravity, solid/one-way/hazard/item/exit metatiles, patrolling walkers, horizontal column-streaming scroll, sprite HUD, 5 APU SFX.
- **Top-Down**: 4-way movement, discrete multi-room transitions (`screens` rooms × 16 cols, destination collision check), walls/water/keys/locked doors, NPC talk & melee attack (8-bit wraparound-guarded), sprite HUD, 5 APU SFX.
- **Shmup**: 8-way bounded movement, continuous horizontal scroll backdrop (min 32 cols), player & enemy projectiles with symmetric AABB hitboxes, enemy waves, invulnerability blink, sprite HUD, 5 APU SFX.

---

## 5. Interfaces

### 5.1 CLI (`nes-forge`)

- `plan --idea <text> [--seed <n>] [-o <spec.json>]`
- `build (--idea <text> | --spec <spec.json>) [--assets <path>] [--levels <path>] [-o <out.nes>] [--dbg <out.dbg>] [--genre <g>] [--mapper <m>] [--seed <n>] [--source <dir>] [--validate] [--screenshot <png>] [--report <json|md>]` (writes sibling `.dbg` automatically alongside `-o`)
- `validate <rom.nes> [--dbg <file.dbg>] [--genre <g>] [--screenshot <png>] [--report <json|md>]`
- `preview <rom.nes> -o <out.png|gif> [--format png|gif] [--genre <g>] [--frames <n>]`
- `flash <rom.nes> [--target everdrive|inlretro|powerpak|nesmaker] [--dbg <file.dbg>] [--json]` (warns honestly when `.dbg` is missing)
- `mcp [--root <dir>]` (sandboxes all file R/W inside `--root`, defaulting to CWD; caps line and text-file sizes)

### 5.2 MCP Server

JSON-RPC 2.0 over stdio exposing `nes_forge_plan`, `nes_forge_build`, `nes_forge_validate`, and `nes_forge_preview`, all path-sandboxed to `--root` with symlink protection and bounded reads.

---

## 6. Runtime Engine & Frame Budget

- **Hardware-safe Reset**: `sei`, `cld`, disable frame IRQ (`$4017=$40`) and DMC IRQ (`$4010=0`), wait 2 vblanks, clear RAM, hide OAM sprites (`Y=$FF`), upload CHR-RAM on mapper 30, load palettes & nametable, enable NMI.
- **NMI / Main split**: NMI only runs OAM DMA (513 cycles), flushes the bounded VRAM update buffer, sets scroll (keeping NMI off when `mask_sh == 0`), and clears the frame flag — staying comfortably under the ~2,273-cycle NTSC vblank limit. Main loop runs input, physics, AI, OAM fill, and column streaming inside the ~27,000-cycle active-frame budget; overruns increment `lag_count`.
- **Audio & HUD**: 5 fixed APU SFX (pulse/noise channels, no music) and sprite-based score/lives/key HUD positioned inside the CRT title-safe overscan area (`y=11`, `x=16..=218`).

---

## 7. Dependencies & Verification

- **Rust** (`clap`, `serde`, `serde_json`, `png`, `gif`) — single orchestration binary with pure-Rust SHA-256 and Base64.
- **cc65** (`ca65` / `ld65`) — assembler and linker.
- **Mesen 2.1.1** (SHA-256 pinned in `scripts/setup.sh`) — headless validator and PNG/GIF preview capture.
- **CI gate** (`.github/workflows/ci.yml`): `cargo clippy --all-targets -- -D warnings`, `cargo test`, and **100.00% Rust line and function coverage** via `llvm-cov`.

---

## 8. Resolved Design Decisions (formerly §12 Open Questions)

1. **Orchestration language**: Rust (single binary, strict type safety, zero runtime interpreter dependency).
2. **Primary headless validator**: Mesen 2 (`--testrunner` with isolated `XDG_CONFIG_HOME`).
3. **Code templates**: `ca65` assembly only (no C/cc65 dual surface).
4. **NMI cycle budget**: Fixed NMI/main split with bounded column/patch VRAM buffer (~1,000 cycles/frame).
5. **CHR-RAM animation**: Deferred; animation uses sprite frame swaps and metatile updates.
6. **Asset generation**: Deterministic built-in library + PNG importer (external model-assisted art enters as PNG).

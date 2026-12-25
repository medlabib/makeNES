# NES Forge — PRD Review & Phase 1 Implementation Plan

Reviewed: `NES_Forge_PRD.md` v0.1 · Target repo: `medlabib/makeNES` (currently empty)
Toolchain check on this VM: `cc65 2.19` and `fceux 2.6.5` are available via apt; Python 3.12 and Rust 1.100 are installed.

---

## Part A — PRD Review

### A1. Correctness issues (fix before building)

| # | Section | Issue | Recommended fix |
|---|---------|-------|-----------------|
| 1 | 3.2.1 GameSpec | A **side-scrolling** platformer is shown with `"mirroring": "horizontal"`. Horizontal scrolling needs the nametables side by side, which is **vertical mirroring** (iNES flag 6, bit 0 = 1). With horizontal mirroring, scrolling glitches visibly. | Have the planner derive mirroring from the scroll axis: horizontal scroll → `vertical`, vertical scroll → `horizontal`. Don't expose it as an independent knob in Phase 1. |
| 2 | 7.2 Main loop | All game logic (player/entities) runs **inside NMI**, and the main loop does nothing. That contradicts the "wait for NMI flag" pattern, risks NMI re-entrancy on slow frames, and makes the 2273-cycle rule impossible to meet. | Use the standard split. **NMI:** OAM DMA, flush the VRAM update buffer, set scroll, set the frame flag. **Main:** read input, update game state, fill the OAM shadow and VRAM buffer, then wait for the flag. |
| 3 | 8 Frame-time rule | "NMI handler ≤ ~2273 cycles" mixes up two things. ~2273 cycles is the NTSC **vblank** window (20 lines × 113.67). Only the PPU-write part has to fit inside it. A whole frame is about 29,780 cycles. | Two rules. (a) Vblank work (OAM DMA 513 cycles + buffer flush + scroll) stays under about 2,000 cycles, checked statically from the buffer size limit. (b) Main-loop logic stays under about 27,000 cycles per frame; if it goes over, the emulator check reports a lag frame. |
| 4 | 6.4 Level | `nametable: [960]u8` and `collision: [960]u8` per level, plus `width: u8` in tiles. Raw nametables take 1 KB per screen, so 32 KB of PRG fills fast. Width in tiles caps a level at 255 tiles (under 8 screens). A 960-byte collision map doesn't fit in RAM for scrolling levels. | Store levels as **metatile columns**: 15 bytes per 16-px column, 240 bytes per screen. Take collision from metatile attributes in ROM instead of a separate map. Measure width in metatile columns (`u16`), or in screens. |
| 5 | 2.2 / 2.3 UNROM 512 | The PRD leaves out the details mapper 30 needs: CHR-RAM, so header CHR = 0; the last 16 KB bank fixed at `$C000`; banked segments in the linker config; a **NES 2.0 header** for CHR-RAM sizes above 8 KB and for battery/self-flash variants. | Specify a NES 2.0 header for mapper 30 and one ld65 config per mapper. Keep plain iNES 1.0 for NROM. Defer all of this to Phase 2. |
| 6 | 3.2.5 Linker | `CHR: $0000–$1FFF (PPU)` is listed as a CPU memory segment. In ld65 it's a separate output region that contributes no CPU addresses. | Clarify in the config: `MEMORY { HDR, PRG (start=$8000), CHR (start=$0000, file=%O) }`. |
| 7 | 2.1 / 3.2.2 Sprites | "≤ 64 total" mixes up **OAM entries** (64 hardware sprites on screen) with **sprite tiles** (up to 256 in the sprite pattern table). | Track two budgets: `oam_budget` (≤ 64, with headroom for flicker) and `sprite_tile_budget` (≤ 256). |
| 8 | 7.1 Memory map | Zero-page addresses are fixed by hand, and entities get only 32 bytes. | Let ca65 allocate zero page (`.segment "ZEROPAGE"` + `.res`). Put entities in a struct-of-arrays at `$0300` (for example 16 slots × 8 fields). The map file then documents the layout. |
| 9 | 7.3 / Reset | Init steps that real hardware needs are missing. | Reset must: `sei`, `cld`; `$4017=$40` (frame IRQ off); `$4010=0` (DMC IRQ off); wait for 2 vblanks; clear RAM; hide all sprites (Y=$FF) before the first DMA. |

### A2. Gaps / ambiguities

1. **Determinism vs. "idea" input.** If the planner (or asset generation) uses an LLM, the same idea won't give the same ROM. Define determinism as **same GameSpec + assets + seed + pinned cc65 version → byte-identical ROM**. The planner output (`GameSpec`) is the cacheable boundary. Every procedural step uses a seeded PRNG.
2. **Level text format is undefined** (`--levels level1.txt`). Proposed ASCII legend: `#` solid, `=` one-way platform, `^` hazard, `o` collectible, `E` walker enemy, `P` player start, `X` exit, `.` empty. 15 rows, any number of columns, one character per 16×16 metatile.
3. **Audio is not mentioned.** It isn't a goal or a non-goal. Recommendation: Phase 1 ships 3–4 fixed SFX (jump, collect, hurt, win) on the pulse and noise channels. No music until a later phase.
4. **HUD under scrolling.** A static HUD with a scrolling playfield needs a sprite-0 split. Phase 1 can draw score and lives as sprites, which costs about 4–6 OAM entries and avoids raster timing work.
5. **Validator feasibility.** FCEUX has no true headless mode; it needs `xvfb-run` plus a Lua script. Mesen 2's `--testrunner` mode is genuinely headless and scriptable. It is not in apt, so it needs a release download (.NET/SDL). Many checks don't need an emulator at all: header, vectors, size, palette `$0D`, tile budget, and per-scanline sprite counts from OAM dumps.
6. **Palette legality.** `$0D` ("blacker than black") can upset sync on some TVs. That check is cheap, so move it from Phase 4 into the Phase 1 validator.
7. **Success criterion 6 (real hardware)** can't be checked in CI. Move it to Phase 4. Until then, accept Mesen 2's cycle-accurate emulation, plus the hardware-safe init in A1 #9, as the proxy.
8. **"or C via cc65"** in 3.2.4 doubles the template surface. Recommendation: assembly-only templates through Phase 3.
9. **Asset generation realism.** Procedurally generating a recognizable "cat" at 16×16 in 3 colors is unreliable. Ship a small **tagged built-in sprite/tile library**: cat, fish, slime, bat, brick, grass, cloud, and so on, plus palette variants. The planner picks from it by keyword.

### A3. Answers to the open questions (§12)

| Question | Recommendation | Rationale |
|----------|----------------|-----------|
| NMI cycle budget | Cap the VRAM update buffer at about 64 bytes per frame. A typical scroll frame: OAM DMA 513 + one 30-tile column (unrolled, about 8 cycles/byte ≈ 250) + 8 attribute bytes (about 100) + scroll/overhead (about 100) ≈ **1,000 cycles**, well under 2,273. | Comes for free from the NMI/main split in A1 #2. |
| CHR-RAM animation in Phase 1? | **Defer.** NROM uses CHR-ROM. Animate by changing sprite tile indices and swapping BG metatiles. | Keeps Phase 1 on mapper 0 with no extra upload code. |
| Orchestration language | **Python** for Phases 1–3: Pillow for PNG, the official MCP SDK, fast iteration. Keep the core pure and deterministic so a later Rust port stays possible. | ca65/ld65 is an external dependency either way, so a single Rust binary gains less than it seems. |
| Procedural vs. model-assisted assets | **Procedural + built-in library by default** (deterministic). Model-assisted generation is an optional step that outputs a PNG, which then goes through the same quantizer. | Determinism holds at the spec+assets boundary. |

---

## Part B — Phase 1 Implementation Plan (Platformer, NROM, CLI)

### B1. Repository layout

```
makeNES/
├── pyproject.toml              # package `nes_forge`, console script `nes-forge`
├── docs/PRD.md, docs/REVIEW_AND_PLAN.md
├── scripts/setup.sh            # apt install cc65; optional Mesen2 download
├── nes_forge/
│   ├── cli.py                  # build / plan / validate subcommands
│   ├── spec.py                 # GameSpec dataclass + JSON Schema
│   ├── planner.py              # rule-based idea → GameSpec (seeded)
│   ├── assets/
│   │   ├── nes_palette.py      # 64-color master palette
│   │   ├── chr.py              # 2bpp tile encode/decode, CHR packer, dedupe
│   │   ├── metatiles.py        # 16×16 metatiles + collision + palette
│   │   └── library/*.txt       # built-in ASCII-art tiles/sprites (tagged)
│   ├── levels/
│   │   ├── ascii.py            # parse ASCII legend (A2 #2)
│   │   ├── generate.py         # seeded procedural level when none is given
│   │   └── encode.py           # metatile columns + attribute tables
│   ├── codegen/
│   │   ├── runtime/*.s         # reset, nmi, ppu buffer, input, oam, sfx
│   │   ├── platformer/*.s      # physics, collision, walker, pickups, camera
│   │   ├── nrom.cfg            # ld65 config
│   │   └── emit.py             # writes generated data .inc files
│   ├── toolchain.py            # runs ca65/ld65, checks the pinned version
│   └── validate/
│       ├── static.py           # header, vectors, size, $0D, tile budgets
│       ├── emulator.py         # Mesen2 testrunner or FCEUX+xvfb Lua harness
│       └── report.py           # JSON + Markdown report, screenshots
├── examples/cat.json, examples/level1.txt
└── tests/                      # pytest: unit + golden-ROM hash + emulator
```

### B2. Milestones

```mermaid
flowchart LR
  M0["M0 Toolchain + hello ROM"] --> M1["M1 Runtime"]
  M1 --> M2["M2 Assets + static level"]
  M2 --> M3["M3 Platformer engine"]
  M3 --> M4["M4 Planner + CLI"]
  M4 --> M5["M5 Validation + report"]
```

| Milestone | Deliverable | Done when |
|-----------|-------------|-----------|
| **M0** Toolchain | `setup.sh`, Python package skeleton, `nrom.cfg`, a hand-written ROM that shows a background color | ROM boots in the emulator; header and vector unit tests pass |
| **M1** Runtime | Hardware-safe reset, NMI with OAM DMA + VRAM buffer + scroll, controller read, frame flag | A sprite moves with the D-pad; the NMI fits the cycle budget (measured) |
| **M2** Assets + level | Tile library → CHR packer (dedupe, budget check), palette assignment, metatiles, ASCII level → nametable + attributes | A static one-screen level renders correctly; a bad palette or too many tiles makes the build fail |
| **M3** Platformer | Gravity/jump with fixed-point velocity, metatile collision (solid, one-way, hazard), walkers that reverse at walls and edges, collectibles + score, exit → win screen, horizontal scroll with column streaming (up to 8 screens), sprite HUD, 4 SFX | `examples/level1.txt` is playable end to end |
| **M4** Planner + CLI | Keyword/rule planner (genre, theme → library sprites, palette set, level count = 1, seed), `nes-forge build/plan` with flags `--idea --spec --levels --output --seed --source` | The same inputs, built twice, give the same SHA-256 (a test) |
| **M5** Validation | Static checks + emulator harness: reset label reached (from the ld65 `.dbg` file), holding Right for 60 frames changes `player_x`, A starts a jump, per-frame OAM dump → ≤ 8 sprites per scanline, lag-frame detection, PNG screenshot; `--validate` emits JSON + Markdown report | Criterion 1 ("simple platformer with a cat" → boots, left/right/jump work) passes in CI |

Phase 1 acceptance means PRD success criteria **1–4**. Criterion 5 (MCP) moves to Phase 3 and criterion 6 (hardware) to Phase 4, matching §11.

### B3. Decisions I need from you

> [!IMPORTANT]
> 1. **Language:** Python, as recommended, or Rust?
> 2. **Validator emulator:** Mesen 2 testrunner, which needs a GitHub release download onto the VM, or FCEUX from apt under `xvfb-run`? I'd use **Mesen 2 as primary and FCEUX as fallback**.
> 3. **Scope additions to Phase 1:** horizontal scrolling (the PRD lists it under the platformer module, but Phase 1 says "single level"), basic SFX, and a sprite HUD. I'd include all three. A single level can still be several screens wide.
> 4. **PRD edits:** should I also update `docs/PRD.md` with the fixes in A1 (for example the mirroring correction), or keep the PRD as written and track the changes only in this review?

Once you approve, I'll start at M0 and commit locally, milestone by milestone, without pushing.

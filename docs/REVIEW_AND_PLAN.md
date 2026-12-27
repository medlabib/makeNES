# makeNES: PRD Review and Phase 1 Implementation Plan

Reviewed: `PRD.md` v0.1 · Target repo: `medlabib/makeNES` (initially empty)

> Historical review of the initial compiler plan. The original findings and decisions are retained below. See the [current roadmap](ROADMAP.md) and [engine architecture](wiki/Engine-Architecture.md) for the implemented system.
Toolchain check on VM at review time: `cc65 2.19` and `fceux 2.6.5` available via apt; Python 3.12 and Rust 1.100 installed.

---

## Part A: PRD Review

### A1. Correctness issues (fix before building)

| # | Section | Issue | Recommended fix |
|---|---|---|---|
| 1 | 3.2.1 GameSpec | A side-scrolling platformer is shown with `"mirroring": "horizontal"`. Horizontal scrolling needs nametables side by side, which is vertical mirroring (iNES flag 6, bit 0 = 1). Horizontal mirroring causes visible scroll glitches. | Derive mirroring from scroll axis: horizontal scroll -> `vertical`, vertical scroll -> `horizontal`. Keep it internal in Phase 1. |
| 2 | 7.2 Main loop | All game logic (player/entities) runs inside NMI while the main loop does nothing. That contradicts "wait for NMI flag", risks NMI re-entrancy on slow frames, and breaks the 2,273-cycle limit. | Use the standard split. NMI: OAM DMA, flush VRAM update buffer, set scroll, set frame flag. Main: read input, update game state, fill OAM shadow and VRAM buffer, wait for flag. |
| 3 | 8 Frame-time rule | "NMI handler <= ~2,273 cycles" mixes two limits. ~2,273 cycles is the NTSC vblank window (20 lines x 113.67). Only PPU writes must fit inside it. A full frame is ~29,780 cycles. | Two rules: (a) vblank work (OAM DMA 513 cycles + buffer flush + scroll) stays under ~2,000 cycles, checked statically from the buffer size limit; (b) main-loop logic stays under ~27,000 cycles/frame or the emulator reports a lag frame. |
| 4 | 6.4 Level | `nametable: [960]u8` and `collision: [960]u8` per level plus `width: u8` in tiles. Raw nametables eat 1 KB per screen, tile width caps levels at 255 tiles (<8 screens), and a 960-byte collision map does not fit in RAM for scrolling levels. | Store levels as metatile columns: 15 bytes per 16 px column (240 bytes per screen). Look up collision from metatile attributes in ROM. Measure width in metatile columns (`u16`) or screens. |
| 5 | 2.2 / 2.3 UNROM 512 | Omits mapper 30 requirements: CHR-RAM (header CHR = 0), last 16 KB bank fixed at `$C000`, banked linker segments, and NES 2.0 header for CHR-RAM > 8 KB or battery/self-flash variants. | Specify a NES 2.0 header for mapper 30 and one `ld65` config per mapper. Keep iNES 1.0 for NROM. Defer to Phase 2. |
| 6 | 3.2.5 Linker | `CHR: $0000-$1FFF (PPU)` is listed as a CPU memory segment. In `ld65` it is a separate output region with no CPU addresses. | Clarify in config: `MEMORY { HDR, PRG (start=$8000), CHR (start=$0000, file=%O) }`. |
| 7 | 2.1 / 3.2.2 Sprites | "<= 64 total" conflates OAM entries (64 hardware sprites on screen) with sprite tiles (up to 256 in the pattern table). | Track two budgets: `oam_budget` (<= 64, headroom for flicker) and `sprite_tile_budget` (<= 256). |
| 8 | 7.1 Memory map | Zero-page addresses are hardcoded, and entities get only 32 bytes. | Let `ca65` allocate zero page (`.segment "ZEROPAGE"` + `.res`). Put entities in a struct-of-arrays at `$0300` (e.g. 16 slots x 8 fields). The map file documents layout. |
| 9 | 7.3 / Reset | Hardware-required init steps are missing. | Reset must: `sei`, `cld`; `$4017=$40` (frame IRQ off); `$4010=0` (DMC IRQ off); wait 2 vblanks; clear RAM; hide all sprites (`Y=$FF`) before the first DMA. |

### A2. Gaps and ambiguities

1. Determinism vs. "idea" input. If planning or art uses an LLM, the same idea produces different ROMs. Define determinism as identical `GameSpec` + assets + seed + pinned `cc65` -> byte-identical ROM. `GameSpec` is the cacheable boundary, and procedural steps use a seeded PRNG.
2. Level text format is undefined (`--levels level1.txt`). Proposed ASCII legend: `#` solid, `=` one-way platform, `^` hazard, `o` collectible, `E` walker enemy, `P` start, `X` exit, `.` empty (15 rows, 1 char per 16x16 metatile).
3. Audio is omitted. Ship 3 to 4 fixed SFX (jump, collect, hurt, win) on pulse and noise in Phase 1; add music later.
4. HUD under scrolling needs a Sprite 0 split. Phase 1 draws score and lives as sprites (4 to 6 OAM entries) to avoid raster timing work.
5. Validator feasibility. FCEUX needs `xvfb-run` plus a Lua script; Mesen 2 `--testrunner` is headless and scriptable, downloaded from a release (.NET/SDL). Static checks cover header, vectors, size, palette `$0D`, tile budget, and per-scanline sprite counts from OAM dumps.
6. Palette legality. `$0D` ("blacker than black") upsets sync on some TVs. Move that check into Phase 1.
7. Success criterion 6 (real hardware) cannot run in CI. Move it to Phase 4 and treat Mesen 2 plus hardware-safe init (A1 #9) as the proxy until then.
8. "or C via cc65" doubles template surface. Stick to assembly templates through Phase 3.
9. Asset generation realism. Generating a recognizable 16x16 3-color cat procedurally is unreliable. Ship a tagged built-in sprite/tile library (cat, fish, slime, bat, brick, grass, cloud) plus palette variants.

### A3. Answers to the open questions (§12)

| Question | Recommendation | Rationale |
|---|---|---|
| NMI cycle budget | Cap the VRAM update buffer around 64 bytes/frame. A scroll frame: OAM DMA 513 + one 30-tile column (unrolled, ~8 cycles/byte = 250) + 8 attribute bytes (~100) + scroll/overhead (~100) = ~1,000 cycles, under 2,273. | Follows directly from the NMI/main split in A1 #2. |
| CHR-RAM animation in Phase 1? | Defer. NROM uses CHR-ROM. Animate via sprite tile indices and BG metatile swaps. | Keeps Phase 1 on mapper 0 without upload code. |
| Orchestration language | Python for Phases 1 to 3 (later implemented in Rust per user choice). | `ca65`/`ld65` is an external dependency either way. |
| Procedural vs. model-assisted assets | Procedural + built-in library by default (deterministic). Model-assisted art outputs a PNG that feeds the same quantizer. | Keeps determinism at the spec+assets boundary. |

---

## Part B: Phase 1 Implementation Plan (Platformer, NROM, CLI)

### B1. Proposed repository layout (historical Phase 1 sketch)

```text
makeNES/
├── pyproject.toml              # package `makenes`, console script `makenes`
├── docs/PRD.md, docs/REVIEW_AND_PLAN.md
├── scripts/setup.sh            # apt install cc65; optional Mesen2 download
├── makenes/
│   ├── cli.py                  # build / plan / validate subcommands
│   ├── spec.py                 # GameSpec dataclass + JSON Schema
│   ├── planner.py              # rule-based idea -> GameSpec (seeded)
│   ├── assets/
│   │   ├── nes_palette.py      # 64-color master palette
│   │   ├── chr.py              # 2bpp tile encode/decode, CHR packer, dedupe
│   │   ├── metatiles.py        # 16x16 metatiles + collision + palette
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
|---|---|---|
| M0 Toolchain | `setup.sh`, package skeleton, `nrom.cfg`, minimal ROM showing a background color | ROM boots in emulator; header and vector tests pass |
| M1 Runtime | Hardware-safe reset, NMI with OAM DMA + VRAM buffer + scroll, controller read, frame flag | Sprite moves with D-pad; NMI fits cycle budget |
| M2 Assets + level | Tile library -> CHR packer (dedupe, budget check), palette assignment, metatiles, ASCII level -> nametable + attributes | Static one-screen level renders; bad palette or excess tiles fails build |
| M3 Platformer | Gravity/jump with fixed-point velocity, metatile collision, walkers, collectibles + score, exit -> win screen, column streaming (up to 8 screens), sprite HUD, 4 SFX | `examples/level1.txt` is playable start to finish |
| M4 Planner + CLI | Keyword/rule planner, `makenes build/plan` with `--idea --spec --levels --output --seed --source` | Same inputs built twice produce identical SHA-256 |
| M5 Validation | Static checks + emulator harness (reset label, Right input moves `player_x`, A jumps, OAM <= 8 sprites/scanline, lag check, PNG screenshot, JSON + Markdown report) | Criterion 1 passes in CI |

Phase 1 acceptance covers PRD success criteria 1 to 4. Criterion 5 (MCP) moves to Phase 3 and criterion 6 (hardware) to Phase 4.

### B3. Open decisions at review time

> [!IMPORTANT]
> 1. Language: Python, as originally proposed, or Rust? (Decided: Rust.)
> 2. Validator emulator: Mesen 2 testrunner or FCEUX under `xvfb-run`? (Decided: Mesen 2 primary.)
> 3. Phase 1 scope additions: horizontal scrolling, basic SFX, and sprite HUD. (Included.)
> 4. PRD edits: update `docs/PRD.md` with A1 fixes or keep as written? (Updated.)


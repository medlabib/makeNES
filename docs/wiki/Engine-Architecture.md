# Engine Architecture

All three game engines are written in hand-tuned **6502 assembly** (`ca65`/`ld65`) embedded directly into the Rust binary via `include_str!`.

## Rust Pipeline Modules (`src/`)

| Module | Responsibility |
|--------|----------------|
| `spec.rs` | `GameSpec` schema, validation, and deterministic rule-based `plan` |
| `art.rs` | Built-in 5×7 font, 16×16 ASCII metatiles, actors, flyer, and 8 themes |
| `palette.rs` | NTSC 2C02 master palette, OKLab conversion/distance, saliency-aware extraction |
| `art_gen.rs` | Chroma stripping, shared-scale normalization, Bayer dither, auditing, checkerboard previews |
| `png_import.rs` | Bounded PNG decoder (`MAX_PNG_DIM = 2048`) and sprite/tilesheet slicer |
| `chr.rs` | 2bpp CHR tile encoder, deduplication, BG/SPR packing, per-level palette tables |
| `level.rs` | ASCII/JSON parsers, procedural generator, column-major encoder, `lint_platformer` BFS |
| `build.rs` | Linker config generator, `data.inc` emitter, `ca65`/`ld65` runner, SHA-256 hashing |
| `validate.rs` | Static iNES/NES 2.0 checks, `.dbg` parser, isolated headless Mesen 2 Lua harness |
| `preview.rs` | Mesen 2 PNG/GIF frame capture and GIF encoder |
| `hardware.rs` | Flash-cart compatibility plans (`everdrive`, `inlretro`, `nesmaker`, `powerpak`) and CRT checks |
| `mcp.rs` | Sandboxed JSON-RPC 2.0 stdio MCP server |
| `cli.rs` | `clap` CLI subcommand parser and dispatcher |

## Mappers & Memory Layout

- **NROM-256 (Mapper 0, iNES 1.0):** `32 KB` fixed PRG (`$8000-$FFFF`) + `8 KB` CHR-ROM (40,976 bytes total). Holds up to `4` levels.
- **UNROM 512 (Mapper 30, NES 2.0):** `64 KB–512 KB` PRG (`4/8/16/32` switchable `16 KB` banks at `$8000-$BFFF` + fixed `$C000-$FFFF` bank) + `32 KB` CHR-RAM (bank 0 stores `8 KB` `CHR_DATA` uploaded on reset). Bus-conflict safe via identity `BANK_TABLE`.
- **RAM map:** `$0000-$00FF` `ZEROPAGE` · `$0200-$02FF` `OAM` · `$0300-$03FF` `BSS` · `$0400-$07FF` `LEVEL` (`128 cols × 8 bytes`, 2 metatiles/byte).

## 6502 Engines (`asm/`)

All three engines share a **4-channel NES 2A03 APU driver** (Pulse 1 lead, Pulse 2 harmony/arp, Triangle bass, Noise drums, win/defeat jingles, per-channel SFX ducking), **Start-to-pause** with a `PAUSE` sprite banner, and procedural **`$E0..=$EF` BG3 backdrops** baked into Pattern Table 0.

- **`platformer.s`** — momentum acceleration, B-button sprint & directional Star Bolt projectile, 6-frame coyote time & jump buffer, variable jump height, 2px ceiling corner nudging, wall-snap borrow & pit-wrap carry guards, 3-frame jump pose, bidirectional column-streaming camera, ground walkers + sine-bobbing Moon Bat flyers (`SPR3`), forgiving stomp + 12-frame invuln + death hop, per-level biome palettes, HUD stage indicator (`1-N`), star/cloud/castle/mist skyline (`$E0..=$EF`), C-minor 4-channel BGM.
- **`topdown.s`** — 4-directional room exploration with diagonal speed normalization (`spd_sub`), keys & locked doors, NPC interaction, melee attack, hazards, enemy X-wrap guards, invulnerability blink frames, score, HUD key/heart counter, chamfered dungeon flagstone floor (`$E0..=$EB`) & gatehouse title torches (`$EC..=$EF`), D-Dorian 4-channel BGM.
- **`shmup.s`** — 8-directional flight with diagonal speed normalization (`$0200` cardinal vs `$016A` diagonal), `A`/`B` fire, 1px OAM bullet Y alignment, auto-scrolling starfield/nebula/ringed-planet/girder streaming (`$E0..=$EF`), player laser & enemy plasma orbs, blinking saucer drones, score/lives HUD, E-minor 4-channel arcade BGM.

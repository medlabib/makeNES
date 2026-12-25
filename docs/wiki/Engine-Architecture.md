# Engine Architecture

All three game engines are written in hand-tuned **6502 assembly** (`ca65`/`ld65`) embedded directly into the Rust binary via `include_str!`.

## Rust Pipeline Modules (`src/`)

| Module | Responsibility |
|--------|----------------|
| `spec.rs` | `GameSpec` schema, validation (`story_line`, `npc_text`, `ending_text`, `room_cols`, `music`), and starter `plan` |
| `music.rs` | NTSC 2A03 note/drum compiler emitting 3-song 64-step `data.inc` tables and jingles |
| `art.rs` | Built-in 5×7 font, 13-slot metatiles, actors, flyer, boss, VFX, icons, and 8 themes |
| `palette.rs` | NTSC 2C02 master palette, OKLab conversion/distance, saliency-aware extraction |
| `art_gen.rs` | Chroma stripping, shared-scale normalization, Bayer dither, auditing, checkerboard previews |
| `png_import.rs` | Bounded PNG decoder (`MAX_PNG_DIM = 2048`) and sprite/boss/tilesheet slicer |
| `chr.rs` | 2bpp CHR tile encoder, deduplication, BG/SPR packing (`$A0..=$B7` VFX/icons/boss), per-level palettes |
| `level.rs` | ASCII/JSON parsers (`mt 0..=12`, `kind 0..=4`), procedural generator, `lint_platformer`, `lint_topdown_with_rooms` |
| `build.rs` | Linker config generator, `data.inc`/`config.inc` emitter, `ca65`/`ld65` runner, SHA-256 hashing |
| `validate.rs` | Static iNES/NES 2.0 checks, `.dbg` parser, headless Mesen 2 harness, `emu_audio`, `ReplaySpec`/`validate_replay` |
| `preview.rs` | Mesen 2 PNG/GIF frame capture and GIF encoder |
| `hardware.rs` | Flash-cart compatibility plans (`everdrive`, `inlretro`, `nesmaker`, `powerpak`) and CRT checks |
| `mcp.rs` | Sandboxed JSON-RPC 2.0 stdio MCP server (`music`, `replay`) |
| `cli.rs` | `clap` CLI subcommand parser and dispatcher (`--music`, `--replay`) |

## Mappers & Memory Layout

- **NROM-256 (Mapper 0, iNES 1.0):** `32 KB` fixed PRG (`$8000-$FFFF`) + `8 KB` CHR-ROM (40,976 bytes total). Holds up to `4` levels.
- **UNROM 512 (Mapper 30, NES 2.0):** `64 KB–512 KB` PRG (`4/8/16/32` switchable `16 KB` banks at `$8000-$BFFF` + fixed `$C000-$FFFF` bank) + `32 KB` CHR-RAM (bank 0 stores `8 KB` `CHR_DATA` uploaded on reset). Bus-conflict safe via identity `BANK_TABLE`.
- **RAM map:** `$0000-$00FF` `ZEROPAGE` · `$0200-$02FF` `OAM` · `$0300-$03FF` `BSS` · `$0400-$07FF` `LEVEL` (`128 cols × 8 bytes`, 2 metatiles/byte).

## 6502 Engines (`asm/`)

All three engines share a **data-driven 3-song 64-step 4-channel NES 2A03 APU driver** (`main`, `alt`, `boss` + `ENV_LEAD`/`ENV_HARM` volume decay + `JINGLE_1UP` + per-channel SFX ducking), non-blocking palette fade-in & shimmer, hitstop + 2-slot explosion VFX pool, **2P alternating mode** (`JOY1,x` toggled via `SELECT`), **HI-SCORE / 1-UP**, Game Over Continue & Victory Ending screens (`ST_END`), **Start-to-pause**, and procedural **`$E0..=$EF` BG3 backdrops**.

- **`platformer.s`** — momentum & B-sprint, Star Bolt, coyote time + jump buffer, variable jump height, 2px ceiling corner nudge, `?` blocks, breakable bricks, checkpoints, moving platforms, walkers/flyers/jumpers/bosses with HP pips, per-level biome palettes, skyline backdrop.
- **`topdown.s`** — 4/8-way exploration with diagonal normalization, **2D multi-room grids (`ROOM_COLS`)**, directional sword slash, bordered NPC dialogue box (`ST_DIALOG`), treasure chests (`C`) & heart drops, keys & locked doors, patrollers/wisps/armored guards/bosses with aimed fireballs & HP pips, flagstone/torch backdrop.
- **`shmup.s`** — 8-way flight with diagonal normalization, `A`/`B` fire, collidable & destructible asteroids, weapon upgrades (rapid/3-way spread) & shield orb, sine drones/dive-bombers/heavy cruisers/bosses with spread orbs & HP pips, per-level palettes, starfield/nebula/planet/girder backdrop.

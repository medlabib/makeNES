# Engine Architecture

The twelve engines and their shared runtime are written in 6502 assembly. Rust embeds them via `include_str!`, prepares per-game data and configuration, and invokes ca65 and ld65 to produce a cartridge ROM.

## Rust Pipeline Modules (`src/`)

| Module | Responsibility |
|---|---|
| `spec.rs` | `GameSpec` schema, validation (`story_line`, `npc_text`, `ending_text`, `dialogues`, `cutscenes`, `endings`, `rules`, `room_cols`, `music`, `mechanics`, `stage_overrides`, `mmc3`), and starter `plan` |
| `rules.rs` | `GameRules` schema, safety validation (`low` jump vs high gravity), BCD conversion, and `config.inc` constant emitter across all 12 engines |
| `mechanics.rs` | Validates native abilities, behaviors, objectives, interactions, animation and boss phases |
| `stage.rs` | Resolves per-stage palette, song and ordinary enemy behavior overrides |
| `story.rs` | Word-wrapped `26x3` multi-page dialog encoder (`$FE`/`$FD`/`$00`), narrative validation (`after_level: 0` intro, `cutscenes[].flag_set`), `analyze_story_graph` (`story_lint`), `template_story`, and `story_flags`/`NPC_TEXT_LO/HI`/`CUTSCENE_*`/`ENDING_*` emitter |
| `music.rs` | NTSC 2A03 note/drum compiler expanding 8-, 16-, 32- and 64-step patterns into three native 64-step songs and jingles |
| `art.rs` | Built-in 43-glyph 5x7 font (with `?` and `,`), 13-slot metatiles (incl. racing, football, basketball surfaces + `$B8..$BC` sport sprites), actors (`car`, `fighter`, `footballer`, `hooper`, etc.), flyer, boss, VFX, icons, 32x32 symmetric title/ending emblems, and 8 themes |
| `palette.rs` | NTSC 2C02 master palette, OKLab conversion/distance, saliency-aware extraction |
| `art_gen.rs` | Chroma stripping, shared-scale normalization, Bayer dither, sprite checks, checkerboard previews |
| `png_import.rs` | Bounded PNG decoder (`MAX_PNG_DIM = 2048`), sprite/boss/tilesheet slicer, and `import_screen_art` (`title.png`/`ending.png`, max `128x32`, `<= 48` deduplicated tiles) |
| `chr.rs` | 2bpp CHR tile encoder, deduplication, BG/SPR packing (screen art keeps `$C0..=$C7` last for MMC3 road tiles), per-level palettes, and 16 KB MMC3 CHR-ROM builder (`build_mmc3_chr_rom`, Bank 15 celebration flash) |
| `level.rs` | ASCII/JSON parsers and exporters (`to_ascii`, `to_json_obj`) across all genres, 4 racing circuit templates, `generate_campaign_level`, and `lint_levels_for_genre` |
| `build.rs` | Linker config generator (`nrom`, `uxrom`, `unrom512`, `mmc3`), `data.inc`/`config.inc` emitter (`TITLE_ART_*`, `END_ART_*`, `rules`), `ca65`/`ld65` runner, SHA-256 hashing |
| `validate.rs` | Static iNES/NES 2.0/MMC3 checks, `.dbg` parser, `append_level_lint`/`append_story_lint`, headless Mesen 2 harness (Port 1 + Port 2, `emu_steer`, `emu_attack`, `emu_road_advance`, `emu_mmc3_irq`, `emu_ball_flight`, `emu_shot_arc`, `emu_dmc_audio`), `ReplaySpec`/`validate_replay` |
| `iteration.rs` | Agent-facing asset and resource audits, symbol inspection and replay playtests |
| `preview.rs` | Mesen 2 PNG/GIF/strip frame capture and encoder across all 12 genres |
| `hardware.rs` | Flash-cart guides (`everdrive`, `inlretro`, `nesmaker`, `powerpak`) for Mappers 0, 2, 4, and 30, plus CRT checks |
| `mcp.rs` | Sandboxed JSON-RPC 2.0 stdio MCP server (`music`, `replay`, `strip`, `title.png`/`ending.png` checks, `level_issues`/`story_issues`, all 12 genres) |
| `cli.rs` | `clap` CLI subcommand parser and dispatcher (`plan`, `build`, `validate`, `preview`, `flash`, `art`, `story`, `level`, `mcp`) |

## Mappers and Memory Layout

- NROM-256 (Mapper 0, iNES 1.0): `32 KB` fixed PRG (`$8000-$FFFF`) + `8 KB` CHR-ROM (40,976 bytes total). Holds up to `4` levels.
- UxROM (Mapper 2, iNES 1.0): fixed `128 KiB` PRG (seven switchable 16 KiB banks and one fixed final bank) + `8 KiB` CHR-RAM. CHR data uploads from bank 0 on reset, and levels 7+ use a later PRG bank. Shares the identity `BANK_TABLE` bus-conflict protection with Mapper 30. No battery save, CHR banking or scanline IRQ. Pseudo3d requires MMC3.
- UNROM 512 (Mapper 30, NES 2.0): `64 KB-512 KB` PRG (`4/8/16/32` total `16 KB` banks; all but the final bank switch at `$8000-$BFFF`, the final bank is fixed at `$C000-$FFFF`) + `32 KB` CHR-RAM (bank 0 stores `8 KB` `CHR_DATA` uploaded on reset). Bus-conflict safe via identity `BANK_TABLE`.
- MMC3 (Mapper 4 / TxROM, iNES 1.0): `64 KB` PRG (switchable `8 KB` banks at `$8000-$9FFF` + fixed `$C000-$FFFF` with `DMC` at `$FC00`) + `16 KB` CHR-ROM (`2 KB` BG / `1 KB` SPR live bank swaps) + `8 KB` battery-backed PRG-RAM (`$6000-$7FFF`) + scanline IRQ counter (`$C000-$E001`). 81,936 bytes total.
- RAM map: `$0000-$00FF` `ZEROPAGE`, `$0200-$02FF` `OAM`, `$0300-$03FF` `BSS` (includes `story_flags[8]`), `$0400-$07FF` `LEVEL` (`128 cols x 8 bytes`, 2 metatiles/byte), `$6000-$7FFF` `SRAM` (MMC3).

## 6502 Engines and Shared Runtime (`asm/`)

Shared includes:
- `story_runtime.inc`: 64-bit `story_flags[8]`, multi-page `26x3` wrapped text box (`draw_wrapped_page`), `try_start_intro_cutscene` (`after_level == 0`) and `ST_CUTSCENE` intermissions with `CUTSCENE_FSET`, conditional `select_ending_ptr`, and `draw_title_art`/`draw_ending_art`/`draw_screen_art` (BG2 quadrant RMW attribute pass).
- `stage_a_common.inc`: simultaneous 2P controller polling (`JOY1`/`JOY2`), Sprite 0 hit split HUD, variable metasprite renderer (`draw_metasprite`) + OAM rotation, and 16-angle `COS_16`/`SIN_16` LUTs.
- `mmc3_runtime.inc`: `$8000/$8001` PRG/CHR banking, `$C000-$E001` scanline IRQs, checksummed `$6000-$7FFF` battery PRG-RAM save/load, and APU DMC (`$4010-$4013`) 1-bit DPCM samples at `$FC00`.

Twelve engines:
- `platformer.s`: momentum and B-sprint, Star Bolt, coyote time and jump buffer, variable jump height, 2 px ceiling corner nudge, `?` blocks, breakable bricks, checkpoints, moving platforms, walkers/flyers/jumpers/bosses with HP pips, per-level biome palettes, cutscenes/multi-endings, skyline backdrop.
- `topdown.s`: 4/8-way movement with diagonal normalization, 2D multi-room grids (`ROOM_COLS`), directional sword slash, multi-page `26x3` NPC dialogue (`NPC_TEXT_LO/HI` + `story_flags`), treasure chests (`C`) and heart drops, keys and locked doors, patrollers/wisps/armored guards/bosses, cutscenes/multi-endings.
- `shmup.s`: 8-way flight with diagonal normalization, `A`/`B` fire, destructible asteroids, weapon upgrades (rapid/3-way spread) and shield orb, sine drones/dive-bombers/heavy cruisers/bosses with HP pips, cutscenes/multi-endings, starfield backdrop.
- `racing.s`: top-down circuit racing with simultaneous 2P / CPU waypoint AI, Sprite 0 split HUD, variable metasprite cars + OAM rotation, 16-angle `COS_16`/`SIN_16` steering/drift, 6 surface classes (road, grass, wall, boost, oil, finish/curb), ordered waypoints, and 3-lap races.
- `fighting.s`: 1v1 fighting with simultaneous 2P + CPU ladder AI, 16x32 variable metasprites, ROM frame-data tables, separate pushbox/hurtbox/hitbox AABBs, 8-frame input buffer (quarter-circle fireball), hitstop + sparks, BG nametable life bars + 99s BCD timer, best-of-3 round loop, and live 1 KB CHR pose swaps + DMC SFX on MMC3.
- `pseudo3d.s`: MMC3 pseudo-3D highway racer using 12-band scanline IRQs (`$C000-$E001`) for per-band `PPUSCROLL` X curve bending, NMI grass/rumble palette cycling, 3 depth-scaled car tiers from CHR Bank 1 (8x8 far, 16x16 mid, 32x16 near), APU DMC horn/bump/finish SFX, and battery PRG-RAM save/load.
- `football.s`: 2-screen NT0/NT1 gridiron with 5v5 actors and OAM rotation across staggered Y lanes, Sprite 0 split HUD, `PH_PLAYCALL`/`PH_LIVE`/`PH_WHISTLE`/`PH_TD` loop, 2.5D ball Z-arc + shadow, simultaneous 2P / CPU AI, APU DMC whistle/crowd SFX, Bank 15 touchdown flash, and battery PRG-RAM season saves.
- `basketball.s`: 2-screen NT0/NT1 oblique 3v3 court with Sprite 0 split HUD, dribble bounce, teammate passing, shot meter charge/release, 2pt/3pt/dunk arc + Bank 15 starburst flash, 24s shot clock, simultaneous 2P / CPU AI, APU DMC SFX, and battery PRG-RAM tournament saves.


- `jrpg.s` links a distinct conditional top-down runtime: contact switches to a separate battle state; A attacks, B uses a bounded tonic, Select guards/boosts the next attack. Experience and consumable stock carry between stages. Clear every foe before leaving.
- `tactics.s` links a bounded single-grid turn runtime. Button edges trigger one-tile movement or an adjacent attack; foes take their native turn after each player action.
- `rungun.s` links a native overhead two-controller runtime, with independent movement, shot slots, weapons and health; P2 regroups with P1 between rooms. OAM pruning limits scanline occupancy.
- `brawler.s` links a native side-view melee runtime with guarding, jump, combo strikes, continuous floor and a clear-foes exit.

The four expansion entry points reuse compatible rendering, audio, map and banking code via conditional assembly, not a runtime script interpreter. See [native engine contracts](../NATIVE-ENGINES.md) and the [controller campaign regressions](../../tests/support/contracts.rs).

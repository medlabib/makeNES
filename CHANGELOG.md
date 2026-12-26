# Changelog

Notable changes to makeNES are listed here.

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- **Stage C Sports Engines (`football`, `basketball`)**: `asm/football.s` (2-screen NT0/NT1 gridiron, 5v5 actors with OAM rotation, `PH_PLAYCALL`/`PH_LIVE`/`PH_WHISTLE`/`PH_TD`, 2.5D ball Z-arc + shadow, 2P/CPU AI, Sprite 0 split HUD, DMC whistle/crowd SFX, SRAM season saves) and `asm/basketball.s` (2-screen oblique 3v3 court, dribble bounce, passing, shot meter charge/release, 2pt/3pt/dunk arc + Bank 15 celebration flash, 24s shot clock, 2P/CPU AI, Sprite 0 split HUD, DMC SFX, SRAM tournament saves).
- **Two new example games**:
  - Gridiron Blitz (`games/gridiron_blitz/`): 3-field MMC3 football game (`grass`/`night`/`snow`, custom home/away sprites, stadium march music, 540-frame replay, 21/21 PASS, 0 lag, max 7 sprites/scanline).
  - Hoop Dynasty (`games/hoop_dynasty/`): 3-court MMC3 3v3 basketball game (`citadel`/`castle`/`twilight`, warm hardwood + blue painted key, custom varsity sprites, court funk music, 480-frame replay scoring `5` pts with `min_score: 2`, 21/21 PASS, 0 lag, max 5 sprites/scanline).
- Expanded `showcase_games_regression` from 6 to 8 games and added `stage_c_sports_coverage` in `tests/coverage_extra.rs`.

### Fixed
- Skipped custom `item.png` override on metatile slot 6 for `football` (`FB_GOAL`) and `basketball` (`BB_CROWD`) in `src/chr.rs`, preventing collectibles from overwriting goalposts and bleacher crowds.
- Mapped `BB_PALETTE` hardwood/court lines to palette 0 (terrain) and painted keys to palette 1 (brick) in `src/art.rs` so the `citadel` court renders golden hardwood with royal blue keys.

### Security
- `resolve_in_root` now rejects write paths with a trailing `/` or `\`, and refuses to write to the sandbox root. This closes a symlink write escape.
- `nes_forge_build` checks each PNG inside an `assets` directory against the sandbox, which closes a symlink read escape.
- ROM and `.dbg` reads are capped at 8 MiB (`MAX_ROM_FILE_BYTES`). Replay button names are validated, and ROM magic is checked before Mesen 2 starts.
- CI workflows pin `actions/checkout` and `dtolnay/rust-toolchain` to commit SHAs, use read-only token permissions, and build with `--locked`.

### Changed
- Removed the LLM benchmark (`nes-forge bench`, `bench/`).
- `nes_forge_preview` accepts `inline_image` and omits images over 32 KB by default. MCP tool results use compact JSON, and unset `EmuMetrics` fields are skipped. Strip PNGs shrank by about 92%.
- OKLab palette lookups are cached, which makes PNG import much faster.
- Rewrote documentation and code comments in plainer language and corrected facts (cutscene and ending limits, font size, theme names, Codex badge).

### Fixed
- Football: first downs now work, touchdowns and tackles are correct across the 255/256 pixel seam, and scores reset per level.
- Platformer, top-down, shmup: scoring happens before the win jingle, and MMC3 builds save progress on level exit. Boss defeat no longer draws gameplay over the ending.
- Platformer: the pause text now renders, and checkpoint respawns scroll to the right column.
- Top-down: moving up at the top edge no longer wraps.
- Shared HUD and `play_sfx` fixes for football and basketball, and `hiscore` now syncs before saves.
- `pseudo3d` levels keep `mmc3` when `levels > 4`. Racing and shmup level art is no longer overwritten by the `item.png` slot.


## [0.1.0] - 2026-12-26

### Added
- Token-light contact-sheet strip previews (`nes-forge preview --format strip --replay <file>`, MCP `nes_forge_preview`), replay softlock/color checks (`min_unique_frames`, `min_distinct_colors`), and explicit `--commit` report stamping (`src/preview.rs`, `src/validate.rs`, `src/cli.rs`, `src/mcp.rs`).
- Tag-triggered release workflow (`.github/workflows/release.yml`) that builds, validates, checksums, and attaches example `.nes` ROMs and `makeNES_showcase_roms.zip` to GitHub Releases.
- Extended all 6 showcase `replay.json` files to 450-560 frames with anti-softlock and color checks.
- **Three new showcase games** with custom pixel art (`make_assets.py`), 3-song soundtracks (`music.json`), deterministic replays (`replay.json`), animated `preview.gif`, and portable SHA-256 validation reports:
  - Turbo Drift (`games/turbo_drift/`): 4-circuit UNROM 512 top-down racer (20/20 PASS, 0 lag).
  - Iron Fist Dojo (`games/iron_fist_dojo/`): 3-stage MMC3 1v1 fighting game with live 1 KB CHR pose swaps, DMC SFX, and battery SRAM (21/21 PASS, 0 lag).
  - Neon Horizon (`games/neon_horizon/`): 3-highway MMC3 pseudo-3D racer with 12-band scanline IRQ curves, 3 depth-scaled car tiers, DMC SFX, and battery SRAM (21/21 PASS, 0 lag).
- **6-game showcase regression test** (`showcase_games_regression`) running all 6 showcase titles end-to-end in CI, plus portable validation reports recording `rom_sha256` and repository-relative screenshot paths (`src/validate.rs`).
- **Stage B MMC3 (Mapper 4 / TxROM) & Pseudo-3D Racing**: `mapper = "mmc3"` toolchain (`src/build.rs`, `src/chr.rs::build_mmc3_chr_rom`, `asm/mmc3_runtime.inc`) with 64 KB PRG + 16 KB CHR-ROM, 1 KB/2 KB live CHR bank swaps, `$C000-$E001` scanline IRQs, checksummed `$6000-$7FFF` battery PRG-RAM save/load, APU DMC (`$4010-$4013`) 1-bit DPCM samples at `$FC00`, and `genre = "pseudo3d"` (`asm/pseudo3d.s`) with 12-band IRQ highway bending, NMI palette cycling, and 3 depth-scaled car tiers.
- **Stage A Arcade Genres & Shared 6502 Primitives**: `asm/stage_a_common.inc` (simultaneous 2P `JOY1`/`JOY2`, Sprite 0 split HUD, variable metasprite renderer + OAM rotation, 16-angle `COS_16`/`SIN_16` LUTs), `genre = "racing"` (`asm/racing.s`: top-down circuit racing with 6 surface types, waypoints, 3 laps, 2P/CPU AI), and `genre = "fighting"` (`asm/fighting.s`: 1v1 fighting with frame-data tables, pushbox/hurtbox/hitbox AABBs, 8-frame input buffer, nametable life bars, best-of-3 rounds, and MMC3 CHR attack swaps).
- **Stage A Storytelling Runtime**: `?` and `,` 5x7 font glyphs (43 glyphs total), `src/story.rs` and `asm/story_runtime.inc` for word-wrapped `26x3` multi-page NPC dialogue (`NPC_TEXT_LO/HI`), 64-bit `story_flags[8]`, `ST_CUTSCENE` between-level intermissions, and conditional `endings[]`.
- Local `docs/assets/badge-codex.svg` replacing the removed Simple Icons `openai` badge slug in `README.md`.
- Classic NES genre and storytelling gap analysis (`docs/GENRE_AND_STORY_ANALYSIS.md`) and wiki summary (`docs/wiki/Genre-and-Story-Roadmap.md`).
- `skills/nes-arcade-genres/SKILL.md` covering NES football, basketball, racing (top-down and pseudo-3D), and 1v1 fighting architectures.
- `skills/nes-storytelling/scripts/story_check.py` to validate `GameSpec` text fields and multi-beat dialog scripts against the 43-glyph `src/art.rs` font.
- Claude Code plugin manifest (`.claude-plugin/plugin.json`) bundling all 7 skills under `skills/` and `.mcp.json`.
- Crypt of Embers (`games/crypt_of_embers/`): 3-dungeon 2x2 UNROM 512 top-down game passing 22/22 validation checks with 0 lag frames.
- 3-song 64-step 4-channel APU music compiler (`src/music.rs`, `--music`, `skills/nes-music/scripts/compose_nes.py`).
- Boss encounters (`G`), story/NPC/ending text fields (`story_line`, `npc_text`, `ending_text`), 2D multi-room top-down grids (`room_cols`), and deterministic Mesen 2 input replays (`--replay`).
- Project logo (`docs/assets/logo.png`), `LICENSE` (MIT), `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, GitHub issue/PR templates, and version-controlled wiki (`docs/wiki/`).
- Solar Drift (`games/solar_drift/`): 3-stage NROM-256 horizontal shmup with 0 lag frames and 19/19 checks passing.
- OKLab palette matching and saliency-aware 3-color extraction in `src/palette.rs`.
- `nes-forge art` CLI subcommand and `src/art_gen.rs` for chroma background stripping, shared-scale multi-frame normalization, center-weighted majority-vote downscaling, optional 2x2 Bayer dithering, sprite checks, and checkerboard previews.
- `skills/nes-pixel-art/SKILL.md`, `skills/nes-level-design/SKILL.md`, `skills/nes-6502-physics/SKILL.md`, `skills/nes-game-qa/SKILL.md`, and `skills/nes-storytelling/SKILL.md`.
- Upgraded platformer engine (`asm/platformer.s`): momentum, B-sprint and Star Bolt projectile, 6-frame coyote time and jump buffer, variable jump height, 2 px ceiling corner nudge, `?` blocks, checkpoints, moving platforms (`M`), jumper (`J`) and boss (`G`) enemies, hitstop/VFX, alternating 2P, HI-SCORE/1-UP, continue and ending screens, moonlit skyline backdrop, and per-level biome palettes.
- Static platformer linter (`lint_platformer`) and 2D room-aware top-down key/door softlock checks.
- Starlight Paws (`games/starlight_paws/`): 5-level, 5-biome UNROM 512 platformer passing 20/20 checks.

### Changed
- Rewrote prose and code/assembly comments across docs, wiki, skills, scripts, Rust source, and 6502 templates to remove AI-style phrasing, stray em dashes, and stale header notes.

### Fixed
- Fixed `asm/topdown.s` dialog box attribute clobber (`$23E8..$23EF` now preserves row-10 low nibble so bricks above the dialog stay brown) and infinite NPC talk score farming (`npc_scored` awards score once per level).
- Fixed `asm/shmup.s` ringed planet clipping where non-asteroid star/nebula metatiles (`mtA < 4`) on row 3 local columns 10-11 overwrote the backdrop planet.
- Fixed `asm/racing.s` attribute table `tmp` clobber in `draw_track` (eliminated alternating grass/border palette stripes), oil-slick infinite spin softlock (added `car_oil_cd` immunity and minimum spin slide speed), and CPU rival waypoint stall (5-stage waypoint loop so both P1 and CPU complete all 3 laps cleanly).
- Fixed `asm/pseudo3d.s` left/right IRQ curve scrolling into empty Nametable 1 by centering the highway across the `$2000`/`$2400` horizontal seam (`band_scroll` centered at `128`), converted HUD `DST` from hexadecimal to 3-digit decimal, and aligned rival car screen X with road curvature at depth `riv_z`.
- Fixed `asm/fighting.s` fireball and hit-spark vertical alignment (`f_y + 20` torso height) and added dedicated P2 metasprites (`$88..$8F`, `enemy.png`) isolated from P1's MMC3 Bank 13 attack pose swap.
- Fixed 6502 loop-index corruption in `asm/shmup.s` and `asm/topdown.s` where `play_sfx` clobbered `X` inside the enemy-hit loop (shmup lag frames dropped from `110` to `0`).
- Fixed `draw_sprites` illegal `ldx e_dir,x` addressing mode, `stream:` `tmp` clobber, branch-range errors, and title-screen `BG3` attribute fill in `asm/platformer.s`.
- Initial `nes-forge` Rust CLI and JSON-RPC 2.0 MCP server with `plan`, `build`, `validate`, `preview`, `flash`, and `mcp`, deterministic NROM-256 / UNROM 512 / MMC3 pipeline, headless Mesen 2 validator, and CI 100.00% Rust line & function coverage gate.

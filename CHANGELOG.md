# Changelog

Notable changes to makeNES are listed here.

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Native extension catalog (P18)

- Share native engine registration between compiler dispatch and MCP capability discovery; document new engine acceptance without promising unimplemented genres.

### Browser player

- Add independent player-two input, gamepad support, compact dual controllers and a collapsible cartridge shelf. Bound ROM downloads and verify hosted deep links against their manifest hashes.
- Gate Pages on native WASM smoke tests and real Chromium player regressions.

### Agent authoring (P17)

- Discover native genres, mappers and schemas through `makenes_capabilities`; preflight resolved maps, rules, budgets and lint with `makenes_check` before compiling.
- Choose a native genre explicitly when planning an idea. Build from inline ASCII or JSON maps without creating a separate temporary level file.
- Preserve P16 showcase cartridge bytes with release-time golden SHA-256 checks.

### Showcase upgrades (P16)

- Use stage-specific pickup objectives in Crypt of Embers, flag-dependent cutscenes in Metro Heat, and progressively tighter ordinary enemy fire in Solar Drift. Enable Down+A platform drop-through in Starlight Paws. Add measured stage pacing checks to all campaign replays.

### Gameplay pacing evidence (P15)

- Add per-stage rendered gameplay update counts and optional replay pacing bounds, without changing cartridge bytes.

### Narrative branches (P14)

- Add optional conditional cutscene variants that react to previously acquired story flags, plus chronology and shadowing diagnostics.

### Difficulty progression (P13)

- Add opt-in per-stage shmup enemy fire intervals with bounded cooldowns; preserve native first-shot delay, boss phases and projectile patterns.

### Level pacing (P12)

- Cap later platformer pit density and preserve grounded recovery space. Rotate three top-down room layouts with distinct obstacles and pickup positions while retaining clear transition corridors.

### Traversal (P11)

- Add opt-in Down+A drop-through for grounded one-way platform tiles. Preserve solid collisions, normal jumps, and existing ROMs; no extra RAM is needed.

### Enemy behavior (P10)

- Add opt-in solid collision for top-down wisps and guardians, with leading-edge hitbox probes and sliding pursuit. Retain default ghost-like motion and existing ROM hashes.

### Stage objectives (P9)

- Add opt-in stage-specific pickup quotas for platformer and top-down campaigns, including native exit gating, a quota HUD only on quota stages, shared level lint and resource audit.

### Hardware timing (P8)

- Use the same read-only frame-ready timing observer for smoke tests and campaign replays.
- Record the minimum rendered-NMI margin in PPU dots before NTSC pre-render, including DMA stalls and RTI. Reject missing or negative margin in strict validation and report its worst replay frame.
- Exercise the deadline with a test-only OAM DMA overrun and a regression where an acceptable CPU cycle count still misses the PPU deadline.

## [0.2.1] - 2026-12-27

### MCP authoring contract

- Clarify all nine tools' parameter descriptions, defaults, modes, result fields and potential output-file overwrites. Advertise read-only and local-workspace annotations and share authoring guidance across modern and legacy discovery.
- Test discovery metadata, mode selection and replay limits without changing tool execution or native cartridge generation.

## [0.2.0] - 2026-12-27

### Distribution

- Publish a versioned collection of all ten showcase cartridges only after strict campaign verification and identical second builds. A deliberate version change in `release-request.json` on `main` or an explicit version tag requests a release; ordinary pushes remain artifact-only.
- Register the local stdio MCP server using release-matched metadata and GitHub OIDC after the verified release. Keep installation from a source checkout and do not advertise a remote endpoint or an unbuilt package.
- Add a browser showcase gallery with existing gameplay screenshots, source links, individual ROM downloads and a separate link to versioned release evidence.

### Stage-level creative direction (P7)

- Add optional per-stage NES palette banks, soundtrack cues and ordinary enemy behaviors. Existing themes, explicit enemy markers and boss music keep their previous behavior when no override applies.
- Expand repeating 8-, 16- and 32-step channel patterns to the same native 64-step music tables. Existing 64-step soundtracks still compile unchanged.
- Validate actual stage bounds, palette values and genre compatibility; resolve stage enemy overrides before linting and report their data costs in MCP audits.
- Verify the authored creative choices with focused engine and replay tests while preserving all ten showcase ROM hashes.

### Whole-campaign runtime evidence (P6)

- Measure logic update and NMI CPU cycles, cumulative lag across counter wrap, palette samples and 8x8 OAM occupancy throughout controller replays. Expose sample counts, peak frame numbers and rendered stage coverage in CLI/MCP reports.
- Enforce NTSC timing and sprite limits throughout strict replays and reject missing or incomplete evidence. The debug-only frame-ready labels do not add ROM instructions.
- Include hash-linked JSON verification reports and full-stage runtime evidence in verified showcase collections. Keep build-only and physical-hardware labels separate.

### Compiler contracts (P5)

- Publish GameSpec, rules, level, music and replay JSON schemas; use the GameSpec and replay schemas in MCP discovery.
- Reject unknown fields and genre-inapplicable rules instead of silently accepting authoring mistakes.
- Check JSON and ASCII level exits and geometry consistently, reject duplicate starts, and account for individual consumable keys in bounded dungeon reachability.
- Report compiled stage widths/source, unused authoring hints, structured level/story diagnostics and exact music track/step errors; fail MCP builds if the required sibling debug map cannot be written.

### Selective expansion

- Add explicit `uxrom` (Mapper 2) cartridge output with 128 KiB PRG and 8 KiB CHR-RAM for the seven non-pseudo3d engines. Reuse bus-conflict-safe stage banking; retain existing mapper defaults and MMC3-only features.
- Build a second Starlight Paws cartridge for UxROM, pin the reference compiler toolchain, generate deterministic downloadable ROM collections and manifests, and require full campaign replays plus repeated identical builds for verified artifacts. Only version tags publish GitHub Releases.
- Add current-ROM and collection downloads to the browser player, SHA-256 checking for hosted cartridges in secure contexts, and a hash-linked physical-hardware checklist and evidence template. No physical-console result is implied.

### Agent iteration

- Add sandboxed `makenes_audit`, `makenes_inspect` and `makenes_playtest` tools. Report actual compiled resource usage, page debug symbol candidates and capture exact-frame PNG snapshots with structured replay assertions. Guard against stale ROM/debug hashes and bound controller timelines. Replay checks now include structured final metrics and assertion results.

### GameSpec mechanics

- Add optional genre-specific mechanics, a JSON Schema for agents, campaign diagnostics, and linked resource totals in CLI and MCP builds. Existing JSON specs can omit the field. Rust callers using exhaustive `GameSpec` literals should add `mechanics: None`.
- Add Sky Steps and Mesen replays for pickup gates, air jumps, guardian attack phases, shield starts and first-to-one fighting matches.
- Add Moonbound, a three-stage MMC3 platformer with an air jump, healing pickups and a phased boss, with a controller replay through its victory ending.

### Reliability and verification
- Verify every showcase campaign in Mesen, including Solar Drift through the Dreadnought fight. The shooter reserves scanline capacity for enemies and incoming shots ahead of friendly fire and effects. A tile that would overflow a line is hidden for that frame.
- Verify five Starlight Paws stages in Mesen, including a final boss win with star bolts.
- Initialize all sprite DMA bytes at reset in the five engines that hide sprites by Y coordinate. Give local campaigns longer than 7,200 frames a 90-second Mesen timeout.
- Race all four Turbo Drift circuits against the CPU and verify checkpoint order, laps, story transitions and the championship ending.
- Verify all nine Neon Horizon laps, both cutscenes and the ending in Mesen. Local builds and validation accept up to 10,800 replay frames. MCP and preview retain their 7,200-frame limit.
- Pause shooter scrolling when all four enemy slots are occupied at a boss spawn. Keep combat active and spawn the boss in the first available slot.
- End a fighting round as soon as its clock reaches zero. Verify a second-controller win on time followed by a knockout and return to title.
- Play all three Iron Fist Dojo matches against the CPU in Mesen and verify all six knockouts, both multi-page cutscenes and the tournament ending.
- Verify all three Crypt of Embers stages, room transitions, the Crypt Lord fight and the victory ending using only controller input in Mesen.
- Keep up to eight top-down enemies across rooms, including the final boss in Crypt of Embers. Lint and reject stages that exceed the runtime table.
- Allow either team to win at a configured `rules.match_points` target and show the target and attacking side in the sports HUD.
- Accept inline replays for MCP validation and preview. Expose read-only frame samples in the CLI, Markdown reports and MCP validation results.
- Report measured active-play and NMI CPU cycle peaks across all eight engines during Mesen validation, with strict checks against NTSC timing limits.
- Derive platformer jump reach from the compiler's jump velocity and gravity settings. Support a GameSpec in CLI and MCP level linting.
- Give both teams playable possessions in basketball and football. Add CPU drives, contested jumpers, shot-clock turnovers, match losses, team-aware HUDs and controller tests. Preserve airborne football passes across camera updates.
- Run full three-stage controller campaigns for Hoop Dynasty and Gridiron Blitz alongside the short showcase replays.
- Restore checksummed MMC3 stage checkpoints through an explicit title-screen B Continue action across all eight engines; START continues to start a new campaign. Save at actual stage entry and campaign victory.
- Fix grounded jump handling when coyote time or jump buffering is disabled.
- Honor the selected 1P/2P control mode in football and basketball.
- Add opt-in strict CLI and MCP validation, with strict showcase regression tests. Fail warnings and missing runtime game checks.
- Add optional `inputs_p2` to replay JSON and share replay input generation between validation and preview.
- Enforce `tile_budget` and `sprite_budget` bounds and measure the peak visible OAM budget during GameSpec runtime validation.
- Add bounded read-only RAM symbol assertions for deterministic intermediate replay checkpoints, and a focused campaign progression and sports controller mode regression.

### Added
- Browser WASM player (`web/`, `web/emu/`, `.github/workflows/pages.yml`): standalone `tetanes-core` 1.0.0 WebAssembly core supporting **iNES 1.0 & NES 2.0** (including NROM, MMC3 scanline IRQs/DMC, and UNROM 512 / Mapper 30 with 32 KB CHR-RAM), native `256x240` pixel rendering, inline `AudioWorklet` WebAudio playback, `WASD`/Arrows + `J`/`Z` + `K`/`X` + `Space`/`Shift` + `Enter` + `P` controls, multi-touch gamepad, `Mute`/`Pause`/`Reset`/`Scanlines`/`Fullscreen`, and GitHub Pages deployment of all 8 showcase ROMs with direct browser-play links in `README.md`, `AGENTS.md`, `docs/wiki/AI-Agents.md`, and `skills/nes-game-qa/SKILL.md`.
- Story engine upgrades (`src/story.rs`, `asm/story_runtime.inc`, `makenes story`): opening intro cutscenes (`after_level: 0` via `try_start_intro_cutscene`), `cutscenes[].flag_set` (`CUTSCENE_FSET`), `analyze_story_graph` (`story_lint` covering unreachable dialogues/endings, orphan rooms, duplicate/post-end cutscenes, shadowed endings, and unused flags), `template_story`, and CLI subcommand `makenes story` (`--spec`, `--template`, `--wrap`).
- Levels engine upgrades (`src/level.rs`, `makenes level`): 4 deterministic racing circuit templates (`(seed + idx) % 4`), `generate_campaign_level` (`?` blocks, `C` checkpoints, chests, flyers, heavy enemies, final bosses), ASCII/JSON exporters (`to_ascii`, `to_json_obj`), `lint_levels_for_genre` across all 8 genres, and CLI subcommand `makenes level` (`--genre`, `--levels`, `--screens`, `--format`, `--lint`).
- Start and end screen art (`src/art.rs`, `src/png_import.rs`, `src/chr.rs`, `asm/story_runtime.inc`): built-in 32x32 symmetric title and ending emblems per genre, optional `title.png`/`ending.png` import (`<= 128x64`, `<= 48` deduplicated tiles packed into Pattern Table 0 keeping `$C0..=$C7` last for MMC3 Bank 1 road tiles), and shared `draw_title_art`/`draw_ending_art`/`draw_screen_art` (BG2 quadrant RMW attribute pass) across all 8 engines.
- Game logic rules (`src/rules.rs`, `GameSpec.rules`, `skills/nes-game-logic/SKILL.md`): validated difficulty, lives, HP, win score, physics, speed, fire cooldown, laps, top speed, fighter HP/round clock/AI skill, shot clock, and touchdown point knobs compiled into `config.inc` across all 8 engines, rejecting `jump_power: "low"` with `gravity > 0x68`.
- Stage C sports engines (`football`, `basketball`): `asm/football.s` (2-screen NT0/NT1 gridiron, 5v5 actors with OAM rotation, `PH_PLAYCALL`/`PH_LIVE`/`PH_WHISTLE`/`PH_TD`, 2.5D ball Z-arc + shadow, 2P/CPU AI, Sprite 0 split HUD, DMC whistle/crowd SFX, SRAM season saves) and `asm/basketball.s` (2-screen oblique 3v3 court, dribble bounce, passing, shot meter charge/release, 2pt/3pt/dunk arc + Bank 15 celebration flash, 24s shot clock, 2P/CPU AI, Sprite 0 split HUD, DMC SFX, SRAM tournament saves).
- Two new example games:
  - Gridiron Blitz (`games/gridiron_blitz/`): 3-field MMC3 football game (`grass`/`night`/`snow`, custom home/away sprites, stadium march music, 540-frame replay, 21/21 PASS, 0 lag, max 7 sprites/scanline).
  - Hoop Dynasty (`games/hoop_dynasty/`): 3-court MMC3 3v3 basketball game (`citadel`/`castle`/`twilight`, warm hardwood + blue painted key, custom varsity sprites, court funk music, 480-frame replay scoring `5` pts with `min_score: 2`, 21/21 PASS, 0 lag, max 5 sprites/scanline).
- Expanded `showcase_games_regression` from 6 to 8 games and added `stage_c_sports_coverage` in `tests/coverage_extra.rs`.

### Security
- `resolve_in_root` rejects write paths with a trailing `/` or `\`, and refuses to write to the sandbox root, closing a symlink write escape.
- `makenes_build` checks each PNG inside an `assets` directory against the sandbox, closing a symlink read escape.
- ROM reads are capped at 8 MiB (`MAX_ROM_FILE_BYTES`) and `.dbg`/text reads at 4 MiB (`MAX_TEXT_FILE_BYTES`). Replay button names are validated, and ROM magic is checked before Mesen 2 starts.
- CI workflows pin `actions/checkout` and `dtolnay/rust-toolchain` to commit SHAs, use read-only token permissions, and build with `--locked`.

### Changed
- Removed the LLM benchmark (`makenes bench`, `bench/`).
- `makenes_preview` accepts `inline_image` and omits images over 32 KB by default. MCP tool results use compact JSON, and unset `EmuMetrics` fields are skipped. Strip PNGs shrank by about 92%.
- Cached OKLab palette lookups in `src/palette.rs`, speeding up PNG import.
- Slimmed `AGENTS.md`, `CLAUDE.md`, and `GEMINI.md`, rewrote docs, skills, and comments in plain language, and fixed stale numbers (cutscene/ending limits, font glyphs, theme names, Codex badge, CLI flags, mapper notes).
- Lowered `MAX_SCREEN_ART_H` from `64` to `32`, split out a round `basketball` title emblem, and exposed `makenes_story` and `makenes_level` in the MCP server.

### Fixed
- Skipped custom `item.png` override on metatile slot 6 for non-collectible engines (`racing`, `shmup`, `football`, `basketball`) in `src/chr.rs`.
- Mapped `BB_PALETTE` hardwood/court lines to palette 0 (terrain) and painted keys to palette 1 (brick) in `src/art.rs`.
- Football: fixed first-down checks, 16-bit touchdowns and tackles across the 255/256 seam, and per-level score resets.
- Platformer, top-down, shmup: score before the win jingle, save SRAM on MMC3 level exit, guard post-boss-defeat draws, render pause text and checkpoint camera scroll in `platformer`, clamp upward Y underflow in `topdown`, and switch `cur_player` on 2P death in `shmup`.
- Racing: only P1 finishing lap 3 advances the level (CPU/P2 finishing first triggers retry), synced `hiscore`, saved SRAM on MMC3 win, and fixed channel-aware `play_sfx` ducking.
- Fighting: allowed the CPU fighter to block when holding away from P1, synced `hiscore`, fixed channel-aware `play_sfx` ducking, and corrected `FLOOR_Y` comment.
- Football, basketball, and pseudo3d: moved HUD rebuilds out of NMI (sports), fixed channel-aware `play_sfx` ducking, and synced `hiscore` before saves.
- `pseudo3d` levels keep `mmc3` when `levels > 4`.
- Audit fixes across engines and tools: fixed `top-down` diagonal speed (`TD_SPD_INT`/`TD_DIAG_INT`), `top-down` `open_dialog` fallback, `platformer` `fade_level`/heal cap/`hp >= 4` HUD sprites, `shmup` title art row (`4`) and `FIRE_CD_RAPID`/`FIRE_CD_SPREAD`, `fighting` `hp_to_bar` scaling and comment, `racing` `BOOST_SPEED`, `pseudo3d` `TOTAL_LAPS` loop and `mmc3_dis_irq`, `check_win_score` (`WIN_SCORE_THOUS`) on all 8 engines, `football`/`basketball` title `STORY_STR` and post-increment MMC3 SRAM saves (`sram_load` restores `level`), `extract_subpalette` dark default slot (`$0F`), sparse backdrop-preserving `draw_screen_art` attributes, shared `@begin_cutscene` helper, fixed-point `story_lint` + `unused_dialogue_genre` + custom level/room counts, `lint_platformer` moving platform support, grounded campaign checkpoints/bosses, widened intro cutscene dismissal in `validate.rs`/`preview.rs`, and `cli.rs` genre/lint checks.


## [0.1.0] - 2026-12-26

### Added
- Token-light contact-sheet strip previews (`makenes preview --format strip --replay <file>`, MCP `makenes_preview`), replay softlock/color checks (`min_unique_frames`, `min_distinct_colors`), and explicit `--commit` report stamping (`src/preview.rs`, `src/validate.rs`, `src/cli.rs`, `src/mcp.rs`).
- Tag-triggered release workflow (`.github/workflows/release.yml`) that builds, validates, checksums, and attaches example `.nes` ROMs and `makeNES_showcase_roms.zip` to GitHub Releases.
- Extended all 6 example `replay.json` files to 450-560 frames with anti-softlock and color checks.
- Three new example games with custom pixel art (`make_assets.py`), 3-song soundtracks (`music.json`), deterministic replays (`replay.json`), animated `preview.gif`, and portable SHA-256 validation reports:
  - Turbo Drift (`games/turbo_drift/`): 4-circuit UNROM 512 top-down racer (20/20 PASS, 0 lag).
  - Iron Fist Dojo (`games/iron_fist_dojo/`): 3-stage MMC3 1v1 fighting game with live 1 KB CHR pose swaps, DMC SFX, and battery SRAM (21/21 PASS, 0 lag).
  - Neon Horizon (`games/neon_horizon/`): 3-highway MMC3 pseudo-3D racer with 12-band scanline IRQ curves, 3 depth-scaled car tiers, DMC SFX, and battery SRAM (21/21 PASS, 0 lag).
- 6-game regression test (`showcase_games_regression`) running all 6 example titles end-to-end in CI, plus portable validation reports recording `rom_sha256` and repository-relative screenshot paths (`src/validate.rs`).
- Stage B MMC3 (Mapper 4 / TxROM) and pseudo-3D racing: `mapper = "mmc3"` toolchain (`src/build.rs`, `src/chr.rs::build_mmc3_chr_rom`, `asm/mmc3_runtime.inc`) with 64 KB PRG + 16 KB CHR-ROM, 1 KB/2 KB live CHR bank swaps, `$C000-$E001` scanline IRQs, checksummed `$6000-$7FFF` battery PRG-RAM save/load, APU DMC (`$4010-$4013`) 1-bit DPCM samples at `$FC00`, and `genre = "pseudo3d"` (`asm/pseudo3d.s`) with 12-band IRQ highway bending, NMI palette cycling, and 3 depth-scaled car tiers.
- Stage A arcade genres and shared 6502 primitives: `asm/stage_a_common.inc` (simultaneous 2P `JOY1`/`JOY2`, Sprite 0 split HUD, variable metasprite renderer + OAM rotation, 16-angle `COS_16`/`SIN_16` LUTs), `genre = "racing"` (`asm/racing.s`: top-down circuit racing with 6 surface types, waypoints, 3 laps, 2P/CPU AI), and `genre = "fighting"` (`asm/fighting.s`: 1v1 fighting with frame-data tables, pushbox/hurtbox/hitbox AABBs, 8-frame input buffer, nametable life bars, best-of-3 rounds, and MMC3 CHR attack swaps).
- Stage A storytelling runtime: `?` and `,` 5x7 font glyphs (43 glyphs total), `src/story.rs` and `asm/story_runtime.inc` for word-wrapped `26x3` multi-page NPC dialogue (`NPC_TEXT_LO/HI`), 64-bit `story_flags[8]`, `ST_CUTSCENE` between-level intermissions, and conditional `endings[]`.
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
- `makenes art` CLI subcommand and `src/art_gen.rs` for chroma background stripping, shared-scale multi-frame normalization, center-weighted majority-vote downscaling, optional 2x2 Bayer dithering, sprite checks, and checkerboard previews.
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
- Initial `makenes` Rust CLI and JSON-RPC 2.0 MCP server with `plan`, `build`, `validate`, `preview`, `flash`, and `mcp`, deterministic NROM-256 / UNROM 512 / MMC3 pipeline, headless Mesen 2 validator, and CI 100.00% Rust line & function coverage gate.


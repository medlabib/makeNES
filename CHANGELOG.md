# Changelog

Notable changes to makeNES are listed here.

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Classic NES genre and storytelling gap analysis (`docs/GENRE_AND_STORY_ANALYSIS.md`) and wiki summary (`docs/wiki/Genre-and-Story-Roadmap.md`).
- `skills/nes-arcade-genres/SKILL.md` covering NES football, basketball, racing (top-down and pseudo-3D), and 1v1 fighting architectures.
- `skills/nes-storytelling/scripts/story_check.py` to validate `GameSpec` text fields and multi-beat dialog scripts against the 41-glyph `src/art.rs` font.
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
- Fixed 6502 loop-index corruption in `asm/shmup.s` and `asm/topdown.s` where `play_sfx` clobbered `X` inside the enemy-hit loop (shmup lag frames dropped from `110` to `0`).
- Fixed `draw_sprites` illegal `ldx e_dir,x` addressing mode, `stream:` `tmp` clobber, branch-range errors, and title-screen `BG3` attribute fill in `asm/platformer.s`.

## [0.1.0] - 2026-12-25

### Added
- Initial makeNES (`nes-forge`) Rust CLI and JSON-RPC 2.0 MCP server with `plan`, `build`, `validate`, `preview`, `flash`, and `mcp`.
- Deterministic `ca65`/`ld65` build pipeline for NROM-256 (Mapper 0) and UNROM 512 (Mapper 30, NES 2.0, CHR-RAM).
- Three 6502 game engines: `platformer`, `top-down`, and `shmup`.
- Headless Mesen 2 runtime validation, PNG/GIF preview capture, CRT checks, and flash-cart guides (`everdrive`, `inlretro`, `nesmaker`, `powerpak`).
- CI workflow enforcing 100.00% Rust line and function coverage via `llvm-cov`.

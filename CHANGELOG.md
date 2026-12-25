# Changelog

All notable changes to **makeNES** are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Project logo (`docs/assets/logo.png`), `LICENSE` (MIT), `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, GitHub issue/PR templates, and version-controlled wiki (`docs/wiki/`).
- **Solar Drift** (`games/solar_drift/`): 3-stage NROM-256 horizontal space shoot-'em-up with 0 lag frames and 15/15 Mesen 2 validation checks passing.
- Perceptual **OKLab** palette matching and saliency-aware 3-color extraction in `src/palette.rs`.
- `nes-forge art` CLI subcommand and `src/art_gen.rs` module for chroma background stripping, shared-scale multi-frame normalization, center-weighted majority-vote downscaling, optional 2×2 Bayer dithering, craft auditing, and checkerboard previews.
- Reusable NES pixel-art skill at `skills/nes-pixel-art/SKILL.md`.
- Upgraded platformer engine (`asm/platformer.s`): momentum acceleration, B-button sprint & Star Bolt projectile, 6-frame coyote time & jump buffer, variable jump height, Start-to-pause, bidirectional camera streaming, flying Moon Bats (`SPR3`), 3-frame jump pose, per-level biome palettes, HUD stage indicator (`1-N`), 2-channel chiptune BGM with SFX ducking, and win/defeat jingles.
- Static platformer level linter (`lint_platformer`) detecting pit spawns, edge-clipped exits, unsupported ground enemies/decor, unreachable exits, and unreachable platforms.
- **Starlight Paws** (`games/starlight_paws/`): upgraded 5-level, 5-biome UNROM 512 platformer passing 16/16 validation checks.

### Fixed
- Fixed 6502 loop-index corruption in `asm/shmup.s` and `asm/topdown.s` where `play_sfx` clobbered `X` inside the enemy-hit loop (fixing the `shmup` freeze on first enemy destroyed: `110` lag frames → `0`).
- Fixed `draw_sprites` illegal `ldx e_dir,x` addressing mode, `stream:` `tmp` clobber, branch-range errors, and title-screen `BG3` attribute fill in `asm/platformer.s`.

## [0.1.0] - 2026-12-25

### Added
- Initial **makeNES** (`nes-forge`) Rust CLI and JSON-RPC 2.0 MCP server supporting `plan`, `build`, `validate`, `preview`, `flash`, and `mcp`.
- Deterministic `ca65`/`ld65` build pipeline for **NROM-256 (Mapper 0)** and **UNROM 512 (Mapper 30, NES 2.0, CHR-RAM)**.
- Three playable 6502 game engines: `platformer`, `top-down`, and `shmup`.
- Headless **Mesen 2** runtime validation, PNG/GIF preview capture, CRT safety checks, and flash-cart guides (`everdrive`, `inlretro`, `nesmaker`, `powerpak`).
- Security hardening, bug fixes, CI workflow, and enforced **100.00% Rust line and function coverage** via `llvm-cov`.

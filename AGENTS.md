# AGENTS.md: makeNES Agent Guide

Canonical project instructions for Claude Code, OpenAI Codex, xAI Grok Build, and Google Gemini CLI.

## Project Overview

makeNES (Rust crate and CLI: `nes-forge`) turns a one-line idea or `GameSpec` JSON into a deterministic, bootable NES ROM (`.nes`) using `ca65`/`ld65` (`cc65`). It validates output statically, checks CRT safety, and runs headless Mesen 2 verification.

- Genres: `platformer` (`asm/platformer.s`), `top-down` (`asm/topdown.s`), `shmup` (`asm/shmup.s`), `racing` (`asm/racing.s`), `fighting` (`asm/fighting.s`), `pseudo3d` (`asm/pseudo3d.s`), `football` (`asm/football.s`), `basketball` (`asm/basketball.s`)
- Mappers: `nrom` (iNES 1.0, Mapper 0, 32 KB PRG + 8 KB CHR-ROM, max 4 levels), `unrom512` (NES 2.0, Mapper 30, CHR-RAM, up to 16 levels), and `mmc3` (iNES Mapper 4 / TxROM, 64 KB PRG + 16 KB CHR-ROM, scanline IRQs, 1 KB/2 KB CHR swaps, battery PRG-RAM, APU DMC)
- MCP server: `cargo run --quiet -- mcp --root .` (exposes `nes_forge_plan`, `nes_forge_build`, `nes_forge_validate`, `nes_forge_preview`)
- Claude Code plugin manifest: `.claude-plugin/plugin.json` (bundles `skills/` and `.mcp.json`)
- Skills (`skills/`): `nes-pixel-art`, `nes-music`, `nes-level-design`, `nes-6502-physics`, `nes-game-qa`, `nes-storytelling`, `nes-arcade-genres`
- Genre and story gap analysis: `docs/GENRE_AND_STORY_ANALYSIS.md`

## Essential Commands

```bash
# Plan a GameSpec JSON from a one-line idea
cargo run -- plan --idea "side-scrolling platformer with a cat collecting fish" -o game.json

# Build and validate (static, CRT, level_lint, headless Mesen 2)
cargo run -- build --idea "cat platformer" -o out.nes --validate --screenshot out.png --report report.md

# Normalize and audit pixel art (OKLab quantization + 6x checkerboard preview)
cargo run -- art raw.png -o assets/player.png --width 16 --height 16 --frames 3 --strip-bg --anchor bottom --preview prev.png --scale 6
cargo run -- art assets/player.png --audit-only --frames 3 --anchor bottom

# Validate narrative fields and multi-beat dialog text
python3 skills/nes-storytelling/scripts/story_check.py --spec game.json

# Capture PNG/GIF preview and flash-cart guide
cargo run -- preview out.nes -o preview.gif --genre platformer --frames 24
cargo run -- flash out.nes --target everdrive

# Quality gates
cargo clippy --all-targets -- -D warnings
cargo test
```

## Hard Engineering Rules

- Coverage gate: Keep 100.00% Rust line and function coverage across `src/` via `llvm-cov` (see `.github/workflows/ci.yml`).
- Clippy clean: `cargo clippy --all-targets -- -D warnings` must pass with 0 warnings.
- Deterministic builds: Identical inputs must produce byte-identical `.nes` SHA-256 outputs.
- NES hardware and CRT safety: Never emit illegal palette byte `$0D` or values `> $3F`; keep `emu_lag_frames == 0` and `emu_sprite_limit <= 8`.
- 6502 safety (`asm/*.s`): Watch branch distances (`Range error`), preserve `X`/`Y` across `jsr` calls inside loops (especially `play_sfx`), keep Mapper 30 bank switches bus-conflict safe via `BANK_TABLE`, and check `.dbg` segment sizes.
- Do not commit binaries: `*.nes`, `*.dbg`, `*.profraw`, and `*.profdata` are gitignored.
- MCP security: Preserve `resolve_in_root` sandboxing and bounded file/PNG/line limits.
- Docs: Update `docs/wiki/` whenever CLI flags, `GameSpec` fields, or level formats change.

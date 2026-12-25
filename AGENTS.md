# AGENTS.md — makeNES Agent Guide

Canonical project instructions for **Claude Code**, **OpenAI Codex**, **xAI Grok Build**, and **Google Gemini CLI**.

## Project Overview

**makeNES** (Rust crate & CLI: `nes-forge`) turns a one-line idea or `GameSpec` JSON into a deterministic, bootable NES ROM (`.nes`) using `ca65`/`ld65` (`cc65`) and validates it statically, for CRT safety, and inside headless **Mesen 2**.

- **Genres:** `platformer` (`asm/platformer.s`), `top-down` (`asm/topdown.s`), `shmup` (`asm/shmup.s`)
- **Mappers:** `nrom` (iNES 1.0, Mapper 0, 32 KB PRG + 8 KB CHR-ROM, max 4 levels) and `unrom512` (NES 2.0, Mapper 30, CHR-RAM, up to 16 levels)
- **MCP Server:** `cargo run --quiet -- mcp --root .` (exposes `nes_forge_plan`, `nes_forge_build`, `nes_forge_validate`, `nes_forge_preview`)
- **Skills (`skills/`):** `nes-pixel-art`, `nes-music`, `nes-level-design`, `nes-6502-physics`, `nes-game-qa`, `nes-storytelling`

## Essential Commands

```bash
# Plan a GameSpec JSON from a one-line idea
cargo run -- plan --idea "side-scrolling platformer with a cat collecting fish" -o game.json

# Build + validate (static, CRT, level_lint, headless Mesen 2)
cargo run -- build --idea "cat platformer" -o out.nes --validate --screenshot out.png --report report.md

# Normalize & audit pixel art (OKLab quantization + 6x checkerboard preview)
cargo run -- art raw.png -o assets/player.png --width 16 --height 16 --frames 3 --strip-bg --anchor bottom --preview prev.png --scale 6
cargo run -- art assets/player.png --audit-only --frames 3 --anchor bottom

# Capture PNG/GIF preview & flash-cart guide
cargo run -- preview out.nes -o preview.gif --genre platformer --frames 24
cargo run -- flash out.nes --target everdrive

# Quality gates
cargo clippy --all-targets -- -D warnings
cargo test
```

## Hard Engineering Rules

- **Coverage gate:** Keep **100.00% Rust line and function coverage** across `src/` via `llvm-cov` (see `.github/workflows/ci.yml`).
- **Clippy clean:** `cargo clippy --all-targets -- -D warnings` must pass with 0 warnings.
- **Deterministic builds:** Identical inputs must produce byte-identical `.nes` SHA-256 outputs.
- **NES hardware & CRT safety:** Never emit illegal palette byte `$0D` or values `> $3F`; keep `emu_lag_frames == 0` and `emu_sprite_limit <= 8`.
- **6502 safety (`asm/*.s`):** Watch branch distances (`Range error`), preserve `X`/`Y` across `jsr` calls inside loops (especially `play_sfx`), keep Mapper 30 bank switches bus-conflict safe via `BANK_TABLE`, and check `.dbg` segment sizes.
- **Do not commit binaries:** `*.nes`, `*.dbg`, `*.profraw`, and `*.profdata` are gitignored.
- **MCP security:** Preserve `resolve_in_root` sandboxing and bounded file/PNG/line limits.
- **Docs:** Update `docs/wiki/` whenever CLI flags, `GameSpec` fields, or level formats change.

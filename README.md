<div align="center">

<img src="docs/assets/logo.png" alt="makeNES logo" width="640" />

### Turn a one-line idea into a deterministic, playable, Mesen 2-validated NES ROM

[![CI](https://github.com/medlabib/makeNES/actions/workflows/ci.yml/badge.svg)](https://github.com/medlabib/makeNES/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-crimson.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2021-orange.svg)](Cargo.toml)
[![Coverage](https://img.shields.io/badge/Coverage-100%25%20lines%20%26%20fns-brightgreen.svg)](.github/workflows/ci.yml)
[![Mappers](https://img.shields.io/badge/Mappers-NROM%200%20%7C%20UNROM%20512-blue.svg)](docs/HARDWARE.md)

[Wiki](docs/wiki/Home.md) · [Getting Started](docs/wiki/Getting-Started.md) · [CLI Reference](docs/wiki/CLI-Reference.md) · [Pixel-Art Pipeline](docs/wiki/Pixel-Art-Pipeline.md) · [Hardware Guide](docs/HARDWARE.md) · [Contributing](CONTRIBUTING.md)

</div>

---

**makeNES** (Rust crate & CLI: `nes-forge`) is a deterministic Rust compiler, 6502 game-engine suite, OKLab pixel-art normalizer, headless **Mesen 2** validator, and sandboxed **MCP server** for Nintendo Entertainment System homebrew development.

It supports three genres (**platformer**, **top-down**, **shmup**) across both **NROM-256 (Mapper 0, iNES 1.0)** and **UNROM 512 (Mapper 30, NES 2.0, CHR-RAM)** — ready for emulators and real flash cartridges.

## Showcase Games

<table>
  <tr>
    <td align="center" width="50%">
      <img src="games/starlight_paws/preview.gif" alt="Starlight Paws animated preview" width="256" />
      <br />
      <strong>Starlight Paws</strong> (<code>games/starlight_paws/</code>)
      <br />
      <sub>5-level, 5-biome UNROM 512 (Mapper 30) platformer · 3-frame Wizard Cat, Moon Bats, Star Bolt, BGM/jingles · <b>16/16 PASS</b>, 0 lag frames</sub>
    </td>
    <td align="center" width="50%">
      <img src="games/solar_drift/preview.gif" alt="Solar Drift animated preview" width="256" />
      <br />
      <strong>Solar Drift</strong> (<code>games/solar_drift/</code>)
      <br />
      <sub>3-stage NROM-256 (Mapper 0) horizontal shmup · Solar Interceptor, Void Saucers, fiery nebulae · <b>15/15 PASS</b>, 0 lag frames</sub>
    </td>
  </tr>
</table>

## Features

- **3 Playable 6502 Engines (`asm/`):**
  - `platformer`: momentum & B-sprint, Star Bolt projectile, coyote time + jump buffer, variable jump height, Start-to-pause, bidirectional camera streaming, flying + walker enemies, per-level biome palettes, HUD stage indicator (`1-N`), 2-channel chiptune BGM with SFX ducking, and win/defeat jingles.
  - `top-down`: 4-way exploration, keys & locked doors, NPCs, melee combat, and HUD counters.
  - `shmup`: 8-way flight, auto-scrolling starfields/nebulae/asteroids, player/enemy projectiles, and blinking saucer waves.
- **Perceptual Pixel-Art Pipeline (`src/palette.rs`, `src/art_gen.rs`):** OKLab palette matching, saliency-aware 3-color extraction, chroma flood-fill background stripping, shared-scale animation normalization, optional 2×2 Bayer dithering, craft auditing, and 6× checkerboard preview export.
- **Static & Runtime Verification (`src/level.rs`, `src/validate.rs`):** jump-envelope BFS `level_lint`, CRT safety checks (no `$0D`, outline contrast, overscan title-safe HUD), isolated headless Mesen 2 execution, lag-frame detection, and scanline sprite limits (`<= 8`).
- **Real-Hardware Ready (`src/hardware.rs`):** flash-cart guides for **EverDrive N8 / Pro**, **INLRetro**, **NESMaker**, and **PowerPak**, plus bus-conflict-safe Mapper 30 bank switching.
- **AI-Agent Friendly (`src/mcp.rs`, `skills/nes-pixel-art/`):** sandboxed JSON-RPC 2.0 MCP server over stdio + reusable NES 2C02 pixel-art workflow skill.
- **100% Coverage Gate:** `cargo clippy --all-targets -- -D warnings`, live Mesen 2 integration tests across all 6 genre × mapper combinations, and **100.00% Rust line and function coverage** enforced in CI.

## Quick Start

### Prerequisites

- **Rust** (`cargo`, stable)
- **cc65** (`ca65`, `ld65`)
- Optional (recommended): **Mesen 2.1.1** + `xvfb` (`./scripts/setup.sh` installs `cc65` and Mesen 2.1.1 on Ubuntu)

### Build & Validate

```bash
# Plan a GameSpec JSON from a one-line idea
cargo run -- plan --idea "side-scrolling platformer with a cat collecting fish" -o game.json

# Build + validate a ROM with screenshot and Markdown report
cargo run -- build --idea "simple platformer with a cat collecting fish" \
  --output cat.nes --validate --screenshot cat.png --report report.md

# Rebuild a showcase game
cargo run -- build --spec games/solar_drift/spec.json \
  --assets games/solar_drift/assets \
  --levels games/solar_drift/levels.txt \
  --output games/solar_drift/solar_drift.nes --validate

# Normalize & audit custom pixel art (AI strip -> NES sprite sheet)
cargo run -- art raw_strip.png -o assets/player.png \
  --width 16 --height 16 --frames 3 --strip-bg --anchor bottom \
  --palette 20,27,0F --preview player_6x.png --scale 6

# Capture PNG/GIF previews, flash guides, or start MCP server
cargo run -- preview cat.nes --output preview.gif --frames 24 --genre platformer
cargo run -- flash cat.nes --target everdrive
cargo run -- mcp --root .
```

See the **[CLI Reference](docs/wiki/CLI-Reference.md)** and **[Level Format](docs/wiki/Level-Format.md)** wiki pages for every flag and ASCII/JSON legend.

## Repository Structure

```text
makeNES/
├── .github/                  # CI workflow, issue forms, PR template
├── asm/                      # 6502 engine templates (platformer, top-down, shmup) + nrom.cfg
├── docs/
│   ├── assets/logo.png       # Project logo
│   ├── wiki/                 # Version-controlled wiki pages & sidebar
│   ├── HARDWARE.md           # Flash-cart & CRT safety guide
│   ├── PRD.md                # Product requirements document
│   └── REVIEW_AND_PLAN.md    # Architecture review & implementation plan
├── examples/                 # Minimal GameSpec, sprite PNG, ASCII/JSON level samples
├── games/
│   ├── solar_drift/          # 3-stage NROM-256 horizontal shmup showcase
│   └── starlight_paws/       # 5-level UNROM 512 platformer showcase
├── scripts/setup.sh          # Ubuntu setup script (cc65 + Mesen 2.1.1)
├── skills/nes-pixel-art/     # Reusable NES 2C02 pixel-art authoring skill
├── src/                      # Rust CLI, OKLab art pipeline, builder, validator, MCP server
└── tests/                    # Integration tests (incl. live Mesen 2) & coverage suite
```

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) and our [Code of Conduct](CODE_OF_CONDUCT.md). Security issues should be reported privately per [SECURITY.md](SECURITY.md).

## License

Licensed under the [MIT License](LICENSE) © 2026 [medlabib](https://github.com/medlabib).

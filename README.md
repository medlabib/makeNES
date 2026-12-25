<div align="center">

<img src="docs/assets/logo.png" alt="makeNES logo" width="640" />

### Agent-native deterministic NES compiler & Mesen 2 verification environment

[![CI](https://github.com/medlabib/makeNES/actions/workflows/ci.yml/badge.svg)](https://github.com/medlabib/makeNES/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-crimson.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2021-orange.svg)](Cargo.toml)
[![Coverage](https://img.shields.io/badge/Coverage-100%25%20lines%20%26%20fns-brightgreen.svg)](.github/workflows/ci.yml)
[![Mappers](https://img.shields.io/badge/Mappers-NROM%200%20%7C%20UNROM%20512-blue.svg)](docs/HARDWARE.md)

<p>
  <a href="https://claude.ai/new?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20nes-forge%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20and%20shmup%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.">
    <img src="https://img.shields.io/badge/Try%20it%20on-Claude-D97757?style=for-the-badge&logo=claude&logoColor=white" alt="Try it on Claude" />
  </a>
  <a href="https://chatgpt.com/?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20nes-forge%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20and%20shmup%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.">
    <img src="https://img.shields.io/badge/Try%20it%20on-Codex-10A37F?style=for-the-badge&logo=openai&logoColor=white" alt="Try it on Codex" />
  </a>
  <a href="https://grok.com/?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20nes-forge%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20and%20shmup%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.">
    <img src="https://img.shields.io/badge/Try%20it%20on-Grok-000000?style=for-the-badge&logo=x&logoColor=white" alt="Try it on Grok" />
  </a>
  <a href="https://gemini.google.com/app">
    <img src="https://img.shields.io/badge/Try%20it%20on-Gemini-4285F4?style=for-the-badge&logo=googlegemini&logoColor=white" alt="Try it on Gemini" />
  </a>
</p>

[Wiki](docs/wiki/Home.md) · [Getting Started](docs/wiki/Getting-Started.md) · [AI Agents](docs/wiki/AI-Agents.md) · [CLI Reference](docs/wiki/CLI-Reference.md) · [Pixel-Art Pipeline](docs/wiki/Pixel-Art-Pipeline.md) · [Hardware Guide](docs/HARDWARE.md) · [Contributing](CONTRIBUTING.md)

</div>

---

**makeNES** (Rust crate & CLI: `nes-forge`) is a deterministic Rust compiler, 6502 game-engine suite, OKLab pixel-art normalizer, headless **Mesen 2** validator, and sandboxed **MCP server** for Nintendo Entertainment System homebrew development.

It supports three genres (**platformer**, **top-down**, **shmup**) across both **NROM-256 (Mapper 0, iNES 1.0)** and **UNROM 512 (Mapper 30, NES 2.0, CHR-RAM)** — ready for emulators and real flash cartridges.

## Use with Your AI Agent

**makeNES** ships native project context and MCP configuration for **Claude Code**, **OpenAI Codex**, **xAI Grok Build**, and **Google Gemini CLI** — clone the repo and your agent discovers the tools automatically:

| Agent | Launch in Browser | Context File | MCP Config | Quick CLI Setup |
|-------|-------------------|--------------|------------|-----------------|
| **Claude** | [Try it on Claude](https://claude.ai/new?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20nes-forge%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20and%20shmup%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.) | [`CLAUDE.md`](CLAUDE.md) | [`.mcp.json`](.mcp.json) | `claude` (auto-detects `.mcp.json`) |
| **Codex** | [Try it on Codex](https://chatgpt.com/?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20nes-forge%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20and%20shmup%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.) | [`AGENTS.md`](AGENTS.md) | [`.codex/config.toml`](.codex/config.toml) | `codex` (auto-detects `AGENTS.md` & `.codex/config.toml`) |
| **Grok** | [Try it on Grok](https://grok.com/?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20nes-forge%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20and%20shmup%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.) | [`AGENTS.md`](AGENTS.md) | [`.grok/config.toml`](.grok/config.toml) / [`.mcp.json`](.mcp.json) | `grok` (auto-detects `AGENTS.md` & MCP config) |
| **Gemini** | [Try it on Gemini](https://gemini.google.com/app) | [`GEMINI.md`](GEMINI.md) | [`.gemini/settings.json`](.gemini/settings.json) / [`gemini-extension.json`](gemini-extension.json) | `gemini extensions install https://github.com/medlabib/makeNES` |

<sub>Gemini's web app doesn't support URL prompt pre-fill, so copy the starter prompt below when opening Gemini in the browser. See the [AI Agents wiki page](docs/wiki/AI-Agents.md) for manual MCP commands and skill installation.</sub>

```text
Help me design and build a playable NES game using https://github.com/medlabib/makeNES (Rust CLI: nes-forge, MCP server + 6502 engines for platformer, top-down, and shmup). Ask me for a genre, theme, and hero idea, then generate the GameSpec JSON, ASCII levels, and custom NES pixel art.
```

## Showcase Games

<table>
  <tr>
    <td align="center" width="33%">
      <img src="games/starlight_paws/preview.gif" alt="Starlight Paws animated preview" width="216" />
      <br />
      <strong>Starlight Paws</strong> (<code>games/starlight_paws/</code>)
      <br />
      <sub>5-level, 5-biome UNROM 512 platformer · Wizard Cat, <code>?</code> blocks, checkpoints, moving platforms, Star Tyrant boss, custom music · <b>20/20 PASS</b>, 0 lag</sub>
    </td>
    <td align="center" width="33%">
      <img src="games/crypt_of_embers/preview.gif" alt="Crypt of Embers animated preview" width="216" />
      <br />
      <strong>Crypt of Embers</strong> (<code>games/crypt_of_embers/</code>)
      <br />
      <sub>3-dungeon 2×2 UNROM 512 top-down adventure · Knight, sword slash, NPC dialog, chests, wisps, Ember Lord boss, custom music · <b>22/22 PASS</b>, 0 lag</sub>
    </td>
    <td align="center" width="33%">
      <img src="games/solar_drift/preview.gif" alt="Solar Drift animated preview" width="216" />
      <br />
      <strong>Solar Drift</strong> (<code>games/solar_drift/</code>)
      <br />
      <sub>3-stage NROM-256 horizontal shmup · Weapon upgrades, shields, destructible asteroids, dive-bombers, Dreadnought boss, custom music · <b>19/19 PASS</b>, 0 lag</sub>
    </td>
  </tr>
</table>

## Features

- **3 Playable 6502 Engines (`asm/`):**
  - `platformer`: momentum & B-sprint, Star Bolt, coyote time + jump buffer, variable jump height, 2px ceiling corner nudge, `?` blocks, checkpoints, breakable bricks, moving platforms (`M`), jumper (`J`) & boss (`G`) enemies with hitstop/VFX/HP pips, 2P alternating, HI-SCORE & 1-UP, Continue/Ending screens, moonlit skyline backdrop, per-level biome palettes, and **3-song 64-step 4-channel APU music** with software decay envelopes.
  - `top-down`: 4/8-way exploration with diagonal normalization, **2D multi-room dungeon grids** (`room_cols`), visible directional sword slash, bordered **NPC dialogue box** (`ST_DIALOG`), treasure chests (`C`) & heart drops, keys & locked doors, chaser wisps (`F`), armored guards (`J`), Dungeon Guardian Boss (`G`) with aimed fireballs & HP pips, 2P alternating, HI-SCORE & 1-UP, Continue/Ending screens, and 3-song 64-step dungeon soundtrack.
  - `shmup`: 8-way flight with diagonal normalization, `A`/`B` fire, collidable & destructible asteroids, **weapon upgrades (rapid / 3-way spread) & shield**, dive-bombers (`F`), heavy cruisers (`J`), Stage Boss (`G`), hitstop/VFX, 2P alternating, HI-SCORE & 1-UP, Continue/Ending screens, parallax starfield/nebula/planet/girder backdrop, and 3-song 64-step arcade soundtrack.
- **Perceptual Pixel-Art Pipeline (`src/palette.rs`, `src/art_gen.rs`):** OKLab palette matching, saliency-aware 3-color extraction, chroma flood-fill background stripping, shared-scale animation normalization, optional 2×2 Bayer dithering, craft auditing, and 6× checkerboard preview export.
- **Static & Runtime Verification (`src/level.rs`, `src/validate.rs`):** jump-envelope BFS `level_lint` (`platformer`) + 2D room-aware key/door softlock checks (`top-down`), CRT safety checks (no `$0D`, outline contrast, overscan title-safe HUD), isolated headless Mesen 2 execution, **`emu_audio`** APU write verification, deterministic **`emu_replay`** input timelines (`--replay`), lag-frame detection, and scanline sprite limits (`<= 8`).
- **Real-Hardware Ready (`src/hardware.rs`):** flash-cart guides for **EverDrive N8 / Pro**, **INLRetro**, **NESMaker**, and **PowerPak**, plus bus-conflict-safe Mapper 30 bank switching.
- **AI-Agent Friendly (`src/mcp.rs`, `skills/`):** sandboxed dual-era MCP server (`2026-07-28` + legacy) and 6 reusable skills: `nes-pixel-art`, `nes-music` (with `compose_nes.py --json`), `nes-level-design`, `nes-6502-physics`, `nes-game-qa`, and `nes-storytelling` (narrative craft + blueprints for sports, racing, and 1v1 fighting).
- **100% Coverage Gate:** `cargo clippy --all-targets -- -D warnings`, live Mesen 2 integration tests across all 6 genre × mapper combinations, and **100.00% Rust line and function coverage** enforced in CI.

## Quick Start

### Prerequisites

- **Rust** (`cargo`, stable)
- **cc65** (`ca65`, `ld65`)
- Optional (recommended): **Mesen 2.1.1** + `xvfb` + `libsdl2-2.0-0` (`./scripts/setup.sh` checks and installs missing Ubuntu packages and Mesen 2.1.1)

### Build & Validate

```bash
# Draft a starter GameSpec JSON via the deterministic keyword/rule planner
cargo run -- plan --idea "side-scrolling platformer with a cat collecting fish" -o game.json

# Build + validate a ROM with screenshot and Markdown report
cargo run -- build --idea "simple platformer with a cat collecting fish" \
  --output cat.nes --validate --screenshot cat.png --report report.md

# Rebuild a showcase game with custom assets, levels, soundtrack, and replay test
cargo run -- build --spec games/crypt_of_embers/spec.json \
  --assets games/crypt_of_embers/assets \
  --levels games/crypt_of_embers/levels.txt \
  --music games/crypt_of_embers/music.json \
  --output games/crypt_of_embers/crypt_of_embers.nes \
  --validate --replay games/crypt_of_embers/replay.json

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
├── .codex/config.toml        # OpenAI Codex CLI MCP config
├── .gemini/settings.json     # Gemini CLI MCP config
├── .github/                  # CI workflow, issue forms, PR template
├── .grok/config.toml         # xAI Grok Build CLI MCP config
├── .mcp.json                 # Claude Code & Grok Build MCP config
├── AGENTS.md                 # Canonical instructions (Codex, Grok Build, shared)
├── CLAUDE.md                 # Claude Code context (imports @AGENTS.md)
├── GEMINI.md                 # Gemini CLI context (imports @AGENTS.md)
├── gemini-extension.json     # One-command Gemini CLI extension manifest
├── asm/                      # 6502 engine templates (platformer, top-down, shmup) + nrom.cfg
├── docs/
│   ├── assets/logo.png       # Project logo
│   ├── wiki/                 # Version-controlled wiki pages & sidebar
│   ├── HARDWARE.md           # Flash-cart & CRT safety guide
│   ├── PRD.md                # Product requirements document
│   └── REVIEW_AND_PLAN.md    # Architecture review & implementation plan
├── examples/                 # Minimal GameSpec, sprite PNG, ASCII/JSON level samples
├── games/
│   ├── crypt_of_embers/      # 3-dungeon 2x2 UNROM 512 top-down showcase
│   ├── solar_drift/          # 3-stage NROM-256 horizontal shmup showcase
│   └── starlight_paws/       # 5-level UNROM 512 platformer showcase
├── scripts/setup.sh          # Ubuntu setup script (cc65 + Mesen 2.1.1)
├── skills/                   # Reusable agent skills (pixel-art, music, level-design, 6502-physics, game-qa, storytelling)
├── src/                      # Rust CLI, music compiler, OKLab art pipeline, builder, validator, MCP server
└── tests/                    # Integration tests (incl. live Mesen 2) & coverage suite
```

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) and our [Code of Conduct](CODE_OF_CONDUCT.md). Security issues should be reported privately per [SECURITY.md](SECURITY.md).

## License

Licensed under the [MIT License](LICENSE) © 2026 [medlabib](https://github.com/medlabib).

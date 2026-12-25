<div align="center">

<img src="docs/assets/logo.png" alt="makeNES logo" width="640" />

### Deterministic NES compiler and Mesen 2 validator for AI agents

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

[Wiki](docs/wiki/Home.md) · [Getting Started](docs/wiki/Getting-Started.md) · [AI Agents](docs/wiki/AI-Agents.md) · [CLI Reference](docs/wiki/CLI-Reference.md) · [Pixel-Art Pipeline](docs/wiki/Pixel-Art-Pipeline.md) · [Genre & Story Analysis](docs/GENRE_AND_STORY_ANALYSIS.md) · [Hardware Guide](docs/HARDWARE.md) · [Contributing](CONTRIBUTING.md)

</div>

---

makeNES (Rust crate and CLI: `nes-forge`) compiles game specs, ASCII or JSON levels, pixel art, and chiptune music into deterministic NES ROMs (`.nes`). It ships three 6502 engines, an OKLab pixel-art normalizer, static and headless Mesen 2 checks, and a sandboxed MCP server.

Supported genres are `platformer`, `top-down`, and `shmup`, built for either NROM-256 (Mapper 0, iNES 1.0) or UNROM 512 (Mapper 30, NES 2.0, CHR-RAM). ROMs boot in emulators and on EverDrive, PowerPak, INLRetro, and NESMaker flash cartridges.

## Use with Your AI Agent

makeNES includes project context and MCP configuration for Claude Code, OpenAI Codex, xAI Grok Build, and Google Gemini CLI. Clone the repository and your agent picks up the server and instructions automatically.

| Agent | Launch in Browser | Context File | MCP / Plugin Config | Quick CLI Setup |
|---|---|---|---|---|
| Claude | [Try it on Claude](https://claude.ai/new?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20nes-forge%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20and%20shmup%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.) | [`CLAUDE.md`](CLAUDE.md) | [`.mcp.json`](.mcp.json), [`.claude-plugin/plugin.json`](.claude-plugin/plugin.json) | `claude` (reads `.mcp.json`; plugin manifest bundles `skills/`) |
| Codex | [Try it on Codex](https://chatgpt.com/?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20nes-forge%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20and%20shmup%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.) | [`AGENTS.md`](AGENTS.md) | [`.codex/config.toml`](.codex/config.toml) | `codex` (reads `AGENTS.md` and `.codex/config.toml`) |
| Grok | [Try it on Grok](https://grok.com/?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20nes-forge%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20and%20shmup%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.) | [`AGENTS.md`](AGENTS.md) | [`.grok/config.toml`](.grok/config.toml), [`.mcp.json`](.mcp.json) | `grok` (reads `AGENTS.md` and MCP config) |
| Gemini | [Try it on Gemini](https://gemini.google.com/app) | [`GEMINI.md`](GEMINI.md) | [`.gemini/settings.json`](.gemini/settings.json), [`gemini-extension.json`](gemini-extension.json) | `gemini extensions install https://github.com/medlabib/makeNES` |

<sub>Gemini's web app does not support URL prompt pre-fill, so copy the starter prompt below when opening Gemini in the browser. See [AI Agents](docs/wiki/AI-Agents.md) for manual MCP commands and skill setup.</sub>

```text
Help me design and build a playable NES game using https://github.com/medlabib/makeNES (Rust CLI: nes-forge, MCP server + 6502 engines for platformer, top-down, and shmup). Ask me for a genre, theme, and hero idea, then generate the GameSpec JSON, ASCII levels, and custom NES pixel art.
```

## Example Games

<table>
  <tr>
    <td align="center" width="33%">
      <img src="games/starlight_paws/preview.gif" alt="Starlight Paws animated preview" width="216" />
      <br />
      <strong>Starlight Paws</strong> (<code>games/starlight_paws/</code>)
      <br />
      <sub>5-level, 5-biome UNROM 512 platformer · Wizard Cat, <code>?</code> blocks, checkpoints, moving platforms, Star Tyrant boss, custom music · 20/20 PASS, 0 lag</sub>
    </td>
    <td align="center" width="33%">
      <img src="games/crypt_of_embers/preview.gif" alt="Crypt of Embers animated preview" width="216" />
      <br />
      <strong>Crypt of Embers</strong> (<code>games/crypt_of_embers/</code>)
      <br />
      <sub>3-dungeon 2x2 UNROM 512 top-down adventure · Knight, sword slash, NPC dialog, chests, wisps, Ember Lord boss, custom music · 22/22 PASS, 0 lag</sub>
    </td>
    <td align="center" width="33%">
      <img src="games/solar_drift/preview.gif" alt="Solar Drift animated preview" width="216" />
      <br />
      <strong>Solar Drift</strong> (<code>games/solar_drift/</code>)
      <br />
      <sub>3-stage NROM-256 horizontal shmup · Weapon upgrades, shields, destructible asteroids, dive-bombers, Dreadnought boss, custom music · 19/19 PASS, 0 lag</sub>
    </td>
  </tr>
</table>

## What's Included

- Three 6502 engines (`asm/`):
  - `platformer`: momentum and B-sprint, Star Bolt shot, coyote time, jump buffer, variable jump height, 2 px ceiling corner nudge, `?` blocks, checkpoints, breakable bricks, moving platforms (`M`), jumper (`J`) and boss (`G`) enemies with hitstop/VFX/HP pips, alternating 2P, HI-SCORE and 1-UP, continue and ending screens, moonlit skyline backdrop, per-level biome palettes, and 3-song 64-step 4-channel APU music.
  - `top-down`: 4/8-way movement with diagonal normalization, 2D multi-room dungeon grids (`room_cols`), directional sword slash, bordered NPC dialog box (`ST_DIALOG`), treasure chests (`C`) and heart drops, keys and locked doors, chaser wisps (`F`), armored guards (`J`), Dungeon Guardian boss (`G`) with aimed fireballs and HP pips, alternating 2P, HI-SCORE and 1-UP, continue and ending screens, and 3-song 64-step music.
  - `shmup`: 8-way flight with diagonal normalization, `A`/`B` fire, destructible asteroids, rapid and 3-way spread weapon upgrades, shields, dive-bombers (`F`), heavy cruisers (`J`), stage boss (`G`), hitstop/VFX, alternating 2P, HI-SCORE and 1-UP, continue and ending screens, parallax starfield backdrop, and 3-song 64-step music.
- Pixel-art pipeline (`src/palette.rs`, `src/art_gen.rs`): OKLab palette matching, saliency-aware 3-color extraction, chroma flood-fill background stripping, shared-scale animation normalization, optional 2x2 Bayer dithering, sprite checks, and 6x checkerboard previews.
- Static and runtime checks (`src/level.rs`, `src/validate.rs`): jump-envelope BFS `level_lint` (`platformer`), 2D room-aware key/door softlock checks (`top-down`), CRT checks (no `$0D`, outline contrast, overscan title-safe HUD), headless Mesen 2 execution, `emu_audio` APU write verification, deterministic `emu_replay` input timelines (`--replay`), lag-frame checks, and scanline sprite limits (`<= 8`).
- Hardware guides (`src/hardware.rs`): flash-cart instructions for EverDrive N8 / Pro, INLRetro, NESMaker, and PowerPak, with bus-conflict-safe Mapper 30 bank switching.
- Agent tooling (`src/mcp.rs`, `skills/`, `.claude-plugin/plugin.json`): sandboxed MCP server (protocol `2026-07-28` plus legacy clients) and 7 skills: `nes-pixel-art`, `nes-music` (with `compose_nes.py --json`), `nes-level-design`, `nes-6502-physics`, `nes-game-qa`, `nes-storytelling` (with `story_check.py`), and `nes-arcade-genres` (football, basketball, racing, and 1v1 fighting blueprints).
- CI checks: `cargo clippy --all-targets -- -D warnings`, headless Mesen 2 integration tests across all 6 genre x mapper combinations, and 100.00% Rust line and function coverage via `llvm-cov`.

For gaps against classic NES football, basketball, racing, 1v1 fighting, and multi-beat storytelling, read [docs/GENRE_AND_STORY_ANALYSIS.md](docs/GENRE_AND_STORY_ANALYSIS.md).

## Quick Start

### Prerequisites

- Rust (`cargo`, stable)
- `cc65` (`ca65`, `ld65`)
- Optional (needed for runtime validation and previews): Mesen 2.1.1, `xvfb`, and `libsdl2-2.0-0` (`./scripts/setup.sh` checks and installs missing Ubuntu packages and Mesen 2.1.1)

### Build and Validate

```bash
# Draft a starter GameSpec JSON with the keyword/rule planner
cargo run -- plan --idea "side-scrolling platformer with a cat collecting fish" -o game.json

# Build and validate a ROM with screenshot and Markdown report
cargo run -- build --idea "simple platformer with a cat collecting fish" \
  --output cat.nes --validate --screenshot cat.png --report report.md

# Rebuild an example game with custom assets, levels, music, and replay test
cargo run -- build --spec games/crypt_of_embers/spec.json \
  --assets games/crypt_of_embers/assets \
  --levels games/crypt_of_embers/levels.txt \
  --music games/crypt_of_embers/music.json \
  --output games/crypt_of_embers/crypt_of_embers.nes \
  --validate --replay games/crypt_of_embers/replay.json

# Normalize and audit pixel art (AI strip -> NES sprite sheet)
cargo run -- art raw_strip.png -o assets/player.png \
  --width 16 --height 16 --frames 3 --strip-bg --anchor bottom \
  --palette 20,27,0F --preview player_6x.png --scale 6

# Validate GameSpec text fields against the 41-glyph 5x7 font
python3 skills/nes-storytelling/scripts/story_check.py --spec games/crypt_of_embers/spec.json

# Capture PNG/GIF previews, print flash guides, or start the MCP server
cargo run -- preview cat.nes --output preview.gif --frames 24 --genre platformer
cargo run -- flash cat.nes --target everdrive
cargo run -- mcp --root .
```

See [CLI Reference](docs/wiki/CLI-Reference.md) and [Level Format](docs/wiki/Level-Format.md) for every flag and ASCII/JSON symbol.

## Repository Structure

```text
makeNES/
├── .claude-plugin/           # Claude Code plugin manifest (bundles skills/ and .mcp.json)
├── .codex/config.toml        # OpenAI Codex CLI MCP config
├── .gemini/settings.json     # Gemini CLI MCP config
├── .github/                  # CI workflow, issue forms, PR template
├── .grok/config.toml         # xAI Grok Build CLI MCP config
├── .mcp.json                 # Claude Code and Grok Build MCP config
├── AGENTS.md                 # Canonical instructions (Codex, Grok Build, shared)
├── CLAUDE.md                 # Claude Code context (imports @AGENTS.md)
├── GEMINI.md                 # Gemini CLI context (imports @AGENTS.md)
├── gemini-extension.json     # Gemini CLI extension manifest
├── asm/                      # 6502 engine templates (platformer, top-down, shmup) + nrom.cfg
├── docs/
│   ├── assets/logo.png       # Project logo
│   ├── wiki/                 # Version-controlled wiki pages and sidebar
│   ├── GENRE_AND_STORY_ANALYSIS.md # Football, basketball, racing, fighting, and story gaps
│   ├── HARDWARE.md           # Flash-cart and CRT safety guide
│   ├── PRD.md                # Product requirements document
│   └── REVIEW_AND_PLAN.md    # Architecture review and plan
├── examples/                 # Minimal GameSpec, sprite PNG, ASCII/JSON level samples
├── games/
│   ├── crypt_of_embers/      # 3-dungeon 2x2 UNROM 512 top-down example
│   ├── solar_drift/          # 3-stage NROM-256 horizontal shmup example
│   └── starlight_paws/       # 5-level UNROM 512 platformer example
├── scripts/setup.sh          # Ubuntu setup script (cc65 + Mesen 2.1.1)
├── skills/                   # 7 agent skills (pixel-art, music, level-design, 6502-physics, game-qa, storytelling, arcade-genres)
├── src/                      # Rust CLI, music compiler, OKLab art pipeline, builder, validator, MCP server
└── tests/                    # Integration tests (incl. live Mesen 2) and coverage suite
```

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). Report security issues privately as described in [SECURITY.md](SECURITY.md).

## License

Licensed under the [MIT License](LICENSE) © 2026 [medlabib](https://github.com/medlabib).

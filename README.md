<div align="center">

<img src="docs/assets/logo.png" alt="makeNES logo" width="640" />

### Deterministic NES compiler and Mesen 2 validator for AI agents

[![CI](https://github.com/medlabib/makeNES/actions/workflows/ci.yml/badge.svg)](https://github.com/medlabib/makeNES/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-crimson.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2021-orange.svg)](Cargo.toml)
[![Coverage](https://img.shields.io/badge/Rust%20Coverage-100%25%20lines%20%26%20fns-brightgreen.svg)](.github/workflows/ci.yml)
[![Mappers](https://img.shields.io/badge/Mappers-NROM%200%20%7C%20UxROM%202%20%7C%20MMC3%204%20%7C%20UNROM%20512-blue.svg)](docs/HARDWARE.md)
[![Play in Browser](https://img.shields.io/badge/Play%20in%20Browser-WASM-3dff9a?labelColor=0b0c12)](https://medlabib.github.io/makeNES/)

[![makeNES MCP server](https://mcprush.com/badge/makenes-mcp/card.svg)](https://mcprush.com/to/makenes-mcp?ref=badge)

<p>
  <a href="https://claude.ai/new?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20makenes%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20shmup%2C%20racing%2C%20fighting%2C%20pseudo3d%2C%20football%2C%20basketball%2C%20jrpg%2C%20tactics%2C%20run-and-gun%2C%20and%20brawler%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.%20If%20I%20want%20to%20play%20directly%20in%20the%20browser%2C%20load%20the%20ROM%20in%20web%2F%20%28or%20https%3A%2F%2Fmedlabib.github.io%2FmakeNES%2F%3From%3D%3Curl%3E%29%20%E2%80%94%20nrom%2C%20uxrom%2C%20mmc3%2C%20and%20unrom512%20%28Mapper%2030%20%2F%20NES%202.0%29%20are%20all%20supported.">
    <img src="https://img.shields.io/badge/Try%20it%20on-Claude-D97757?style=for-the-badge&logo=claude&logoColor=white" alt="Try it on Claude" />
  </a>
  <a href="https://chatgpt.com/?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20makenes%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20shmup%2C%20racing%2C%20fighting%2C%20pseudo3d%2C%20football%2C%20basketball%2C%20jrpg%2C%20tactics%2C%20run-and-gun%2C%20and%20brawler%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.%20If%20I%20want%20to%20play%20directly%20in%20the%20browser%2C%20load%20the%20ROM%20in%20web%2F%20%28or%20https%3A%2F%2Fmedlabib.github.io%2FmakeNES%2F%3From%3D%3Curl%3E%29%20%E2%80%94%20nrom%2C%20uxrom%2C%20mmc3%2C%20and%20unrom512%20%28Mapper%2030%20%2F%20NES%202.0%29%20are%20all%20supported.">
    <img src="docs/assets/badge-codex.svg" alt="Try it on Codex" />
  </a>
  <a href="https://grok.com/?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20makenes%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20shmup%2C%20racing%2C%20fighting%2C%20pseudo3d%2C%20football%2C%20basketball%2C%20jrpg%2C%20tactics%2C%20run-and-gun%2C%20and%20brawler%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.%20If%20I%20want%20to%20play%20directly%20in%20the%20browser%2C%20load%20the%20ROM%20in%20web%2F%20%28or%20https%3A%2F%2Fmedlabib.github.io%2FmakeNES%2F%3From%3D%3Curl%3E%29%20%E2%80%94%20nrom%2C%20uxrom%2C%20mmc3%2C%20and%20unrom512%20%28Mapper%2030%20%2F%20NES%202.0%29%20are%20all%20supported.">
    <img src="https://img.shields.io/badge/Try%20it%20on-Grok-000000?style=for-the-badge&logo=x&logoColor=white" alt="Try it on Grok" />
  </a>
  <a href="https://medlabib.github.io/makeNES/gemini.html">
    <img src="https://img.shields.io/badge/Try%20it%20on-Gemini-4285F4?style=for-the-badge&logo=googlegemini&logoColor=white" alt="Try it on Gemini" />
  </a>
</p>

[Play Online](https://medlabib.github.io/makeNES/) · [Showcase](https://medlabib.github.io/makeNES/showcase.html) · [Releases](https://github.com/medlabib/makeNES/releases/latest) · [Wiki](docs/wiki/Home.md) · [Getting Started](docs/wiki/Getting-Started.md) · [AI Agents](docs/wiki/AI-Agents.md) · [CLI Reference](docs/wiki/CLI-Reference.md) · [Pixel-Art Pipeline](docs/wiki/Pixel-Art-Pipeline.md) · [Genre & Story Analysis](docs/GENRE_AND_STORY_ANALYSIS.md) · [Hardware Guide](docs/HARDWARE.md) · [Contributing](CONTRIBUTING.md)

</div>

---

makeNES is a toolchain for creating real NES games with AI coding agents. The agent writes a GameSpec, designs levels, draws pixel art and composes music. The Rust CLI (`makenes`) compiles those inputs into a native 6502 cartridge ROM; identical inputs and pinned tools produce byte-identical builds.

Choose from twelve native genres: platformer, top-down adventure, shoot 'em up, racing, fighting, pseudo-3D racing, football, basketball, turn-based RPG, grid tactics, overhead co-op run-and-gun, and scrolling brawler. The compiler targets four cartridge mappers (NROM, UxROM, MMC3 and UNROM 512). It checks the hardware limits that shaped NES game design, from palette and tile counts to sprite budgets and NTSC frame timing.

Use headless Mesen 2 to test the resulting ROM with controller inputs, inspect the rendered frames and measure runtime behavior. You can build without Mesen, but strict validation requires it. Running on a physical console is a separate test; see the [hardware guide](docs/HARDWARE.md).

## Quick Start

### Prerequisites

- Rust (version pinned in [`rust-toolchain.toml`](rust-toolchain.toml))
- `cc65` (`ca65`, `ld65`)
- Optional for compilation (required for `--strict` runtime validation and previews): Mesen 2.1.1, `xvfb`, and `libsdl2-2.0-0` (`./scripts/setup.sh` checks and installs missing Ubuntu packages and Mesen 2.1.1)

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

# Lint story graphs, scaffold a story arc, or generate/lint multi-stage levels
cargo run -- story --spec games/crypt_of_embers/spec.json
cargo run -- level --genre platformer --levels 3 --screens 4 -o levels.txt

# Validate GameSpec text fields against the 43-glyph 5x7 font
python3 skills/nes-storytelling/scripts/story_check.py --spec games/crypt_of_embers/spec.json

# Capture PNG/GIF previews, print flash guides, or start the MCP server
cargo run -- preview cat.nes --output preview.gif --frames 24 --genre platformer
cargo run -- flash cat.nes --target everdrive
cargo run -- mcp --root .
```

See [CLI Reference](docs/wiki/CLI-Reference.md) and [Level Format](docs/wiki/Level-Format.md) for every flag and ASCII/JSON symbol.

## Use with Your AI Agent

Call `makenes_capabilities` to discover the twelve native engines and seven authoring schemas. Select a genre explicitly with `makenes_plan.genre` or `makenes plan --genre top-down --idea "underground village"`. Call `makenes_example` with a genre to retrieve an editable original spec, map and input replay. Agents can write their own levels, run `makenes_check` to see the compiler's static diagnostics and exact generated map JSON, then pass the revised maps as `level_data` to `makenes_build`. The live resource ledger reports tile, RAM, mapper-bank and sampled runtime headroom throughout the agent loop. Use `makenes_check` with `link_probe: true` for exact linked allocation without saving a ROM, and `makenes_compare_budget` to compare iterations. [Learn how to read budget evidence](docs/wiki/MCP-Server.md#live-hardware-budget-p31p35). Static checks don't replace strict Mesen controller replays. To extend the actual native engine set, see [Adding a native NES engine](docs/NATIVE-ENGINES.md). For 16-bit games, see the sister project [makeSNES](https://github.com/medlabib/makeSNES).

Clone the repository and open it in Claude Code, OpenAI Codex, xAI Grok Build or Google Gemini CLI. Each has project instructions and an MCP configuration. Trust or enable the server in your client as needed. The browser links start a design conversation; building and testing still require an agent with access to the repository and toolchain.

| Agent | Launch in Browser | Context File | MCP / Plugin Config | Quick CLI Setup |
|---|---|---|---|---|
| Claude | [Try it on Claude](https://claude.ai/new?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20makenes%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20shmup%2C%20racing%2C%20fighting%2C%20pseudo3d%2C%20football%2C%20basketball%2C%20jrpg%2C%20tactics%2C%20run-and-gun%2C%20and%20brawler%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.%20If%20I%20want%20to%20play%20directly%20in%20the%20browser%2C%20load%20the%20ROM%20in%20web%2F%20%28or%20https%3A%2F%2Fmedlabib.github.io%2FmakeNES%2F%3From%3D%3Curl%3E%29%20%E2%80%94%20nrom%2C%20uxrom%2C%20mmc3%2C%20and%20unrom512%20%28Mapper%2030%20%2F%20NES%202.0%29%20are%20all%20supported.) | [`CLAUDE.md`](CLAUDE.md) | [`.mcp.json`](.mcp.json), [`.claude-plugin/plugin.json`](.claude-plugin/plugin.json) | `claude` (reads `.mcp.json`; plugin manifest bundles `skills/`) |
| Codex | [Try it on Codex](https://chatgpt.com/?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20makenes%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20shmup%2C%20racing%2C%20fighting%2C%20pseudo3d%2C%20football%2C%20basketball%2C%20jrpg%2C%20tactics%2C%20run-and-gun%2C%20and%20brawler%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.%20If%20I%20want%20to%20play%20directly%20in%20the%20browser%2C%20load%20the%20ROM%20in%20web%2F%20%28or%20https%3A%2F%2Fmedlabib.github.io%2FmakeNES%2F%3From%3D%3Curl%3E%29%20%E2%80%94%20nrom%2C%20uxrom%2C%20mmc3%2C%20and%20unrom512%20%28Mapper%2030%20%2F%20NES%202.0%29%20are%20all%20supported.) | [`AGENTS.md`](AGENTS.md) | [`.codex/config.toml`](.codex/config.toml) | `codex` (reads `AGENTS.md` and `.codex/config.toml`) |
| Grok | [Try it on Grok](https://grok.com/?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20makenes%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20shmup%2C%20racing%2C%20fighting%2C%20pseudo3d%2C%20football%2C%20basketball%2C%20jrpg%2C%20tactics%2C%20run-and-gun%2C%20and%20brawler%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.%20If%20I%20want%20to%20play%20directly%20in%20the%20browser%2C%20load%20the%20ROM%20in%20web%2F%20%28or%20https%3A%2F%2Fmedlabib.github.io%2FmakeNES%2F%3From%3D%3Curl%3E%29%20%E2%80%94%20nrom%2C%20uxrom%2C%20mmc3%2C%20and%20unrom512%20%28Mapper%2030%20%2F%20NES%202.0%29%20are%20all%20supported.) | [`AGENTS.md`](AGENTS.md) | [`.grok/config.toml`](.grok/config.toml), [`.mcp.json`](.mcp.json) | `grok` (reads `AGENTS.md` and MCP config) |
| Gemini | [Try it on Gemini](https://medlabib.github.io/makeNES/gemini.html) | [`GEMINI.md`](GEMINI.md) | [`.gemini/settings.json`](.gemini/settings.json), [`gemini-extension.json`](gemini-extension.json) | `gemini extensions install https://github.com/medlabib/makeNES` |

<sub>Because `gemini.google.com/app` does not read prompts from URL query strings, the Gemini link opens the makeNES launcher page where you can copy-and-open Gemini in one click or launch pre-filled directly in Google AI Studio. See [AI Agents](docs/wiki/AI-Agents.md) for manual MCP commands and skill setup.</sub>

```text
Help me design and build a playable NES game using https://github.com/medlabib/makeNES (Rust CLI: makenes, MCP server + 6502 engines for platformer, top-down, shmup, racing, fighting, pseudo3d, football, basketball, jrpg, tactics, run-and-gun, and brawler). Ask me for a genre, theme, and hero idea, then generate the GameSpec JSON, ASCII levels, and custom NES pixel art. If I want to play directly in the browser, load the ROM in web/ (or https://medlabib.github.io/makeNES/?rom=<url>) — nrom, uxrom, mmc3, and unrom512 (Mapper 30 / NES 2.0) are all supported.
```

## Example Games

The current source collection covers twelve engines and builds fifteen cartridges: ten existing authored games, the Starlight Paws UxROM variant, and four new native examples. The new examples use the toolchain's built-in art and music; replace those assets when developing your own game. Each cartridge has a controller replay. Check the linked workflows for acceptance of a particular commit.

The browser supports two independent controller ports through on-screen controls, keyboards and standard gamepads. Use Player 2 to reveal the second touch pad; the game must itself support multiplayer.

Play the current games, including the [Starlight Paws UxROM cartridge variant](https://medlabib.github.io/makeNES/?rom=roms/starlight_paws_uxrom.nes), in [the browser player](https://medlabib.github.io/makeNES/). Download individual ROMs or the [complete ZIP](https://medlabib.github.io/makeNES/roms/makeNES_showcase_roms.zip), with [SHA-256 checksums](https://medlabib.github.io/makeNES/roms/SHA256SUMS.txt) and [build manifest](https://medlabib.github.io/makeNES/roms/manifest.json). The Pages collection is labeled `build_only`. The [release workflow](https://github.com/medlabib/makeNES/actions/workflows/release.yml) builds all showcase ROMs twice and verifies their entire campaigns with Mesen. [Versioned releases](https://github.com/medlabib/makeNES/releases/latest) are published only for an explicit version tag or a deliberate version change in `release-request.json`. ROM binaries are not committed to git. The [showcase gallery](https://medlabib.github.io/makeNES/showcase.html) links each game, its source and the release collection.

MMC3 ROMs use a checksummed battery-backed stage checkpoint. On the title screen, press **START** for a new campaign or **B** to continue a valid unfinished campaign (the prompt appears only when a checkpoint is available). The current stage, high score and story flags persist; the resumed stage starts a fresh attempt with default lives, score and match state. NROM, UxROM and UNROM 512 do not use this battery-save path.

In basketball and football, press **Select** on the title screen to choose 1P or 2P. The HUD marks the attacking team with `!` and shows the target as `TO` followed by two digits. Set `rules.match_points` to change the default score needed to win. Both teams attack to the right and retain their team colors when they switch roles. In 1P, you control the defense during the CPU's possession. In 2P, each controller stays with its team.

- **Basketball** — Move with the D-pad, pass with B, and hold then release A to shoot. On defense, switch guards with B and stay within 16 pixels of the shooter on both axes to contest a jump shot. Dunks bypass the contest. Possession changes after a shot or shot-clock violation. First to 10 wins by default.
- **Football** — Snap with A or B, run with the D-pad, hold A to sprint, and tap B as quarterback to pass. On defense, steer the lead defender into the carrier. Touchdowns and turnovers on downs switch possession. First to 14 wins by default.

### Four new native game styles

| Original example | Native gameplay | Controls |
| --- | --- | --- |
| [Moonwell](examples/moonwell) | Single-hero exploration, separate turn-based encounters, experience and healing stock | D-pad explore; A attack, B tonic, Select guard during encounters |
| [Iron Causeway](examples/iron_causeway) | Single-grid tactical movement and alternating enemy turns | Tap D-pad to move one tile, A attack adjacent foe, B guard |
| [Signal Patrol](examples/signal_patrol) | Shared-room overhead action with two independent players, two weapons and regrouping | Select 2P at title; D-pad move, A fire, B switch weapon |
| [Brass Ward](examples/brass_ward) | Side-scrolling melee, combo hits and clear-foes exit | D-pad move, A jump, B melee, Down guard |

These examples are deliberately small and editable. They are native engines, not arbitrary scripting systems or copies of commercial games. The RPG currently has one playable hero, tactics uses one controllable unit, co-op shares a room, and the brawler uses a continuous side-view floor rather than a belt-scrolling depth plane.

### What the showcase tests cover

[CI](https://github.com/medlabib/makeNES/actions/workflows/ci.yml) rebuilds the authored showcase games with their own assets and runs strict checks, short controller replays and full campaigns in Mesen. The reports linked below are snapshots of earlier builds. To check your current checkout with cc65 and Mesen installed, run `cargo test --locked --test coverage_extra showcase_games_regression -- --exact`.

Each game also has a full controller-only campaign that reaches its victory ending. The release workflow checks every stage, authored pacing windows, cumulative lag, scanline sprites, total visible OAM entries and CPU/NMI timing. It includes the UxROM variant in the same checks. The new native examples also have a dedicated strict mapper and balance regression (`cargo test --locked --test coverage_extra native_expansion_`).

| Campaign replay | What it checks |
| --- | --- |
| [Crypt of Embers](games/crypt_of_embers/campaign.json) | Ember quotas that unlock the first two exits, three interconnected dungeons, the Ember Crypt Lord encounter and the ending |
| [Iron Fist Dojo](games/iron_fist_dojo/campaign.json) | Six round wins against the CPU and both pages of each intermission |
| [Neon Horizon](games/neon_horizon/campaign.json) | Three laps on each of three highways, both cutscenes and the championship ending |
| [Turbo Drift](games/turbo_drift/campaign.json) | Twelve laps against the CPU, all ordered checkpoints, both cutscenes and the cup ending |
| [Starlight Paws](games/starlight_paws/campaign.json) | Five stages, four transitions, the Citadel boss fight and the ending |
| [Solar Drift](games/solar_drift/campaign.json) | Three stages with increasing ordinary enemy fire pressure, a scrolling stop at the Dreadnought, its defeat and the ending |
| [Gridiron Blitz](games/gridiron_blitz/campaign.json) | Three football matches, changes of possession and both cutscenes |
| [Hoop Dynasty](games/hoop_dynasty/campaign.json) | Scoring by both teams, three basketball wins and both cutscenes |
| [Moonbound](games/moonbound/campaign.json) | Three stages with air jumps, a phased final boss and the relay restored |
| [Metro Heat](games/metro_heat/campaign.json) | Three districts, the Fixer conversation and its reactive intermission, vehicle transitions, final boss and escape |
| [Moonwell](examples/moonwell/campaign.json) | Separate encounter, attack, tonic, guard, experience and victory |
| [Iron Causeway](examples/iron_causeway/campaign.json) | Single-tile movement, guard, enemy action, attack and victory |
| [Signal Patrol](examples/signal_patrol/campaign.json) | 2P selection, independent movement and shot, weapon switching and victory |
| [Brass Ward](examples/brass_ward/campaign.json) | Guard, melee hit, cleared foe, scrolling traversal and victory |

Starlight Paws also supports Down+A to descend through one-way platforms; a focused engine regression covers this move separately from its complete campaign. These tests run in an emulator. See the [hardware guide](docs/HARDWARE.md) for console testing.

### Selected showcase previews

[View the complete, current cartridge gallery](https://medlabib.github.io/makeNES/showcase.html). Versioned release collections remain tied to their own source commits.

<table>
  <tr>
    <td align="center" width="25%">
      <img src="games/starlight_paws/preview.gif" alt="Starlight Paws animated preview" width="192" />
      <br />
      <strong>Starlight Paws</strong> (<a href="https://medlabib.github.io/makeNES/?rom=roms/starlight_paws.nes">play</a> · <a href="games/starlight_paws/validation_report.md">report</a>)
      <br />
      <sub><code>platformer</code> · UNROM 512 · 5 biomes, Wizard Cat, <code>?</code> blocks, checkpoints, moving platforms, boss</sub>
    </td>
    <td align="center" width="25%">
      <img src="games/crypt_of_embers/preview.gif" alt="Crypt of Embers animated preview" width="192" />
      <br />
      <strong>Crypt of Embers</strong> (<a href="https://medlabib.github.io/makeNES/?rom=roms/crypt_of_embers.nes">play</a> · <a href="games/crypt_of_embers/validation_report.md">report</a>)
      <br />
      <sub><code>top-down</code> · UNROM 512 · 3 dungeons (2x2), Knight, sword slash, NPC dialog, chests, keys, boss</sub>
    </td>
    <td align="center" width="25%">
      <img src="games/solar_drift/preview.gif" alt="Solar Drift animated preview" width="192" />
      <br />
      <strong>Solar Drift</strong> (<a href="https://medlabib.github.io/makeNES/?rom=roms/solar_drift.nes">play</a> · <a href="games/solar_drift/validation_report.md">report</a>)
      <br />
      <sub><code>shmup</code> · NROM-256 · 3 stages, weapon upgrades, shields, destructible asteroids, Dreadnought boss</sub>
    </td>
    <td align="center" width="25%">
      <img src="games/turbo_drift/preview.gif" alt="Turbo Drift animated preview" width="192" />
      <br />
      <strong>Turbo Drift</strong> (<a href="https://medlabib.github.io/makeNES/?rom=roms/turbo_drift.nes">play</a> · <a href="games/turbo_drift/validation_report.md">report</a>)
      <br />
      <sub><code>racing</code> · UNROM 512 · 4 circuits, 2P / CPU AI, Sprite 0 HUD, 16-angle drift, boosts &amp; oil, cutscenes</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="25%">
      <img src="games/iron_fist_dojo/preview.gif" alt="Iron Fist Dojo animated preview" width="192" />
      <br />
      <strong>Iron Fist Dojo</strong> (<a href="https://medlabib.github.io/makeNES/?rom=roms/iron_fist_dojo.nes">play</a> · <a href="games/iron_fist_dojo/validation_report.md">report</a>)
      <br />
      <sub><code>fighting</code> · MMC3 · 3 arenas, 2P / CPU AI, frame data, fireballs, 1 KB CHR swaps, DMC SFX, SRAM</sub>
    </td>
    <td align="center" width="25%">
      <img src="games/neon_horizon/preview.gif" alt="Neon Horizon animated preview" width="192" />
      <br />
      <strong>Neon Horizon</strong> (<a href="https://medlabib.github.io/makeNES/?rom=roms/neon_horizon.nes">play</a> · <a href="games/neon_horizon/validation_report.md">report</a>)
      <br />
      <sub><code>pseudo3d</code> · MMC3 · 3 highways, 12-band scanline IRQ curves, 3 scaled car tiers, DMC SFX, SRAM</sub>
    </td>
    <td align="center" width="25%">
      <img src="games/gridiron_blitz/preview.gif" alt="Gridiron Blitz animated preview" width="192" />
      <br />
      <strong>Gridiron Blitz</strong> (<a href="https://medlabib.github.io/makeNES/?rom=roms/gridiron_blitz.nes">play</a> · <a href="games/gridiron_blitz/validation_report.md">report</a>)
      <br />
      <sub><code>football</code> · MMC3 · 3 fields, 5v5, Sprite 0 HUD, play-calling, 2.5D ball arc, 2P / CPU AI, DMC SFX, SRAM</sub>
    </td>
    <td align="center" width="25%">
      <img src="games/hoop_dynasty/preview.gif" alt="Hoop Dynasty animated preview" width="192" />
      <br />
      <strong>Hoop Dynasty</strong> (<a href="https://medlabib.github.io/makeNES/?rom=roms/hoop_dynasty.nes">play</a> · <a href="games/hoop_dynasty/validation_report.md">report</a>)
      <br />
      <sub><code>basketball</code> · MMC3 · 3 courts, 3v3, Sprite 0 HUD, shot meter, 2pt/3pt/dunks, 2P / CPU AI, DMC SFX, SRAM</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="25%">
      <img src="games/moonbound/preview.gif" alt="Moonbound animated preview" width="192" />
      <br />
      <strong>Moonbound</strong> (<a href="https://medlabib.github.io/makeNES/?rom=roms/moonbound.nes">play</a> · <a href="games/moonbound/validation_report.md">report</a>)
      <br />
      <sub><code>platformer</code> · MMC3 · 3 stages, air jump, healing pickups, phased Warden boss</sub>
    </td>
  </tr>
</table>

## What's Included

- [GameSpec mechanics](docs/wiki/GameSpec-Reference.md#native-mechanics): optional abilities, enemy behaviors, interactions, objectives, animation timing and boss phases. Try [Sky Steps](examples/sky-steps.json) with [its map](examples/sky-steps.txt), or explore [Moonbound's spec](games/moonbound/spec.json) for a complete campaign.
- [Stage overrides](docs/wiki/GameSpec-Reference.md#stage-level-creative-direction): select NES palette banks, music cues and ordinary enemy behavior for individual stages. Music supports repeating 8-, 16-, 32- and 64-step channel patterns compiled to the same native tables.
- [Level design](docs/wiki/Level-Format.md): ASCII and JSON maps, deterministic campaign templates, jump reach estimates, room-aware key/door checks and genre-specific linting.
- [Storytelling](docs/wiki/GameSpec-Reference.md): a 43-glyph NES font, multi-page dialogue, intro and intermission cutscenes, 64 story flags, conditional endings and graph linting.
- [Pixel art](docs/wiki/Pixel-Art-Pipeline.md): PNG asset import, OKLab palette matching, background removal, shared-scale sprite normalization, optional Bayer dithering and previews. Title and ending art accepts up to 128x32 pixels and 48 unique tiles.
- [Agent iteration](docs/wiki/MCP-Server.md#iterate-on-an-authored-game): audit assets and music, inspect linked resources and symbols, then playtest controller timelines with frame screenshots and structured assertions.
- [Hardware targets](docs/HARDWARE.md): mapper-specific cartridge output and flash-cart instructions for EverDrive, PowerPak, INLRetro and NESMaker.

For the 6502 engines, memory layout, cartridge banking, shared runtime and APU/DMC audio, see [Engine Architecture](docs/wiki/Engine-Architecture.md). The [agent setup guide](docs/wiki/AI-Agents.md) lists all eight bundled NES design and QA skills.

### What validation means

- The Rust compiler and validator must pass Clippy with no warnings and retain 100% line and function coverage in `src/`. These numbers do not measure coverage of 6502 assembly instructions.
- `--strict` on `build` or `validate` (or `strict: true` on `makenes_validate`) requires Mesen runtime checks and treats warnings as failures. Use a two-controller replay with `inputs_p2` when needed. See the [CLI reference](docs/wiki/CLI-Reference.md).
- A short smoke test checks boot, controls, rendering and audio. A complete campaign replay additionally checks the authored victory path and frame-by-frame hardware budgets. The release collection records the results with ROM and replay hashes.
- Console testing is still manual. Emulator evidence does not establish physical NES or Famicom compatibility.

The [roadmap](docs/ROADMAP.md) records the work through P35 and its acceptance criteria. The [original genre and story analysis](docs/GENRE_AND_STORY_ANALYSIS.md) explains the earlier design decisions.

## Repository Structure

```text
makeNES/
├── .claude-plugin/           # Claude Code plugin manifest (bundles skills/ and .mcp.json)
├── .claudeignore             # Keeps build artifacts and binaries out of agent context
├── .codex/config.toml        # OpenAI Codex CLI MCP config
├── .gemini/settings.json     # Gemini CLI MCP config
├── .geminiignore             # Keeps build artifacts and binaries out of agent context
├── .github/                  # CI and release workflows, issue forms, PR template
├── .grok/config.toml         # xAI Grok Build CLI MCP config
├── .mcp.json                 # Claude Code and Grok Build MCP config
├── AGENTS.md                 # Shared agent instructions (Codex, Grok Build, others)
├── CLAUDE.md                 # Claude Code context (imports @AGENTS.md)
├── GEMINI.md                 # Gemini CLI context (imports @AGENTS.md)
├── gemini-extension.json     # Gemini CLI extension manifest
├── asm/                      # 8 6502 engines (platformer, topdown, shmup, racing, fighting,
│                             #   pseudo3d, football, basketball), runtimes, linker cfgs
├── docs/
│   ├── assets/               # Project logo and Codex badge SVG
│   ├── wiki/                 # Version-controlled wiki pages and sidebar
│   ├── GENRE_AND_STORY_ANALYSIS.md # Original genre and storytelling gap analysis
│   ├── HARDWARE.md           # Flash-cart and CRT safety guide
│   ├── PRD.md                # Historical product requirements
│   ├── ROADMAP.md            # P0–P7 milestones
│   └── REVIEW_AND_PLAN.md    # Architecture review and plan
├── examples/                 # Minimal GameSpec, sprite PNG, ASCII/JSON level samples
├── games/
│   ├── crypt_of_embers/      # 3-dungeon 2x2 UNROM 512 top-down example
│   ├── gridiron_blitz/       # 3-field MMC3 5v5 football example
│   ├── hoop_dynasty/         # 3-court MMC3 3v3 basketball example
│   ├── iron_fist_dojo/       # 3-arena MMC3 1v1 fighting example
│   ├── moonbound/            # 3-stage MMC3 platformer using native mechanics
│   ├── neon_horizon/         # 3-highway MMC3 pseudo-3D racer example
│   ├── solar_drift/          # 3-stage NROM-256 horizontal shmup example
│   ├── starlight_paws/       # 5-level UNROM 512 platformer example
│   └── turbo_drift/          # 4-circuit UNROM 512 top-down racer example
├── scripts/                  # Toolchain setup and reproducible showcase builds
├── skills/                   # 8 agent skills (pixel-art, music, level-design, 6502-physics,
│                             #   game-logic, game-qa, storytelling, arcade-genres)
├── src/                      # Rust CLI, music/story compilers, OKLab art pipeline, validator, MCP
├── tests/                    # Integration tests (incl. live Mesen 2) and coverage suite
└── web/                      # Browser player and WebAssembly emulator
```

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). Report security issues privately as described in [SECURITY.md](SECURITY.md).

## License

Licensed under the [MIT License](LICENSE) © 2026 [medlabib](https://github.com/medlabib).

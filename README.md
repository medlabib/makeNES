<div align="center">

<img src="docs/assets/logo.png" alt="makeNES logo" width="640" />

### Deterministic NES compiler and Mesen 2 validator for AI agents

[![CI](https://github.com/medlabib/makeNES/actions/workflows/ci.yml/badge.svg)](https://github.com/medlabib/makeNES/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-crimson.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2021-orange.svg)](Cargo.toml)
[![Coverage](https://img.shields.io/badge/Rust%20Coverage-100%25%20lines%20%26%20fns-brightgreen.svg)](.github/workflows/ci.yml)
[![Mappers](https://img.shields.io/badge/Mappers-NROM%200%20%7C%20UxROM%202%20%7C%20MMC3%204%20%7C%20UNROM%20512-blue.svg)](docs/HARDWARE.md)
[![Play in Browser](https://img.shields.io/badge/Play%20in%20Browser-WASM-3dff9a?labelColor=0b0c12)](https://medlabib.github.io/makeNES/)

<p>
  <a href="https://claude.ai/new?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20makenes%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20shmup%2C%20racing%2C%20fighting%2C%20pseudo3d%2C%20football%2C%20and%20basketball%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.%20If%20I%20want%20to%20play%20directly%20in%20the%20browser%2C%20load%20the%20ROM%20in%20web%2F%20%28or%20https%3A%2F%2Fmedlabib.github.io%2FmakeNES%2F%3From%3D%3Curl%3E%29%20%E2%80%94%20nrom%2C%20uxrom%2C%20mmc3%2C%20and%20unrom512%20%28Mapper%2030%20%2F%20NES%202.0%29%20are%20all%20supported.">
    <img src="https://img.shields.io/badge/Try%20it%20on-Claude-D97757?style=for-the-badge&logo=claude&logoColor=white" alt="Try it on Claude" />
  </a>
  <a href="https://chatgpt.com/?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20makenes%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20shmup%2C%20racing%2C%20fighting%2C%20pseudo3d%2C%20football%2C%20and%20basketball%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.%20If%20I%20want%20to%20play%20directly%20in%20the%20browser%2C%20load%20the%20ROM%20in%20web%2F%20%28or%20https%3A%2F%2Fmedlabib.github.io%2FmakeNES%2F%3From%3D%3Curl%3E%29%20%E2%80%94%20nrom%2C%20uxrom%2C%20mmc3%2C%20and%20unrom512%20%28Mapper%2030%20%2F%20NES%202.0%29%20are%20all%20supported.">
    <img src="docs/assets/badge-codex.svg" alt="Try it on Codex" />
  </a>
  <a href="https://grok.com/?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20makenes%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20shmup%2C%20racing%2C%20fighting%2C%20pseudo3d%2C%20football%2C%20and%20basketball%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.%20If%20I%20want%20to%20play%20directly%20in%20the%20browser%2C%20load%20the%20ROM%20in%20web%2F%20%28or%20https%3A%2F%2Fmedlabib.github.io%2FmakeNES%2F%3From%3D%3Curl%3E%29%20%E2%80%94%20nrom%2C%20uxrom%2C%20mmc3%2C%20and%20unrom512%20%28Mapper%2030%20%2F%20NES%202.0%29%20are%20all%20supported.">
    <img src="https://img.shields.io/badge/Try%20it%20on-Grok-000000?style=for-the-badge&logo=x&logoColor=white" alt="Try it on Grok" />
  </a>
  <a href="https://gemini.google.com/app">
    <img src="https://img.shields.io/badge/Try%20it%20on-Gemini-4285F4?style=for-the-badge&logo=googlegemini&logoColor=white" alt="Try it on Gemini" />
  </a>
</p>

[Play Online](https://medlabib.github.io/makeNES/) · [Wiki](docs/wiki/Home.md) · [Getting Started](docs/wiki/Getting-Started.md) · [AI Agents](docs/wiki/AI-Agents.md) · [CLI Reference](docs/wiki/CLI-Reference.md) · [Pixel-Art Pipeline](docs/wiki/Pixel-Art-Pipeline.md) · [Genre & Story Analysis](docs/GENRE_AND_STORY_ANALYSIS.md) · [Hardware Guide](docs/HARDWARE.md) · [Contributing](CONTRIBUTING.md)

</div>

---

makeNES (Rust crate and CLI: `makenes`) is a deterministic NES development and verification environment for AI game-creation agents. It compiles `GameSpec` JSON, ASCII or JSON levels, pixel art, and chiptune music into byte-identical `.nes` ROMs, then verifies them through static checks, level linters, headless Mesen 2 runs, and deterministic controller replays.

Supported genres are `platformer`, `top-down`, `shmup`, `racing`, `fighting`, `pseudo3d`, `football`, and `basketball`, targeting NROM-256 (Mapper 0, iNES 1.0), UxROM (Mapper 2, 128 KiB PRG, 8 KiB CHR-RAM), UNROM 512 (Mapper 30, NES 2.0, CHR-RAM), and MMC3 (Mapper 4 / TxROM, scanline IRQs, 1 KB/2 KB CHR swaps, battery PRG-RAM, and APU DMC audio). Generated ROMs are verified in headless Mesen 2 and include flash-cart packaging profiles for EverDrive, PowerPak, INLRetro, and NESMaker (see [Hardware Guide](docs/HARDWARE.md) for emulator vs. physical hardware testing boundaries).

## Use with Your AI Agent

makeNES includes project context and MCP configuration for Claude Code, OpenAI Codex, xAI Grok Build, and Google Gemini CLI. Clone the repository and your agent picks up the server and instructions automatically.

| Agent | Launch in Browser | Context File | MCP / Plugin Config | Quick CLI Setup |
|---|---|---|---|---|
| Claude | [Try it on Claude](https://claude.ai/new?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20makenes%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20shmup%2C%20racing%2C%20fighting%2C%20pseudo3d%2C%20football%2C%20and%20basketball%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.%20If%20I%20want%20to%20play%20directly%20in%20the%20browser%2C%20load%20the%20ROM%20in%20web%2F%20%28or%20https%3A%2F%2Fmedlabib.github.io%2FmakeNES%2F%3From%3D%3Curl%3E%29%20%E2%80%94%20nrom%2C%20uxrom%2C%20mmc3%2C%20and%20unrom512%20%28Mapper%2030%20%2F%20NES%202.0%29%20are%20all%20supported.) | [`CLAUDE.md`](CLAUDE.md) | [`.mcp.json`](.mcp.json), [`.claude-plugin/plugin.json`](.claude-plugin/plugin.json) | `claude` (reads `.mcp.json`; plugin manifest bundles `skills/`) |
| Codex | [Try it on Codex](https://chatgpt.com/?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20makenes%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20shmup%2C%20racing%2C%20fighting%2C%20pseudo3d%2C%20football%2C%20and%20basketball%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.%20If%20I%20want%20to%20play%20directly%20in%20the%20browser%2C%20load%20the%20ROM%20in%20web%2F%20%28or%20https%3A%2F%2Fmedlabib.github.io%2FmakeNES%2F%3From%3D%3Curl%3E%29%20%E2%80%94%20nrom%2C%20uxrom%2C%20mmc3%2C%20and%20unrom512%20%28Mapper%2030%20%2F%20NES%202.0%29%20are%20all%20supported.) | [`AGENTS.md`](AGENTS.md) | [`.codex/config.toml`](.codex/config.toml) | `codex` (reads `AGENTS.md` and `.codex/config.toml`) |
| Grok | [Try it on Grok](https://grok.com/?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20makenes%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20shmup%2C%20racing%2C%20fighting%2C%20pseudo3d%2C%20football%2C%20and%20basketball%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.%20If%20I%20want%20to%20play%20directly%20in%20the%20browser%2C%20load%20the%20ROM%20in%20web%2F%20%28or%20https%3A%2F%2Fmedlabib.github.io%2FmakeNES%2F%3From%3D%3Curl%3E%29%20%E2%80%94%20nrom%2C%20uxrom%2C%20mmc3%2C%20and%20unrom512%20%28Mapper%2030%20%2F%20NES%202.0%29%20are%20all%20supported.) | [`AGENTS.md`](AGENTS.md) | [`.grok/config.toml`](.grok/config.toml), [`.mcp.json`](.mcp.json) | `grok` (reads `AGENTS.md` and MCP config) |
| Gemini | [Try it on Gemini](https://gemini.google.com/app) | [`GEMINI.md`](GEMINI.md) | [`.gemini/settings.json`](.gemini/settings.json), [`gemini-extension.json`](gemini-extension.json) | `gemini extensions install https://github.com/medlabib/makeNES` |

<sub>Gemini's web app does not support URL prompt pre-fill, so copy the starter prompt below when opening Gemini in the browser. See [AI Agents](docs/wiki/AI-Agents.md) for manual MCP commands and skill setup.</sub>

```text
Help me design and build a playable NES game using https://github.com/medlabib/makeNES (Rust CLI: makenes, MCP server + 6502 engines for platformer, top-down, shmup, racing, fighting, pseudo3d, football, and basketball). Ask me for a genre, theme, and hero idea, then generate the GameSpec JSON, ASCII levels, and custom NES pixel art. If I want to play directly in the browser, load the ROM in web/ (or https://medlabib.github.io/makeNES/?rom=<url>) — nrom, uxrom, mmc3, and unrom512 (Mapper 30 / NES 2.0) are all supported.
```

## Example Games

All eight example games below are regression-tested in CI (`showcase_games_regression`) with custom assets, custom music, deterministic controller replays, and portable SHA-256 validation reports.

Play all eight games plus the Starlight Paws UxROM cartridge variant directly in [the browser player](https://medlabib.github.io/makeNES/). Download individual ROMs or the [complete ZIP](https://medlabib.github.io/makeNES/roms/makeNES_showcase_roms.zip), with [SHA-256 checksums](https://medlabib.github.io/makeNES/roms/SHA256SUMS.txt) and [build manifest](https://medlabib.github.io/makeNES/roms/manifest.json). [GitHub Actions](https://github.com/medlabib/makeNES/actions/workflows/release.yml) builds a separate strict campaign-verified collection on main. Intentional version tags publish these ROMs to [GitHub Releases](https://github.com/medlabib/makeNES/releases). ROM binaries are not committed to git.

MMC3 ROMs use a checksummed battery-backed stage checkpoint. On the title screen, press **START** for a new campaign or **B** to continue a valid unfinished campaign (the prompt appears only when a checkpoint is available). The current stage, high score and story flags persist; the resumed stage starts a fresh attempt with default lives, score and match state. NROM, UxROM and UNROM 512 do not use this battery-save path.

In basketball and football, press **Select** on the title screen to choose 1P or 2P. The HUD marks the attacking team with `!` and shows the target as `TO` followed by two digits. Set `rules.match_points` to change the default score needed to win. Both teams attack to the right and retain their team colors when they switch roles. In 1P, you control the defense during the CPU's possession. In 2P, each controller stays with its team.

- **Basketball** — Move with the D-pad, pass with B, and hold then release A to shoot. On defense, switch guards with B and stay within 16 pixels of the shooter on both axes to contest a jump shot. Dunks bypass the contest. Possession changes after a shot or shot-clock violation. First to 10 wins by default.
- **Football** — Snap with A or B, run with the D-pad, hold A to sprint, and tap B as quarterback to pass. On defense, steer the lead defender into the carrier. Touchdowns and turnovers on downs switch possession. First to 14 wins by default.

### What the showcase tests cover

[CI](https://github.com/medlabib/makeNES/actions/workflows/ci.yml) rebuilds all eight games with their own assets and runs strict checks and a short controller replay in Mesen. The reports linked below are snapshots of earlier builds. To check your current checkout with cc65 and Mesen installed, run `cargo test --locked --test coverage_extra showcase_games_regression -- --exact`.

All eight showcases have a second, controller-only replay that reaches the victory ending on the same ROM. Each replay enforces zero lag and at most eight sprites per scanline.

| Campaign replay | What it checks |
| --- | --- |
| [Crypt of Embers](games/crypt_of_embers/campaign.json) | South and east passages in three dungeons, the Crypt Lord encounter, a sword kill and the ending |
| [Iron Fist Dojo](games/iron_fist_dojo/campaign.json) | Six round wins against the CPU and both pages of each intermission |
| [Neon Horizon](games/neon_horizon/campaign.json) | Three laps on each of three highways, both cutscenes and the championship ending |
| [Turbo Drift](games/turbo_drift/campaign.json) | Twelve laps against the CPU, all ordered checkpoints, both cutscenes and the cup ending |
| [Starlight Paws](games/starlight_paws/campaign.json) | Five stages, four transitions, the Citadel boss fight and the ending |
| [Solar Drift](games/solar_drift/campaign.json) | Three stages, a scrolling stop at the Dreadnought, its defeat and the ending |
| [Gridiron Blitz](games/gridiron_blitz/campaign.json) | Three football matches, changes of possession and both cutscenes |
| [Hoop Dynasty](games/hoop_dynasty/campaign.json) | Scoring by both teams, three basketball wins and both cutscenes |

These tests run in an emulator. See the [hardware guide](docs/HARDWARE.md) for console testing.

### Play the showcases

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
</table>

## What's Included

- [Stage-level creative direction](docs/wiki/GameSpec-Reference.md#stage-level-creative-direction): independently author native palettes, soundtrack cues and ordinary enemy behaviors per stage; use compact repeating track patterns without changing native music playback.
- [Agent iteration tools](docs/wiki/MCP-Server.md#iterate-on-an-authored-game) preflight assets and music, inspect linked resources and symbols, and run deterministic replays with exact-frame screenshots and structured observations.

- [GameSpec mechanics](docs/wiki/GameSpec-Reference.md#native-mechanics) compile optional abilities, behaviors, interactions, objectives, animation timing and boss phases into the existing engines. Try [Sky Steps](examples/sky-steps.json) with [its map](examples/sky-steps.txt).

- Eight 6502 engines (`asm/`):
  - `platformer`: momentum and B-sprint, Star Bolt shot, coyote time, jump buffer, variable jump height, 2 px ceiling corner nudge, `?` blocks, checkpoints, breakable bricks, moving platforms (`M`), jumper (`J`) and boss (`G`) enemies with hitstop/VFX/HP pips, alternating 2P, HI-SCORE and 1-UP, cutscenes and multi-endings, moonlit skyline backdrop, per-level biome palettes, and 3-song 64-step 4-channel APU music.
  - `top-down`: 4/8-way movement with diagonal normalization, 2D multi-room dungeon grids (`room_cols`), directional sword slash, multi-page `26x3` NPC dialogue (`NPC_TEXT_LO/HI` + 64-bit `story_flags`), treasure chests (`C`) and heart drops, keys and locked doors, chaser wisps (`F`), armored guards (`J`), Dungeon Guardian boss (`G`), cutscenes and multi-endings, and 3-song 64-step music.
  - `shmup`: 8-way flight with diagonal normalization, `A`/`B` fire, destructible asteroids, rapid and 3-way spread weapon upgrades, shields, dive-bombers (`F`), heavy cruisers (`J`), stage boss (`G`), hitstop/VFX, cutscenes and multi-endings, parallax starfield backdrop, and 3-song 64-step music.
  - `racing`: top-down circuit racing with simultaneous 2P (`JOY1`/`JOY2`) or CPU waypoint AI, Sprite 0 split HUD, variable metasprite cars + OAM rotation, 16-angle `COS_16`/`SIN_16` steering/drift, 6 surface types (road, grass, wall, boost, oil, finish/curb), ordered waypoints, and 3-lap races.
  - `fighting`: 1v1 fighting with simultaneous 2P + CPU ladder AI, variable metasprites, ROM frame-data tables, separate pushbox/hurtbox/hitbox AABBs, 8-frame input buffer (quarter-circle fireball), hitstop + sparks, BG nametable life bars + 99s BCD timer, best-of-3 round loop, and live 1 KB CHR pose swaps + APU DMC SFX on MMC3.
  - `pseudo3d`: MMC3 pseudo-3D highway racer with 12-band scanline IRQ (`$C000-$E001`) curve bending, NMI grass/rumble palette cycling, 3 depth-scaled car sprite tiers from CHR Bank 1 (8x8 far, 16x16 mid, 32x16 near), APU DMC SFX, and battery PRG-RAM high-score persistence.
  - `football`: 2-screen NT0/NT1 gridiron with 5v5 actors and OAM rotation, Sprite 0 split HUD, `PH_PLAYCALL`/`PH_LIVE`/`PH_WHISTLE`/`PH_TD` loop, 2.5D ball Z-arc + shadow, simultaneous 2P / CPU AI, APU DMC whistle/crowd SFX, Bank 15 touchdown flash, and battery PRG-RAM season saves.
  - `basketball`: 2-screen oblique 3v3 court with Sprite 0 split HUD, dribble bounce, passing, shot meter charge/release, 2pt/3pt/dunk arc + Bank 15 starburst flash, 24s shot clock, simultaneous 2P / CPU AI, APU DMC SFX, and battery PRG-RAM tournament saves.
- Story engine (`src/story.rs`, `asm/story_runtime.inc`, `makenes story`): 43-glyph font (with `?` and `,`), word-wrapped `26x3` multi-page dialog, `NPC_TEXT_LO/HI` pointer table, 64-bit `story_flags`, opening intro (`after_level: 0`) and between-level `ST_CUTSCENE` intermissions with `flag_set`, conditional `endings[]`, `story_lint` graph checks, and starter templates.
- Start/end art & pixel-art pipeline (`src/art.rs`, `src/palette.rs`, `src/art_gen.rs`, `src/png_import.rs`): built-in 32x32 symmetric title/ending emblems per genre, optional `title.png`/`ending.png` import (`<= 128x64`, `<= 48` deduplicated tiles on `BG2`), OKLab palette matching, saliency-aware 3-color extraction, chroma flood-fill background stripping, shared-scale animation normalization, optional 2x2 Bayer dithering, sprite checks, and 6x checkerboard previews.
- Levels engine & static/runtime checks (`src/level.rs`, `src/validate.rs`, `makenes level`): campaign generator (`?` blocks, `C` checkpoints, chests, flyers, heavy enemies, bosses, 4 racing circuit templates), ASCII/JSON export, jump-envelope BFS `level_lint` (`platformer`), 2D room-aware key/door softlock checks (`top-down`), lint checks for all 8 genres, CRT checks (no `$0D`, outline contrast, overscan title-safe HUD), headless Mesen 2 execution (Port 1 + Port 2, `emu_audio`, `emu_steer`, `emu_attack`, `emu_road_advance`, `emu_mmc3_irq`, `emu_ball_flight`, `emu_shot_arc`, `emu_dmc_audio`), deterministic `emu_replay` input timelines (`--replay`), lag-frame checks, scanline sprite limits (`<= 8`), and portable Markdown reports recording `rom_sha256`.
- Game logic rules (`src/rules.rs`): optional `GameSpec.rules` knobs (difficulty, lives, HP, gravity, jump power, coyote/buffer frames, speeds, fire cooldown, laps, top speed, fighter HP/round clock/AI skill, shot clock, TD points) validated and compiled into `config.inc` across all 8 engines.
- Hardware guides (`src/hardware.rs`): flash-cart instructions for EverDrive N8 / Pro, INLRetro, NESMaker, and PowerPak across Mappers 0, 4 (MMC3), and 30 (UNROM 512).
- Agent tooling (`src/mcp.rs`, `skills/`, `.claude-plugin/plugin.json`): sandboxed MCP server (protocol `2026-07-28` plus legacy clients) and 8 skills: `nes-pixel-art`, `nes-music` (with `compose_nes.py --json`), `nes-level-design`, `nes-6502-physics`, `nes-game-logic`, `nes-game-qa`, `nes-storytelling` (with `story_check.py`), and `nes-arcade-genres`.
- Verification scope:
  - `--strict` on `build` or `validate` (and `strict: true` on `makenes_validate`) requires the actual emulator game checks and fails on warnings. Standard validation preserves static-only use with a warning. Showcase CI uses strict validation. Two-controller timelines use `inputs_p2` in replay JSON.
  - Rust compiler and validator (`src/`): 100.00% line and function coverage enforced in CI via `llvm-cov`, plus `cargo clippy --all-targets -- -D warnings`.
  - 6502 engines and example games (`asm/`, `games/`): checked with static iNES/NES 2.0/CRT checks, headless Mesen 2.1.1 execution, visual frame-diff checks, and deterministic controller replays (`emu_replay`). Coverage numbers apply to Rust code in `src/`, not 6502 instructions.
  - Playtests: scripted Mesen 2 play sessions and frame audits (attribute tables, nametable seams, sprite alignment, AI lap progress, HUD readability) are covered in [skills/nes-game-qa/SKILL.md](skills/nes-game-qa/SKILL.md). Those passes caught and fixed 7 bugs in `racing`, `pseudo3d`, and `fighting`, 3 in `top-down` and `shmup`, and the `mt_id == 6` collectible overwrite plus court palette bugs in `football` and `basketball`.
  - Physical NES hardware: Mesen 2 checks ROM format, timing budgets, and mapper behavior, which is separate from running on a real console. See [docs/HARDWARE.md](docs/HARDWARE.md) for the hardware checklist.

For the [forward roadmap](docs/ROADMAP.md) and engine notes, read [docs/GENRE_AND_STORY_ANALYSIS.md](docs/GENRE_AND_STORY_ANALYSIS.md) and [docs/wiki/Genre-and-Story-Roadmap.md](docs/wiki/Genre-and-Story-Roadmap.md).

## Quick Start

### Prerequisites

- Rust (`cargo`, stable)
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
│   ├── PRD.md                # Product requirements document
│   └── REVIEW_AND_PLAN.md    # Architecture review and plan
├── examples/                 # Minimal GameSpec, sprite PNG, ASCII/JSON level samples
├── games/
│   ├── crypt_of_embers/      # 3-dungeon 2x2 UNROM 512 top-down example
│   ├── gridiron_blitz/       # 3-field MMC3 5v5 football example
│   ├── hoop_dynasty/         # 3-court MMC3 3v3 basketball example
│   ├── iron_fist_dojo/       # 3-arena MMC3 1v1 fighting example
│   ├── neon_horizon/         # 3-highway MMC3 pseudo-3D racer example
│   ├── solar_drift/          # 3-stage NROM-256 horizontal shmup example
│   ├── starlight_paws/       # 5-level UNROM 512 platformer example
│   └── turbo_drift/          # 4-circuit UNROM 512 top-down racer example
├── scripts/setup.sh          # Ubuntu setup script (cc65 + Mesen 2.1.1)
├── skills/                   # 8 agent skills (pixel-art, music, level-design, 6502-physics,
│                             #   game-logic, game-qa, storytelling, arcade-genres)
├── src/                      # Rust CLI, music/story compilers, OKLab art pipeline, validator, MCP
└── tests/                    # Integration tests (incl. live Mesen 2) and coverage suite
```

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). Report security issues privately as described in [SECURITY.md](SECURITY.md).

## License

Licensed under the [MIT License](LICENSE) © 2026 [medlabib](https://github.com/medlabib).


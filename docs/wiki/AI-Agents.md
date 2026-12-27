# AI Agents Setup (Claude, Codex, Grok, Gemini)

Open the repository in your coding agent to use its instructions and MCP configuration. Some clients require you to trust the project or approve the server first. The browser links below open a design conversation; they do not install the compiler or run Mesen.

## Try it in Your Browser

<p>
  <a href="https://claude.ai/new?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20makenes%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20shmup%2C%20racing%2C%20fighting%2C%20pseudo3d%2C%20football%2C%20and%20basketball%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.%20If%20I%20want%20to%20play%20directly%20in%20the%20browser%2C%20load%20the%20ROM%20in%20web%2F%20%28or%20https%3A%2F%2Fmedlabib.github.io%2FmakeNES%2F%3From%3D%3Curl%3E%29%20%E2%80%94%20nrom%2C%20uxrom%2C%20mmc3%2C%20and%20unrom512%20%28Mapper%2030%20%2F%20NES%202.0%29%20are%20all%20supported.">
    <img src="https://img.shields.io/badge/Try%20it%20on-Claude-D97757?style=for-the-badge&logo=claude&logoColor=white" alt="Try it on Claude" />
  </a>
  <a href="https://chatgpt.com/?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20makenes%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20shmup%2C%20racing%2C%20fighting%2C%20pseudo3d%2C%20football%2C%20and%20basketball%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.%20If%20I%20want%20to%20play%20directly%20in%20the%20browser%2C%20load%20the%20ROM%20in%20web%2F%20%28or%20https%3A%2F%2Fmedlabib.github.io%2FmakeNES%2F%3From%3D%3Curl%3E%29%20%E2%80%94%20nrom%2C%20uxrom%2C%20mmc3%2C%20and%20unrom512%20%28Mapper%2030%20%2F%20NES%202.0%29%20are%20all%20supported.">
    <img src="../assets/badge-codex.svg" alt="Try it on Codex" />
  </a>
  <a href="https://grok.com/?q=Help%20me%20design%20and%20build%20a%20playable%20NES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeNES%20%28Rust%20CLI%3A%20makenes%2C%20MCP%20server%20%2B%206502%20engines%20for%20platformer%2C%20top-down%2C%20shmup%2C%20racing%2C%20fighting%2C%20pseudo3d%2C%20football%2C%20and%20basketball%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%20ASCII%20levels%2C%20and%20custom%20NES%20pixel%20art.%20If%20I%20want%20to%20play%20directly%20in%20the%20browser%2C%20load%20the%20ROM%20in%20web%2F%20%28or%20https%3A%2F%2Fmedlabib.github.io%2FmakeNES%2F%3From%3D%3Curl%3E%29%20%E2%80%94%20nrom%2C%20uxrom%2C%20mmc3%2C%20and%20unrom512%20%28Mapper%2030%20%2F%20NES%202.0%29%20are%20all%20supported.">
    <img src="https://img.shields.io/badge/Try%20it%20on-Grok-000000?style=for-the-badge&logo=x&logoColor=white" alt="Try it on Grok" />
  </a>
  <a href="https://medlabib.github.io/makeNES/gemini.html">
    <img src="https://img.shields.io/badge/Try%20it%20on-Gemini-4285F4?style=for-the-badge&logo=googlegemini&logoColor=white" alt="Try it on Gemini" />
  </a>
</p>

## Play Directly in the Browser

The WebAssembly NES player in `web/` (powered by `tetanes-core`) is deployed to [medlabib.github.io/makeNES](https://medlabib.github.io/makeNES/) via `.github/workflows/pages.yml`.

- Direct ROM launch: `https://medlabib.github.io/makeNES/?rom=<url>` (or serve locally with `python3 -m http.server 8000 --directory web` and open `?rom=roms/game.nes`).
- Browser core mapper support: **iNES 1.0 & NES 2.0**, covering all makeNES targets (`nrom` / Mapper 0, `uxrom` / Mapper 2, `mmc3` / Mapper 4, and `unrom512` / Mapper 30 with 32 KB CHR-RAM) plus 30+ additional mappers.
- Controls: `WASD` or Arrow keys (D-Pad), `J`/`Z` (B), `K`/`X` (A), `Space`/`Shift` (Select), `Enter` (Start), `P` (Pause).

## Claude Code

- Context: `CLAUDE.md` (imports `@AGENTS.md`)
- Plugin manifest: `.claude-plugin/plugin.json` (bundles all 8 skills under `skills/` and `.mcp.json`)
- Project MCP config: `.mcp.json` (loaded automatically when running `claude` in the repo)
- Manual CLI add:
  ```bash
  claude mcp add makenes -- cargo run --quiet -- mcp --root .
  ```

## OpenAI Codex (CLI and Desktop)

- Context: `AGENTS.md`
- Project MCP config: `.codex/config.toml` (loaded when the project is trusted)
- Manual CLI add:
  ```bash
  codex mcp add makenes -- cargo run --quiet -- mcp --root .
  ```

## xAI Grok Build

- Context: `AGENTS.md` (Grok Build also reads `CLAUDE.md`)
- Project MCP config: `.grok/config.toml` and `.mcp.json`
- Manual CLI add:
  ```bash
  grok mcp add makenes -- cargo run --quiet -- mcp --root .
  ```

## Google Gemini CLI

- Context: `GEMINI.md` (imports `@AGENTS.md`)
- Project MCP config: `.gemini/settings.json`
- Extension install (uses `gemini-extension.json`):
  ```bash
  gemini extensions install https://github.com/medlabib/makeNES
  ```
- Manual CLI add:
  ```bash
  gemini mcp add makenes cargo -- run --quiet -- mcp --root .
  ```

## Agent Skills (`skills/`)

Copy or symlink `skills/*` into your agent's skills directory (for example `~/.claude/skills/` or `~/.codex/skills/`) or load the repository via `.claude-plugin/plugin.json`:

- `nes-pixel-art`: OKLab normalization, 3-color NES palette rules, `title.png`/`ending.png` 48-tile screen art, reserved `$E0..=$EF` backdrop slots, grounding, and 6x visual checks.
- `nes-music`: 4-channel NES 2A03 APU composition, three-song `MusicSpec` JSON with repeating 8-, 16-, 32- or 64-step patterns, SFX ducking, and `scripts/compose_nes.py --json`.
- `nes-level-design`: `makenes level` campaign generation, jump envelopes, layered backgrounds, top-down dungeon softlock prevention, shmup wave pacing, 4 racing circuits, and all-genre linting.
- `nes-6502-physics`: fixed-point movement, carry/borrow and wrap guards, ceiling corner nudging, diagonal normalization, and Mapper 2/30 bus-conflict safety.
- `nes-game-logic`: shared state machine, `GameSpec.rules`, native mechanics, stage overrides, difficulty curves and replay verification.
- `nes-game-qa`: build, Mesen 2 validation, asset audits, linked symbol inspection, frame-by-frame playtests, determinism checks and flash-cart readiness.
- `nes-storytelling`: 28-char NES narrative craft (`story_line`, `npc_text`, `ending_text`), multi-page `dialogues`, intro/intermission `cutscenes` with `flag_set`, `endings`, `makenes story` graph linting, `scripts/story_check.py`, and environmental/musical arcs.
- `nes-arcade-genres`: 6502/PPU/MMC3 design notes for NES football, basketball, racing (top-down and pseudo-3D), and 1v1 fighting.

## MCP Tools

See [MCP Server](MCP-Server.md) for versioned local installation, official MCP Registry metadata, tool schemas and sandboxing rules.


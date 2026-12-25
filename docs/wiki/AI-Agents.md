# AI Agents Setup (Claude, Codex, Grok, Gemini)

**makeNES** ships ready-to-use instruction files, project-scoped MCP server configs, and extension manifests for all four major AI coding agents.

## Try it in Your Browser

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

## Claude Code

- Context: `CLAUDE.md` (imports `@AGENTS.md`)
- Project MCP config: `.mcp.json` (auto-detected when running `claude` inside the repo)
- Manual CLI add:
  ```bash
  claude mcp add makenes -- cargo run --quiet -- mcp --root .
  ```

## OpenAI Codex (CLI & Desktop)

- Context: `AGENTS.md` (read natively)
- Project MCP config: `.codex/config.toml` (loaded when the project is trusted)
- Manual CLI add:
  ```bash
  codex mcp add makenes -- cargo run --quiet -- mcp --root .
  ```

## xAI Grok Build

- Context: `AGENTS.md` (read natively; Grok Build also reads `CLAUDE.md`)
- Project MCP config: `.grok/config.toml` and `.mcp.json`
- Manual CLI add:
  ```bash
  grok mcp add makenes -- cargo run --quiet -- mcp --root .
  ```

## Google Gemini CLI

- Context: `GEMINI.md` (imports `@AGENTS.md`)
- Project MCP config: `.gemini/settings.json`
- One-command extension install (uses `gemini-extension.json`):
  ```bash
  gemini extensions install https://github.com/medlabib/makeNES
  ```
- Manual CLI add:
  ```bash
  gemini mcp add makenes cargo -- run --quiet -- mcp --root .
  ```

## Shared Pixel-Art Skill

Copy or symlink `skills/nes-pixel-art/` into your agent's skills directory (for example `~/.claude/skills/nes-pixel-art` or `~/.codex/skills/nes-pixel-art`) so any agent follows the OKLab normalization, 3-color NES palette, grounding, and 6× visual audit workflow.

## MCP Tools Exposed

See [MCP Server](MCP-Server.md) for full tool schemas and sandboxing guarantees.

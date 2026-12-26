@AGENTS.md

## Claude Code Notes

- `.claude-plugin/plugin.json` packages the repository as a Claude Code plugin bundling all 7 skills under `skills/` and the MCP config in `.mcp.json`.
- Project MCP server is pre-configured in `.mcp.json` as `makenes` (`cargo run --quiet -- mcp --root .`).
- Use the MCP tools (`nes_forge_plan`, `nes_forge_build`, `nes_forge_validate`, `nes_forge_preview`) or `cargo run -- ...` directly.
- Follow the matching skill for specialized work: `skills/nes-pixel-art/SKILL.md` (with `cargo run -- art ... --audit-only`), `skills/nes-storytelling/SKILL.md` (with `scripts/story_check.py`), and `skills/nes-arcade-genres/SKILL.md` for football, basketball, racing, and 1v1 fighting design notes.

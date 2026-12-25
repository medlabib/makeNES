@AGENTS.md

## Claude Code Notes

- Project MCP server is pre-configured in `.mcp.json` as `makenes` (`cargo run --quiet -- mcp --root .`).
- Use the MCP tools (`nes_forge_plan`, `nes_forge_build`, `nes_forge_validate`, `nes_forge_preview`) or `cargo run -- ...` directly.
- When authoring or normalizing NES sprites/tiles, follow `skills/nes-pixel-art/SKILL.md` and run `cargo run -- art ... --audit-only`.

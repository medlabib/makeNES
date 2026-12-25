# MCP Server

**makeNES** exposes a sandboxed JSON-RPC 2.0 **Model Context Protocol (MCP)** server over stdio so AI coding agents can plan, build, validate, and preview NES ROMs safely.

## Starting the Server

```bash
cargo run -- mcp --root /path/to/workspace
```

All file arguments are resolved via `resolve_in_root`: paths escaping `--root`, containing NUL bytes, or writing through symlinks are rejected. Input lines are bounded to `1 MiB`.

## Exposed Tools

| Tool | Required Args | Description |
|------|---------------|-------------|
| `nes_forge_plan` | `idea` | Convert a natural-language idea into deterministic `GameSpec` JSON |
| `nes_forge_build` | `output` | Build a deterministic `.nes` ROM from `idea` or `spec` (optional `assets`, `levels`) |
| `nes_forge_validate` | `rom` | Run static, CRT, and headless Mesen 2 checks (optional `dbg`, `genre`, `screenshot`) |
| `nes_forge_preview` | `rom`, `output` | Capture PNG screenshot or animated GIF preview via Mesen 2 and return base64 image data |

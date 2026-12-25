# MCP Server

**makeNES** exposes a sandboxed JSON-RPC 2.0 **Model Context Protocol (MCP)** server over stdio so AI coding agents can plan, build, validate, and preview NES ROMs safely.

## Starting the Server

```bash
cargo run -- mcp --root /path/to/workspace
```

All file arguments are resolved via `resolve_in_root`: paths escaping `--root`, containing NUL bytes, or writing through symlinks are rejected. Input lines are bounded to `1 MiB`.

## Protocol Compatibility

- **Modern (`2026-07-28`):** stateless `server/discover` capability discovery, per-request `_meta["io.modelcontextprotocol/protocolVersion"]`, `resultType: "complete"`, `ttlMs`/`cacheScope` on `tools/list`, and JSON-RPC error `-32022` on unsupported versions.
- **Legacy (`2024-11-05`, `2025-03-26`, `2025-06-18`, `2025-11-25`):** stateful `initialize` version negotiation (echoes supported version or defaults to `2025-11-25`).

## Exposed Tools

| Tool | Required Args | Description |
|------|---------------|-------------|
| `nes_forge_plan` | `idea` | Deterministic keyword/rule **starter planner** that drafts `GameSpec` JSON from a short idea |
| `nes_forge_build` | `output` + (`idea` xor `spec`) | Build a deterministic `.nes` ROM (and sibling `.dbg`) from authored `spec` JSON or a starter-planner `idea` (optional `assets`, `levels`, `music`) |
| `nes_forge_validate` | `rom` (plus `genre` when no `.dbg` allows inference) | Run static, CRT, black-box visual, `emu_audio`, and headless Mesen 2 checks (optional `dbg`, `genre` enum, `replay`, `screenshot`) |
| `nes_forge_preview` | `rom`, `output` (plus `genre` when no `.dbg` allows inference) | Capture PNG screenshot or animated GIF preview via Mesen 2 and return base64 image data |

`nes_forge_validate` and `nes_forge_preview` **never** silently default to `platformer`: when `genre` is omitted, they infer it from unique symbols in the sibling `.dbg` file (`coyote`, `interact_cnt`, `shots_fired`) or return an explicit error.

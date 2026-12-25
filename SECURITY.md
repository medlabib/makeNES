# Security Policy

## Supported Versions

Only the latest commit on the `main` branch is actively supported with security updates.

## Reporting a Vulnerability

Please **do not** report security vulnerabilities through public GitHub issues.

Instead, report them privately via **GitHub Security Advisories** on [medlabib/makeNES](https://github.com/medlabib/makeNES/security/advisories/new). Include:

- A clear description of the issue and affected component (`src/mcp.rs`, `src/png_import.rs`, `src/validate.rs`, CLI, or 6502 template).
- Minimal reproduction steps or input fixture.
- Potential impact (e.g., path traversal, symlink escape, oversized input DoS, or Lua script injection).

## Security Design Notes

**makeNES** enforces defense-in-depth by default:

- **MCP server sandboxing:** `resolve_in_root` blocks path escapes, NUL bytes, and symlink writes, and caps JSON-RPC input line sizes (`MAX_MCP_LINE_BYTES = 1 MiB`).
- **Bounded input parsing:** text reads are capped (`MAX_TEXT_FILE_BYTES = 4 MiB`), PNG dimensions are capped (`MAX_PNG_DIM = 2048`), and level dimensions/entity counts are validated before code generation.
- **Safe Mesen 2 execution:** emulator runs use private `0700` temp directories, isolated `XDG_CONFIG_HOME`, and Lua string escaping (`lua_escape`).

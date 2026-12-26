# Security Policy

## Supported Versions

Only the latest commit on `main` receives security updates.

## Reporting a Vulnerability

Do not report security vulnerabilities in public GitHub issues.

Submit reports privately through GitHub Security Advisories on [medlabib/makeNES](https://github.com/medlabib/makeNES/security/advisories/new). Include:

- The affected component (`src/mcp.rs`, `src/png_import.rs`, `src/validate.rs`, CLI, or a 6502 template).
- Minimal reproduction steps or input fixture.
- Potential impact (path traversal, symlink escape, oversized input DoS, or Lua script injection).

## Security Design Notes

- MCP server sandboxing: `resolve_in_root` blocks path escapes, NUL bytes, trailing-slash writes, and symlink writes (including symlinked PNGs inside an `assets` directory), and caps JSON-RPC input lines (`MAX_MCP_LINE_BYTES = 1 MiB`).
- Bounded input parsing: text reads are capped (`MAX_TEXT_FILE_BYTES = 4 MiB`), ROM and `.dbg` reads are capped (`MAX_ROM_FILE_BYTES = 8 MiB`), replay button names are validated, PNG dimensions are capped (`MAX_PNG_DIM = 2048`), and level dimensions and entity counts are checked before code generation.
- Isolated Mesen 2 runs: emulator invocations use private `0700` temp directories, isolated `XDG_CONFIG_HOME`, and Lua string escaping (`lua_escape`).

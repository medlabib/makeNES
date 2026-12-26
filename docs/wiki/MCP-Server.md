# MCP Server

makeNES exposes a sandboxed JSON-RPC 2.0 Model Context Protocol (MCP) server over stdio so coding agents can plan, build, validate, and preview NES ROMs.

## Starting the Server

```bash
cargo run -- mcp --root /path/to/workspace
```

All file arguments go through `resolve_in_root`: paths escaping `--root`, containing NUL bytes, or writing through symlinks are rejected. Input lines are capped at `1 MiB`.

## Protocol Compatibility

- Modern (`2026-07-28`): stateless `server/discover` capability discovery, per-request `_meta["io.modelcontextprotocol/protocolVersion"]`, `resultType: "complete"`, `ttlMs`/`cacheScope` on `tools/list`, and JSON-RPC error `-32022` on unsupported versions.
- Legacy (`2024-11-05`, `2025-03-26`, `2025-06-18`, `2025-11-25`): stateful `initialize` version negotiation (echoes supported version or defaults to `2025-11-25`).

## Tools

| Tool | Required Args | Description |
|---|---|---|
| `makenes_plan` | `idea` | Keyword/rule starter planner that drafts `GameSpec` JSON from a short idea |
| `makenes_build` | `output` + (`idea` xor `spec`) | Build a deterministic `.nes` ROM (and sibling `.dbg`) from authored `spec` JSON or a starter-planner `idea` (optional `assets`, `levels`, `music`); includes `level_issues`/`story_issues` when present |
| `makenes_validate` | `rom` (plus `genre` when no `.dbg` allows inference) | Run static, CRT, visual, `emu_audio`, and headless Mesen 2 checks (optional `dbg`, `genre` enum, `replay`, `screenshot`, `strict` boolean) |
| `makenes_preview` | `rom`, `output` (plus `genre` when no `.dbg` allows inference) | Capture PNG screenshot, animated GIF, or contact-sheet `strip` preview via Mesen 2 (optional `replay`) and return base64 image data. Optional `inline_image` (boolean) forces or suppresses the image. By default the image is omitted when it is larger than 32 KB, and the reply carries `image_omitted: true` plus the output path |
| `makenes_story` | `spec`, `template`, or `wrap` | Lint a `GameSpec` story graph (`spec`), generate a multi-act starter template (`template`), or preview `26x3` word wrapping (`wrap`) |
| `makenes_level` | Optional `spec` object or `genre`, plus `lint` for an existing file | Generate ASCII/JSON levels for any of the 8 genres or lint an existing level file inside `--root` (optional `output` writes inside `--root`) |

Tool results are compact JSON to keep token use low. Use `strict: true` to require runtime verification with makeNES debug symbols and fail on warnings. Replay JSON supports `inputs_p2` for the second controller.

`makenes_validate` and `makenes_preview` do not default to `platformer`: when `genre` is omitted, they infer it from unique symbols in the sibling `.dbg` file (`coyote`, `interact_cnt`, `shots_fired`, `race_lap`, `fight_hp1`, `road_dist`, `fb_down`, `bb_owner`) or return an error.

## Inspect a replay

`makenes_validate` and `makenes_preview` accept either a workspace-relative replay file or an inline object. This validation request reads two RAM bytes at frame 40 of a basketball game.

```json
{
  "rom": "hoops.nes",
  "strict": true,
  "replay": {
    "frames": 90,
    "inputs": [{"from": 15, "to": 20, "buttons": ["start"]}],
    "watch": [{"frame": 40, "symbol": "state"}, {"frame": 40, "symbol": "sports_side"}]
  }
}
```

Find the `emu_replay` check in the validation result. Each requested `samples` entry contains `frame`, `symbol` and `value`. Missing samples fail the check. Use the same replay for preview to see the controller timeline. Preview only captures images. Watches and assertions together are limited to 128 reads of one byte each in internal RAM and require matching debug symbols.

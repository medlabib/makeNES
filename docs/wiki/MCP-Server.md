# MCP Server

The makeNES MCP server lets coding agents build, inspect and playtest NES ROMs through sandboxed JSON-RPC 2.0 over stdio.

## Starting the Server

The official MCP Registry metadata in [`server.json`](../../server.json) identifies `io.github.medlabib/makenes`. It describes a local, manually installed stdio server, not a hosted endpoint or a published package. The registry points to these instructions for the corresponding tagged source.

Clone the repository, check out the release tag matching the registry version, then install the pinned Rust toolchain and cc65. Mesen 2.1.1 is needed for strict runtime validation and previews; see [Getting Started](Getting-Started.md). For example, for version 0.2.1:

```bash
git clone https://github.com/medlabib/makeNES.git
cd makeNES
git checkout v0.2.1
./scripts/setup.sh
cargo build --locked --release
cargo run --locked --quiet -- mcp --root /path/to/workspace
```

Keep the source checkout, including `asm/`. Run the server from that checkout or use an absolute `--manifest-path` to its `Cargo.toml`. The selected `--root` is the game workspace, not a network service. [AI Agents](AI-Agents.md) documents client configuration. Release CI publishes matching registry metadata only after the verified GitHub release; it uses GitHub OIDC rather than a stored publisher token.

All file arguments go through `resolve_in_root`: paths escaping `--root`, containing NUL bytes, or writing through symlinks are rejected. Input lines are capped at `1 MiB`.

## Authoring contracts

- `makenes_capabilities` returns native genre contracts, mapper budgets and all seven schemas. Each genre contract identifies the actual linked assembly path. This is the implemented engine catalog, not a promise of arbitrary mechanics.
- `makenes_plan` accepts an optional explicit `genre`. This chooses native engine defaults before applying the usual idea/theme/seed heuristics.
- `makenes_check` accepts a GameSpec, optional sandboxed `assets` and `music`, plus either sandboxed `levels` or inline `level_data` (ASCII text, JSON level object, or JSON array). It returns the exact pre-override map JSON, actual stage count/widths, compiler diagnostics, and asset/music audit. By default it does not invoke ca65 or Mesen and writes no files. Set `link_probe: true` to run an isolated temporary assembly/link; no ROM or debug file is saved to the workspace. `passed` refers to static diagnostics only; structural and compiler errors return a tool error.
- `makenes_build` also accepts `level_data`, or explicit `genre` with `idea`. Reuse the check response's `spec` and `level_data` (and the same asset overrides) to build. With authored maps, their count retains the existing precedence over `GameSpec.levels`; stage overrides and mapper limits are checked against that count.

`tools/list` exposes the full [GameSpec v1](../game-spec.schema.json) wherever a GameSpec is accepted, and the [replay schema](../replay.schema.json) with a 7200-frame MCP cap. Use the compiler for contextual validation. Unknown authored JSON fields and unsupported rules are errors.

`makenes_build` reports `level_source` (authored/generated), `level_widths`, `authoring_notes`, `level_diagnostics` (zero-based level/column/row, kind, message) and `story_diagnostics` (kind, message), in addition to the established human-readable issues. Notes are advisory; lint failures are distinct from runtime checks. ROM and debug map must both be written successfully; an unsafe or unwritable debug target returns an error, even if a ROM was already written.

The `makenes_playtest` tool and strict `makenes_validate` replays apply the [whole-replay hardware ceilings](CLI-Reference.md#whole-replay-hardware-evidence). `check.replay_metrics.runtime` reports sample counts, peak cycles and frames, OAM, rendered-stage mask, per-stage completed gameplay update counts, and first lag frame. Optional `replay.expect.stage_updates` checks author-selected pacing bounds using the same measured counters. Missing timing evidence or an incomplete replay fails the run; a raw wrapping lag byte alone is not accepted. A replay needs rendered gameplay to verify the logic budget. No ROM byte changes or injected instrumentation code are needed.

## Protocol Compatibility

- Modern (`2026-07-28`): stateless `server/discover` capability discovery, per-request `_meta["io.modelcontextprotocol/protocolVersion"]`, `resultType: "complete"`, `ttlMs`/`cacheScope` on `tools/list`, and JSON-RPC error `-32022` on unsupported versions.
- Legacy (`2024-11-05`, `2025-03-26`, `2025-06-18`, `2025-11-25`): stateful `initialize` version negotiation (echoes supported version or defaults to `2025-11-25`).

## Tools

| Tool | Required Args | Description |
|---|---|---|
| `makenes_capabilities` | None | List the twelve native genre contracts, maps, mapper limits, controller mechanics and schemas |
| `makenes_example` | `genre` | Retrieve an editable original spec, inline level map and replay; source-only, not validation evidence |
| `makenes_check` | `spec` | Static preflight with exact maps, authoring diagnostics and resource audits; optional temporary link probe |
| `makenes_compare_budget` | `before`, `after` | Compare two versioned resource ledgers, returning signed cost and margin deltas for like evidence |
| `makenes_plan` | `idea` | Keyword/rule starter planner that drafts `GameSpec` JSON from a short idea |
| `makenes_build` | `output` + (`idea` xor `spec`) | Build a deterministic `.nes` ROM (and sibling `.dbg`) from authored `spec` JSON or a starter-planner `idea` (optional `assets`, `levels`, `music`); includes `level_issues`/`story_issues` when present |
| `makenes_validate` | `rom` (plus `genre` when no `.dbg` allows inference) | Run static, CRT, visual, `emu_audio`, and headless Mesen 2 checks (optional `dbg`, `genre` enum, `replay`, `screenshot`, `strict` boolean) |
| `makenes_preview` | `rom`, `output` (plus `genre` when no `.dbg` allows inference) | Capture PNG screenshot, animated GIF, or contact-sheet `strip` preview via Mesen 2 (optional `replay`) and return base64 image data. Optional `inline_image` (boolean) forces or suppresses the image. By default the image is omitted when it is larger than 32 KB, and the reply carries `image_omitted: true` plus the output path |
| `makenes_audit` | `spec` | Preflight the CHR and music compiler without assembly (optional `assets`, `music` override paths). Returns tile counts, per-stage palettes, tempos and music table bytes. |
| `makenes_inspect` | `rom` | Linked ROM and debug map inspection (optional `dbg`, `prefix`, `offset`, `limit`). Returns hashes, segment sizes, static checks and a paginated RAM symbol list. |
| `makenes_playtest` | `rom`, `replay` | Run a deterministic replay with mandatory hardware limits, structured assertion results and exact-frame PNG snapshots (optional `dbg`, expected hashes and `snapshots`). Requires Mesen and a debug map. |
| `makenes_story` | `spec`, `template`, or `wrap` | Lint a `GameSpec` story graph (`spec`), generate a multi-act starter template (`template`), or preview `26x3` word wrapping (`wrap`) |
| `makenes_level` | Optional `spec` object or `genre`, plus `lint` for an existing file | Generate ASCII/JSON levels for any of the 12 genres or lint an existing level file inside `--root` (optional `output` writes inside `--root`) |

Both modern discovery and legacy initialization include the same authoring and verification guidance. Each tool advertises parameter descriptions, applicable defaults and advisory MCP annotations. Capabilities, example, check, plan, audit, inspect and story are read-only. Build, preview, validate, playtest and level may write output files; existing files at the chosen output paths may be replaced. Use separate output paths to preserve source artifacts, ROMs and debug maps. All tools operate on the local workspace.

Successful tool calls return compact JSON in the text content block to keep token use low; preview may also return an image content block. A malformed request or operational failure returns `isError: true`. A completed lint, validation or replay can instead return `isError: false` with `passed: false` and diagnostics. Inspect the payload, not just the RPC status. Use `strict: true` to require runtime verification with makeNES debug symbols and fail on warnings. Replay JSON supports `inputs_p2` for the second controller.

### Mode selection and defaults

- Story: supply `spec` to lint, `template` for a genre-specific starter, or `wrap` for NES dialogue pages. Prefer exactly one selector; if combined, the precedence is wrap, template, then spec. Template mode defaults to 3 stages (clamped to 1–16). Lint returns `passed` and `issues`; wrap returns `pages` and encoded `bytes`.
- Level: supply `spec` for contextual linting or generation, or `genre` alone, never both. With neither, the genre is platformer. A `lint` path selects read-only lint mode and ignores generation options and output. Generation defaults to 3 levels, 4 screens per stage, seed 1, and ASCII (`txt`); the count and seed are independent of the spec. Levels clamp to 1–16, screens to 2–8; the top-down `room_cols` override clamps to 1–4. Without `output`, generated content is returned inline. Generation returns the issues even when it writes the map.
- Preview: omitted format follows the output extension (PNG if none); explicitly set `format: "strip"` for a PNG contact sheet. Requested frames default to 12; PNG captures one, GIF clamps the count to 2–60 and strip to 2–16. Fewer frames may actually be captured. Preview does not evaluate replay watches or assertions; use playtest for exact-frame observations.

`makenes_validate` and `makenes_preview` do not default to `platformer`: when `genre` is omitted, they infer it from unique symbols in a debug map (explicit `dbg` for validation, otherwise the sibling `.dbg` file) (including `coyote`, `interact_cnt`, `shots_fired`, `race_lap`, `fight_hp1`, `road_dist`, `fb_down`, `bb_owner`, and dedicated expansion engine symbols) or return an error.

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

## Per-stage creative direction

Pass [stage overrides](GameSpec-Reference.md#stage-level-creative-direction) in `spec` to build, audit and level lint. Audit uses the declared number of levels and returns all computed palette tables and `music.stage_songs` (0 main, 1 alt, 2 boss, null if no explicit cue table), including `stage_song_table_bytes`. For shmup difficulty tuning it also reports `stage_enemy_fire_intervals` and `stage_enemy_fire_table_bytes` (zero interval entries retain native defaults). Build and level lint use the actual number of parsed or generated stages. The source maps keep their ordinary E markers; their compiled behavior is selected from the spec.

## Iterate on an authored game

1. Call `makenes_audit` with the authored `spec` and any asset or music paths. It uses the same PNG importer, CHR compiler, level palette compiler and music compiler as build. A successful audit means those inputs compile, including the BG tile budget. Linker fit, map reachability, visual quality and runtime budgets still need build and validation. Music table bytes include the compiled note tables, track pointers, tempos, tracks and jingles.
2. Call `makenes_build` with that spec and the level file. Keep both the ROM and sibling debug file. Inspect build issues before accepting the ROM.
3. Call `makenes_inspect` to find scene or gameplay variables in the debug map. For example, `{"rom":"sky.nes","prefix":"items_","limit":32}`. It reports mapper, ROM and CHR-ROM sizes, linked segment allocations, static checks and SHA-256 of both inputs. Symbols are sorted by name and restricted to the existing watch syntax and addresses below $0800. Some entries may be assembler constants with small values. Select known engine RAM labels. Page with `next_offset` until it is null. Limit is 1–128 (default 64). A debug hash identifies the supplied map and does not independently establish its correspondence to the ROM.
4. Run `makenes_playtest` with explicit controller input and assertions. Use snapshots for exact visual context and observations to diagnose unexpected state. For [Sky Steps](../../examples/sky-steps.json), build with [its map](../../examples/sky-steps.txt), then try:

```json
{
  "rom": "sky.nes",
  "replay": {
    "frames": 240,
    "inputs": [
      {"from": 15, "to": 20, "buttons": ["start"]},
      {"from": 35, "to": 225, "buttons": ["right"]}
    ],
    "assertions": [{"frame": 80, "symbol": "items_left", "equals": 2}],
    "watch": [{"frame": 155, "symbol": "items_left"}],
    "expect": {"state_in": [5], "level_at_least": 1}
  },
  "snapshots": [
    {"frame": 80, "output": "shots/locked.png"},
    {"frame": 240, "output": "shots/end.png"}
  ]
}
```

Pass the inspector's `sha256` and `dbg_sha256` as `expected_sha256` and `expected_dbg_sha256` to detect stale artifacts. Inspect after each build, since ld65 debug metadata may change even when the ROM bytes remain identical. Each replay uses a fresh copy of the hashed ROM with an isolated emulator configuration. Both controller ports are set at every poll; no prior save state is loaded. Frames are emulator end-frame numbers, starting at 1. RAM reads and screenshot captures use the same end-frame callback. Up to 8 snapshots may be written within the workspace; each has a frame number, path, byte count and SHA-256. The tool returns paths and hashes instead of embedding large image data in JSON. Inspect those PNGs using the agent's image viewer.

The result contains `passed`, `check.replay_metrics`, `check.samples` (watches), `check.assertion_results` (actual, expected and pass/fail for each assertion), and `snapshots`. Missing Mesen, invalid paths or malformed inputs are tool errors. A completed replay that fails expectations returns `passed: false` with its observations and images, so the agent can diagnose the failure. Playtest enforces zero cumulative lag, at most eight sprites per scanline, OAM and NTSC timing budgets, and legal sampled palette values. It does not replace the strict smoke checks in `makenes_validate`.

5. Change the authored inputs, rebuild, inspect the new hashes and repeat the same replay. Run `makenes_validate` with `strict: true` for final verification. Keep the replay alongside the spec and level.

Sandboxed replays have a 7200-frame limit, 1024 input segments per controller, at most 8 buttons per segment and 128 byte observations combined. Snapshot files are individually bounded to 1 MiB. The agent supplies JSON only. The emulator script is generated by the compiler; no arbitrary Lua, shell commands, CPU memory writes or user-supplied executable code are accepted.


### Retrieve an editable native example

`makenes_example` takes one `genre` and returns the corresponding original
GameSpec, inline ASCII map (null for procedural pseudo-3D), and controller
replay. The returned data is source, not a built ROM or a verification report.
Use it to understand native mechanics, then change the title, assets, rules,
maps and story; run `makenes_check`, `makenes_build`, and
`makenes_playtest`. `makenes_capabilities` includes the actual compiler
entry point, map family, and new engine-specific controller contract.

## Live hardware budget (P31–P35)

The `budget` field has the same [versioned contract](../budget.schema.json) in
`makenes_audit`, `makenes_check`, `makenes_build`, `makenes_inspect`,
`makenes_playtest` and `makenes_validate`. The planner continues to return an
editable GameSpec rather than mixing report metadata into a compiler input.
Read the ledger after each edit, not only when the assembler rejects a game.

Each resource has `used`, `limit`, signed `remaining`, `unit`, `evidence`,
`status`, and an optional resource-specific `recommendation`. Negative
remaining values are deficits. A tight resource is at 80% or more of its
limit. Zero lag is a separate zero-limit check. Null means unknown, not zero.

| Evidence | Meaning |
|---|---|
| `compiled` | Actual pattern occupancy from the CHR compiler and authored tile limit. Sprite-pattern occupancy is **not** freely allocatable sprite art; the engine uses a fixed layout. |
| `reserved` | Native RAM reservations: 256 bytes of DMA OAM and 1,024 bytes for the level buffer. The stack page is also reserved, never included in general-purpose RAM capacity. |
| `lower_bound` | Minimum known stage payload in a cartridge bank; no exact remaining value. |
| `estimated` | Per-switch-bank stage payload based on the prepared maps, 1,024-byte encoding, entity pairs plus terminator, and CHR-RAM upload data where applicable. Other fixed code and data require linking. |
| `linked` | Segment sizes from an ld65 map: separate zero page and BSS (256 bytes each), reserved level/OAM, switch banks and CODE/RODATA capacity before reserved vectors (and MMC3 DMC area). This is allocation, not measured stack use. |
| `measured` | Peaks from an identified complete controller replay with samples: logic/NMI cycles, scanline sprites, visible OAM and cumulative lag NMIs. |
| `unknown` | The tool does not have evidence for this resource yet. |

### Design while the constraints are live

1. Start from `makenes_example`, modify the spec and inline maps, then call
   `makenes_check`. Inspect `budget.resources`, especially tile and predicted
   bank costs. A smaller authored tile limit can return `passed: false` with
   a structured deficit; malformed inputs and physical compilation failures
   remain tool errors.
2. Call the same check with `link_probe: true` while deciding on mechanics and
   assets. It assembles and links in a private temporary directory, returns
   exact linked headroom and ROM/debug hashes, then removes the directory.
   No output paths are accepted, no emulator runs, and nothing is saved in the
   game workspace. A failed link returns `passed: false`, `link_error` and the
   static budget instead of invented linked values. The default remains
   assembler-free. For example:
   
   ```json
   {"spec":{"title":"TEST","genre":"platformer"},"link_probe":true}
   ```

3. Save the returned budget object, change your authored inputs, and run the
   same check again. Pass the two budget objects as `before` and `after` to
   `makenes_compare_budget`. A positive `used_delta` means more resource
   consumption; a negative `remaining_delta` means less headroom. Mapper layout,
   unit and evidence must match. Lower bounds and unknown values do not produce
   numeric deltas. Caller-provided reports are not independently verified.
4. Build the accepted spec. The ROM SHA from a matching link probe and build
   should agree. Inspect to see the linked RAM allocation again; new debug maps also retain compiler-only art counts and the authored OAM ceiling as exported absolute constants, consuming no ROM or RAM. Older maps lack those fields; use the earlier build ledger instead. Do not infer free stack bytes,
   spare SRAM, or additional freely allocatable graphics from these numbers.
5. Run the same full controller replay with `makenes_playtest`. The ledger
   includes the hash of the exact replay specification (including effective
   expectations), completed-frame count, ROM hash and debug-map hash. Missing
   metrics or incomplete replays leave runtime margins unknown. The authored OAM ceiling from a new debug map is applied to strict controller replays. An explicit tighter `expect.max_oam` still takes precedence; older maps default to the hardware ceiling. Runtime
   deltas require matching complete replay hashes; change the replay and the
   comparison is intentionally nonnumeric. Finish with strict validation.

Recommendations are deterministic suggestions on tight/over-limit resources;
they never rewrite a GameSpec, relax hardware ceilings, or guarantee that a
suggested optimization will fix a scene. Runtime evidence is scoped to the
sampled replay, not all possible input sequences or physical NES operation.
A linked map supplied by a caller is descriptive, not proof that it is authentic.
A structurally valid external cartridge outside the native layouts can return a
null ledger instead of an inaccurate makeNES-specific allocation.

# CLI Reference

The compiler checks inputs against its [authoring contracts](../game-spec.schema.json) and reports unsupported or misspelled fields. `build` prints the actual stage widths and source, authoring notes, and level/story warnings even without `--validate`. Strict validation still combines lint and emulator checks.

## Whole-replay hardware evidence

`build --strict --replay campaign.json --report evidence.json` and `validate --strict --replay campaign.json --report evidence.json` require successful completion of the specified replay and measured timing. The same metrics are included in Markdown reports.

| Replay expectation | Strict ceiling |
|---|---:|
| `max_lag` (cumulative missed-update NMIs, not the final wrapping byte) | 0 |
| `max_sprites` (8x8 OAM entries overlapping any visible scanline) | 8 |
| `max_oam` (visible OAM entries) | GameSpec sprite_budget, otherwise 64 |
| `max_logic_cycles` (elapsed main-loop to frame-ready handshake) | 29,780 |
| `max_nmi_cycles` (NMI entry, service including DMA and RTI) | 2,273 |
| Rendered NMI completion before NTSC pre-render begins | Minimum margin >= 0 PPU dots |

An author may request tighter limits in the [replay schema](../replay.schema.json). Strict mode never raises a hardware ceiling. Rebuild with the current compiler and keep the matching .dbg map: timing/lag limits fail if the observer cannot collect samples. A title-only replay with no active gameplay does not establish the logic budget.

`replay_metrics.frames` is the number observed, not the requested count. `lag_counter` is the raw final byte for debugging; `lag` is the per-NMI cumulative observation. `runtime` contains sample counts, peak cycles and peak frame numbers, maximum visible OAM entries, first lag frame (if present), rendered gameplay frames and a zero-based `played_levels_mask`. Bit i indicates stage i completed a measured rendered gameplay update without changing stages. Intentional rendering-off room/stage transitions are excluded from logic timing; NMI samples include all observed complete NMIs. Smoke and replay timing use the same frame-ready handshake. The rendered-NMI margin uses the actual Mesen PPU scanline and dot at handler entry, elapsed CPU cycles (including stalls), and the six RTI cycles. The strict NMI check requires a measured nonnegative margin and reports the worst replay frame. Forced-blank initialization and MMC3 mid-frame scroll IRQs are outside this deadline check. Palette and OAM are end-frame samples, not exhaustive per-dot PPU traces. OAM sampling begins with the first engine DMA, not undefined power-on OAM. This measures the supplied replay in the pinned NTSC emulator; it is not physical-console verification.

### Gameplay pacing checks

`replay_metrics.runtime.stage_updates` contains sixteen counts, indexed by zero-based stage. Each increments only when an update begins and ends in the same rendered gameplay stage. Menus, cutscenes, forced-blank loads and stage-transition updates do not count. Repeated attempts accumulate. With a matching debug map, authors can opt into pacing bounds such as:

```json
{"expect":{"stage_updates":[{"stage":0,"min":120,"max":600},{"stage":1,"min":180,"max":900}]}}
```

Include each stage at most once; use `0 <= min <= max <= frames`. Missing or inconsistent measurements fail when bounds are requested. Compare replays that reach the intended endings, and use assertions for specific mechanics. These bounds establish regression evidence for the supplied input sequence, not a universal difficulty or fun score.

The makeNES CLI binary is built as `makenes` (`cargo run -- <subcommand>`).

## `plan`

Keyword/rule starter planner that drafts a `GameSpec` JSON from a short idea. It does not perform general natural-language parsing; for custom games, author `GameSpec` JSON directly or let an AI agent write it.

```bash
cargo run -- plan --idea "top-down dungeon adventure with a knight" --seed 42 -o game.json
```

| Flag | Description |
|---|---|
| `--idea <TEXT>` | Required short game idea string (keyword/rule matching) |
| `--genre <NAME>` | Select a supported native genre explicitly, including its starter rules and map defaults |
| `--seed <U64>` | Optional deterministic seed (defaults to FNV-1a hash of `--idea`) |
| `-o, --output <PATH>` | Write JSON to file instead of stdout |

## `build`

Build a deterministic iNES 1.0 (NROM-256 or UxROM), NES 2.0 (UNROM 512), or iNES MMC3 (Mapper 4) `.nes` ROM and sibling `.dbg` symbol file.

```bash
cargo run -- build --spec games/starlight_paws/spec.json \
  --assets games/starlight_paws/assets \
  --levels games/starlight_paws/levels.txt \
  --music games/starlight_paws/music.json \
  --output starlight_paws.nes \
  --validate --replay games/starlight_paws/replay.json \
  --screenshot shot.png --report report.md
```

| Flag | Description |
|---|---|
| `--idea <TEXT>` / `--spec <PATH>` | Mutually exclusive game source |
| `--assets <PATH>` | Single PNG or directory (`player.png`, `enemy.png`, `flyer.png`, `boss.png`, `item.png`, `tiles.png`, `title.png`, `ending.png`) |
| `--levels <PATH>` | ASCII `.txt` or `.json` levels file |
| `--music <PATH>` | Optional `MusicSpec` JSON soundtrack (3 songs x 64 compiled steps + jingles; input tracks may contain 8, 16, 32 or 64 steps) |
| `--replay <PATH>` | Optional deterministic Mesen 2 input replay JSON (`emu_replay`) |
| `-o, --output <PATH>` | Output ROM path (default: `out.nes`) |
| `--dbg <PATH>` | Custom `.dbg` output path |
| `--genre <NAME>` | Select genre with `--idea`, or override the authored spec's genre with `--spec` (`platformer`, `top-down`, `shmup`, `racing`, `fighting`, `pseudo3d`, `football`, `basketball`) |
| `--mapper <NAME>` | Override mapper (`nrom`, `uxrom`, `unrom512`, `mmc3`) |
| `--seed <U64>` | Override deterministic seed |
| `--source <DIR>` | Keep generated `engine.s`, `data.inc`, `chr.bin`, and linker config |
| `--validate` | Run static, CRT, `level_lint` (all 8 genres), `story_lint`, `emu_audio`, and headless Mesen 2 checks |
| `--strict` | Imply validation and require Mesen 2, game debug symbols, and zero warnings (including lag and scanline overflow) |
| `--screenshot <PATH>` | Capture gameplay screenshot via Mesen 2 |
| `--report <PATH>` | Write validation report (`.md` or `.json`) |
| `--commit <SHA>` | Record a git commit SHA in the validation report |

## `validate`

Validate an existing `.nes` ROM statically and in headless Mesen 2.

```bash
cargo run -- validate out.nes --genre platformer --replay replay.json --screenshot shot.png --report report.md
```

| Flag | Description |
|---|---|
| `--dbg <PATH>` | Sibling `.dbg` symbol file (auto-detected if omitted) |
| `--genre <NAME>` | Genre profile (default `platformer`) |
| `--strict` | Fail if dynamic game checks are unavailable or a warning remains |
| `--replay <PATH>` | Deterministic Mesen 2 input replay JSON |
| `--screenshot <PATH>` | Save gameplay screenshot via Mesen 2 |
| `--report <PATH>` | Write validation report (`.md` or `.json`) |
| `--commit <SHA>` | Record a git commit SHA in the report |

### CPU and vblank timing

With a matching debug file, the Mesen smoke test samples the NES CPU clock during execution. `emu_logic_cycles` reports the longest active-play interval from `main_loop` to `wait_frame`, excluding menu transitions and the wait itself. `emu_nmi_cycles` measures the NMI handler through the return instruction, including DMA and 13 CPU cycles for interrupt entry and return. The markers add no instructions to the ROM.

The [NTSC timing reference](https://www.nesdev.org/wiki/Cycle_reference_chart) gives whole-cycle ceilings of 29,780 per frame and 2,273 for vblank. Missing samples or peaks above these ceilings warn, and fail under `--strict`. Rebuild older ROMs and debug symbols to obtain both measurements. These peaks come from the smoke test. To measure the full authored campaign, run a strict replay as described under [whole-replay hardware evidence](#whole-replay-hardware-evidence). Test on a console separately.

### Replay format

Local `build` and `validate` accept 1–10,800 frames, enough for all nine laps of [Neon Horizon](../../games/neon_horizon/campaign.json). Preview and MCP accept 1–7,200 frames. Input ranges are inclusive. Omit `inputs_p2` for a single-controller game. Overlapping ranges on each port combine their pressed buttons.

```json
{
  "frames": 180,
  "inputs": [
    {"from": 10, "to": 11, "buttons": ["select"]},
    {"from": 15, "to": 20, "buttons": ["start"]}
  ],
  "inputs_p2": [
    {"from": 40, "to": 70, "buttons": ["right"]}
  ],
  "expect": {"max_lag": 0, "max_sprites": 8}
}
```

Use `level_at_least` (zero-based level counter) and `state_in` to verify progression and ending states. Optional `assertions` entries such as `{"frame":150,"symbol":"state","equals":6}` verify specific intermediate frames. Use `"watch": [{"frame": 40, "symbol": "state"}]` to inspect a byte without predicting its value. Samples appear in the CLI output, Markdown report and MCP replay check. Watches and assertions share a limit of 128 entries per replay and require a matching `.dbg` file. Each reads one byte of internal RAM. Use symbol names of up to 64 ASCII letters, digits or underscores. They cannot change emulator state. A short replay that verifies movement alone does not verify campaign completion. The same two-port timeline drives previews.

## `preview`

Capture a PNG screenshot, animated GIF, or 4-column contact-sheet strip from headless Mesen 2.

```bash
cargo run -- preview out.nes -o strip.png --format strip --replay replay.json --genre shmup --frames 8
cargo run -- preview out.nes -o preview.gif --genre shmup --frames 24
```

| Flag | Description |
|---|---|
| `-o, --output <PATH>` | Output PNG or GIF path |
| `--format <FMT>` | `png`, `gif`, or `strip` (inferred from extension if omitted) |
| `--genre <NAME>` | Genre profile (default `platformer`) |
| `--replay <PATH>` | Optional replay JSON to drive preview frames |
| `--frames <N>` | Number of captured frames (default `12`) |

## `flash`

Print flash-cart instructions and CRT checks (`everdrive`, `inlretro`, `nesmaker`, `powerpak`).

```bash
cargo run -- flash out.nes --target everdrive [--dbg out.dbg] [--json]
```

| Flag | Description |
|---|---|
| `--target <NAME>` | `everdrive`, `inlretro`, `nesmaker`, or `powerpak` (default `everdrive`) |
| `--dbg <PATH>` | Optional `.dbg` symbol file for CRT palette checks |
| `--json` | Emit JSON instead of formatted text |

## `art`

Normalize raw or AI-generated images into NES pixel art, render zoomed checkerboard previews, and run sprite checks.

```bash
cargo run -- art raw_strip.png -o assets/player.png \
  --width 16 --height 16 --frames 3 --strip-bg --anchor bottom \
  --palette 20,27,0F --preview preview_6x.png --scale 6

cargo run -- art assets/player.png --audit-only --frames 3 --anchor bottom
```

| Flag | Description |
|---|---|
| `--width`, `--height` | Target per-frame dimensions (default `16`) |
| `--frames <N>` | Horizontal animation frame count (default `1`) |
| `--strip-bg` | Alpha hardening + corner-color OKLab flood-fill background removal |
| `--anchor <MODE>` | `bottom`, `center`, or `full` |
| `--dither` | Apply 2x2 Bayer dithering during palette mapping |
| `--palette <HEX3>` | Lock 3 comma-separated hex NES bytes (e.g. `20,27,0F`) |
| `--backdrop <HEX>` | Optional transparent backdrop NES index |
| `--preview <PATH>` | Write integer-scaled preview over dark checkerboard |
| `--scale <N>` | Preview scale factor (`1..=16`, default `6`) |
| `--audit-only` | Check palette count, fill ratio, grounding, orphans, and tile wrap without writing output |

## `story`

Lint `GameSpec` story graphs (`story_lint`), preview `26x3` word-wrapping, or emit a starter multi-act story template.

```bash
cargo run -- story --spec games/crypt_of_embers/spec.json
cargo run -- story --template top-down --levels 3 -o story_template.json
cargo run -- story --wrap "FIND THE IRON KEY AND DESCEND."
```

| Flag | Description |
|---|---|
| `--spec <PATH>` | Validate `GameSpec` JSON and run `analyze_story_graph` (`story_lint`) |
| `--template <GENRE>` | Emit a graph-valid starter `StoryTemplate` JSON for a genre |
| `--levels <N>` | Campaign level count used for `--template` (default `3`) |
| `--wrap <TEXT>` | Preview `26x3` dialog pagination using the 43-glyph font |
| `-o, --output <PATH>` | Write `--template` JSON to file instead of stdout |

## `level`

Generate paced multi-stage ASCII or JSON level campaigns or lint existing level files across all 8 genres.

```bash
cargo run -- level --genre platformer --levels 3 --screens 4 --seed 42 --format txt -o levels.txt
cargo run -- level --genre top-down --levels 2 --screens 4 --format json -o levels.json
cargo run -- level --genre racing --levels 4 --lint levels.txt
cargo run -- level --spec game.json --lint levels.txt
```

| Flag | Description |
|---|---|
| `--genre <NAME>` | Target genre (default `platformer`) |
| `--levels <N>` | Number of stages to generate (`1..=16`, default `3`) |
| `--screens <N>` | Screens per generated level (`2..=8`, default `4`) |
| `--spec <FILE>` | Read genre, room columns and platformer jump physics from a validated GameSpec. Omit `--genre`. Generation still uses the level command's seed, count and size options. |
| `--room-cols <N>` | Override 2D room grid columns for `top-down` linting |
| `--seed <U64>` | Deterministic PRNG seed (default `1`) |
| `--format <FMT>` | Output format: `txt` or `json` (default `txt`) |
| `--lint <PATH>` | Parse and run `lint_levels_for_genre` on an existing level file |
| `-o, --output <PATH>` | Write generated output to file instead of stdout |

## `mcp`

Run the sandboxed JSON-RPC 2.0 MCP server over stdio. See [MCP Server](MCP-Server.md).


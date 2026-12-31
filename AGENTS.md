# AGENTS.md: makeNES Agent Guide

makeNES (`makenes`) turns a one-line idea or `GameSpec` JSON into a deterministic NES ROM (`.nes`) via `ca65`/`ld65`, with static, CRT, and headless Mesen 2 checks.

- Genres (`asm/*.s`): `platformer`, `top-down`, `shmup`, `racing`, `fighting`, `pseudo3d`, `football`, `basketball`, `jrpg`, `tactics`, `run-and-gun`, `brawler`
- Mappers: `nrom` (Mapper 0, max 4 levels), `uxrom` (Mapper 2, 128 KiB PRG, 8 KiB CHR-RAM, max 16 levels), `unrom512` (Mapper 30, CHR-RAM, max 16 levels), `mmc3` (Mapper 4, 64 KB PRG + 16 KB CHR-ROM, IRQs, battery PRG-RAM, DMC)
- MCP: `cargo run -q -- mcp --root .` (`makenes_capabilities`, `makenes_example`, `makenes_check`, `makenes_plan`, `makenes_build`, `makenes_validate`, `makenes_preview`, `makenes_story`, `makenes_level`, `makenes_audit`, `makenes_inspect`, `makenes_playtest`, `makenes_compare_budget`)
- Skills (`skills/`): `nes-pixel-art`, `nes-music`, `nes-level-design`, `nes-6502-physics`, `nes-game-logic`, `nes-game-qa`, `nes-storytelling`, `nes-arcade-genres`
- Web player (`web/`): `https://medlabib.github.io/makeNES/?rom=<url>` (GitHub Pages via `.github/workflows/pages.yml`, powered by `tetanes-core`). Plays all makeNES mappers (`nrom`, `uxrom`, `mmc3`, and `unrom512` / Mapper 30 / NES 2.0) directly in the browser.

## Authoring and verification

- Use the [GameSpec reference](docs/wiki/GameSpec-Reference.md) and [schemas](docs/game-spec.schema.json). `player.abilities` is descriptive; actual moves come from native mechanics and genre rules. Stage overrides select existing NES palettes, music and enemy behaviors. Do not add a runtime script interpreter.
- Add engines through the shared catalog in `src/engine.rs` and follow [the native engine contributor guide](docs/NATIVE-ENGINES.md). Discover native genre contracts with `makenes_capabilities`; use `makenes_plan.genre` or `makenes plan --genre` to select an engine explicitly. `makenes_check` shares compiler campaign preparation, returns exact input maps as `level_data`, and reports static diagnostics without writing files. Use `makenes_audit`, `makenes_build`, `makenes_inspect` and `makenes_playtest` to iterate on authored games. Keep the matching debug map and finish with strict validation. Read the returned `budget.resources` after each edit. Use `makenes_check(link_probe: true)` for linked RAM and PRG headroom without saving a ROM; compare like evidence with `makenes_compare_budget`. Unknown or lower-bound margins are not zero or available capacity. Never relax hardware checks to satisfy a budget.
- Ten original games, the UxROM Starlight Paws variant and four native examples are in the source showcase collection. Use `makenes_example` for editable native recipes; check CI and release reports for acceptance of a specific commit. Use the [release collection](docs/wiki/Getting-Started.md#reproducible-showcase-collections) for hash-linked evidence; a browser build or smoke pass alone is not a full campaign check.

## Commands

```bash
cargo run -q -- plan --idea "cat platformer" -o game.json
cargo run -q -- build --idea "cat platformer" -o out.nes --validate --screenshot out.png --report report.md
cargo run -q -- art assets/player.png --audit-only --frames 3 --anchor bottom
cargo run -q -- story --spec game.json
cargo run -q -- level --genre platformer --levels 3 -o levels.txt
python3 skills/nes-storytelling/scripts/story_check.py --spec game.json
cargo clippy --locked --all-targets -- -D warnings
cargo test -q --locked
```

## Hard Engineering Rules

- Coverage: Keep 100.00% Rust line and function coverage across `src/` via `llvm-cov` (`.github/workflows/ci.yml`).
- Clippy: `cargo clippy --locked --all-targets -- -D warnings` must report 0 warnings.
- Determinism: Identical inputs must produce identical `.nes` SHA-256 outputs.
- Hardware/CRT: Never emit palette byte `$0D` or `> $3F`; keep `emu_lag_frames == 0` and `emu_sprite_limit <= 8`. Strict campaign replays also require zero cumulative lag NMIs, OAM within budget, measured logic <=29,780 and NMI <=2,273 NTSC CPU cycles. Preserve `frame_wait_ready` as a debug-only label at the wait handshake after HUD prep; do not add ROM instrumentation. Keep emulator and physical hardware evidence distinct.
- 6502 (`asm/*.s`): Watch branch distances (`Range error`), preserve `X`/`Y` across `jsr` calls in loops (especially `play_sfx`), keep Mapper 2 and 30 switches bus-conflict safe via `BANK_TABLE`, check `.dbg` segment sizes.
- Binaries: Never commit `*.nes`, `*.dbg`, `*.profraw`, or `*.profdata`.
- Security: Preserve `resolve_in_root` sandboxing and bounded file/PNG/line limits in `src/mcp.rs` and `src/lib.rs`.
- Docs: Update `docs/wiki/` when CLI flags, `GameSpec` fields, or level formats change.

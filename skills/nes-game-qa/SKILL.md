---
name: nes-game-qa
description: Build verification, visual preview review, CRT/hardware safety checks, and deterministic ROM QA workflow for makeNES games.
---

# NES Game QA and Verification

Run these checks after building or changing a game. A smoke test checks boot and controls; a campaign replay checks the intended path to victory. Neither replaces testing on a real NES.

## 1. Automated Build and Checks

```bash
cargo run -q -- build \
  --spec games/<name>/spec.json \
  --assets games/<name>/assets \
  --levels games/<name>/levels.txt \
  --music games/<name>/music.json \
  --output games/<name>/<name>.nes \
  --strict \
  --replay games/<name>/replay.json \
  --screenshot games/<name>/screenshot.png \
  --report games/<name>/validation_report.md \
  --commit "$(git rev-parse --short HEAD)"
```

Omit `--levels` for procedurally generated maps (such as Neon Horizon). Confirm the applicable checks pass without warnings:
- `ines_header`, `rom_sha256`, `mirroring`, `vectors`, `tile_budget`
- `crt_palette` (no `$0D` "blacker than black", all bytes `<= $3F`), `crt_contrast`, `crt_overscan`
- `level_lint` (reachability, pit spawns, enemy support, key/door softlocks)
- `emu_boot`, `emu_start`, directional movement, genre checks (`emu_jump`, `emu_fire`, `emu_interact`, `emu_steer`, `emu_attack`, `emu_2p_input`, `emu_road_advance`, `emu_mmc3_irq`, `emu_ball_flight`, `emu_shot_arc`, `emu_dmc_audio`)
- `emu_audio` (`apu_writes > 0`), `emu_replay` (supports `min_unique_frames` softlock checks and `min_distinct_colors` screen checks)
- `emu_screen_rendered` (non-blank frame 10) and `emu_visual_response` (title -> start -> play -> end all change visually)
- `emu_lag_frames == 0`, `emu_sprite_limit <= 8`, `emu_palette_ram`

For a full campaign, use the same ROM and matching debug map with `validate --strict --replay campaign.json --report evidence.json`. Record the actual ending, rendered-stage mask, zero cumulative lag, at most eight sprites per scanline, visible OAM within the spec budget (set replay `expect.max_oam` explicitly when validating an existing ROM), at most 29,780 elapsed logic cycles and 2,273 NMI cycles. Missing evidence fails strict validation. For pacing regressions, compare `runtime.stage_updates` across reference replays and optionally set `expect.stage_updates` to stage/min/max bounds. Test both intended routes and failure cases; a passing replay is evidence for its input sequence, not a fun score. See `docs/wiki/CLI-Reference.md#whole-replay-hardware-evidence`.

## 2. Playtest and Visual Review

Use `makenes_audit` before assembly, `makenes_inspect` after build to find usable symbols, and `makenes_playtest` to check inputs, assertions and exact-frame PNG snapshots. For visual review, use the single-image contact-sheet strip (`--format strip --replay`) as the default low-token visual audit, and capture a GIF for example-game READMEs:

```bash
cargo run -q -- preview games/<name>/<name>.nes \
  -o strip.png --format strip --replay games/<name>/replay.json \
  --genre <platformer|top-down|shmup|racing|fighting|pseudo3d|football|basketball> --frames 8

cargo run -q -- preview games/<name>/<name>.nes \
  -o games/<name>/preview.gif \
  --genre <platformer|top-down|shmup|racing|fighting|pseudo3d|football|basketball> --frames 24
```

Inspect `strip.png` (and `screenshot.png` / `preview.gif`) for:
1. Gameplay loop: can P1 and CPU finish a lap (`racing`), score hits/KO (`fighting`), steer left and right curves (`pseudo3d`), complete passes/downs/shots (`football`, `basketball`), or talk/collect/transition rooms (`top-down`) without softlocks or exploits?
2. Nametable and attributes: no scrambled 32x32 attribute stripes (especially above dialog boxes), no blank nametable wrap during mid-frame IRQ scrolling, and intact backdrop landmarks.
3. Sprite and VFX alignment: run `cargo run -q -- art <png> --audit-only` on custom PNGs; characters sit flush on floors and projectiles/sparks spawn at torso height.
4. HUD and text: decimal counters (no hex artifacts), title-safe CRT bounds, and clean `26x3` wrapping with no 1-word orphan pages.

## 3. Determinism and Flash-Cart Check

- Rebuild into two clean directories and compare bytes and SHA-256 hashes. The reference collection uses `python3 scripts/build_showcases.py --output release_dist --verify` after a locked release build.
- Check flash-cart guidance:
  ```bash
  cargo run -q -- flash games/<name>/<name>.nes --target everdrive
  ```
- Flash guidance is not console evidence. Record real runs against the exact ROM hash using `docs/hardware-run-template.json`.
- Reference toolchain: `rustc 1.101.0` (pinned by `rust-toolchain.toml`), `cc65 V2.18 (Ubuntu 2.19-2build1)`, and Mesen 2.1.1.
- Optional interactive playtest: for any makeNES build (`nrom`, `uxrom`, `mmc3`, or `unrom512` / Mapper 30), open `https://medlabib.github.io/makeNES/?rom=<url>` or run `python3 -m http.server 8000 --directory web` (`WASD`/Arrows, `J`/`Z`, `K`/`X`, `Space`/`Shift`=Select, `Enter`=Start, `P`=Pause).

## 4. Repository Quality Gates (when editing `src/` or `asm/`)

```bash
cargo clippy --locked --all-targets -- -D warnings
cargo test -q --locked
```

Keep 100.00% Rust line and function coverage via `llvm-cov` (see `.github/workflows/ci.yml`), and never commit `*.nes` or `*.dbg` binaries.

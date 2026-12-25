---
name: nes-game-qa
description: Build verification, visual preview review, CRT/hardware safety checks, and deterministic ROM QA workflow for makeNES games.
---

# NES Game QA and Verification

Run these checks after building or changing a game to confirm it boots, plays cleanly, passes CRT checks, and builds deterministically.

## 1. Automated Build and Checks

```bash
cargo run -- build \
  --spec games/<name>/spec.json \
  --assets games/<name>/assets \
  --levels games/<name>/levels.txt \
  --music games/<name>/music.json \
  --output games/<name>/<name>.nes \
  --validate \
  --replay games/<name>/replay.json \
  --screenshot games/<name>/screenshot.png \
  --report games/<name>/validation_report.md
```

Verify every check reports `PASS`:
- `ines_header`, `mirroring`, `vectors`, `tile_budget`
- `crt_palette` (no `$0D` "blacker than black", all bytes `<= $3F`), `crt_contrast`, `crt_overscan`
- `level_lint` (reachability, pit spawns, enemy support, key/door softlocks)
- `emu_boot`, `emu_start`, directional movement, jump/fire/interact
- `emu_audio` (`apu_writes > 0`), `emu_replay` (when `--replay` is given)
- `emu_screen_rendered` (non-blank frame 10) and `emu_visual_response` (title -> start -> play -> end all change visually, independent of RAM symbols)
- `emu_lag_frames == 0`, `emu_sprite_limit <= 8`, `emu_palette_ram`

## 2. Visual Preview Review

Capture an animated GIF and inspect `screenshot.png` and `preview.gif`:

```bash
cargo run -- preview games/<name>/<name>.nes \
  -o games/<name>/preview.gif --genre <platformer|top-down|shmup> --frames 24
```

Check:
1. Background depth: does the scene use the `BG3` backdrop (sky/stars/mountains/castle, flagstones, or nebula/planet) rather than a flat color?
2. Contrast: do player, enemies, projectiles, and collectibles separate clearly from the backdrop?
3. Sprite art: run `nes-forge art <png> --audit-only` on every PNG; check grounding, silhouettes, and frame alignment.
4. HUD bounds: score, lives, keys, and stage indicator fit inside the CRT title-safe box without blocking action.

## 3. Determinism and Flash-Cart Check

- Rebuild into two clean directories and verify identical bytes and SHA-256 hashes.
- Check flash-cart guidance:
  ```bash
  cargo run -- flash games/<name>/<name>.nes --target everdrive
  ```
- Reference toolchain: `rustc 1.100.0` (stable), `cc65 V2.18 (Ubuntu 2.19-1)`, and Mesen 2.1.1.

## 4. Repository Quality Gates (when editing `src/` or `asm/`)

```bash
cargo clippy --all-targets -- -D warnings
cargo test
```

Keep 100.00% Rust line and function coverage via `llvm-cov` (see `.github/workflows/ci.yml`), and never commit `*.nes` or `*.dbg` binaries.

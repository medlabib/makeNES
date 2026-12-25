---
name: nes-game-qa
description: End-to-end verification, visual preview critique, CRT/hardware safety audit, and deterministic build QA workflow for makeNES games.
---

# NES Game QA & Verification Workflow

Use this skill after building or revising any game to confirm it is genuinely playable, visually sharp, CRT-safe, deterministic, and regression-free before delivering the ROM.

## 1. Automated Build + Verification Gate

```bash
cargo run -- build \
  --spec games/<name>/spec.json \
  --assets games/<name>/assets \
  --levels games/<name>/levels.txt \
  --output games/<name>/<name>.nes \
  --validate \
  --screenshot games/<name>/screenshot.png \
  --report games/<name>/validation_report.md
```

Confirm every check is `PASS`:
- `ines_header`, `mirroring`, `vectors`, `tile_budget`
- `crt_palette` (no `$0D` "blacker than black", all bytes `<= $3F`), `crt_contrast`, `crt_overscan`
- `level_lint` (reachability, pit spawns, enemy support, key/door softlocks)
- `emu_boot`, `emu_start`, directional movement / jump / fire / interact
- `emu_screen_rendered` (non-blank frame 10) and `emu_visual_response` (title→start→play→end all change visually — black-box proof independent of RAM symbols)
- `emu_lag_frames == 0`, `emu_sprite_limit <= 8`, `emu_palette_ram`

## 2. Visual Preview Critique

Capture an animated GIF and inspect both `screenshot.png` and `preview.gif` critically as a player:

```bash
cargo run -- preview games/<name>/<name>.nes \
  -o games/<name>/preview.gif --genre <platformer|top-down|shmup> --frames 24
```

Check:
1. **Background depth:** is the scene richly layered (sky/stars/mountains/castle, flagstones, or nebula/planet) rather than a flat solid void?
2. **Figure-ground contrast:** do player, enemies, projectiles, and collectibles pop instantly off the muted `BG3` backdrop?
3. **Sprite craft:** run `nes-forge art <png> --audit-only` on every asset; check grounding, silhouette readability, and animation beats.
4. **HUD safety:** score, lives, keys, and stage indicator sit inside the CRT title-safe box without crowding gameplay.

## 3. Determinism & Flash-Cart Check

- Rebuild into two clean directories and confirm identical bytes and SHA-256 hash.
- Check hardware guidance:
  ```bash
  cargo run -- flash games/<name>/<name>.nes --target everdrive
  ```
- Reference reproducible toolchain: `rustc 1.100.0` (stable), `cc65 V2.18 (Ubuntu 2.19-1)`, and `Mesen 2.1.1`.

## 4. Repository Quality Gates (when changing `src/` or `asm/`)

```bash
cargo clippy --all-targets -- -D warnings
cargo test
```

Ensure **100.00% Rust line and function coverage** via `llvm-cov` (see `.github/workflows/ci.yml`), and never commit `*.nes` or `*.dbg` binaries.

# NES Forge

Deterministic Rust CLI and MCP server that turns a one-line idea (or `GameSpec` JSON) into a bootable, playable Nintendo Entertainment System ROM — supporting **platformer**, **top-down**, and **shmup** genres on **NROM-256 (Mapper 0)** and **UNROM 512 (Mapper 30, NES 2.0, CHR-RAM)**.

## Prerequisites

- Rust toolchain (`cargo`)
- `cc65` (`ca65`, `ld65`)
- Optional: [Mesen 2](https://github.com/SourMesen/Mesen2) for headless validation and PNG/GIF previews (`MESEN_BIN`, `PATH`, or `~/tools/mesen/Mesen`)

Run `./scripts/setup.sh` on Ubuntu to install `cc65` and Mesen 2.1.1.

## CLI Usage

```bash
# Plan a GameSpec JSON from an idea
cargo run -- plan --idea "side-scrolling platformer with a cat collecting fish" -o game.json

# Build and validate a platformer (NROM) with screenshot and Markdown report
cargo run -- build --idea "simple platformer with a cat collecting fish" \
  --output cat.nes --validate --screenshot cat.png --report report.md

# Build a 6-level UNROM 512 (Mapper 30) game with PNG sprite override and JSON/ASCII levels
cargo run -- build --spec examples/cat.json --assets examples/cat_sprite.png \
  --levels examples/level1.txt --output cat.nes --source ./build_src

# Top-down dungeon & scrolling shmup genres
cargo run -- build --idea "top-down dungeon adventure with a knight" --output dungeon.nes --validate
cargo run -- build --idea "space shmup shooter with a starfighter" --output shmup.nes --validate

# Capture PNG screenshot or animated GIF preview
cargo run -- preview cat.nes --output preview.gif --frames 12 --genre platformer

# Real-hardware flash-cart guide + CRT safety checks
cargo run -- flash cat.nes --target everdrive

# Run the JSON-RPC 2.0 MCP server over stdio (plan/build/validate/preview tools)
cargo run -- mcp
```

## Level Formats

- **ASCII** (`.txt`, 15 rows × 16–128 cols; separate multiple levels with a `---` line):
  - **Platformer**: `#` ground · `B` brick · `=` one-way platform · `^` spikes · `o` item · `E` enemy · `P` start · `X` exit · `c` cloud · `b` bush
  - **Top-down**: `#` wall · `~` water · `D` locked door · `T` tree · `N` NPC · `o` item · `K` key · `E` enemy · `P` start · `X` exit · `b` decor
  - **Shmup**: `*` star1 · `+` star2 · `n` nebula · `A` asteroid · `E` enemy wave
- **JSON** (`.json`): `{ "width": 32, "height": 15, "grid": [[...]], "entities": [{"col":10,"row":11}], "start": {"col":2,"row":11} }` (or an array of levels).

See [docs/HARDWARE.md](docs/HARDWARE.md) for flash-cart flashing instructions and CRT-safe rules.

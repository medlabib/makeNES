# NES Forge

Deterministic CLI tool that turns a one-line idea (or `GameSpec` JSON) into a bootable, playable Nintendo Entertainment System ROM (iNES NROM-256, mapper 0, vertical mirroring for horizontal scrolling).

## Prerequisites

- Rust toolchain (`cargo`)
- `cc65` (`ca65`, `ld65`)
- Optional: [Mesen 2](https://github.com/SourMesen/Mesen2) for headless emulator validation (`MESEN_BIN`, on `PATH`, or `~/tools/mesen/Mesen`)

Run `./scripts/setup.sh` on Ubuntu to install `cc65` and Mesen 2.1.1.

## Usage

```bash
# Plan a GameSpec JSON from an idea
cargo run -- plan --idea "side-scrolling platformer with a cat collecting fish" -o game.json

# Build and validate a ROM with screenshot and report
cargo run -- build --idea "simple platformer with a cat collecting fish" \
  --output cat.nes --validate --screenshot cat.png --report report.md

# Build from an existing GameSpec and custom ASCII level
cargo run -- build --spec examples/cat.json --levels examples/level1.txt --output cat.nes --source ./build_src

# Validate an existing ROM
cargo run -- validate cat.nes --screenshot cat.png
```

## ASCII Level Legend

15 rows × 16–128 columns (one char per 16×16 metatile):

`#` ground (auto grass/dirt) · `B` brick · `=` one-way platform · `^` spikes · `o` collectible · `E` enemy · `P` player start · `X` exit · `c` cloud · `b` bush · `.` / space empty

# Getting Started

## Prerequisites

- Rust toolchain (`cargo`, stable)
- `cc65` (`ca65` and `ld65`) for 6502 assembly and linking
- Optional (needed for runtime validation and previews): Mesen 2.1.1, `xvfb`, and `libsdl2-2.0-0` (`MESEN_BIN`, `PATH`, or `~/tools/mesen/Mesen`)

On Ubuntu/Debian (`./scripts/setup.sh` checks each dependency separately and installs missing ones):

```bash
sudo apt-get update && sudo apt-get install -y cc65 xvfb libsdl2-2.0-0 curl unzip jq
./scripts/setup.sh
```

Reference toolchain for reproducible ROM hashes: `rustc 1.100.0` (stable), `cc65 V2.18 (Ubuntu 2.19-1)`, and Mesen 2.1.1 (SHA-256 `7a9947575cc198209f743fef83fb2b702b786ea705506bdf3f2aea01ab7c1ce9`).

## Build Your First ROM

Start from the keyword/rule planner:

```bash
cargo run -- build \
  --idea "side-scrolling platformer with a cat collecting fish" \
  --output cat.nes \
  --validate \
  --screenshot cat.png \
  --report report.md
```

Capture an animated GIF preview:

```bash
cargo run -- preview cat.nes --output preview.gif --frames 24 --genre platformer
```

## Rebuild the Example Games

```bash
# Starlight Paws (5-level UNROM 512 platformer)
cargo run -- build \
  --spec games/starlight_paws/spec.json \
  --assets games/starlight_paws/assets \
  --levels games/starlight_paws/levels.txt \
  --music games/starlight_paws/music.json \
  --output games/starlight_paws/starlight_paws.nes \
  --validate \
  --replay games/starlight_paws/replay.json

# Crypt of Embers (3-dungeon 2x2 UNROM 512 top-down adventure)
cargo run -- build \
  --spec games/crypt_of_embers/spec.json \
  --assets games/crypt_of_embers/assets \
  --levels games/crypt_of_embers/levels.txt \
  --music games/crypt_of_embers/music.json \
  --output games/crypt_of_embers/crypt_of_embers.nes \
  --validate \
  --replay games/crypt_of_embers/replay.json

# Solar Drift (3-stage NROM-256 horizontal shmup)
cargo run -- build \
  --spec games/solar_drift/spec.json \
  --assets games/solar_drift/assets \
  --levels games/solar_drift/levels.txt \
  --music games/solar_drift/music.json \
  --output games/solar_drift/solar_drift.nes \
  --validate \
  --replay games/solar_drift/replay.json
```

## Playing Generated ROMs

Open any generated `.nes` file in Mesen 2, FCEUX, or Nestopia, or print flash-cart instructions with:

```bash
cargo run -- flash games/solar_drift/solar_drift.nes --target everdrive
```

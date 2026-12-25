# Getting Started

## Prerequisites

- **Rust toolchain** (`cargo`, stable)
- **cc65** (`ca65` and `ld65`) for 6502 assembly and linking
- **Optional (recommended):** **Mesen 2.1.1** + `xvfb` + `libsdl2-2.0-0` for headless runtime validation and PNG/GIF capture (`MESEN_BIN`, `PATH`, or `~/tools/mesen/Mesen`)

On Ubuntu/Debian (`./scripts/setup.sh` checks each package independently and installs any missing ones):

```bash
sudo apt-get update && sudo apt-get install -y cc65 xvfb libsdl2-2.0-0 curl unzip jq
./scripts/setup.sh
```

Reference toolchain for reproducible ROM hashes: `rustc 1.100.0` (stable), `cc65 V2.18 (Ubuntu 2.19-1)`, and `Mesen 2.1.1` (SHA-256 `7a9947575cc198209f743fef83fb2b702b786ea705506bdf3f2aea01ab7c1ce9`).

## Build Your First ROM

From the deterministic keyword/rule starter planner:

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

## Rebuild the Showcase Games

```bash
# Starlight Paws (5-level UNROM 512 platformer)
cargo run -- build \
  --spec games/starlight_paws/spec.json \
  --assets games/starlight_paws/assets \
  --levels games/starlight_paws/levels.txt \
  --output games/starlight_paws/starlight_paws.nes \
  --validate

# Solar Drift (3-stage NROM-256 horizontal shmup)
cargo run -- build \
  --spec games/solar_drift/spec.json \
  --assets games/solar_drift/assets \
  --levels games/solar_drift/levels.txt \
  --output games/solar_drift/solar_drift.nes \
  --validate
```

## Playing Generated ROMs

Open any generated `.nes` file in **Mesen 2**, **FCEUX**, or **Nestopia**, or check flash-cart instructions with:

```bash
cargo run -- flash games/solar_drift/solar_drift.nes --target everdrive
```

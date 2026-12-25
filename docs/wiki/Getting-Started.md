# Getting Started

## Prerequisites

- **Rust toolchain** (`cargo`, stable)
- **cc65** (`ca65` and `ld65`) for 6502 assembly and linking
- **Optional (recommended):** **Mesen 2.1.1** + `xvfb` for headless runtime validation and PNG/GIF capture (`MESEN_BIN`, `PATH`, or `~/tools/mesen/Mesen`)

On Ubuntu/Debian:

```bash
sudo apt-get update && sudo apt-get install -y cc65 xvfb jq
./scripts/setup.sh
```

## Build Your First ROM

From a one-line prompt:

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

# makeNES Browser Player

Static WebAssembly NES player deployed to GitHub Pages via [`.github/workflows/pages.yml`](../.github/workflows/pages.yml).

## Features

- Direct ROM launching via `?rom=<url>` (relative, `http:`, or `https:`), file picker, drag-and-drop, or one-click showcase cartridges (`roms/manifest.json`).
- Click-to-Play overlay that unlocks WebAudio and 60 fps emulation inside a user gesture before calling `start_emulator()`.
- Controls matching `nes-emulator_bg.wasm` (`WASD`, `J`/`K`, `Space` = Select, `Enter` = Start, `P` = Pause) plus automatic `Arrow` and `Z`/`X` forwarding.
- Header validation (`NES\x1a`, 4 MiB limit) with clear errors for NES 2.0 / unsupported mappers.
- Exact `256:240` viewport scaling, scanlines toggle, fullscreen mode, reset, and pause controls.

## Supported Mappers

The bundled Rust/WASM core (`nes-emulator.js` + `nes-emulator_bg.wasm`) supports **iNES 1.0** ROMs using:
- Mapper 0 (`NROM`)
- Mapper 1 (`MMC1`)
- Mapper 2 (`UxROM`)
- Mapper 3 (`CNROM`)
- Mapper 4 (`MMC3`)

NES 2.0 / UNROM 512 (Mapper 30) ROMs such as `starlight_paws`, `crypt_of_embers`, and `turbo_drift` are rejected by this core (`Unsupported ROM version: v2`); play them in Mesen 2 or on a flash cart from [GitHub Releases](https://github.com/medlabib/makeNES/releases/latest).

## Local Preview

```bash
python3 -m http.server 8000 --directory web
# Then open http://localhost:8000/ (or ?rom=roms/solar_drift.nes)
```

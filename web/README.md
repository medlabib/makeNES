# makeNES Browser Player

Static WebAssembly NES player deployed to GitHub Pages via [`.github/workflows/pages.yml`](../.github/workflows/pages.yml), powered by [`tetanes-core`](https://github.com/lukexor/tetanes) 1.0.0 (`MIT OR Apache-2.0`; see [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md)).

## Features

- Direct ROM launching via `?rom=<url>` (relative, `http:`, or `https:`), file picker, drag-and-drop, or one-click showcase cartridges (`roms/manifest.json`).
- Reads iNES 1.0 and NES 2.0 cartridges, including the makeNES showcase games plus the UxROM Starlight Paws variant (`nrom`, `uxrom`, `mmc3`, and `unrom512` / Mapper 30 with 32 KB CHR-RAM).
- Native `256×240` pixel-art rendering (`image-rendering: pixelated`), fixed-timestep 60.0988 Hz pacing, and inline WebAudio `AudioWorklet` playback.
- Keyboard controls (`WASD` or Arrow keys, `J`/`Z` = B, `K`/`X` = A, `Space`/`Shift` = Select, `Enter` = Start, `P` = Pause) plus two independent multi-touch on-screen controllers and up to two standard browser gamepads. P2 keyboard uses numpad 8/2/4/6, 1/3 for B/A, 0 for Select, and Numpad Enter for Start. Includes `Mute`, `Pause`, hard `Reset`, `Scanlines` toggle, and `Fullscreen`.

## Supported Mappers

The bundled `tetanes-core` 1.0.0 WebAssembly core (`nes-emulator.js` + `nes-emulator_bg.wasm`) supports **iNES 1.0** and **NES 2.0** headers across 30+ mappers, including all makeNES targets:
- Mapper 0 (`NROM`)
- Mapper 1 (`MMC1`)
- Mapper 2 (`UxROM`)
- Mapper 3 (`CNROM`)
- Mapper 4 (`MMC3` — scanline IRQs, 1 KB / 2 KB CHR swaps, DMC audio, SRAM)
- Mapper 30 (`UNROM 512` / NES 2.0 — 32 KB CHR-RAM, PRG banking, mirroring, flash save)

## Showcase gallery

[`showcase.html`](showcase.html) is a static companion to the playable cartridge shelf. Pages copies the existing game screenshots into `showcase/`, builds the ROM collection from source, then renders the static gallery from that exact manifest using `scripts/build_showcase_page.py`. New cartridges appear automatically; a missing screenshot has a text fallback. The gallery links each game to the native player, its source and the downloadable ROM; it does not claim that the live Pages build is campaign-verified.

## Gemini prompt launcher

[`gemini.html`](gemini.html) is a static helper linked from the **Try it on Gemini** badges in `README.md` and `docs/wiki/AI-Agents.md`. Because `gemini.google.com/app` ignores URL prompt parameters, the launcher pre-loads the makeNES starter prompt (with optional genre presets and `?q=`/`?prompt=` query overrides), lets users copy and open Gemini in one click, or opens Google AI Studio with the prompt pre-filled via URL.

## Local Preview

```bash
python3 -m http.server 8000 --directory web
# Then open http://localhost:8000/ (or ?rom=roms/starlight_paws.nes)
```

## Rebuilding the WASM Core

The minimal `wasm-bindgen` wrapper lives in `web/emu/` (standalone from the root `makenes` Cargo package):

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
cargo build --locked --manifest-path web/emu/Cargo.toml --target wasm32-unknown-unknown --release
wasm-bindgen --target web --no-typescript --out-dir web --out-name nes-emulator \
  web/emu/target/wasm32-unknown-unknown/release/makenes_web_emu.wasm
```

Pages runs both a Node WASM smoke test against every generated cartridge and Chromium tests covering independent controller ports, responsive player layout, pause/reset, local downloads, and hosted-ROM checksum validation before deployment. These smoke tests complement the strict native campaign validation; they do not prove full browser campaign completion.

Download the current cartridge with **Download ROM**, or use the collection ZIP and SHA-256 list linked in the manifest. The player checks hosted ROM hashes in secure contexts (HTTPS or localhost). Pages builds are labeled `build_only`; the [release workflow](../.github/workflows/release.yml) produces separate campaign-verified artifacts. Neither establishes physical hardware compatibility.


# Adding a native NES engine

makeNES is a native compiler, not a collection of prebuilt ROMs or a runtime scripting VM. A new genre is a new 6502 engine, together with its authoring contract and validation. Agents can use the existing genres to author original games, but must not claim an unsupported gameplay loop is implemented.

## Extension checklist

1. Design original gameplay: goals, controls, enemy behavior, stage/world progression, a loss/retry path and an actual victory state. Fit the NES's two action buttons and D-pad; specify whether the second port changes gameplay.
2. Add the engine in `asm/` and register its source in `src/engine.rs`. Publish map constraints and any required mapper. The compiler and MCP discovery share this catalog.
3. Set native defaults in `src/spec.rs`, update the JSON schemas, and make rules/mechanics, level generation and lint, terrain and asset contracts explicit. Reject unsupported fields instead of interpreting decorative hints as game logic.
4. Connect the runtime to the existing map/asset/music compiler. Document name table, CHR, PRG bank, zero-page and RAM constraints. Keep the mapper assumptions explicit. Do not borrow a commercial game's assets, music or level layouts.
5. Export the runtime debug symbols needed by the validation observer. Use native controller input, not direct RAM writes, for replay evidence of the gameplay loop.
6. Create an original showcase with source spec, levels/assets and a controller replay covering every stage and the actual victory ending. Include multiplayer and failure/retry evidence if supported.
7. Run Clippy, all Rust tests, the 100% line/function coverage gate, strict Mesen 2 campaign checks, repeat-build SHA-256 checks and the browser deployment tests. Preserve every existing golden ROM unless changing it intentionally with new evidence.

## Baseline hardware constraints

- 2 KiB internal CPU RAM (with reserved zero page, stack and OAM DMA page); budget all buffers and state. Cartridge RAM is mapper-dependent.
- 256 background and 256 sprite tile slots per pattern-table selection; use bounded 2bpp art and palette changes. Follow the target mapper's bank and CHR limits.
- Up to 64 OAM entries, at most eight 8x8 sprites on a visible scanline. Enforce the project's authored sprite budget if tighter.
- NTSC measured logic update limit 29,780 CPU cycles; full NMI including DMA and RTI limit 2,273; rendered NMI must finish before pre-render starts. See [hardware guide](HARDWARE.md) for the timing observer and its limitations.

A passing boot or static preflight does not prove an engine is playable. Complete a native controller replay and check the precise linked ROM. Physical-console verification requires separate hardware evidence.

## Native expansion acceptance

The four original expansion examples demonstrate different native mechanics while using compatible map/rendering code: single-hero JRPG, one-grid tactics, shared-room overhead co-op action, and side-view brawler. Their source recipes are available from `makenes_example`. To check their real cartridge builds and controller timelines across the four cartridge formats:

```bash
cargo test --locked --test coverage_extra native_expansion_
cargo test --locked --test coverage_extra native_jrpg_two_stage_campaign_preserves_experience
```

The matrix requires deterministic linked ROMs, a complete campaign, rendering in every stage, zero lag, the authored OAM budget, no more than eight sprites per scanline, and measured NTSC logic/NMI deadlines. It does not establish physical NES compatibility. The browser gallery uses the same source recipes and runs the authored inputs on the served WASM core, while strict release reports come from Mesen.

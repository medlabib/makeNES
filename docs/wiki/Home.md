# makeNES Wiki

makeNES compiles a GameSpec, levels, pixel art and music into a native NES ROM. The Rust CLI (`makenes`) can draft a starter spec with `plan`. It checks authoring inputs and can test the built ROM in headless Mesen 2. Physical console testing is separate.

## Pages

- [Getting Started](Getting-Started.md): install dependencies and build your first NES ROM
- [CLI Reference](CLI-Reference.md): subcommands (`plan`, `build`, `validate`, `preview`, `flash`, `art`, `story`, `level`, `mcp`)
- [GameSpec Reference](GameSpec-Reference.md): JSON schemas, rules, mechanics, stage overrides, story and music
- [Level Format](Level-Format.md): ASCII `.txt` and `.json` formats and linting for `platformer`, `top-down`, `shmup`, `racing`, `fighting`, `pseudo3d`, `football`, and `basketball`
- [Pixel-Art Pipeline](Pixel-Art-Pipeline.md): OKLab quantization, `makenes art`, `title.png`/`ending.png` screen art, and sprite normalization
- [Engine Architecture](Engine-Architecture.md): 6502 memory maps, NROM, UxROM, UNROM 512 and MMC3 banking, scanline IRQs, audio/DMC, and streaming
- [Hardware and Flash Carts](Hardware-and-Flash-Carts.md): EverDrive, INLRetro, NESMaker, PowerPak, CRT rules, and emulator vs. hardware verification boundaries
- [MCP Server](MCP-Server.md): JSON-RPC 2.0 stdio server for coding agents
- [AI Agents](AI-Agents.md): setup for Claude, Codex, Grok, Gemini, plugin manifest, and 8 skills
- [Genre and Story Roadmap](Genre-and-Story-Roadmap.md): completed Stage A, Stage B, and Stage C milestones

## Example Games

Each game has custom music and controller replays.

[Play all nine games and the UxROM variant](https://medlabib.github.io/makeNES/). For full campaign checks and reproducible downloads, see [Getting Started](Getting-Started.md#reproducible-showcase-collections).

- [Starlight Paws](../../games/starlight_paws/spec.json): 5-level, 5-biome UNROM 512 (Mapper 30) platformer with `?` blocks, checkpoints, moving platforms, Star Tyrant boss
- [Crypt of Embers](../../games/crypt_of_embers/spec.json): 3-dungeon 2x2 UNROM 512 (Mapper 30) top-down adventure with sword slash, NPC dialog, chests, wisps, Ember Crypt Lord boss
- [Solar Drift](../../games/solar_drift/spec.json): 3-stage NROM-256 (Mapper 0) horizontal shmup with weapon upgrades, shields, destructible asteroids, Void Dreadnought boss
- [Turbo Drift](../../games/turbo_drift/spec.json): 4-circuit UNROM 512 (Mapper 30) top-down racer with 2P / CPU AI, Sprite 0 split HUD, 16-angle drift, boosts/oil, cutscenes
- [Iron Fist Dojo](../../games/iron_fist_dojo/spec.json): 3-arena MMC3 (Mapper 4) 1v1 fighting game with 2P / CPU AI, frame data, fireballs, live 1 KB CHR swaps, APU DMC SFX, battery SRAM
- [Neon Horizon](../../games/neon_horizon/spec.json): 3-highway MMC3 (Mapper 4) pseudo-3D racer with 12-band scanline IRQ curves, 3 depth-scaled car tiers, APU DMC SFX, battery SRAM
- [Gridiron Blitz](../../games/gridiron_blitz/spec.json): 3-field MMC3 (Mapper 4) 5v5 football game with Sprite 0 split HUD, play-calling, 2.5D ball arc + shadow, OAM rotation, 2P / CPU AI, APU DMC SFX, battery SRAM
- [Hoop Dynasty](../../games/hoop_dynasty/spec.json): 3-court MMC3 (Mapper 4) 3v3 basketball game with Sprite 0 split HUD, golden hardwood courts, shot meter, 2pt/3pt/dunk arc + Bank 15 flash, 2P / CPU AI, APU DMC SFX, battery SRAM

- [Moonbound](../../games/moonbound/spec.json): 3-stage MMC3 platformer with an air jump, healing pickups, stage themes, a phased boss and multiple endings.

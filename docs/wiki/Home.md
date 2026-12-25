# makeNES Wiki

Welcome to the **makeNES** documentation wiki!

**makeNES** (Rust crate & CLI: `nes-forge`) is an agent-native, deterministic Nintendo Entertainment System compiler and verification environment. An external AI agent (or human) authors a `GameSpec` JSON, custom assets, and levels — or drafts a starting point with the deterministic keyword/rule starter planner (`plan`) — and **makeNES** compiles a bootable ROM, checks CRT safety, lints reachability, and verifies it inside headless **Mesen 2**.

## Quick Links

- **[Getting Started](Getting-Started.md)** — install dependencies and build your first NES ROM in under a minute
- **[CLI Reference](CLI-Reference.md)** — every `nes-forge` subcommand (`plan`, `build`, `validate`, `preview`, `flash`, `art`, `mcp`)
- **[GameSpec Reference](GameSpec-Reference.md)** — JSON schema, genres, themes, per-level palettes, and metatile bank overrides
- **[Level Format](Level-Format.md)** — ASCII `.txt` and `.json` formats for `platformer`, `top-down`, and `shmup`
- **[Pixel-Art Pipeline](Pixel-Art-Pipeline.md)** — OKLab quantization, `nes-forge art`, and AI-to-NES sprite workflows
- **[Engine Architecture](Engine-Architecture.md)** — 6502 memory maps, NROM vs UNROM 512 banking, audio, and camera streaming
- **[Hardware & Flash Carts](Hardware-and-Flash-Carts.md)** — EverDrive, INLRetro, NESMaker, PowerPak, and CRT safety rules
- **[MCP Server](MCP-Server.md)** — integrate makeNES with AI coding agents over JSON-RPC 2.0 stdio
- **[AI Agents](AI-Agents.md)** — one-click setup for Claude, Codex, Grok, and Gemini plus 6 reusable skills (`nes-pixel-art`, `nes-music`, `nes-level-design`, `nes-6502-physics`, `nes-game-qa`, `nes-storytelling`)

## Showcase Games

- **Starlight Paws** (`games/starlight_paws/`) — 5-level, 5-biome UNROM 512 (Mapper 30) platformer with `?` blocks, checkpoints, moving platforms, Star Tyrant boss, custom music, and replay test
- **Crypt of Embers** (`games/crypt_of_embers/`) — 3-dungeon 2×2 UNROM 512 (Mapper 30) top-down adventure with sword slash, NPC dialog, chests, wisps, Ember Lord boss, custom music, and replay test
- **Solar Drift** (`games/solar_drift/`) — 3-stage NROM-256 (Mapper 0) horizontal space shoot-'em-up with weapon upgrades, shields, destructible asteroids, Void Dreadnought boss, custom music, and replay test

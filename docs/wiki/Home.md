# makeNES Wiki

makeNES (Rust crate and CLI: `nes-forge`) compiles a `GameSpec` JSON, optional pixel art, levels, and music into a deterministic NES ROM. You can also draft a starter spec with the keyword/rule planner (`plan`). Output is checked for CRT safety, level reachability, audio writes, and runtime behavior inside headless Mesen 2.

## Pages

- [Getting Started](Getting-Started.md): install dependencies and build your first NES ROM
- [CLI Reference](CLI-Reference.md): subcommands (`plan`, `build`, `validate`, `preview`, `flash`, `art`, `mcp`)
- [GameSpec Reference](GameSpec-Reference.md): JSON schema, genres, themes, story fields, and music
- [Level Format](Level-Format.md): ASCII `.txt` and `.json` formats for `platformer`, `top-down`, and `shmup`
- [Pixel-Art Pipeline](Pixel-Art-Pipeline.md): OKLab quantization, `nes-forge art`, and sprite normalization
- [Engine Architecture](Engine-Architecture.md): 6502 memory maps, NROM vs UNROM 512 banking, audio, and streaming
- [Hardware and Flash Carts](Hardware-and-Flash-Carts.md): EverDrive, INLRetro, NESMaker, PowerPak, and CRT rules
- [MCP Server](MCP-Server.md): JSON-RPC 2.0 stdio server for coding agents
- [AI Agents](AI-Agents.md): setup for Claude, Codex, Grok, Gemini, plugin manifest, and 7 skills
- [Genre and Story Roadmap](Genre-and-Story-Roadmap.md): gaps and plans for football, basketball, racing, 1v1 fighting, and multi-beat stories

## Example Games

- Starlight Paws (`games/starlight_paws/`): 5-level, 5-biome UNROM 512 (Mapper 30) platformer with `?` blocks, checkpoints, moving platforms, Star Tyrant boss, custom music, and replay test
- Crypt of Embers (`games/crypt_of_embers/`): 3-dungeon 2x2 UNROM 512 (Mapper 30) top-down adventure with sword slash, NPC dialog, chests, wisps, Ember Lord boss, custom music, and replay test
- Solar Drift (`games/solar_drift/`): 3-stage NROM-256 (Mapper 0) horizontal shmup with weapon upgrades, shields, destructible asteroids, Void Dreadnought boss, custom music, and replay test

# Genre and Story Roadmap

makeNES compiles `platformer`, `top-down`, `shmup`, `racing`, `fighting`, `pseudo3d`, `football`, and `basketball` games across NROM-256 (Mapper 0), UxROM (Mapper 2), UNROM 512 (Mapper 30), and MMC3 (Mapper 4 / TxROM). For the full technical breakdown of classic NES football, basketball, racing, 1v1 fighting, and storytelling, read [GENRE_AND_STORY_ANALYSIS.md](../GENRE_AND_STORY_ANALYSIS.md).

The three stages below describe the original genre expansion. Later compiler, mechanics, mapper and verification work is recorded in the [P0–P7 roadmap](../ROADMAP.md).

## Completed Stages

### Stage A (NROM-256 / UNROM 512 / MMC3)
- Expanded storytelling (`src/story.rs`, `asm/story_runtime.inc`): `?` and `,` font glyphs (43 glyphs total), word-wrapped multi-page `26x3` dialog box (`$FE` newline, `$FD` page break), `NPC_TEXT_LO/HI` pointer table, 64-bit `story_flags[8]`, `ST_CUTSCENE` between-level intermissions, and conditional multi-endings (`endings[]`).
- Shared 6502 primitives (`asm/stage_a_common.inc`): simultaneous 2P controller polling (`JOY1`/`JOY2`), Sprite 0 hit split HUD, variable metasprite renderer (`draw_metasprite`) + OAM rotation, and 16-angle `COS_16`/`SIN_16` signed LUTs.
- Top-down racing (`genre = "racing"`, `asm/racing.s`): simultaneous 2P / CPU waypoint AI, Sprite 0 split HUD, 16-angle steering/drift, 6 surface types (road, grass, wall, boost, oil, finish/curb), ordered waypoints, and 3-lap races.
- Compact 1v1 fighting (`genre = "fighting"`, `asm/fighting.s`): simultaneous 2P + CPU ladder AI, 16x32 variable metasprites, ROM frame-data tables, separate pushbox/hurtbox/hitbox AABBs, 8-frame input buffer (quarter-circle fireball), hitstop + sparks, nametable life bars + 99s BCD timer, and best-of-3 round loop.

### Stage B (MMC3 / Mapper 4)
- MMC3 hardware runtime (`asm/mmc3_runtime.inc`, `src/chr.rs::build_mmc3_chr_rom`, `src/build.rs`): 64 KB PRG + 16 KB CHR-ROM, `$8000/$8001` 8 KB PRG and 1 KB/2 KB CHR bank switching, `$C000-$E001` scanline IRQs, checksummed battery-backed PRG-RAM (`$6000-$7FFF`), and APU DMC (`$4010-$4013`) 1-bit DPCM samples at `$FC00`.
- Pseudo-3D highway racing (`genre = "pseudo3d"`, `asm/pseudo3d.s`): 12-band MMC3 scanline IRQ road bending, NMI grass/rumble palette cycling, 3 depth-scaled car sprite tiers from CHR Bank 1 (8x8 far, 16x16 mid, 32x16 near), DMC audio SFX, and battery PRG-RAM high-score persistence.

### Stage C (Sports Engines on MMC3 / NROM / UNROM 512)
- Football (`genre = "football"`, `asm/football.s`): 2-screen NT0/NT1 scrolling gridiron, 5v5 actors with staggered Y lanes and OAM rotation, Sprite 0 split HUD, `PH_PLAYCALL`/`PH_LIVE`/`PH_WHISTLE`/`PH_TD` loop, 2.5D ball Z-arc + shadow, simultaneous 2P / CPU AI, APU DMC whistle/crowd SFX, Bank 15 touchdown flash, and battery PRG-RAM season saves (`games/gridiron_blitz/`).
- Basketball (`genre = "basketball"`, `asm/basketball.s`): 2-screen NT0/NT1 oblique 3v3 court, dribble bounce, teammate passing, shot meter charge/release, 2pt/3pt/dunk arc + Bank 15 celebration flash, 24s shot clock, simultaneous 2P / CPU AI, APU DMC SFX, and battery PRG-RAM tournament saves (`games/hoop_dynasty/`).

## Related Skills

- [`skills/nes-storytelling/SKILL.md`](../../skills/nes-storytelling/SKILL.md) and `scripts/story_check.py`
- [`skills/nes-arcade-genres/SKILL.md`](../../skills/nes-arcade-genres/SKILL.md)


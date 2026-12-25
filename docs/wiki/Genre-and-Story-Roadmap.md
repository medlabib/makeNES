# Genre and Story Roadmap

makeNES currently compiles `platformer`, `top-down`, and `shmup` games on NROM-256 (Mapper 0) and UNROM 512 (Mapper 30). For the full technical breakdown of classic NES football, basketball, racing, 1v1 fighting, and storytelling, read [GENRE_AND_STORY_ANALYSIS.md](../GENRE_AND_STORY_ANALYSIS.md).

## Summary of Gaps

| Area | Classics Analyzed | Main Missing Pieces in makeNES |
|---|---|---|
| Football | *Tecmo Bowl*, *Tecmo Super Bowl*, *10-Yard Fight* | Simultaneous 2P (`JOY1`/`JOY2`), 10-14 actors with OAM rotation, 2.5D ball Z-arc + shadow, Sprite 0 HUD, play-calling loop, battery PRG-RAM |
| Basketball | *Double Dribble*, *Arch Rivals*, *Tecmo NBA* | Oblique 2.5D projection, ball ownership/passing, shot meter and rim bounce, teammate switching, CHR dunk cutscenes, APU DMC SFX |
| Racing | *Rad Racer*, *R.C. Pro-Am*, *Micro Machines* | MMC3 scanline IRQs for pseudo-3D roads, NMI palette cycling, scaled car sprite tiers, 4-way scrolling, `COS_16`/`SIN_16` LUTs, surface friction, waypoints |
| 1v1 Fighting | *Joy Mech Fight*, *TMNT: Tournament Fighters*, *Yie Ar Kung-Fu* | MMC3 CHR bank swaps, variable metasprite renderer, frame-data tables, pushbox/hurtbox/hitbox AABBs, 8-16 frame input buffer, best-of-3 round loop |
| Storytelling | *Ninja Gaiden*, *Dragon Quest*, *Final Fantasy*, *Zelda*, *Metroid*, *Castlevania*, *Mega Man* | Multi-page wrapped dialog box (26x3), `NPC_TEXT_LO/HI` pointer table, 64-bit `story_flags`, `ST_CUTSCENE` intermissions, `?` and `,` font glyphs, multi-endings |

## Planned Stages

- Stage A (UNROM 512): simultaneous 2P input, Sprite 0 split HUD, variable metasprite table renderer + OAM rotation, multi-page dialogue + event flags + `ST_CUTSCENE`, top-down racing, and compact 16x32 1v1 fighting prototype.
- Stage B (MMC3 / Mapper 4): scanline IRQs (`$C000-$E001`), pseudo-3D road raster bending, 1 KB/2 KB CHR-ROM bank swaps, battery PRG-RAM (`$6000-$7FFF`), and APU DMC audio channel (`$4010-$4013`).

## Related Skills

- [`skills/nes-storytelling/SKILL.md`](../../skills/nes-storytelling/SKILL.md) and `scripts/story_check.py`
- [`skills/nes-arcade-genres/SKILL.md`](../../skills/nes-arcade-genres/SKILL.md)

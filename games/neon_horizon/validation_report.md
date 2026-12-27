# makeNES Validation Report

Result: **PASS**

| Check | Status | Detail |
|-------|--------|--------|
| ines_header | PASS | iNES MMC3 (Mapper 4), 64K PRG, 16K CHR-ROM, battery=true, mirroring=1 |
| rom_sha256 | PASS | 6c4b673266798ff00ce9a32368156e96c2c27329221bcc4da0161136219b1c6f |
| mirroring | PASS | ROM mirroring=1 matches spec (vertical) |
| vectors | PASS | NMI=$C0D9 RESET=$C000 IRQ=$C165 |
| crt_palette | PASS | all 32 palette bytes are CRT-safe (no $0D, <= $3F) |
| crt_contrast | PASS | player and enemy palettes have strong outline contrast |
| crt_overscan | PASS | HUD sprites within title-safe area (y=11, x=16..=218) |
| tile_budget | PASS | 160/256 BG tiles used |
| emu_boot | PASS | frames=180 hit_main_loop=true frame_cnt=Some(176) |
| emu_start | PASS | state after Start = Some(1) (expected 1 = ST_PLAY) |
| emu_move_right | PASS | x: Some(112) -> Some(184), cam: Some(0) -> Some(0) |
| emu_road_advance | PASS | road_dist=Some(20) |
| emu_mmc3_irq | PASS | irq_hits=Some(255) |
| emu_dmc_audio | PASS | dmc_writes=Some(8) |
| emu_logic_cycles | PASS | peak 6213 CPU cycles, NTSC ceiling 29780 |
| emu_nmi_cycles | PASS | peak 1223 CPU cycles, NTSC ceiling 2273 |
| emu_lag_frames | PASS | 0 lag frames |
| emu_audio | PASS | apu_writes=364 |
| emu_sprite_limit | PASS | max sprites on any scanline = 8 |
| emu_oam_budget | PASS | peak visible OAM sprites=Some(20), budget=64 |
| emu_palette_ram | PASS | all palette RAM entries valid |
| emu_screen_rendered | PASS | sampled 5 distinct colors on frame 10 |
| emu_visual_response | PASS | title->start=true start->play=true play->end=true |
| level_lint | PASS | all levels pass reachability and placement checks |
| story_lint | PASS | story graph has no unreachable or duplicate beats |
| emu_replay | PASS | frames=560 score=Some(29) level=Some(0) state=Some(1) lag=Some(0) max_spr=8 OAM=Some(24) logic=Some(6783) NMI=Some(1223) apu=1136 unique_frames=20 colors=9 assertions=0 |

### Replay runtime evidence

Observed 560 / 560 frames, 557 PPU samples, 556 sprite samples, 544 rendered play frames (stage mask `0x0001`).

| Metric | Peak / total | Replay frame |
|---|---:|---:|
| Logic CPU cycles (542 samples) | Some(6783) | Some(532) |
| NMI CPU cycles (556 samples) | Some(1223) | Some(53) |
| Scanline sprites | 8 | Some(53) |
| Visible OAM entries | Some(24) | Some(312) |
| Cumulative lag NMIs | Some(0) | None (first) |

Screenshot: `games/neon_horizon/screenshot.png`

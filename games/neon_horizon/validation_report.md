# NES Forge Validation Report

Result: **PASS**

| Check | Status | Detail |
|-------|--------|--------|
| ines_header | PASS | iNES MMC3 (Mapper 4), 64K PRG, 16K CHR-ROM, battery=true, mirroring=1 |
| rom_sha256 | PASS | 59f792a89680ac9e491b1aa056e7560180b1eddf36c16d94accee678470126d1 |
| mirroring | PASS | ROM mirroring=1 matches spec (vertical) |
| vectors | PASS | NMI=$C0C8 RESET=$C000 IRQ=$C154 |
| crt_palette | PASS | all 32 palette bytes are CRT-safe (no $0D, <= $3F) |
| crt_contrast | PASS | player and enemy palettes have strong outline contrast |
| crt_overscan | PASS | HUD sprites within title-safe area (y=11, x=16..=218) |
| tile_budget | PASS | 100/256 BG tiles used |
| emu_boot | PASS | frames=180 hit_main_loop=true frame_cnt=Some(177) |
| emu_start | PASS | state after Start = Some(1) (expected 1 = ST_PLAY) |
| emu_move_right | PASS | x: Some(112) -> Some(184), cam: Some(0) -> Some(0) |
| emu_road_advance | PASS | road_dist=Some(27) |
| emu_mmc3_irq | PASS | irq_hits=Some(255) |
| emu_dmc_audio | PASS | dmc_writes=Some(6) |
| emu_lag_frames | PASS | 0 lag frames |
| emu_audio | PASS | apu_writes=364 |
| emu_sprite_limit | PASS | max sprites on any scanline = 8 |
| emu_palette_ram | PASS | all palette RAM entries valid |
| emu_screen_rendered | PASS | sampled 4 distinct colors on frame 10 |
| emu_visual_response | PASS | title->start=true start->play=true play->end=true |
| emu_replay | PASS | frames=240 score=Some(9) level=Some(0) state=Some(1) lag=Some(0) max_spr=8 apu=475 |

Screenshot: `games/neon_horizon/screenshot.png`

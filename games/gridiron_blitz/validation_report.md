# NES Forge Validation Report

Result: **PASS**

| Check | Status | Detail |
|-------|--------|--------|
| ines_header | PASS | iNES MMC3 (Mapper 4), 64K PRG, 16K CHR-ROM, battery=true, mirroring=1 |
| rom_sha256 | PASS | df44ca8f0a440fff945dafcb1b7183a4e45bf60dc92ad177e233265827498ec1 |
| mirroring | PASS | ROM mirroring=1 matches spec (vertical) |
| vectors | PASS | NMI=$C0CA RESET=$C000 IRQ=$C10A |
| crt_palette | PASS | all 32 palette bytes are CRT-safe (no $0D, <= $3F) |
| crt_contrast | PASS | player and enemy palettes have strong outline contrast |
| crt_overscan | PASS | HUD sprites within title-safe area (y=11, x=16..=218) |
| tile_budget | PASS | 80/256 BG tiles used |
| emu_boot | PASS | frames=180 hit_main_loop=true frame_cnt=Some(171) |
| emu_start | PASS | state after Start = Some(1) (expected 1 = ST_PLAY) |
| emu_move_right | PASS | x: Some(120) -> Some(175), cam: Some(24) -> Some(79) |
| emu_ball_flight | PASS | ball_max_z=Some(40) |
| emu_2p_input | PASS | joy2_seen=Some(129) |
| emu_dmc_audio | PASS | dmc_writes=Some(6) |
| emu_lag_frames | PASS | 0 lag frames |
| emu_audio | PASS | apu_writes=294 |
| emu_sprite_limit | PASS | max sprites on any scanline = 7 |
| emu_palette_ram | PASS | all palette RAM entries valid |
| emu_screen_rendered | PASS | sampled 2 distinct colors on frame 10 |
| emu_visual_response | PASS | title->start=true start->play=true play->end=true |
| emu_replay | PASS | frames=540 score=Some(0) level=Some(0) state=Some(1) lag=Some(0) max_spr=7 apu=918 unique_frames=18 colors=10 |

Screenshot: `games/gridiron_blitz/screenshot.png`

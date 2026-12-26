# NES Forge Validation Report

Result: **PASS**

| Check | Status | Detail |
|-------|--------|--------|
| ines_header | PASS | NES 2.0 UNROM 512, 64K PRG, CHR-RAM (9), mapper 30, mirroring=1 |
| rom_sha256 | PASS | 89d6ab5331877e1b5c1e3f653e2ffe6be22b112302197835011198063d3365a3 |
| mirroring | PASS | ROM mirroring=1 matches spec (vertical) |
| vectors | PASS | NMI=$C0F6 RESET=$C000 IRQ=$C136 |
| crt_palette | PASS | all 32 palette bytes are CRT-safe (no $0D, <= $3F) |
| crt_contrast | PASS | player and enemy palettes have strong outline contrast |
| crt_overscan | PASS | HUD sprites within title-safe area (y=11, x=16..=218) |
| tile_budget | PASS | 103/256 BG tiles used |
| emu_boot | PASS | frames=180 hit_main_loop=true frame_cnt=Some(170) |
| emu_start | PASS | state after Start = Some(1) (expected 1 = ST_PLAY) |
| emu_move_right | PASS | x: Some(64) -> Some(185), cam: Some(0) -> Some(0) |
| emu_steer | PASS | y: Some(192) -> Some(132) |
| emu_2p_input | PASS | joy2_seen=Some(129) |
| emu_lag_frames | PASS | 0 lag frames |
| emu_audio | PASS | apu_writes=311 |
| emu_sprite_limit | PASS | max sprites on any scanline = 4 |
| emu_palette_ram | PASS | all palette RAM entries valid |
| emu_screen_rendered | PASS | sampled 4 distinct colors on frame 10 |
| emu_visual_response | PASS | title->start=true start->play=true play->end=true |
| level_lint | PASS | all levels pass reachability and placement checks |
| story_lint | PASS | story graph has no unreachable or duplicate beats |
| emu_replay | PASS | frames=480 score=Some(0) level=Some(0) state=Some(1) lag=Some(0) max_spr=2 apu=1093 unique_frames=17 colors=10 |

Screenshot: `games/turbo_drift/screenshot.png`

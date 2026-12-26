# NES Forge Validation Report

Result: **PASS**

| Check | Status | Detail |
|-------|--------|--------|
| ines_header | PASS | iNES NROM-256, 32K PRG, 8K CHR, mapper 0, mirroring=1 |
| rom_sha256 | PASS | c4320d9d8ee6958124f94f6cefc3f45b23389e0dc32bd86be744b48f470bbd38 |
| mirroring | PASS | ROM mirroring=1 matches spec (vertical) |
| vectors | PASS | NMI=$80F9 RESET=$8000 IRQ=$8170 |
| crt_palette | PASS | all 32 palette bytes are CRT-safe (no $0D, <= $3F) |
| crt_contrast | PASS | player and enemy palettes have strong outline contrast |
| crt_overscan | PASS | HUD sprites within title-safe area (y=11, x=16..=218) |
| tile_budget | PASS | 103/256 BG tiles used |
| emu_boot | PASS | frames=180 hit_main_loop=true frame_cnt=Some(169) |
| emu_start | PASS | state after Start = Some(1) (expected 1 = ST_PLAY) |
| emu_move_right | PASS | x: Some(32) -> Some(111), cam: Some(6) -> Some(69) |
| emu_scroll | PASS | cam: Some(6) -> Some(69) |
| emu_fire | PASS | shots_fired=Some(10) |
| emu_lag_frames | PASS | 0 lag frames |
| emu_audio | PASS | apu_writes=396 |
| emu_sprite_limit | PASS | max sprites on any scanline = 8 |
| emu_palette_ram | PASS | all palette RAM entries valid |
| emu_screen_rendered | PASS | sampled 7 distinct colors on frame 10 |
| emu_visual_response | PASS | title->start=true start->play=true play->end=true |
| level_lint | PASS | all levels pass reachability and placement checks |
| story_lint | PASS | story graph has no unreachable or duplicate beats |
| emu_replay | PASS | frames=480 score=Some(100) level=Some(0) state=Some(1) lag=Some(0) max_spr=8 apu=1078 unique_frames=17 colors=12 |

Screenshot: `games/solar_drift/screenshot.png`

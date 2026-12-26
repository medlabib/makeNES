# NES Forge Validation Report

Result: **PASS**

| Check | Status | Detail |
|-------|--------|--------|
| ines_header | PASS | NES 2.0 UNROM 512, 64K PRG, CHR-RAM (9), mapper 30, mirroring=0 |
| rom_sha256 | PASS | 7ee6fd1809f53c90c047826d782c260ca40e11e2e5e8eb3e3c9794a0f9e9e6fe |
| mirroring | PASS | ROM mirroring=0 matches spec (horizontal) |
| vectors | PASS | NMI=$C150 RESET=$C000 IRQ=$C1BB |
| crt_palette | PASS | all 32 palette bytes are CRT-safe (no $0D, <= $3F) |
| crt_contrast | PASS | player and enemy palettes have strong outline contrast |
| crt_overscan | PASS | HUD sprites within title-safe area (y=11, x=16..=218) |
| tile_budget | PASS | 128/256 BG tiles used |
| emu_boot | PASS | frames=180 hit_main_loop=true frame_cnt=Some(165) |
| emu_start | PASS | state after Start = Some(1) (expected 1 = ST_PLAY) |
| emu_move_right | PASS | x: Some(48) -> Some(87), cam: Some(0) -> Some(0) |
| emu_move_down | PASS | y: Some(112) -> Some(157) |
| emu_move_left | PASS | x: Some(87) -> Some(48) |
| emu_move_up | PASS | y: Some(157) -> Some(109) |
| emu_interact | PASS | interact_cnt=Some(1) |
| emu_lag_frames | PASS | 0 lag frames |
| emu_audio | PASS | apu_writes=289 |
| emu_sprite_limit | PASS | max sprites on any scanline = 6 |
| emu_palette_ram | PASS | all palette RAM entries valid |
| emu_screen_rendered | PASS | sampled 5 distinct colors on frame 10 |
| emu_visual_response | PASS | title->start=true start->play=true play->end=true |
| level_lint | PASS | all levels pass reachability and placement checks |
| story_lint | PASS | story graph has no unreachable or duplicate beats |
| emu_replay | PASS | frames=450 score=Some(20) level=Some(0) state=Some(1) lag=Some(0) max_spr=6 apu=759 unique_frames=14 colors=9 |

Screenshot: `games/crypt_of_embers/screenshot.png`

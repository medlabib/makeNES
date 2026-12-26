# NES Forge Validation Report

Result: **PASS**

| Check | Status | Detail |
|-------|--------|--------|
| ines_header | PASS | NES 2.0 UNROM 512, 64K PRG, CHR-RAM (9), mapper 30, mirroring=1 |
| rom_sha256 | PASS | 62335a1259d036464e329e8e431627a1dbac2176f503cb663ca8405d719725ef |
| mirroring | PASS | ROM mirroring=1 matches spec (vertical) |
| vectors | PASS | NMI=$C12E RESET=$C000 IRQ=$C1A5 |
| crt_palette | PASS | all 32 palette bytes are CRT-safe (no $0D, <= $3F) |
| crt_contrast | PASS | player and enemy palettes have strong outline contrast |
| crt_overscan | PASS | HUD sprites within title-safe area (y=11, x=16..=218) |
| tile_budget | PASS | 126/256 BG tiles used |
| emu_boot | PASS | frames=180 hit_main_loop=true frame_cnt=Some(166) |
| emu_start | PASS | state after Start = Some(1) (expected 1 = ST_PLAY) |
| emu_move_right | PASS | x: Some(32) -> Some(117), cam: Some(0) -> Some(5) |
| emu_jump | PASS | y0=Some(176) min_y_jump=Some(115) |
| emu_move_left | PASS | x: Some(117) -> Some(83) |
| emu_lag_frames | PASS | 0 lag frames |
| emu_audio | PASS | apu_writes=302 |
| emu_sprite_limit | PASS | max sprites on any scanline = 6 |
| emu_palette_ram | PASS | all palette RAM entries valid |
| emu_screen_rendered | PASS | sampled 9 distinct colors on frame 10 |
| emu_visual_response | PASS | title->start=true start->play=true play->end=true |
| level_lint | PASS | all levels pass reachability and placement checks |
| story_lint | PASS | story graph has no unreachable or duplicate beats |
| emu_replay | PASS | frames=480 score=Some(10) level=Some(0) state=Some(2) lag=Some(0) max_spr=6 apu=654 unique_frames=14 colors=13 |

Screenshot: `games/starlight_paws/screenshot.png`

# NES Forge Validation Report

Result: **PASS**

| Check | Status | Detail |
|-------|--------|--------|
| ines_header | PASS | iNES MMC3 (Mapper 4), 64K PRG, 16K CHR-ROM, battery=true, mirroring=1 |
| rom_sha256 | PASS | 92a867bebb61cd0afd3cded6e933b8faaece0fc84a3152d35042b402c55a6c08 |
| mirroring | PASS | ROM mirroring=1 matches spec (vertical) |
| vectors | PASS | NMI=$C0D9 RESET=$C000 IRQ=$C119 |
| crt_palette | PASS | all 32 palette bytes are CRT-safe (no $0D, <= $3F) |
| crt_contrast | PASS | player and enemy palettes have strong outline contrast |
| crt_overscan | PASS | HUD sprites within title-safe area (y=11, x=16..=218) |
| tile_budget | PASS | 124/256 BG tiles used |
| emu_boot | PASS | frames=180 hit_main_loop=true frame_cnt=Some(175) |
| emu_start | PASS | state after Start = Some(1) (expected 1 = ST_PLAY) |
| emu_move_right | PASS | x: Some(64) -> Some(104), cam: Some(0) -> Some(0) |
| emu_jump | PASS | y0=Some(176) min_y_jump=Some(134) |
| emu_attack | PASS | fight_hits=Some(2) |
| emu_2p_input | PASS | joy2_seen=Some(129) |
| emu_lag_frames | PASS | 0 lag frames |
| emu_audio | PASS | apu_writes=320 |
| emu_sprite_limit | PASS | max sprites on any scanline = 6 |
| emu_palette_ram | PASS | all palette RAM entries valid |
| emu_screen_rendered | PASS | sampled 5 distinct colors on frame 10 |
| emu_visual_response | PASS | title->start=true start->play=true play->end=true |
| level_lint | PASS | all levels pass reachability and placement checks |
| story_lint | PASS | story graph has no unreachable or duplicate beats |
| emu_replay | PASS | frames=450 score=Some(0) level=Some(0) state=Some(1) lag=Some(0) max_spr=7 apu=701 unique_frames=15 colors=8 |

Screenshot: `games/iron_fist_dojo/screenshot.png`

# makeNES Validation Report

Result: **PASS**

| Check | Status | Detail |
|-------|--------|--------|
| ines_header | PASS | iNES MMC3 (Mapper 4), 64K PRG, 16K CHR-ROM, battery=true, mirroring=0 |
| rom_sha256 | PASS | feecce6c3d06f03e016fdf878ac422a53785b0420db1eeee0b5f46efd03cff10 |
| mirroring | PASS | ROM mirroring=0 matches spec (horizontal) |
| vectors | PASS | NMI=$C132 RESET=$C000 IRQ=$C19D |
| crt_palette | PASS | all 32 palette bytes are CRT-safe (no $0D, <= $3F) |
| crt_contrast | PASS | player and enemy palettes have strong outline contrast |
| crt_overscan | PASS | HUD sprites within title-safe area (y=11, x=16..=218) |
| tile_budget | PASS | 180/256 BG tiles used |
| emu_boot | PASS | frames=180 hit_main_loop=true frame_cnt=Some(168) |
| emu_start | PASS | state after Start = Some(1) (expected 1 = ST_PLAY) |
| emu_move_right | PASS | x: Some(48) -> Some(87), cam: Some(0) -> Some(0) |
| emu_move_down | PASS | y: Some(112) -> Some(130) |
| emu_move_left | PASS | x: Some(87) -> Some(48) |
| emu_move_up | PASS | y: Some(130) -> Some(109) |
| emu_interact | PASS | interact_cnt=Some(1) |
| emu_logic_cycles | PASS | peak 6454 CPU cycles, NTSC ceiling 29780 |
| emu_nmi_cycles | PASS | peak 1680 CPU cycles, NTSC ceiling 2273 |
| emu_lag_frames | PASS | 0 lag frames |
| emu_audio | PASS | apu_writes=277 |
| emu_sprite_limit | PASS | max sprites on any scanline = 6 |
| emu_oam_budget | PASS | peak visible OAM sprites=Some(23), budget=64 |
| emu_palette_ram | PASS | all palette RAM entries valid |
| emu_screen_rendered | PASS | sampled 7 distinct colors on frame 10 |
| emu_visual_response | PASS | title->start=true start->play=true play->end=true |
| level_lint | PASS | all levels pass reachability and placement checks |
| story_lint | PASS | story graph has no unreachable or duplicate beats |

Screenshot: `games/metro_heat/screenshot.png`

# NES Forge Validation Report

Result: **PASS**

| Check | Status | Detail |
|-------|--------|--------|
| ines_header | PASS | NES 2.0 UNROM 512, 64K PRG, CHR-RAM (9), mapper 30, mirroring=1 |
| mirroring | PASS | ROM mirroring=1 matches spec (vertical) |
| vectors | PASS | NMI=$C0A5 RESET=$C000 IRQ=$C0D7 |
| crt_palette | PASS | all 32 palette bytes are CRT-safe (no $0D, <= $3F) |
| crt_contrast | PASS | player and enemy palettes have strong outline contrast |
| crt_overscan | PASS | HUD sprites within title-safe area (y=11, x=16..=218) |
| tile_budget | PASS | 74/256 BG tiles used |
| emu_boot | PASS | frames=180 hit_main_loop=true frame_cnt=Some(168) |
| emu_start | PASS | state after Start = Some(1) (expected 1 = ST_PLAY) |
| emu_move_right | PASS | x: Some(32) -> Some(122), cam: Some(0) -> Some(10) |
| emu_jump | PASS | y0=Some(176) min_y_jump=Some(115) |
| emu_move_left | PASS | x: Some(122) -> Some(84) |
| emu_lag_frames | PASS | 0 lag frames |
| emu_sprite_limit | PASS | max sprites on any scanline = 6 |
| emu_palette_ram | PASS | all palette RAM entries valid |

Screenshot: `/home/antigravity/medlabib/makeNES/games/starlight_paws/screenshot.png`

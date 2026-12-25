# NES Forge Validation Report

Result: **PASS**

| Check | Status | Detail |
|-------|--------|--------|
| ines_header | PASS | iNES NROM-256, 32K PRG, 8K CHR, mapper 0, mirroring=1 |
| mirroring | PASS | ROM mirroring=1 matches spec (vertical) |
| vectors | PASS | NMI=$8073 RESET=$8000 IRQ=$80A5 |
| crt_palette | PASS | all 32 palette bytes are CRT-safe (no $0D, <= $3F) |
| crt_contrast | PASS | player and enemy palettes have strong outline contrast |
| crt_overscan | PASS | HUD sprites within title-safe area (y=11, x=16..=218) |
| tile_budget | PASS | 66/256 BG tiles used |
| emu_boot | PASS | frames=180 hit_main_loop=true frame_cnt=Some(172) |
| emu_start | PASS | state after Start = Some(1) (expected 1 = ST_PLAY) |
| emu_move_right | PASS | x: Some(32) -> Some(152), cam: Some(7) -> Some(74) |
| emu_scroll | PASS | cam: Some(7) -> Some(74) |
| emu_fire | PASS | shots_fired=Some(10) |
| emu_lag_frames | PASS | 0 lag frames |
| emu_sprite_limit | PASS | max sprites on any scanline = 8 |
| emu_palette_ram | PASS | all palette RAM entries valid |

Screenshot: `/home/antigravity/medlabib/makeNES/games/solar_drift/screenshot.png`

# makeNES Validation Report

Result: **PASS**

| Check | Status | Detail |
|-------|--------|--------|
| ines_header | PASS | iNES MMC3 (Mapper 4), 64K PRG, 16K CHR-ROM, battery=true, mirroring=1 |
| rom_sha256 | PASS | fc6aa0d88b644fc9c41545b2cd0ecf87849e11b32bdf5504475769ca6e8a87fe |
| mirroring | PASS | ROM mirroring=1 matches spec (vertical) |
| vectors | PASS | NMI=$C10D RESET=$C000 IRQ=$C184 |
| crt_palette | PASS | all 32 palette bytes are CRT-safe (no $0D, <= $3F) |
| crt_contrast | PASS | player and enemy palettes have strong outline contrast |
| crt_overscan | PASS | HUD sprites within title-safe area (y=11, x=16..=218) |
| tile_budget | PASS | 166/256 BG tiles used |
| emu_boot | PASS | frames=180 hit_main_loop=true frame_cnt=Some(168) |
| emu_start | PASS | state after Start = Some(1) (expected 1 = ST_PLAY) |
| emu_move_right | PASS | x: Some(32) -> Some(117), cam: Some(0) -> Some(5) |
| emu_jump | PASS | y0=Some(176) min_y_jump=Some(90) |
| emu_move_left | PASS | x: Some(117) -> Some(83) |
| emu_logic_cycles | PASS | peak 7784 CPU cycles, NTSC ceiling 29780 |
| emu_nmi_cycles | PASS | peak 1705 CPU cycles, NTSC ceiling 2273 |
| emu_lag_frames | PASS | 0 lag frames |
| emu_audio | PASS | apu_writes=326 |
| emu_sprite_limit | PASS | max sprites on any scanline = 6 |
| emu_oam_budget | PASS | peak visible OAM sprites=Some(19), budget=64 |
| emu_palette_ram | PASS | all palette RAM entries valid |
| emu_screen_rendered | PASS | sampled 10 distinct colors on frame 10 |
| emu_visual_response | PASS | title->start=true start->play=true play->end=true |
| level_lint | PASS | all levels pass reachability and placement checks |
| story_lint | PASS | story graph has no unreachable or duplicate beats |
| emu_replay | PASS | frames=240 score=Some(10) level=Some(0) state=Some(1) lag=Some(0) max_spr=8 OAM=Some(20) logic=Some(11616) NMI=Some(2158) apu=419 unique_frames=9 colors=17 assertions=3 |

### Replay runtime evidence

Observed 240 / 240 frames, 235 PPU samples, 228 sprite samples, 210 rendered play frames (stage mask `0x0001`).

| Metric | Peak / total | Replay frame |
|---|---:|---:|
| Logic CPU cycles (209 samples) | Some(11616) | Some(83) |
| NMI CPU cycles (228 samples) | Some(2158) | Some(84) |
| Scanline sprites | 8 | Some(135) |
| Visible OAM entries | Some(20) | Some(37) |
| Cumulative lag NMIs | Some(0) | None (first) |

Screenshot: `games/moonbound/screenshot.png`

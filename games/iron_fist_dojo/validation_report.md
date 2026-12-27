# makeNES Validation Report

Result: **PASS**

| Check | Status | Detail |
|-------|--------|--------|
| ines_header | PASS | iNES MMC3 (Mapper 4), 64K PRG, 16K CHR-ROM, battery=true, mirroring=1 |
| rom_sha256 | PASS | 093815d035cd624c8ace0b5d47ee1ed3c8bdf82cdd3b0e999a25817387cc43ea |
| mirroring | PASS | ROM mirroring=1 matches spec (vertical) |
| vectors | PASS | NMI=$C0E7 RESET=$C000 IRQ=$C127 |
| crt_palette | PASS | all 32 palette bytes are CRT-safe (no $0D, <= $3F) |
| crt_contrast | PASS | player and enemy palettes have strong outline contrast |
| crt_overscan | PASS | HUD sprites within title-safe area (y=11, x=16..=218) |
| tile_budget | PASS | 157/256 BG tiles used |
| emu_boot | PASS | frames=180 hit_main_loop=true frame_cnt=Some(175) |
| emu_start | PASS | state after Start = Some(1) (expected 1 = ST_PLAY) |
| emu_move_right | PASS | x: Some(64) -> Some(104), cam: Some(0) -> Some(0) |
| emu_jump | PASS | y0=Some(176) min_y_jump=Some(134) |
| emu_attack | PASS | fight_hits=Some(2) |
| emu_2p_input | PASS | joy2_seen=Some(129) |
| emu_logic_cycles | PASS | peak 5199 CPU cycles, NTSC ceiling 29780 |
| emu_nmi_cycles | PASS | peak 1624 CPU cycles, NTSC ceiling 2273 |
| emu_lag_frames | PASS | 0 lag frames |
| emu_audio | PASS | apu_writes=320 |
| emu_sprite_limit | PASS | max sprites on any scanline = 6 |
| emu_oam_budget | PASS | peak visible OAM sprites=Some(10), budget=64 |
| emu_palette_ram | PASS | all palette RAM entries valid |
| emu_screen_rendered | PASS | sampled 5 distinct colors on frame 10 |
| emu_visual_response | PASS | title->start=true start->play=true play->end=true |
| level_lint | PASS | all levels pass reachability and placement checks |
| story_lint | PASS | story graph has no unreachable or duplicate beats |
| emu_replay | PASS | frames=450 score=Some(0) level=Some(0) state=Some(1) lag=Some(0) max_spr=7 OAM=Some(10) logic=Some(5360) NMI=Some(1628) apu=701 unique_frames=15 colors=8 assertions=0 |

### Replay runtime evidence

Observed 450 / 450 frames, 447 PPU samples, 443 sprite samples, 371 rendered play frames (stage mask `0x0001`).

| Metric | Peak / total | Replay frame |
|---|---:|---:|
| Logic CPU cycles (367 samples) | Some(5360) | Some(208) |
| NMI CPU cycles (443 samples) | Some(1628) | Some(333) |
| Scanline sprites | 7 | Some(82) |
| Visible OAM entries | Some(10) | Some(85) |
| Cumulative lag NMIs | Some(0) | None (first) |

Screenshot: `games/iron_fist_dojo/screenshot.png`

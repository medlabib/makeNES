# makeNES Validation Report

Result: **PASS**

| Check | Status | Detail |
|-------|--------|--------|
| ines_header | PASS | iNES MMC3 (Mapper 4), 64K PRG, 16K CHR-ROM, battery=true, mirroring=1 |
| rom_sha256 | PASS | 1ea00b793e6b895ec81adb440123daa1a96ab9c1257a1575cebeff3224d7a337 |
| mirroring | PASS | ROM mirroring=1 matches spec (vertical) |
| vectors | PASS | NMI=$C0DB RESET=$C000 IRQ=$C11D |
| crt_palette | PASS | all 32 palette bytes are CRT-safe (no $0D, <= $3F) |
| crt_contrast | PASS | player and enemy palettes have strong outline contrast |
| crt_overscan | PASS | HUD sprites within title-safe area (y=11, x=16..=218) |
| tile_budget | PASS | 134/256 BG tiles used |
| emu_boot | PASS | frames=180 hit_main_loop=true frame_cnt=Some(171) |
| emu_start | PASS | state after Start = Some(1) (expected 1 = ST_PLAY) |
| emu_move_right | PASS | x: Some(120) -> Some(175), cam: Some(24) -> Some(79) |
| emu_ball_flight | PASS | ball_max_z=Some(40) |
| emu_2p_input | PASS | joy2_seen=Some(129) |
| emu_dmc_audio | PASS | dmc_writes=Some(4) |
| emu_logic_cycles | PASS | peak 8813 CPU cycles, NTSC ceiling 29780 |
| emu_nmi_cycles | PASS | peak 1133 CPU cycles, NTSC ceiling 2273 |
| emu_lag_frames | PASS | 0 lag frames |
| emu_audio | PASS | apu_writes=294 |
| emu_sprite_limit | PASS | max sprites on any scanline = 5 |
| emu_oam_budget | PASS | peak visible OAM sprites=Some(43), budget=64 |
| emu_palette_ram | PASS | all palette RAM entries valid |
| emu_screen_rendered | PASS | sampled 4 distinct colors on frame 10 |
| emu_visual_response | PASS | title->start=true start->play=true play->end=true |
| level_lint | PASS | all levels pass reachability and placement checks |
| story_lint | PASS | story graph has no unreachable or duplicate beats |
| emu_replay | PASS | frames=540 score=Some(0) level=Some(0) state=Some(1) lag=Some(0) max_spr=5 OAM=Some(42) logic=Some(9034) NMI=Some(1133) apu=920 unique_frames=13 colors=10 assertions=0 |

### Replay runtime evidence

Observed 540 / 540 frames, 537 PPU samples, 531 sprite samples, 519 rendered play frames (stage mask `0x0001`).

| Metric | Peak / total | Replay frame |
|---|---:|---:|
| Logic CPU cycles (517 samples) | Some(9034) | Some(162) |
| NMI CPU cycles (531 samples) | Some(1133) | Some(163) |
| Scanline sprites | 5 | Some(58) |
| Visible OAM entries | Some(42) | Some(23) |
| Cumulative lag NMIs | Some(0) | None (first) |

Screenshot: `games/gridiron_blitz/screenshot.png`

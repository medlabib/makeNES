# makeNES Validation Report

Result: **PASS**

| Check | Status | Detail |
|-------|--------|--------|
| ines_header | PASS | iNES MMC3 (Mapper 4), 64K PRG, 16K CHR-ROM, battery=true, mirroring=1 |
| rom_sha256 | PASS | beb54c40f593e0a1b65a3f0cda6d8935c79dbd00f0f824241492095405d5467e |
| mirroring | PASS | ROM mirroring=1 matches spec (vertical) |
| vectors | PASS | NMI=$C0DB RESET=$C000 IRQ=$C11D |
| crt_palette | PASS | all 32 palette bytes are CRT-safe (no $0D, <= $3F) |
| crt_contrast | PASS | player and enemy palettes have strong outline contrast |
| crt_overscan | PASS | HUD sprites within title-safe area (y=11, x=16..=218) |
| tile_budget | PASS | 143/256 BG tiles used |
| emu_boot | PASS | frames=180 hit_main_loop=true frame_cnt=Some(171) |
| emu_start | PASS | state after Start = Some(1) (expected 1 = ST_PLAY) |
| emu_move_right | PASS | x: Some(120) -> Some(240), cam: Some(8) -> Some(128) |
| emu_shot_arc | PASS | ball_max_z=Some(57) shot_meter_max=Some(19) |
| emu_2p_input | PASS | joy2_seen=Some(129) |
| emu_dmc_audio | PASS | dmc_writes=Some(4) |
| emu_logic_cycles | PASS | peak 6114 CPU cycles, NTSC ceiling 29780 |
| emu_nmi_cycles | PASS | peak 1136 CPU cycles, NTSC ceiling 2273 |
| emu_lag_frames | PASS | 0 lag frames |
| emu_audio | PASS | apu_writes=318 |
| emu_sprite_limit | PASS | max sprites on any scanline = 5 |
| emu_oam_budget | PASS | peak visible OAM sprites=Some(28), budget=64 |
| emu_palette_ram | PASS | all palette RAM entries valid |
| emu_screen_rendered | PASS | sampled 3 distinct colors on frame 10 |
| emu_visual_response | PASS | title->start=true start->play=true play->end=true |
| level_lint | PASS | all levels pass reachability and placement checks |
| story_lint | PASS | story graph has no unreachable or duplicate beats |
| emu_replay | PASS | frames=480 score=Some(2) level=Some(0) state=Some(1) lag=Some(0) max_spr=5 OAM=Some(27) logic=Some(6603) NMI=Some(1134) apu=892 unique_frames=17 colors=10 assertions=0 |

### Replay runtime evidence

Observed 480 / 480 frames, 477 PPU samples, 471 sprite samples, 459 rendered play frames (stage mask `0x0001`).

| Metric | Peak / total | Replay frame |
|---|---:|---:|
| Logic CPU cycles (457 samples) | Some(6603) | Some(83) |
| NMI CPU cycles (471 samples) | Some(1134) | Some(282) |
| Scanline sprites | 5 | Some(23) |
| Visible OAM entries | Some(27) | Some(23) |
| Cumulative lag NMIs | Some(0) | None (first) |

Screenshot: `games/hoop_dynasty/screenshot.png`

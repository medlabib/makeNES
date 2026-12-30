//! CHR-ROM / CHR-RAM builder: 2bpp encoding, genre metatiles, PNG overrides, deduplication, and palettes.
use crate::art;
use crate::palette::is_legal_color;
use crate::png_import::AssetOverrides;
use crate::spec::GameSpec;

pub struct ChrData {
    pub chr: [u8; 8192],
    pub mt_tl: [u8; art::MT_COUNT],
    pub mt_tr: [u8; art::MT_COUNT],
    pub mt_bl: [u8; art::MT_COUNT],
    pub mt_br: [u8; art::MT_COUNT],
    pub mt_col: [u8; art::MT_COUNT],
    pub mt_pal: [u8; art::MT_COUNT],
    pub palettes: [u8; 32],
    pub bg_tiles_used: usize,
    pub spr_tiles_used: usize,
    pub title_art_w: u8,
    pub title_art_h: u8,
    pub title_art_map: Vec<u8>,
    pub ending_art_w: u8,
    pub ending_art_h: u8,
    pub ending_art_map: Vec<u8>,
}

/// Encode an 8x8 grid of 2-bit color indices (0..=3) into 16 NES CHR bytes.
/// Bytes 0..8 = bitplane 0, bytes 8..16 = bitplane 1, bit 7 = leftmost pixel.
pub fn encode_tile(grid: [[u8; 8]; 8]) -> [u8; 16] {
    let mut out = [0u8; 16];
    for (r, row) in grid.iter().enumerate() {
        let mut p0 = 0u8;
        let mut p1 = 0u8;
        for (c, &px) in row.iter().enumerate() {
            let bit = 7 - c;
            if (px & 1) != 0 {
                p0 |= 1 << bit;
            }
            if (px & 2) != 0 {
                p1 |= 1 << bit;
            }
        }
        out[r] = p0;
        out[r + 8] = p1;
    }
    out
}

fn encode_font_glyph(rows: [u8; 7]) -> [u8; 16] {
    let mut out = [0u8; 16];
    for (r, &bits) in rows.iter().enumerate() {
        out[r] = (bits & 0x1F) << 1;
    }
    out
}

fn encode_8x8_art(art_str: &str) -> Result<[u8; 16], String> {
    let rows = art::parse_art(art_str, 8)?;
    let mut grid = [[0u8; 8]; 8];
    for r in 0..8 {
        for c in 0..8 {
            grid[r][c] = rows[r][c];
        }
    }
    Ok(encode_tile(grid))
}

fn split_16x16(art_str: &str) -> Result<[[u8; 16]; 4], String> {
    let px = art::parse_art(art_str, 16)?;
    let quads = [(0, 0), (8, 0), (0, 8), (8, 8)]; // TL, TR, BL, BR
    let mut out = [[0u8; 16]; 4];
    for (qi, &(ox, oy)) in quads.iter().enumerate() {
        let mut tile = [[0u8; 8]; 8];
        for r in 0..8 {
            for c in 0..8 {
                tile[r][c] = px[oy + r][ox + c];
            }
        }
        out[qi] = encode_tile(tile);
    }
    Ok(out)
}

fn write_tile(chr: &mut [u8; 8192], table: usize, idx: u8, bytes: &[u8; 16]) {
    let off = table * 4096 + (idx as usize) * 16;
    chr[off..off + 16].copy_from_slice(bytes);
}

fn read_tile(chr: &[u8; 8192], table: usize, idx: u8) -> &[u8] {
    let off = table * 4096 + (idx as usize) * 16;
    &chr[off..off + 16]
}

fn check_palette(pal: &[u8; 32]) -> Result<(), String> {
    for (i, &c) in pal.iter().enumerate() {
        if !is_legal_color(c) {
            return Err(format!("illegal NES palette color ${c:02X} at index {i}"));
        }
    }
    Ok(())
}

fn alloc_bg_tile(
    chr: &mut [u8; 8192],
    bg_used: &mut [bool; 256],
    free_slots: &[u8],
    free_pos: &mut usize,
    tile: &[u8; 16],
) -> Result<u8, String> {
    let blank = [0u8; 16];
    if *tile == blank {
        return Ok(0);
    }
    if let Some(idx) = (0..256).find(|&i| bg_used[i] && read_tile(chr, 0, i as u8) == tile) {
        return Ok(idx as u8);
    }
    if *free_pos >= free_slots.len() {
        return Err("BG tile budget exceeded (256 tiles max)".into());
    }
    let slot = free_slots[*free_pos];
    *free_pos += 1;
    write_tile(chr, 0, slot, tile);
    bg_used[slot as usize] = true;
    Ok(slot)
}

/// Build validated 32-byte NES palettes for each level using `spec.level_themes` (falling back to `spec.theme`).
pub fn build_level_palettes(
    spec: &GameSpec,
    overrides: Option<&AssetOverrides>,
    num_levels: usize,
) -> Result<Vec<[u8; 32]>, String> {
    let player = art::find(art::PLAYERS, &spec.player.sprite, |a| a.name)
        .ok_or_else(|| format!("unknown player sprite '{}'", spec.player.sprite))?;
    let enemy_name = spec.enemies.first().map(|s| s.as_str()).unwrap_or("slime");
    let enemy = art::find(art::ENEMIES, enemy_name, |a| a.name)
        .ok_or_else(|| format!("unknown enemy '{enemy_name}'"))?;
    let item_name = spec.collectibles.first().ok_or("need one collectible")?;
    let item = art::find(art::ITEMS, item_name, |i| i.name)
        .ok_or_else(|| format!("unknown collectible '{item_name}'"))?;

    let p_col = overrides.and_then(|o| o.player_colors).unwrap_or(player.colors);
    let e_col = overrides.and_then(|o| o.enemy_colors).unwrap_or(enemy.colors);
    let i_col = overrides.and_then(|o| o.item_colors).unwrap_or(item.colors);
    let f_col = overrides
        .and_then(|o| o.flyer_colors.or(o.boss_colors))
        .unwrap_or(art::FLYER_BAT.colors);

    let count = num_levels.max(1);
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let t_name = spec.level_themes.get(i).map(String::as_str).unwrap_or(&spec.theme);
        let theme = art::find(art::THEMES, t_name, |t| t.name)
            .ok_or_else(|| format!("unknown theme '{t_name}'"))?;
        let b = theme.backdrop;
        let mut pal: [u8; 32] = [
            // BG0..BG3
            b, theme.terrain[0], theme.terrain[1], theme.terrain[2],
            b, theme.brick[0], theme.brick[1], theme.brick[2],
            b, i_col[0], i_col[1], i_col[2],
            b, theme.sky[0], theme.sky[1], theme.sky[2],
            // SPR0..SPR3 (player, walker enemy, HUD/bolt, flyer enemy)
            b, p_col[0], p_col[1], p_col[2],
            b, e_col[0], e_col[1], e_col[2],
            b, 0x30, 0x16, 0x0F,
            b, f_col[0], f_col[1], f_col[2],
        ];
        if let Some(custom) = spec.stage_overrides.get(i).and_then(|stage| stage.palette.as_ref()) {
            pal = custom.bytes();
        }
        check_palette(&pal)?;
        out.push(pal);
    }
    Ok(out)
}

pub fn build_chr(spec: &GameSpec, overrides: Option<&AssetOverrides>) -> Result<ChrData, String> {
    let palettes = build_level_palettes(spec, overrides, 1)?[0];
    let player = art::find(art::PLAYERS, &spec.player.sprite, |a| a.name).unwrap();
    let enemy_name = spec.enemies.first().map(|s| s.as_str()).unwrap_or("slime");
    let enemy = art::find(art::ENEMIES, enemy_name, |a| a.name).unwrap();
    let item_name = spec.collectibles.first().unwrap();
    let item = art::find(art::ITEMS, item_name, |i| i.name).unwrap();

    let mut chr = [0u8; 8192];
    let mut bg_used = [false; 256];
    bg_used[0x00] = true;
    bg_used[0x20] = true;

    for &(ch, rows) in art::FONT {
        let idx = ch as usize;
        write_tile(&mut chr, 0, idx as u8, &encode_font_glyph(rows));
        bg_used[idx] = true;
    }

    let backdrop_tiles = match crate::engine::map_genre(&spec.genre) {
        "top-down" => &art::BG_TOPDOWN,
        "shmup" => &art::BG_SHMUP,
        _ => &art::BG_PLATFORMER,
    };
    for (i, tile_art) in backdrop_tiles.iter().enumerate() {
        let slot = 0xE0 + i as u8;
        write_tile(&mut chr, 0, slot, &encode_8x8_art(tile_art)?);
        bg_used[slot as usize] = true;
    }

    let mut free_slots: Vec<u8> = (0x80u8..=0xBF)
        .chain(0xC8u8..=0xFF)
        .chain(0x5Bu8..=0x7F)
        .chain(0x01u8..=0x1F)
        .chain(0xC0u8..=0xC7)
        .collect();
    free_slots.retain(|&s| !bg_used[s as usize]);
    let mut free_pos = 0usize;

    let mut mt_tl = [0u8; art::MT_COUNT];
    let mut mt_tr = [0u8; art::MT_COUNT];
    let mut mt_bl = [0u8; art::MT_COUNT];
    let mut mt_br = [0u8; art::MT_COUNT];

    let (metatile_art, mt_col, base_mt_pal): ([&str; 12], [u8; art::MT_COUNT], [u8; art::MT_COUNT]) = match crate::engine::map_genre(&spec.genre) {
        "top-down" => (
            [
                art::BRICK,
                art::TD_WATER_ART,
                art::TD_DOOR_ART,
                art::TD_TREE_ART,
                art::TD_NPC_ART,
                item.art,
                art::EXIT,
                art::TD_KEY_ART,
                art::BUSH,
                art::TD_CHEST_ART,
                art::BUSH,
                art::BUSH,
            ],
            art::TD_COLLISION,
            art::TD_PALETTE,
        ),
        "racing" => (
            [
                art::RC_GRASS_ART,
                art::RC_WALL_ART,
                art::RC_BOOST_ART,
                art::RC_OIL_ART,
                art::RC_FINISH_ART,
                art::RC_CURB_ART,
                art::RC_GRASS_ART,
                art::RC_GRASS_ART,
                art::RC_GRASS_ART,
                art::RC_GRASS_ART,
                art::RC_GRASS_ART,
                art::RC_GRASS_ART,
            ],
            art::RC_COLLISION,
            art::RC_PALETTE,
        ),
        "shmup" => (
            [
                art::SH_STAR1_ART,
                art::SH_STAR2_ART,
                art::SH_NEBULA_ART,
                art::SH_ASTEROID_ART,
                art::SH_STAR1_ART,
                art::SH_STAR2_ART,
                art::SH_STAR1_ART,
                art::SH_STAR2_ART,
                art::SH_STAR1_ART,
                art::SH_STAR1_ART,
                art::SH_STAR1_ART,
                art::SH_STAR1_ART,
            ],
            art::SH_COLLISION,
            art::SH_PALETTE,
        ),
        "football" => (
            [
                art::FB_TURF_ART,
                art::FB_YARD_ART,
                art::FB_HASH_ART,
                art::FB_ENDZONE_ART,
                art::FB_WALL_ART,
                art::FB_GOAL_ART,
                art::FB_MID_ART,
                art::FB_TURF_ART,
                art::FB_TURF_ART,
                art::FB_TURF_ART,
                art::FB_TURF_ART,
                art::FB_TURF_ART,
            ],
            art::FB_COLLISION,
            art::FB_PALETTE,
        ),
        "basketball" => (
            [
                art::BB_WOOD_ART,
                art::BB_WALL_ART,
                art::BB_KEY_ART,
                art::BB_LINE_ART,
                art::BB_HOOP_ART,
                art::BB_CROWD_ART,
                art::BB_WOOD_ART,
                art::BB_WOOD_ART,
                art::BB_WOOD_ART,
                art::BB_WOOD_ART,
                art::BB_WOOD_ART,
                art::BB_WOOD_ART,
            ],
            art::BB_COLLISION,
            art::BB_PALETTE,
        ),
        _ => (
            [
                art::GRASS,
                art::DIRT,
                art::BRICK,
                art::PLATFORM,
                art::SPIKES,
                item.art,
                art::EXIT,
                art::CLOUD,
                art::BUSH,
                art::QBLOCK_ART,
                art::USED_BLOCK_ART,
                art::CHECKPOINT_ART,
            ],
            art::MT_COLLISION,
            art::MT_PALETTE,
        ),
    };
    let mut mt_pal = base_mt_pal;
    if let Some(ref custom) = spec.mt_palettes {
        for (i, &p) in custom.iter().enumerate() {
            mt_pal[i] = p;
        }
    }

    for (i, art_str) in metatile_art.iter().enumerate() {
        let mt_id = i + 1;
        let quads = if mt_id == 6
            && matches!(crate::engine::map_genre(&spec.genre), "platformer" | "top-down")
            && overrides.and_then(|o| o.item_tiles).is_some()
        {
            overrides.unwrap().item_tiles.unwrap()
        } else if i < 9 {
            if let Some(ov_mt) = overrides.and_then(|o| o.metatile_overrides[i]) {
                ov_mt
            } else {
                split_16x16(art_str)?
            }
        } else {
            split_16x16(art_str)?
        };
        let mut ids = [0u8; 4];
        for (qi, tile) in quads.iter().enumerate() {
            ids[qi] = alloc_bg_tile(&mut chr, &mut bg_used, &free_slots, &mut free_pos, tile)?;
        }
        mt_tl[mt_id] = ids[0];
        mt_tr[mt_id] = ids[1];
        mt_bl[mt_id] = ids[2];
        mt_br[mt_id] = ids[3];
    }

    if let Some(ov) = overrides {
        for tile in &ov.extra_bg_tiles {
            let _ = alloc_bg_tile(&mut chr, &mut bg_used, &free_slots, &mut free_pos, tile)?;
        }
    }

    let (title_art_w, title_art_h, title_art_map) = match overrides.and_then(|o| o.title_art.as_ref()) {
        Some(sa) => pack_screen_art(&mut chr, &mut bg_used, &free_slots, &mut free_pos, sa)?,
        None => pack_emblem_32x32(&mut chr, &mut bg_used, &free_slots, &mut free_pos, &art::title_emblem(&spec.genre))?,
    };
    let (ending_art_w, ending_art_h, ending_art_map) = match overrides.and_then(|o| o.ending_art.as_ref()) {
        Some(sa) => pack_screen_art(&mut chr, &mut bg_used, &free_slots, &mut free_pos, sa)?,
        None => pack_emblem_32x32(&mut chr, &mut bg_used, &free_slots, &mut free_pos, &art::ending_emblem(&spec.genre))?,
    };

    let bg_tiles_used = bg_used.iter().filter(|&&u| u).count();
    if bg_tiles_used > spec.tile_budget.min(256) as usize {
        return Err(format!(
            "BG tile count {bg_tiles_used} exceeds budget ({})",
            spec.tile_budget.min(256)
        ));
    }

    // Sprite table ($1000-$1FFF).
    let mut spr_used = 0usize;
    for &(ch, rows) in art::FONT {
        if ch.is_ascii_digit() || matches!(ch, '-' | 'P' | 'A' | 'U' | 'S' | 'E' | 'B' | 'H' | 'I' | 'C' | 'W') {
            write_tile(&mut chr, 1, ch as u8, &encode_font_glyph(rows));
            spr_used += 1;
        }
    }
    let pf = match overrides.and_then(|o| o.player_frames) {
        Some(frames) => frames,
        None => [split_16x16(player.frames[0])?, split_16x16(player.frames[1])?],
    };
    for i in 0..4 {
        write_tile(&mut chr, 1, 0x80 + i as u8, &pf[0][i]);
        write_tile(&mut chr, 1, 0x84 + i as u8, &pf[1][i]);
    }
    spr_used += 8;

    let ef = match overrides.and_then(|o| o.enemy_frames) {
        Some(frames) => frames,
        None => [split_16x16(enemy.frames[0])?, split_16x16(enemy.frames[1])?],
    };
    for i in 0..4 {
        write_tile(&mut chr, 1, 0x88 + i as u8, &ef[0][i]);
        write_tile(&mut chr, 1, 0x8C + i as u8, &ef[1][i]);
    }
    spr_used += 8;

    write_tile(&mut chr, 1, 0x90, &encode_8x8_art(art::HEART)?);
    let strike_art = if spec.genre == "brawler" { art::SLASH_H } else { art::BULLET_P };
    write_tile(&mut chr, 1, 0x91, &encode_8x8_art(strike_art)?);
    write_tile(&mut chr, 1, 0x92, &encode_8x8_art(art::BULLET_E)?);
    write_tile(&mut chr, 1, 0x93, &encode_8x8_art(art::KEY_ICON)?);
    spr_used += 4;

    let ff = match overrides.and_then(|o| o.flyer_frames) {
        Some(frames) => frames,
        None => [split_16x16(art::FLYER_BAT.frames[0])?, split_16x16(art::FLYER_BAT.frames[1])?],
    };
    for i in 0..4 {
        write_tile(&mut chr, 1, 0x94 + i as u8, &ff[0][i]);
        write_tile(&mut chr, 1, 0x98 + i as u8, &ff[1][i]);
    }
    spr_used += 8;

    let pj = overrides.and_then(|o| o.player_jump_frame).unwrap_or(pf[1]);
    for (i, tile) in pj.iter().enumerate() {
        write_tile(&mut chr, 1, 0x9C + i as u8, tile);
    }
    spr_used += 4;

    // VFX explosion frames ($A0..=$A7).
    let boom0 = split_16x16(art::VFX_BOOM_0)?;
    let boom1 = split_16x16(art::VFX_BOOM_1)?;
    for i in 0..4 {
        write_tile(&mut chr, 1, 0xA0 + i as u8, &boom0[i]);
        write_tile(&mut chr, 1, 0xA4 + i as u8, &boom1[i]);
    }
    spr_used += 8;

    // 8x8 action & HUD icons ($A8..=$AF).
    for (i, icon) in [
        art::SLASH_H,
        art::SLASH_V,
        art::POWER_ORB,
        art::HEART_DROP,
        art::BOSS_PIP,
        art::MPLAT_TILE,
        art::SHIELD_ORB,
        art::CURSOR_ARROW,
    ]
    .iter()
    .enumerate()
    {
        write_tile(&mut chr, 1, 0xA8 + i as u8, &encode_8x8_art(icon)?);
    }
    spr_used += 8;

    // Boss 16x16 sprite frames ($B0..=$B7).
    let bf = match overrides.and_then(|o| o.boss_frames) {
        Some(frames) => frames,
        None => [split_16x16(art::BOSS_DEFAULT.frames[0])?, split_16x16(art::BOSS_DEFAULT.frames[1])?],
    };
    for i in 0..4 {
        write_tile(&mut chr, 1, 0xB0 + i as u8, &bf[0][i]);
        write_tile(&mut chr, 1, 0xB4 + i as u8, &bf[1][i]);
    }
    spr_used += 8;

    // Dedicated sport sprite tiles ($B8..=$BC) written only for football/basketball.
    if matches!(crate::engine::map_genre(&spec.genre), "football" | "basketball") {
        for (i, art_str) in [
            art::SPR_FB_BALL_ART,
            art::SPR_BB_BALL_ART,
            art::SPR_SHADOW_ART,
            art::SPR_SPORT_IND_ART,
            art::SPR_METER_PIP_ART,
        ]
        .iter()
        .enumerate()
        {
            write_tile(&mut chr, 1, 0xB8 + i as u8, &encode_8x8_art(art_str)?);
        }
        spr_used += 5;
    }

    Ok(ChrData {
        chr,
        mt_tl,
        mt_tr,
        mt_bl,
        mt_br,
        mt_col,
        mt_pal,
        palettes,
        bg_tiles_used,
        spr_tiles_used: spr_used,
        title_art_w,
        title_art_h,
        title_art_map,
        ending_art_w,
        ending_art_h,
        ending_art_map,
    })
}

fn pack_screen_art(
    chr: &mut [u8; 8192],
    bg_used: &mut [bool; 256],
    free_slots: &[u8],
    free_pos: &mut usize,
    sa: &crate::png_import::ScreenArt,
) -> Result<(u8, u8, Vec<u8>), String> {
    let mut slot_ids = Vec::with_capacity(sa.tiles.len());
    for tile in &sa.tiles {
        slot_ids.push(alloc_bg_tile(chr, bg_used, free_slots, free_pos, tile)?);
    }
    let map = sa
        .map
        .iter()
        .map(|&idx| if idx == 0 { 0 } else { slot_ids[(idx - 1) as usize] })
        .collect();
    Ok((sa.width_tiles, sa.height_tiles, map))
}

fn pack_emblem_32x32(
    chr: &mut [u8; 8192],
    bg_used: &mut [bool; 256],
    free_slots: &[u8],
    free_pos: &mut usize,
    px: &[[u8; 32]; 32],
) -> Result<(u8, u8, Vec<u8>), String> {
    let mut map = Vec::with_capacity(16);
    for ty in 0..4 {
        for tx in 0..4 {
            let mut grid = [[0u8; 8]; 8];
            for r in 0..8 {
                for c in 0..8 {
                    grid[r][c] = px[ty * 8 + r][tx * 8 + c];
                }
            }
            let tile = encode_tile(grid);
            map.push(alloc_bg_tile(chr, bg_used, free_slots, free_pos, &tile)?);
        }
    }
    Ok((4, 4, map))
}

/// Build a 16 KB (2 x 8 KB = 16 x 1 KB) CHR-ROM image for MMC3 (Mapper 4).
/// Bank 0 ($0000..$1FFF) holds the base BG/SPR sheets; Bank 1 ($2000..$3FFF) holds
/// pseudo-3D road stripe BG tiles, 3 depth-scaled car tiers (8x8 far, 16x16 mid, 32x16 near),
/// alternate 1 KB fighter poses (bank 13), and sport dunk/TD celebration flash tiles (bank 15).
pub fn build_mmc3_chr_rom(base: &ChrData) -> Result<Vec<u8>, String> {
    let mut bank1 = [0u8; 8192];
    // Copy font + base BG into Bank 1 low half so HUD text stays legible across BG swaps
    bank1[0..4096].copy_from_slice(&base.chr[0..4096]);

    // Pseudo-3D road band tiles ($C0..$C7 in Bank 1 BG):
    // $C0 = grass solid (color 1), $C1 = road asphalt (color 2), $C2 = rumble strip (color 3),
    // $C3 = center dashed stripe (color 3 on 2), $C4 = horizon mountain ridge
    let road_tiles: [(u8, &str); 5] = [
        (0xC0, "11111111 11111111 11111111 11111111 11111111 11111111 11111111 11111111"),
        (0xC1, "22222222 22222222 22222222 22222222 22222222 22222222 22222222 22222222"),
        (0xC2, "33333333 33333333 11111111 11111111 33333333 33333333 11111111 11111111"),
        (0xC3, "22233222 22233222 22233222 22233222 22222222 22222222 22222222 22222222"),
        (0xC4, ".......3 ......31 .....311 ....3111 ...31111 ..311111 .3111111 31111111"),
    ];
    for (slot, art_str) in road_tiles {
        write_tile(&mut bank1, 0, slot, &encode_8x8_art(art_str)?);
    }

    // Bank 1 Sprite table ($1000..$1FFF = 1 KB banks 12..15):
    // Copy base sprites first, then populate scaled car tiers and alternate fighter action poses
    bank1[4096..8192].copy_from_slice(&base.chr[4096..8192]);
    // Far 8x8 car ($80)
    write_tile(
        &mut bank1,
        1,
        0x80,
        &encode_8x8_art("..3333.. .311113. 32222223 32222223 33222233 33333333 .3....3. ........")?,
    );
    // Mid 16x16 rear-view car ($84..$87)
    let mid_car = split_16x16(
        "....33333333.... ...3111111113... ..311111111113.. .33222222222233. \
         3222222222222223 3222111111112223 3222222222222223 3322222222222233 \
         3333222222223333 3333333333333333 333..........333 333..........333 \
         .33..........33. ................ ................ ................",
    )?;
    for (i, tile) in mid_car.iter().enumerate() {
        write_tile(&mut bank1, 1, 0x84 + i as u8, tile);
    }
    // Near 32x16 rear-view car left/right halves ($88..$8F)
    let near_l = split_16x16(
        "......3333333333 .....31111111111 ....311111111111 ...3322222222222 \
         ..32222222222222 .322222111111111 3222222222222222 3222222222222222 \
         3332222222222222 3333332222222222 3333333333333333 33333........... \
         33333........... .3333........... ................ ................",
    )?;
    let near_r = split_16x16(
        "3333333333...... 11111111113..... 111111111113.... 2222222222233... \
         22222222222223.. 111111111222223. 2222222222222223 2222222222222223 \
         2222222222222333 2222222222333333 3333333333333333 ...........33333 \
         ...........33333 ...........3333. ................ ................",
    )?;
    for i in 0..4 {
        write_tile(&mut bank1, 1, 0x88 + i as u8, &near_l[i]);
        write_tile(&mut bank1, 1, 0x8C + i as u8, &near_r[i]);
    }

    // Alternate high-action fighter pose bank in 1 KB bank 13 ($1400-$17FF in Bank 1 -> $40..$7F):
    // mirrors base $80..$BF so P1/P2/projectiles stay intact, while upgrading $84..$87 on attack!
    bank1[4096 + 0x400..4096 + 0x800].copy_from_slice(&base.chr[4096 + 0x800..4096 + 0xC00]);
    let alt_pose = split_16x16(
        ".....333333..... ....31111113.... ...3122222213... ...3123223213... \
         ....31222213.... ..333333333333.. .311122222211113 3111122222211113 \
         .311122222211113 ..333311113333.. ...3222222223... ..3223....3223.. \
         .3223......3223. .333........333. ................ ................",
    )?;
    for (i, tile) in alt_pose.iter().enumerate() {
        write_tile(&mut bank1, 1, 0x44 + i as u8, tile);
    }

    // Sport celebration / dunk flash bank in 1 KB bank 15 ($1C00-$1FFF in Bank 1 -> $C0..$FF):
    // mirrors base $C0..$FF so HUD font & base tiles stay intact, adding starburst tiles at $C0..$C3.
    let burst = split_16x16(
        "3..3..3..3..3..3 .3.3.3.3.3.3.3.. ..3322222233.... ..2211111122.... \
         .321133331123... 3.2133333312.3.. ..2133333312.... ..2133333312.... \
         ..2133333312.... 3.2133333312.3.. .321133331123... ..2211111122.... \
         ..3322222233.... .3.3.3.3.3.3.3.. 3..3..3..3..3..3 ................",
    )?;
    for (i, tile) in burst.iter().enumerate() {
        write_tile(&mut bank1, 1, 0xC0 + i as u8, tile);
    }

    let mut out = Vec::with_capacity(16384);
    out.extend_from_slice(&base.chr);
    out.extend_from_slice(&bank1);
    Ok(out)
}


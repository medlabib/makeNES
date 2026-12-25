//! CHR-ROM builder: 2bpp encoding, BG/sprite table packing, deduplication, and palettes.
use crate::art;
use crate::spec::GameSpec;

pub struct ChrData {
    pub chr: [u8; 8192],
    pub mt_tl: [u8; 10],
    pub mt_tr: [u8; 10],
    pub mt_bl: [u8; 10],
    pub mt_br: [u8; 10],
    pub palettes: [u8; 32],
    pub bg_tiles_used: usize,
    pub spr_tiles_used: usize,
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
    // Shift 5-bit bitmap right by 1 so bits 6..=2 hold the glyph in plane 0 (color 1); row 7 blank.
    for (r, &bits) in rows.iter().enumerate() {
        out[r] = (bits & 0x1F) << 1;
    }
    out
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
        if c == 0x0D || c > 0x3F {
            return Err(format!("illegal NES palette color ${c:02X} at index {i}"));
        }
    }
    Ok(())
}

pub fn build_chr(spec: &GameSpec) -> Result<ChrData, String> {
    let theme = art::find(art::THEMES, &spec.theme, |t| t.name)
        .ok_or_else(|| format!("unknown theme '{}'", spec.theme))?;
    let player = art::find(art::PLAYERS, &spec.player.sprite, |a| a.name)
        .ok_or_else(|| format!("unknown player sprite '{}'", spec.player.sprite))?;
    let enemy_name = spec.enemies.first().map(|s| s.as_str()).unwrap_or("slime");
    let enemy = art::find(art::ENEMIES, enemy_name, |a| a.name)
        .ok_or_else(|| format!("unknown enemy '{enemy_name}'"))?;
    let item_name = spec.collectibles.first().ok_or("need one collectible")?;
    let item = art::find(art::ITEMS, item_name, |i| i.name)
        .ok_or_else(|| format!("unknown collectible '{item_name}'"))?;

    let mut chr = [0u8; 8192];
    let mut bg_used = [false; 256];

    // Tile $00 and $20 are blank.
    bg_used[0x00] = true;
    bg_used[0x20] = true;

    // Place font glyphs at their ASCII code points in BG pattern table.
    for &(ch, rows) in art::FONT {
        let idx = ch as usize;
        if idx >= 256 {
            continue;
        }
        let tile = encode_font_glyph(rows);
        write_tile(&mut chr, 0, idx as u8, &tile);
        bg_used[idx] = true;
    }

    // Free slots for metatile tiles: $80..=$FF then $01..=$1F.
    let mut free_slots: Vec<u8> = (0x80u8..=0xFF).chain(0x01u8..=0x1F).collect();
    free_slots.retain(|&s| !bg_used[s as usize]);
    let mut free_pos = 0usize;

    let blank = [0u8; 16];
    let mut mt_tl = [0u8; 10];
    let mut mt_tr = [0u8; 10];
    let mut mt_bl = [0u8; 10];
    let mut mt_br = [0u8; 10];

    let metatile_art: [&str; 9] = [
        art::GRASS,
        art::DIRT,
        art::BRICK,
        art::PLATFORM,
        art::SPIKES,
        item.art,
        art::EXIT,
        art::CLOUD,
        art::BUSH,
    ];

    for (i, art_str) in metatile_art.iter().enumerate() {
        let mt_id = i + 1;
        let quads = split_16x16(art_str)?;
        let mut ids = [0u8; 4];
        for (qi, tile) in quads.iter().enumerate() {
            if *tile == blank {
                ids[qi] = 0;
                continue;
            }
            // Deduplicate against already-used BG tiles.
            let existing = (0..256).find(|&idx| bg_used[idx] && read_tile(&chr, 0, idx as u8) == tile);
            if let Some(idx) = existing {
                ids[qi] = idx as u8;
            } else {
                if free_pos >= free_slots.len() {
                    return Err("BG tile budget exceeded (256 tiles max)".into());
                }
                let slot = free_slots[free_pos];
                free_pos += 1;
                write_tile(&mut chr, 0, slot, tile);
                bg_used[slot as usize] = true;
                ids[qi] = slot;
            }
        }
        mt_tl[mt_id] = ids[0];
        mt_tr[mt_id] = ids[1];
        mt_bl[mt_id] = ids[2];
        mt_br[mt_id] = ids[3];
    }

    let bg_tiles_used = bg_used.iter().filter(|&&u| u).count();
    if bg_tiles_used > 256 || bg_tiles_used > spec.tile_budget as usize {
        return Err(format!(
            "BG tile count {bg_tiles_used} exceeds budget ({})",
            spec.tile_budget.min(256)
        ));
    }

    // Sprite table ($1000-$1FFF).
    let mut spr_used = 0usize;
    for &(ch, rows) in art::FONT {
        if ch.is_ascii_digit() {
            write_tile(&mut chr, 1, ch as u8, &encode_font_glyph(rows));
            spr_used += 1;
        }
    }
    let pf0 = split_16x16(player.frames[0])?;
    let pf1 = split_16x16(player.frames[1])?;
    for i in 0..4 {
        write_tile(&mut chr, 1, 0x80 + i as u8, &pf0[i]);
        write_tile(&mut chr, 1, 0x84 + i as u8, &pf1[i]);
    }
    spr_used += 8;

    let ef0 = split_16x16(enemy.frames[0])?;
    let ef1 = split_16x16(enemy.frames[1])?;
    for i in 0..4 {
        write_tile(&mut chr, 1, 0x88 + i as u8, &ef0[i]);
        write_tile(&mut chr, 1, 0x8C + i as u8, &ef1[i]);
    }
    spr_used += 8;

    let heart_rows = art::parse_art(art::HEART, 8)?;
    let mut heart_grid = [[0u8; 8]; 8];
    for r in 0..8 {
        for c in 0..8 {
            heart_grid[r][c] = heart_rows[r][c];
        }
    }
    write_tile(&mut chr, 1, 0x90, &encode_tile(heart_grid));
    spr_used += 1;

    let b = theme.backdrop;
    let palettes: [u8; 32] = [
        // BG0..BG3
        b, theme.terrain[0], theme.terrain[1], theme.terrain[2],
        b, theme.brick[0], theme.brick[1], theme.brick[2],
        b, item.colors[0], item.colors[1], item.colors[2],
        b, theme.sky[0], theme.sky[1], theme.sky[2],
        // SPR0..SPR3
        b, player.colors[0], player.colors[1], player.colors[2],
        b, enemy.colors[0], enemy.colors[1], enemy.colors[2],
        b, 0x30, 0x16, 0x0F,
        b, 0x30, 0x28, 0x0F,
    ];
    check_palette(&palettes)?;

    Ok(ChrData { chr, mt_tl, mt_tr, mt_bl, mt_br, palettes, bg_tiles_used, spr_tiles_used: spr_used })
}

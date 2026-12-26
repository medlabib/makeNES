//! PNG asset importer: loads sprites and tile sheets and quantizes them into NES 2bpp CHR tiles.
use crate::chr::encode_tile;
use crate::palette::extract_subpalette;
use std::fs::File;
use std::path::Path;

pub const MAX_PNG_DIM: u32 = 2048;

pub const MAX_SCREEN_ART_W: u32 = 128;
pub const MAX_SCREEN_ART_H: u32 = 32;
pub const MAX_SCREEN_ART_TILES: usize = 48;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenArt {
    pub width_tiles: u8,
    pub height_tiles: u8,
    /// Unique non-blank 8x8 2bpp tiles; index 0 in `map` denotes blank tile `$00`.
    pub tiles: Vec<[u8; 16]>,
    /// Row-major indices into `tiles` (1-based) or `0` for blank tile `$00`.
    pub map: Vec<u8>,
}

#[derive(Default, Clone, Debug)]
pub struct AssetOverrides {
    pub player_frames: Option<[[[u8; 16]; 4]; 2]>,
    pub player_jump_frame: Option<[[u8; 16]; 4]>,
    pub player_colors: Option<[u8; 3]>,
    pub enemy_frames: Option<[[[u8; 16]; 4]; 2]>,
    pub enemy_colors: Option<[u8; 3]>,
    pub flyer_frames: Option<[[[u8; 16]; 4]; 2]>,
    pub flyer_colors: Option<[u8; 3]>,
    pub boss_frames: Option<[[[u8; 16]; 4]; 2]>,
    pub boss_colors: Option<[u8; 3]>,
    pub item_tiles: Option<[[u8; 16]; 4]>,
    pub item_colors: Option<[u8; 3]>,
    pub metatile_overrides: [Option<[[u8; 16]; 4]>; 9],
    pub extra_bg_tiles: Vec<[u8; 16]>,
    pub title_art: Option<ScreenArt>,
    pub ending_art: Option<ScreenArt>,
}

/// Decode any PNG (RGB, RGBA, Grayscale, GrayscaleAlpha, Indexed) into RGBA8 pixels.
pub fn load_png_rgba(path: &Path) -> Result<(u32, u32, Vec<[u8; 4]>), String> {
    let file = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16 | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().map_err(|e| format!("decode {}: {e}", path.display()))?;
    let hdr = reader.info();
    if hdr.width == 0 || hdr.height == 0 || hdr.width > MAX_PNG_DIM || hdr.height > MAX_PNG_DIM {
        return Err(format!(
            "{} dimensions {}x{} exceed allowed range 1..={MAX_PNG_DIM}",
            path.display(),
            hdr.width,
            hdr.height
        ));
    }
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).map_err(|e| format!("read frame {}: {e}", path.display()))?;
    let raw = &buf[..info.buffer_size()];
    let rgba: Vec<[u8; 4]> = if info.color_type == png::ColorType::GrayscaleAlpha {
        raw.as_chunks::<2>().0.iter().map(|c| [c[0], c[0], c[0], c[1]]).collect()
    } else {
        raw.as_chunks::<4>().0.to_vec()
    };
    Ok((info.width, info.height, rgba))
}

type ActorImport = ([[[u8; 16]; 4]; 2], [u8; 3]);
type PlayerImport = ([[[u8; 16]; 4]; 2], Option<[[u8; 16]; 4]>, [u8; 3]);
type SheetImport = (Vec<[u8; 16]>, [Option<[[u8; 16]; 4]>; 9]);

fn slice_tile(indices: &[u8], sheet_w: usize, ox: usize, oy: usize) -> [u8; 16] {
    let mut grid = [[0u8; 8]; 8];
    for r in 0..8 {
        for c in 0..8 {
            grid[r][c] = indices[(oy + r) * sheet_w + (ox + c)];
        }
    }
    encode_tile(grid)
}

fn slice_quad(indices: &[u8], sheet_w: usize, ox: usize) -> [[u8; 16]; 4] {
    [
        slice_tile(indices, sheet_w, ox, 0),
        slice_tile(indices, sheet_w, ox + 8, 0),
        slice_tile(indices, sheet_w, ox, 8),
        slice_tile(indices, sheet_w, ox + 8, 8),
    ]
}

fn import_16x16(path: &Path, backdrop: u8) -> Result<([[u8; 16]; 4], [u8; 3]), String> {
    let (w, h, rgba) = load_png_rgba(path)?;
    if w != 16 || h != 16 {
        return Err(format!("{} must be 16x16, got {w}x{h}", path.display()));
    }
    let (colors, idx) = extract_subpalette(&rgba, Some(backdrop));
    Ok((slice_quad(&idx, 16, 0), colors))
}

fn import_actor_png(path: &Path) -> Result<ActorImport, String> {
    let (w, h, rgba) = load_png_rgba(path)?;
    if (w != 16 && w != 32) || h != 16 {
        return Err(format!("{} must be 16x16 or 32x16, got {w}x{h}", path.display()));
    }
    let (colors, idx) = extract_subpalette(&rgba, None);
    let sw = w as usize;
    let frame0 = slice_quad(&idx, sw, 0);
    let frame1 = if w == 32 { slice_quad(&idx, sw, 16) } else { frame0 };
    Ok(([frame0, frame1], colors))
}

fn import_player_png(path: &Path) -> Result<PlayerImport, String> {
    let (w, h, rgba) = load_png_rgba(path)?;
    if (w != 16 && w != 32 && w != 48) || h != 16 {
        return Err(format!("{} must be 16x16, 32x16, or 48x16, got {w}x{h}", path.display()));
    }
    let (colors, idx) = extract_subpalette(&rgba, None);
    let sw = w as usize;
    let frame0 = slice_quad(&idx, sw, 0);
    let frame1 = if w >= 32 { slice_quad(&idx, sw, 16) } else { frame0 };
    let jump_frame = if w == 48 { Some(slice_quad(&idx, sw, 32)) } else { None };
    Ok(([frame0, frame1], jump_frame, colors))
}

fn import_sheet_png(path: &Path, backdrop: u8) -> Result<SheetImport, String> {
    let (w, h, rgba) = load_png_rgba(path)?;
    if w == 0 || h == 0 || w % 8 != 0 || h % 8 != 0 {
        return Err(format!("{} dimensions {w}x{h} must be non-zero multiples of 8", path.display()));
    }
    let sw = w as usize;
    let mut extra_tiles = Vec::new();
    let mut metatile_overrides = [None; 9];
    if w % 16 == 0 && h % 16 == 0 {
        let mut k = 0usize;
        for by in (0..h as usize).step_by(16) {
            for bx in (0..sw).step_by(16) {
                let mut block = Vec::with_capacity(256);
                for r in 0..16 {
                    for c in 0..16 {
                        block.push(rgba[(by + r) * sw + (bx + c)]);
                    }
                }
                if block.iter().any(|p| p[3] >= 128) {
                    let (_colors, idx) = extract_subpalette(&block, Some(backdrop));
                    let quads = slice_quad(&idx, 16, 0);
                    if k < 9 {
                        metatile_overrides[k] = Some(quads);
                    } else {
                        extra_tiles.extend_from_slice(&quads);
                    }
                }
                k += 1;
            }
        }
    } else {
        let (_colors, idx) = extract_subpalette(&rgba, Some(backdrop));
        for ty in (0..h as usize).step_by(8) {
            for tx in (0..sw).step_by(8) {
                extra_tiles.push(slice_tile(&idx, sw, tx, ty));
            }
        }
    }
    Ok((extra_tiles, metatile_overrides))
}

/// Import a start (`title.png`) or end (`ending.png`) banner/emblem PNG (max 128x32,
/// multiples of 8) and deduplicate it into at most `MAX_SCREEN_ART_TILES` 2bpp tiles.
/// Pixel intensities map onto the game's `BG2` subpalette (`1=bright, 2=mid, 3=dark`).
pub fn import_screen_art(path: &Path, backdrop: u8) -> Result<ScreenArt, String> {
    let (w, h, rgba) = load_png_rgba(path)?;
    if w == 0 || h == 0 || w % 8 != 0 || h % 8 != 0 || w > MAX_SCREEN_ART_W || h > MAX_SCREEN_ART_H {
        return Err(format!(
            "{} dimensions {w}x{h} must be multiples of 8 within {MAX_SCREEN_ART_W}x{MAX_SCREEN_ART_H}",
            path.display()
        ));
    }
    let (_colors, idx) = extract_subpalette(&rgba, Some(backdrop));
    let wt = (w / 8) as usize;
    let ht = (h / 8) as usize;
    let blank = [0u8; 16];
    let mut tiles: Vec<[u8; 16]> = Vec::new();
    let mut map = Vec::with_capacity(wt * ht);
    for ty in 0..ht {
        for tx in 0..wt {
            let tile = slice_tile(&idx, w as usize, tx * 8, ty * 8);
            if tile == blank {
                map.push(0);
            } else if let Some(pos) = tiles.iter().position(|t| *t == tile) {
                map.push((pos + 1) as u8);
            } else {
                if tiles.len() >= MAX_SCREEN_ART_TILES {
                    return Err(format!(
                        "{} uses more than {MAX_SCREEN_ART_TILES} unique tiles",
                        path.display()
                    ));
                }
                tiles.push(tile);
                map.push(tiles.len() as u8);
            }
        }
    }
    Ok(ScreenArt {
        width_tiles: wt as u8,
        height_tiles: ht as u8,
        tiles,
        map,
    })
}

/// Load PNG asset overrides from either a single PNG file or a directory containing
/// optional `player.png`, `enemy.png`, `flyer.png`, `boss.png`, `item.png`, `tiles.png`, `title.png`, and `ending.png`.
pub fn load_assets(path: &Path, backdrop: u8) -> Result<AssetOverrides, String> {
    if !path.exists() {
        return Err(format!("asset path does not exist: {}", path.display()));
    }
    let mut ov = AssetOverrides::default();
    if path.is_dir() {
        let mut loaded = false;
        let player_p = path.join("player.png");
        if player_p.is_file() {
            let (frames, jump, colors) = import_player_png(&player_p)?;
            ov.player_frames = Some(frames);
            ov.player_jump_frame = jump;
            ov.player_colors = Some(colors);
            loaded = true;
        }
        let enemy_p = path.join("enemy.png");
        if enemy_p.is_file() {
            let (frames, colors) = import_actor_png(&enemy_p)?;
            ov.enemy_frames = Some(frames);
            ov.enemy_colors = Some(colors);
            loaded = true;
        }
        let flyer_p = path.join("flyer.png");
        if flyer_p.is_file() {
            let (frames, colors) = import_actor_png(&flyer_p)?;
            ov.flyer_frames = Some(frames);
            ov.flyer_colors = Some(colors);
            loaded = true;
        }
        let boss_p = path.join("boss.png");
        if boss_p.is_file() {
            let (frames, colors) = import_actor_png(&boss_p)?;
            ov.boss_frames = Some(frames);
            ov.boss_colors = Some(colors);
            loaded = true;
        }
        let item_p = path.join("item.png");
        if item_p.is_file() {
            let (tiles, colors) = import_16x16(&item_p, backdrop)?;
            ov.item_tiles = Some(tiles);
            ov.item_colors = Some(colors);
            loaded = true;
        }
        let tiles_p = path.join("tiles.png");
        if tiles_p.is_file() {
            let (extra, mts) = import_sheet_png(&tiles_p, backdrop)?;
            ov.extra_bg_tiles = extra;
            ov.metatile_overrides = mts;
            loaded = true;
        }
        let title_p = path.join("title.png");
        if title_p.is_file() {
            ov.title_art = Some(import_screen_art(&title_p, backdrop)?);
            loaded = true;
        }
        let ending_p = path.join("ending.png");
        if ending_p.is_file() {
            ov.ending_art = Some(import_screen_art(&ending_p, backdrop)?);
            loaded = true;
        }
        if !loaded {
            return Err(format!(
                "no recognized PNGs (player.png, enemy.png, flyer.png, boss.png, item.png, tiles.png, title.png, ending.png) in {}",
                path.display()
            ));
        }
        Ok(ov)
    } else {
        let (w, h, _) = load_png_rgba(path)?;
        if (w == 16 || w == 32 || w == 48) && h == 16 {
            let (frames, jump, colors) = import_player_png(path)?;
            ov.player_frames = Some(frames);
            ov.player_jump_frame = jump;
            ov.player_colors = Some(colors);
            Ok(ov)
        } else {
            let (extra, mts) = import_sheet_png(path, backdrop)?;
            ov.extra_bg_tiles = extra;
            ov.metatile_overrides = mts;
            Ok(ov)
        }
    }
}

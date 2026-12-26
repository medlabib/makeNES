//! AI-to-NES pixel-art normalizer, preview renderer, and sprite/tile checker.
//! Handles grid alignment, shared multi-frame scaling, OKLab matching,
//! 3-color NES subpalettes, optional 2x2 Bayer dithering, and quality checks.
use crate::palette::{extract_subpalette, is_legal_color, oklab_dist_sq, quantize_rgb, rgb_to_oklab, MASTER_PALETTE};
use crate::png_import::load_png_rgba;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs::File;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    Bottom,
    Center,
    Full,
}

impl Anchor {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "bottom" => Ok(Self::Bottom),
            "center" => Ok(Self::Center),
            "full" => Ok(Self::Full),
            _ => Err(format!("unknown anchor '{s}' (expected bottom, center, or full)")),
        }
    }
}

#[derive(Clone, Debug)]
pub struct ArtOptions {
    pub width: u32,
    pub height: u32,
    pub frames: usize,
    pub strip_bg: bool,
    pub anchor: Anchor,
    pub dither: bool,
    pub forced_palette: Option<[u8; 3]>,
    pub backdrop: Option<u8>,
}

impl Default for ArtOptions {
    fn default() -> Self {
        Self {
            width: 16,
            height: 16,
            frames: 1,
            strip_bg: false,
            anchor: Anchor::Bottom,
            dither: false,
            forced_palette: None,
            backdrop: None,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct ArtAudit {
    pub width: u32,
    pub height: u32,
    pub frames: usize,
    pub nes_colors: Vec<u8>,
    pub fill_ratio: f32,
    pub grounded: bool,
    pub orphan_pixels: usize,
    pub seamless_edges: bool,
    pub warnings: Vec<String>,
}

pub struct ArtResult {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<[u8; 4]>,
    pub palette: [u8; 3],
    pub audit: ArtAudit,
}

/// Parse 3 comma-separated hex NES palette indices (e.g. `"20,27,0F"`).
pub fn parse_palette_hex(s: &str) -> Result<[u8; 3], String> {
    let parts: Vec<&str> = s.split(',').map(str::trim).collect();
    if parts.len() != 3 {
        return Err(format!("palette must have exactly 3 comma-separated hex bytes, got '{s}'"));
    }
    let mut out = [0u8; 3];
    for (i, part) in parts.iter().enumerate() {
        let cleaned = part
            .strip_prefix('$')
            .or_else(|| part.strip_prefix("0x"))
            .or_else(|| part.strip_prefix("0X"))
            .unwrap_or(part);
        let v = u8::from_str_radix(cleaned, 16).map_err(|_| format!("invalid hex color '{part}'"))?;
        if !is_legal_color(v) {
            return Err(format!("illegal NES palette color ${v:02X}"));
        }
        out[i] = v;
    }
    Ok(out)
}

fn rgba_from_nes(idx: u8) -> [u8; 4] {
    let (r, g, b) = MASTER_PALETTE[(idx & 0x3F) as usize];
    [r, g, b, 255]
}

/// Harden alpha and flood-fill connected border pixels matching the dominant corner color.
pub fn strip_background(w: u32, h: u32, rgba: &[[u8; 4]]) -> Vec<[u8; 4]> {
    let (wu, hu) = (w as usize, h as usize);
    let mut out: Vec<[u8; 4]> = rgba
        .iter()
        .map(|&[r, g, b, a]| if a < 128 { [0, 0, 0, 0] } else { [r, g, b, 255] })
        .collect();
    let corners = [
        out[0],
        out[wu - 1],
        out[(hu - 1) * wu],
        out[(hu - 1) * wu + (wu - 1)],
    ];
    let mut counts: BTreeMap<[u8; 3], usize> = BTreeMap::new();
    for p in corners {
        if p[3] >= 128 {
            *counts.entry([p[0], p[1], p[2]]).or_insert(0) += 1;
        }
    }
    let Some((&key_rgb, _)) = counts.iter().max_by_key(|&(_, &c)| c) else {
        return out;
    };
    let key_lab = rgb_to_oklab(key_rgb[0], key_rgb[1], key_rgb[2]);
    let mut visited = vec![false; wu * hu];
    let mut q = VecDeque::new();
    let push = |x: usize, y: usize, out: &mut [[u8; 4]], vis: &mut [bool], q: &mut VecDeque<(usize, usize)>| {
        let idx = y * wu + x;
        if vis[idx] || out[idx][3] < 128 {
            return;
        }
        let lab = rgb_to_oklab(out[idx][0], out[idx][1], out[idx][2]);
        if oklab_dist_sq(lab, key_lab) <= 0.018 {
            vis[idx] = true;
            out[idx] = [0, 0, 0, 0];
            q.push_back((x, y));
        }
    };
    for x in 0..wu {
        push(x, 0, &mut out, &mut visited, &mut q);
        push(x, hu - 1, &mut out, &mut visited, &mut q);
    }
    for y in 0..hu {
        push(0, y, &mut out, &mut visited, &mut q);
        push(wu - 1, y, &mut out, &mut visited, &mut q);
    }
    while let Some((x, y)) = q.pop_front() {
        if x > 0 { push(x - 1, y, &mut out, &mut visited, &mut q); }
        if x + 1 < wu { push(x + 1, y, &mut out, &mut visited, &mut q); }
        if y > 0 { push(x, y - 1, &mut out, &mut visited, &mut q); }
        if y + 1 < hu { push(x, y + 1, &mut out, &mut visited, &mut q); }
    }
    out
}

fn slot_bbox(rgba: &[[u8; 4]], sheet_w: usize, x0: usize, slot_w: usize, h: usize) -> Option<(usize, usize, usize, usize)> {
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (slot_w, h, 0usize, 0usize);
    let mut found = false;
    for y in 0..h {
        for lx in 0..slot_w {
            if rgba[y * sheet_w + x0 + lx][3] >= 128 {
                found = true;
                min_x = min_x.min(lx);
                max_x = max_x.max(lx);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
        }
    }
    if found { Some((min_x, min_y, max_x - min_x + 1, max_y - min_y + 1)) } else { None }
}

fn sample_cell(rgba: &[[u8; 4]], sheet_w: usize, rect: [f32; 4], bounds: (usize, usize, usize)) -> [u8; 4] {
    let [sx0, sy0, sx1, sy1] = rect;
    let (ox, max_x, max_y) = bounds;
    let x_start = (sx0.floor() as isize).max(0) as usize;
    let x_end = (sx1.ceil() as usize).min(max_x).max(x_start + 1);
    let y_start = (sy0.floor() as isize).max(0) as usize;
    let y_end = (sy1.ceil() as usize).min(max_y).max(y_start + 1);
    let (cx, cy) = ((sx0 + sx1) * 0.5, (sy0 + sy1) * 0.5);
    let (hx, hy) = (((sx1 - sx0) * 0.25).max(0.5), ((sy1 - sy0) * 0.25).max(0.5));
    let (mut opaque_w, mut total_w) = (0usize, 0usize);
    let mut votes: BTreeMap<u8, usize> = BTreeMap::new();
    for sy in y_start..y_end {
        for sx in x_start..x_end {
            let in_center = (sx as f32 + 0.5 - cx).abs() <= hx && (sy as f32 + 0.5 - cy).abs() <= hy;
            let wt = if in_center { 2 } else { 1 };
            total_w += wt;
            let p = rgba[sy * sheet_w + ox + sx];
            if p[3] >= 128 {
                opaque_w += wt;
                let idx = quantize_rgb(p[0], p[1], p[2]);
                *votes.entry(idx).or_insert(0) += wt;
            }
        }
    }
    if opaque_w * 2 < total_w {
        return [0, 0, 0, 0];
    }
    let winner = votes.into_iter().max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0))).unwrap().0;
    rgba_from_nes(winner)
}

/// Normalize a raw image or horizontal animation strip into strict NES pixel art.
pub fn normalize_frames(in_w: u32, in_h: u32, rgba: &[[u8; 4]], opts: &ArtOptions) -> Result<ArtResult, String> {
    if opts.width == 0 || opts.height == 0 || opts.frames == 0 {
        return Err("target width, height, and frames must be non-zero".into());
    }
    if in_h == 0 || rgba.len() != (in_w as usize).saturating_mul(in_h as usize) {
        return Err(format!("input pixel buffer length {} does not match {in_w}x{in_h}", rgba.len()));
    }
    if (in_w as usize) < opts.frames {
        return Err(format!("input width {in_w} is smaller than frame count {}", opts.frames));
    }
    let prepared = if opts.strip_bg { strip_background(in_w, in_h, rgba) } else { rgba.to_vec() };
    let (sw, sh) = (in_w as usize, in_h as usize);
    let slot_w = sw / opts.frames;
    let (tw, th) = (opts.width as usize, opts.height as usize);
    let out_w = tw * opts.frames;

    let bboxes: Vec<Option<(usize, usize, usize, usize)>> = (0..opts.frames)
        .map(|f| slot_bbox(&prepared, sw, f * slot_w, slot_w, sh))
        .collect();
    let max_bw = bboxes.iter().flatten().map(|b| b.2).max().unwrap_or(slot_w);
    let max_bh = bboxes.iter().flatten().map(|b| b.3).max().unwrap_or(sh);
    let shared_scale = (max_bw as f32 / tw as f32).max(max_bh as f32 / th as f32);

    let mut downscaled = vec![[0u8; 4]; out_w * th];
    for (f, bbox) in bboxes.iter().enumerate() {
        let slot_x = f * slot_w;
        for ty in 0..th {
            for tx in 0..tw {
                let px = if opts.anchor == Anchor::Full {
                    let sx0 = tx as f32 * slot_w as f32 / tw as f32;
                    let sx1 = (tx + 1) as f32 * slot_w as f32 / tw as f32;
                    let sy0 = ty as f32 * sh as f32 / th as f32;
                    let sy1 = (ty + 1) as f32 * sh as f32 / th as f32;
                    sample_cell(&prepared, sw, [sx0, sy0, sx1, sy1], (slot_x, slot_w, sh))
                } else if let Some((bx, by, bw, bh)) = *bbox {
                    let dst_w = (bw as f32 / shared_scale).round().max(1.0) as usize;
                    let dst_h = (bh as f32 / shared_scale).round().max(1.0) as usize;
                    let dx = (tw.saturating_sub(dst_w)) / 2;
                    let dy = if opts.anchor == Anchor::Bottom { th.saturating_sub(dst_h) } else { (th.saturating_sub(dst_h)) / 2 };
                    if tx < dx || tx >= dx + dst_w || ty < dy || ty >= dy + dst_h {
                        [0, 0, 0, 0]
                    } else {
                        let lx = tx - dx;
                        let ly = ty - dy;
                        let sx0 = bx as f32 + lx as f32 * shared_scale;
                        let sx1 = (sx0 + shared_scale).min((bx + bw) as f32);
                        let sy0 = by as f32 + ly as f32 * shared_scale;
                        let sy1 = (sy0 + shared_scale).min((by + bh) as f32);
                        sample_cell(&prepared, sw, [sx0, sy0, sx1, sy1], (slot_x, slot_w, sh))
                    }
                } else {
                    [0, 0, 0, 0]
                };
                downscaled[ty * out_w + f * tw + tx] = px;
            }
        }
    }

    let palette = match opts.forced_palette {
        Some(p) => {
            if !p.iter().all(|&c| is_legal_color(c)) {
                return Err("forced palette contains illegal NES color".into());
            }
            p
        }
        None => extract_subpalette(&downscaled, opts.backdrop).0,
    };
    let pal_labs: Vec<(f32, f32, f32)> = palette.iter().map(|&c| {
        let (r, g, b) = MASTER_PALETTE[(c & 0x3F) as usize];
        rgb_to_oklab(r, g, b)
    }).collect();
    const BAYER2: [[i16; 2]; 2] = [[-12, 4], [12, -4]];
    let mut final_rgba = vec![[0u8; 4]; downscaled.len()];
    for y in 0..th {
        for x in 0..out_w {
            let p = downscaled[y * out_w + x];
            if p[3] < 128 {
                continue;
            }
            let off = if opts.dither { BAYER2[y & 1][x & 1] } else { 0 };
            let r = (p[0] as i16 + off).clamp(0, 255) as u8;
            let g = (p[1] as i16 + off).clamp(0, 255) as u8;
            let b = (p[2] as i16 + off).clamp(0, 255) as u8;
            let target = rgb_to_oklab(r, g, b);
            let best_i = pal_labs
                .iter()
                .enumerate()
                .min_by(|a, b| oklab_dist_sq(target, *a.1).total_cmp(&oklab_dist_sq(target, *b.1)))
                .unwrap()
                .0;
            final_rgba[y * out_w + x] = rgba_from_nes(palette[best_i]);
        }
    }

    let audit = audit_rgba(out_w as u32, opts.height, opts.frames, &final_rgba, opts.anchor);
    Ok(ArtResult { width: out_w as u32, height: opts.height, rgba: final_rgba, palette, audit })
}

/// Inspect a native-resolution sprite/tile PNG for NES palette discipline, grounding, orphans, and tiling.
pub fn audit_rgba(width: u32, height: u32, frames: usize, rgba: &[[u8; 4]], anchor: Anchor) -> ArtAudit {
    let (wu, hu) = (width as usize, height as usize);
    let frames = frames.clamp(1, wu.max(1));
    let slot_w = wu / frames;
    let mut colors = BTreeSet::new();
    let mut opaque = 0usize;
    let mut orphan_pixels = 0usize;
    let mut grounded = true;

    for f in 0..frames {
        let ox = f * slot_w;
        let mut frame_bottom = false;
        for y in 0..hu {
            for lx in 0..slot_w {
                let p = rgba[y * wu + ox + lx];
                if p[3] < 128 {
                    continue;
                }
                opaque += 1;
                colors.insert(quantize_rgb(p[0], p[1], p[2]));
                if y == hu - 1 {
                    frame_bottom = true;
                }
                let has_neighbor = (lx > 0 && rgba[y * wu + ox + lx - 1][3] >= 128)
                    || (lx + 1 < slot_w && rgba[y * wu + ox + lx + 1][3] >= 128)
                    || (y > 0 && rgba[(y - 1) * wu + ox + lx][3] >= 128)
                    || (y + 1 < hu && rgba[(y + 1) * wu + ox + lx][3] >= 128);
                if !has_neighbor {
                    orphan_pixels += 1;
                }
            }
        }
        if !frame_bottom {
            grounded = false;
        }
    }

    let mut seamless_edges = true;
    if anchor == Anchor::Full {
        let mut mismatch = 0usize;
        let total = frames * (hu + slot_w);
        for f in 0..frames {
            let ox = f * slot_w;
            for y in 0..hu {
                if rgba[y * wu + ox] != rgba[y * wu + ox + slot_w - 1] {
                    mismatch += 1;
                }
            }
            for lx in 0..slot_w {
                if rgba[ox + lx] != rgba[(hu - 1) * wu + ox + lx] {
                    mismatch += 1;
                }
            }
        }
        seamless_edges = mismatch * 4 <= total * 3;
    }

    let fill_ratio = opaque as f32 / (wu * hu) as f32;
    let nes_colors: Vec<u8> = colors.into_iter().collect();
    let mut warnings = Vec::new();
    if nes_colors.len() > 3 {
        warnings.push(format!("uses {} NES colors (single sprite/metatile supports 3 + transparent)", nes_colors.len()));
    }
    if fill_ratio < 0.08 {
        warnings.push(format!("low fill ratio ({:.1}%)", fill_ratio * 100.0));
    }
    if anchor == Anchor::Bottom && !grounded {
        warnings.push("sprite is not grounded flush on the bottom row".into());
    }
    if orphan_pixels > 0 {
        warnings.push(format!("{orphan_pixels} isolated orphan pixel(s) detected"));
    }
    if anchor == Anchor::Full && !seamless_edges {
        warnings.push("tile edges do not wrap seamlessly".into());
    }
    ArtAudit { width, height, frames, nes_colors, fill_ratio, grounded, orphan_pixels, seamless_edges, warnings }
}

/// Load a PNG file and normalize it into NES-ready pixel art.
pub fn process_png(path: &Path, opts: &ArtOptions) -> Result<ArtResult, String> {
    let (w, h, rgba) = load_png_rgba(path)?;
    normalize_frames(w, h, &rgba, opts)
}

fn png_enc_err(e: png::EncodingError) -> String {
    e.to_string()
}

/// Write an RGBA8 pixel buffer as a PNG file.
pub fn write_rgba_png(path: &Path, width: u32, height: u32, rgba: &[[u8; 4]]) -> Result<(), String> {
    crate::ensure_parent(path)?;
    let file = File::create(path).map_err(crate::io_err)?;
    let mut enc = png::Encoder::new(file, width, height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_compression(png::Compression::Best);
    let mut writer = enc.write_header().map_err(png_enc_err)?;
    let mut raw = Vec::with_capacity(rgba.len() * 4);
    for p in rgba {
        raw.extend_from_slice(p);
    }
    writer.write_image_data(&raw).map_err(png_enc_err)
}

/// Render an integer-scaled nearest-neighbor preview over a dark checkerboard for easy visual review.
pub fn write_preview_png(path: &Path, width: u32, height: u32, rgba: &[[u8; 4]], scale: u32) -> Result<(), String> {
    let s = scale.clamp(1, 16) as usize;
    let (wu, hu) = (width as usize, height as usize);
    let (pw, ph) = (wu * s, hu * s);
    let mut out = vec![[0u8; 4]; pw * ph];
    for y in 0..ph {
        let sy = y / s;
        for x in 0..pw {
            let sx = x / s;
            let fg = rgba[sy * wu + sx];
            let px = if fg[3] >= 128 {
                fg
            } else if ((sx / 4) + (sy / 4)).is_multiple_of(2) {
                [0x1C, 0x1C, 0x28, 255]
            } else {
                [0x2A, 0x2A, 0x3C, 255]
            };
            out[y * pw + x] = px;
        }
    }
    write_rgba_png(path, pw as u32, ph as u32, &out)
}

//! Authentic 64-entry NTSC 2C02 NES master palette, RGB quantization, and CRT luma helpers.
use std::collections::BTreeMap;

/// Approximate sRGB values for the NTSC 2C02 64-color master palette (`$00..=$3F`).
pub const MASTER_PALETTE: [(u8, u8, u8); 64] = [
    // $00-$0F
    (0x62, 0x62, 0x62), (0x00, 0x1F, 0xB2), (0x24, 0x04, 0xC8), (0x52, 0x00, 0xB2),
    (0x73, 0x00, 0x76), (0x80, 0x00, 0x24), (0x73, 0x0B, 0x00), (0x52, 0x28, 0x00),
    (0x24, 0x44, 0x00), (0x00, 0x57, 0x00), (0x00, 0x5C, 0x00), (0x00, 0x53, 0x24),
    (0x00, 0x3C, 0x76), (0x00, 0x00, 0x00), (0x00, 0x00, 0x00), (0x00, 0x00, 0x00),
    // $10-$1F
    (0xAB, 0xAB, 0xAB), (0x0D, 0x57, 0xFF), (0x4B, 0x30, 0xFF), (0x8A, 0x13, 0xFF),
    (0xBC, 0x08, 0xD6), (0xD2, 0x12, 0x69), (0xC7, 0x2E, 0x00), (0x9D, 0x54, 0x00),
    (0x60, 0x7B, 0x00), (0x20, 0x98, 0x00), (0x00, 0xA3, 0x00), (0x00, 0x99, 0x42),
    (0x00, 0x7D, 0xB4), (0x00, 0x00, 0x00), (0x00, 0x00, 0x00), (0x00, 0x00, 0x00),
    // $20-$2F
    (0xFF, 0xFF, 0xFF), (0x53, 0xAE, 0xFF), (0x90, 0x85, 0xFF), (0xD3, 0x65, 0xFF),
    (0xFF, 0x57, 0xFF), (0xFF, 0x5D, 0xCF), (0xFF, 0x77, 0x57), (0xFA, 0x9E, 0x00),
    (0xBD, 0xC7, 0x00), (0x7A, 0xE7, 0x00), (0x43, 0xF6, 0x11), (0x26, 0xEF, 0x7E),
    (0x2C, 0xD5, 0xF6), (0x4E, 0x4E, 0x4E), (0x00, 0x00, 0x00), (0x00, 0x00, 0x00),
    // $30-$3F
    (0xFF, 0xFF, 0xFF), (0xB6, 0xE1, 0xFF), (0xCE, 0xD1, 0xFF), (0xE9, 0xC3, 0xFF),
    (0xFF, 0xBC, 0xFF), (0xFF, 0xBF, 0xEA), (0xFF, 0xC9, 0xB8), (0xFF, 0xDA, 0x99),
    (0xE8, 0xE9, 0x90), (0xCA, 0xF3, 0x92), (0xB2, 0xF8, 0xA8), (0xA8, 0xF6, 0xCA),
    (0xA8, 0xEA, 0xF6), (0xB8, 0xB8, 0xB8), (0x00, 0x00, 0x00), (0x00, 0x00, 0x00),
];

/// Canonical legal indices used when quantizing RGB (excludes `$0D` and black/gray duplicates).
const CANONICAL_INDICES: &[u8] = &[
    0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0F,
    0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B, 0x1C,
    0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2A, 0x2B, 0x2C,
    0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3A, 0x3B, 0x3C,
];

/// Return true if `idx` is a safe NES palette byte (`<= $3F` and not `$0D`).
pub fn is_legal_color(idx: u8) -> bool {
    idx <= 0x3F && idx != 0x0D
}

fn sq_dist(a: (u8, u8, u8), b: (u8, u8, u8)) -> i32 {
    let dr = a.0 as i32 - b.0 as i32;
    let dg = a.1 as i32 - b.1 as i32;
    let db = a.2 as i32 - b.2 as i32;
    dr * dr + dg * dg + db * db
}

/// Quantize an sRGB triplet to the nearest legal canonical NES palette index.
pub fn quantize_rgb(r: u8, g: u8, b: u8) -> u8 {
    let mut best = 0x0Fu8;
    let mut best_d = i32::MAX;
    for &idx in CANONICAL_INDICES {
        let d = sq_dist((r, g, b), MASTER_PALETTE[idx as usize]);
        if d < best_d {
            best_d = d;
            best = idx;
        }
    }
    best
}

/// Perceived luminance (0.0..=255.0) for a palette index, used by CRT contrast checks.
pub fn luminance(idx: u8) -> f32 {
    let (r, g, b) = MASTER_PALETTE[(idx & 0x3F) as usize];
    0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32
}

/// Extract up to 3 foreground NES palette colors from RGBA pixels and map every pixel to 0..=3.
/// Transparent pixels (`a < 128`) or pixels matching `backdrop` (when `Some`) map to index 0.
/// Pass `backdrop = None` for sprites so opaque black outlines are preserved on dark themes.
pub fn extract_subpalette(pixels_rgba: &[[u8; 4]], backdrop: Option<u8>) -> ([u8; 3], Vec<u8>) {
    let mut counts: BTreeMap<u8, usize> = BTreeMap::new();
    let quantized: Vec<Option<u8>> = pixels_rgba
        .iter()
        .map(|&[r, g, b, a]| {
            if a < 128 {
                None
            } else {
                let q = quantize_rgb(r, g, b);
                if backdrop == Some(q) {
                    None
                } else {
                    *counts.entry(q).or_insert(0) += 1;
                    Some(q)
                }
            }
        })
        .collect();

    let mut ranked: Vec<(u8, usize)> = counts.into_iter().collect();
    // Sort by frequency descending, then palette index ascending for determinism.
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut colors = [0x0Fu8, 0x10u8, 0x20u8];
    let chosen_len = ranked.len().min(3);
    for (i, &(idx, _)) in ranked.iter().take(chosen_len).enumerate() {
        colors[i] = idx;
    }
    // Sort chosen colors by luminance descending so 1=brightest, 2=mid, 3=darkest matches theme BG palettes.
    colors[..chosen_len].sort_by(|&a, &b| luminance(b).total_cmp(&luminance(a)));

    let mapped = quantized
        .into_iter()
        .map(|q_opt| match q_opt {
            None => 0u8,
            Some(q) => {
                let rgb = MASTER_PALETTE[q as usize];
                let mut best_i = 0usize;
                let mut best_d = i32::MAX;
                for i in 0..chosen_len.max(1) {
                    let d = sq_dist(rgb, MASTER_PALETTE[colors[i] as usize]);
                    if d < best_d {
                        best_d = d;
                        best_i = i;
                    }
                }
                (best_i + 1) as u8
            }
        })
        .collect();

    (colors, mapped)
}

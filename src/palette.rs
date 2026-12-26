//! 64-entry NTSC 2C02 NES master palette, RGB quantization, and CRT luma helpers.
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

fn srgb_to_linear(v: u8) -> f32 {
    let c = v as f32 / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

/// Convert an sRGB triplet into perceptual OKLab `(L, a, b)` coordinates.
pub fn rgb_to_oklab(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let (lr, lg, lb) = (srgb_to_linear(r), srgb_to_linear(g), srgb_to_linear(b));
    let l = (0.412_221_47 * lr + 0.536_332_54 * lg + 0.051_445_99 * lb).cbrt();
    let m = (0.211_903_5 * lr + 0.680_699_5 * lg + 0.107_396_96 * lb).cbrt();
    let s = (0.088_302_46 * lr + 0.281_718_84 * lg + 0.629_978_7 * lb).cbrt();
    (
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_05 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_04 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    )
}

/// Squared Euclidean distance between two OKLab colors.
pub fn oklab_dist_sq(a: (f32, f32, f32), b: (f32, f32, f32)) -> f32 {
    let (dl, da, db) = (a.0 - b.0, a.1 - b.1, a.2 - b.2);
    dl * dl + da * da + db * db
}

fn nes_oklab(idx: u8) -> (f32, f32, f32) {
    let (r, g, b) = MASTER_PALETTE[(idx & 0x3F) as usize];
    rgb_to_oklab(r, g, b)
}

type Lab = (f32, f32, f32);

fn canonical_oklab() -> &'static [(u8, Lab)] {
    static CACHE: std::sync::OnceLock<Vec<(u8, Lab)>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| {
        CANONICAL_INDICES
            .iter()
            .map(|&idx| {
                let (r, g, b) = MASTER_PALETTE[(idx & 0x3F) as usize];
                (idx, rgb_to_oklab(r, g, b))
            })
            .collect()
    })
}

/// Quantize an sRGB triplet to the perceptually nearest legal canonical NES palette index.
pub fn quantize_rgb(r: u8, g: u8, b: u8) -> u8 {
    let target = rgb_to_oklab(r, g, b);
    let mut best = 0x0Fu8;
    let mut best_d = f32::INFINITY;
    for &(idx, lab) in canonical_oklab() {
        let d = oklab_dist_sq(target, lab);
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
/// When more than 3 NES colors are present, picks the dominant color first, then balances frequency
/// against OKLab separation so small high-contrast eyes and outlines survive quantization.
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
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut colors = [0x20u8, 0x10u8, 0x0Fu8];
    let chosen_len = ranked.len().min(3);
    if ranked.len() <= 3 {
        for (i, &(idx, _)) in ranked.iter().take(chosen_len).enumerate() {
            colors[i] = idx;
        }
    } else {
        colors[0] = ranked[0].0;
        let mut picked = 1usize;
        while picked < 3 {
            let mut best_idx = ranked[0].0;
            let mut best_score = -1.0f32;
            for &(cand, count) in &ranked {
                if colors[..picked].contains(&cand) {
                    continue;
                }
                let c_lab = nes_oklab(cand);
                let min_d = colors[..picked]
                    .iter()
                    .map(|&p| oklab_dist_sq(c_lab, nes_oklab(p)))
                    .fold(f32::INFINITY, f32::min);
                let score = (count as f32).sqrt() * min_d;
                if score > best_score {
                    best_score = score;
                    best_idx = cand;
                }
            }
            colors[picked] = best_idx;
            picked += 1;
        }
    }
    // Sort chosen colors by luminance descending so 1=brightest, 2=mid, 3=darkest matches theme BG palettes.
    colors[..chosen_len].sort_by(|&a, &b| luminance(b).total_cmp(&luminance(a)));

    let chosen_labs: Vec<(f32, f32, f32)> = colors[..chosen_len.max(1)].iter().map(|&c| nes_oklab(c)).collect();
    let mapped = quantized
        .into_iter()
        .map(|q_opt| match q_opt {
            None => 0u8,
            Some(q) => {
                let target = nes_oklab(q);
                let mut best_i = 0usize;
                let mut best_d = f32::INFINITY;
                for (i, &lab) in chosen_labs.iter().enumerate() {
                    let d = oklab_dist_sq(target, lab);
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

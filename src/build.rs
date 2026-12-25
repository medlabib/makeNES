//! Deterministic NROM ROM builder invoking ca65 + ld65.
use crate::art;
use crate::chr;
use crate::level::Level;
use crate::spec::GameSpec;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

const ENGINE_ASM: &str = include_str!("../asm/engine.s");
const NROM_CFG: &str = include_str!("../asm/nrom.cfg");

static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

pub struct BuildOutput {
    pub rom: Vec<u8>,
    pub dbg: String,
    pub sha256: String,
    pub bg_tiles: usize,
    pub spr_tiles: usize,
    pub levels: usize,
}

fn format_bytes(out: &mut String, label: &str, data: &[u8]) {
    let _ = writeln!(out, "{label}:");
    for chunk in data.chunks(16) {
        out.push_str("    .byte ");
        for (i, b) in chunk.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            let _ = write!(out, "${b:02X}");
        }
        out.push('\n');
    }
}

fn format_sym_table(out: &mut String, label: &str, count: usize, prefix: &str, hi: bool) {
    let _ = write!(out, "{label}: .byte ");
    for i in 0..count {
        if i > 0 {
            out.push_str(", ");
        }
        let op = if hi { '>' } else { '<' };
        let _ = write!(out, "{op}{prefix}{i}");
    }
    out.push('\n');
}

fn format_u8_table(out: &mut String, label: &str, vals: &[u8]) {
    let _ = write!(out, "{label}: .byte ");
    for (i, v) in vals.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let _ = write!(out, "${v:02X}");
    }
    out.push('\n');
}

fn make_temp_dir(prefix: &str) -> Result<PathBuf, String> {
    let id = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("{prefix}_{}_{id}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).map_err(|e| format!("failed to create temp dir {}: {e}", dir.display()))?;
    Ok(dir)
}

fn emit_data_inc(spec: &GameSpec, chr: &chr::ChrData, levels: &[Level]) -> String {
    let mut s = String::with_capacity(16384);
    let title = spec.title.replace('"', "").replace('\\', "");
    let _ = writeln!(s, "TITLE_STR: .byte \"{title}\", 0\n");

    format_bytes(&mut s, "PALETTES", &chr.palettes);
    s.push('\n');

    format_u8_table(&mut s, "MT_TL", &chr.mt_tl);
    format_u8_table(&mut s, "MT_TR", &chr.mt_tr);
    format_u8_table(&mut s, "MT_BL", &chr.mt_bl);
    format_u8_table(&mut s, "MT_BR", &chr.mt_br);
    format_u8_table(&mut s, "MT_COL", &art::MT_COLLISION);
    format_u8_table(&mut s, "MT_PAL", &art::MT_PALETTE);
    s.push('\n');

    let n = levels.len();
    let cols: Vec<u8> = levels.iter().map(|l| l.cols() as u8).collect();
    let maxcam_lo: Vec<u8> = levels.iter().map(|l| ((l.cols().saturating_sub(16)) * 16 & 0xFF) as u8).collect();
    let maxcam_hi: Vec<u8> = levels.iter().map(|l| (((l.cols().saturating_sub(16)) * 16 >> 8) & 0xFF) as u8).collect();
    let start_col: Vec<u8> = levels.iter().map(|l| l.start.0).collect();
    let start_row: Vec<u8> = levels.iter().map(|l| l.start.1).collect();

    format_sym_table(&mut s, "LVL_DATA_LO", n, "LVL_DATA_", false);
    format_sym_table(&mut s, "LVL_DATA_HI", n, "LVL_DATA_", true);
    format_u8_table(&mut s, "LVL_COLS", &cols);
    format_u8_table(&mut s, "LVL_MAXCAM_LO", &maxcam_lo);
    format_u8_table(&mut s, "LVL_MAXCAM_HI", &maxcam_hi);
    format_sym_table(&mut s, "LVL_ENT_LO", n, "LVL_ENT_", false);
    format_sym_table(&mut s, "LVL_ENT_HI", n, "LVL_ENT_", true);
    format_u8_table(&mut s, "LVL_START_COL", &start_col);
    format_u8_table(&mut s, "LVL_START_ROW", &start_row);
    s.push('\n');

    for (i, lv) in levels.iter().enumerate() {
        format_bytes(&mut s, &format!("LVL_DATA_{i}"), &lv.encode());
        let mut ent_bytes = Vec::with_capacity(lv.ents.len() * 2 + 1);
        for &(c, r) in &lv.ents {
            ent_bytes.push(c);
            ent_bytes.push(r);
        }
        ent_bytes.push(0xFF);
        format_bytes(&mut s, &format!("LVL_ENT_{i}"), &ent_bytes);
        s.push('\n');
    }
    s
}

pub fn build_rom(
    spec: &GameSpec,
    custom_levels: Option<Vec<Level>>,
    source_dir: Option<&Path>,
) -> Result<BuildOutput, String> {
    spec.validate()?;

    let levels = match custom_levels {
        Some(ls) => {
            if ls.is_empty() || ls.len() > 4 {
                return Err(format!("custom levels count must be 1..=4, got {}", ls.len()));
            }
            ls
        }
        None => (0..spec.levels as usize)
            .map(|i| Level::generate(spec.seed, i, spec.screens as usize, !spec.enemies.is_empty()))
            .collect(),
    };

    let chr = chr::build_chr(spec)?;
    let (workdir, cleanup) = match source_dir {
        Some(p) => {
            fs::create_dir_all(p).map_err(|e| format!("failed to create {}: {e}", p.display()))?;
            (p.to_path_buf(), false)
        }
        None => (make_temp_dir("nes_forge_build")?, true),
    };

    let res = (|| -> Result<BuildOutput, String> {
        let config_inc = format!("MIRRORING = 1\nNUM_LEVELS = {}\n", levels.len());
        let data_inc = emit_data_inc(spec, &chr, &levels);

        fs::write(workdir.join("engine.s"), ENGINE_ASM).map_err(|e| format!("write engine.s: {e}"))?;
        fs::write(workdir.join("nrom.cfg"), NROM_CFG).map_err(|e| format!("write nrom.cfg: {e}"))?;
        fs::write(workdir.join("chr.bin"), &chr.chr).map_err(|e| format!("write chr.bin: {e}"))?;
        fs::write(workdir.join("config.inc"), config_inc).map_err(|e| format!("write config.inc: {e}"))?;
        fs::write(workdir.join("data.inc"), data_inc).map_err(|e| format!("write data.inc: {e}"))?;

        let ca65 = Command::new("ca65")
            .args(["-g", "-o", "engine.o", "engine.s"])
            .current_dir(&workdir)
            .output()
            .map_err(|e| format!("failed to run ca65 (install cc65): {e}"))?;
        if !ca65.status.success() {
            return Err(format!("ca65 failed:\n{}", String::from_utf8_lossy(&ca65.stderr)));
        }

        let ld65 = Command::new("ld65")
            .args(["-C", "nrom.cfg", "--dbgfile", "game.dbg", "-o", "game.nes", "engine.o"])
            .current_dir(&workdir)
            .output()
            .map_err(|e| format!("failed to run ld65 (install cc65): {e}"))?;
        if !ld65.status.success() {
            return Err(format!("ld65 failed:\n{}", String::from_utf8_lossy(&ld65.stderr)));
        }

        let rom = fs::read(workdir.join("game.nes")).map_err(|e| format!("read game.nes: {e}"))?;
        let dbg = fs::read_to_string(workdir.join("game.dbg")).map_err(|e| format!("read game.dbg: {e}"))?;
        let sha256 = sha256_hex(&rom);
        Ok(BuildOutput {
            rom,
            dbg,
            sha256,
            bg_tiles: chr.bg_tiles_used,
            spr_tiles: chr.spr_tiles_used,
            levels: levels.len(),
        })
    })();

    if cleanup {
        let _ = fs::remove_dir_all(&workdir);
    }
    res
}

/// Pure-Rust SHA-256 returning lowercase hex.
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (hv, v) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *hv = hv.wrapping_add(v);
        }
    }
    let mut out = String::with_capacity(64);
    for hv in h {
        let _ = write!(out, "{hv:08x}");
    }
    out
}

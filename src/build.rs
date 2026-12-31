//! Deterministic NROM, UxROM (Mapper 2), UNROM 512 (Mapper 30), and MMC3 (Mapper 4) ROM builder invoking ca65 + ld65.
use crate::chr;
use crate::level::Level;
use crate::png_import::AssetOverrides;
use crate::spec::GameSpec;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::Command;

const MECHANICS_INC: &str = include_str!("../asm/mechanics.inc");
const STORY_RUNTIME_INC: &str = include_str!("../asm/story_runtime.inc");
const STAGE_A_COMMON_INC: &str = include_str!("../asm/stage_a_common.inc");
const MMC3_RUNTIME_INC: &str = include_str!("../asm/mmc3_runtime.inc");
const NROM_CFG: &str = include_str!("../asm/nrom.cfg");

pub struct BuildOutput {
    pub rom: Vec<u8>,
    pub dbg: String,
    pub sha256: String,
    pub bg_tiles: usize,
    pub spr_tiles: usize,
    pub levels: usize,
    pub mapper: String,
    pub genre: String,
    pub palettes: [u8; 32],
    pub level_issues: Vec<String>,
    pub story_issues: Vec<String>,
    pub level_diagnostics: Vec<crate::level::LevelIssue>,
    pub story_diagnostics: Vec<crate::story::StoryIssue>,
    pub authoring_notes: Vec<String>,
    pub level_widths: Vec<usize>,
    pub level_source: &'static str,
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

fn build_screen_art_attrs(col: u8, row: u8, w: u8, h: u8, map: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let wt = w as usize;
    let ht = h as usize;
    for ry in 0..ht {
        for rx in 0..wt {
            if map[ry * wt + rx] == 0 {
                continue;
            }
            let r = row as usize + ry;
            let c = col as usize + rx;
            let attr_lo = (0xC0 + ((r >> 2) << 3) + (c >> 2)) as u8;
            let quad = (((r & 2) != 0) as u8) * 2 + (((c & 2) != 0) as u8);
            let exists = out.as_chunks::<2>().0.iter().any(|p| p[0] == attr_lo && p[1] == quad);
            if !exists {
                out.push(attr_lo);
                out.push(quad);
            }
        }
    }
    out.push(0);
    out
}

/// Choose a valid power-of-2 16 KB PRG bank count for UNROM 512 (4, 8, 16, or 32).
pub fn choose_prg_banks(num_levels: usize) -> usize {
    // Bank 0 holds 8 KB CHR_DATA (up to 6 levels fit in remaining 8 KB);
    // banks 1..=N-2 hold up to 12 levels each; last bank is fixed CODE/RODATA.
    let mut banks = 4usize;
    while banks < 32 {
        let cap = 6 + (banks - 2) * 12;
        if num_levels <= cap {
            return banks;
        }
        banks *= 2;
    }
    32
}

/// Assign each level index to a switchable 16 KB PRG bank (UxROM and UNROM 512).
pub fn level_banks(num_levels: usize) -> Vec<u8> {
    (0..num_levels)
        .map(|i| {
            if i < 6 {
                0
            } else {
                (1 + (i - 6) / 12) as u8
            }
        })
        .collect()
}

/// Assign each level index to a switchable 8 KB PRG bank (MMC3 / Mapper 4, 7 levels per 8 KB bank).
pub fn mmc3_level_banks(num_levels: usize) -> Vec<u8> {
    (0..num_levels).map(|i| (i / 7) as u8).collect()
}

fn make_mmc3_cfg(prg_banks_16k: usize, chr_banks_8k: usize) -> String {
    let switch_8k = prg_banks_16k * 2 - 2;
    let chr_size = chr_banks_8k * 0x2000;
    let mut s = String::new();
    s.push_str("MEMORY {\n");
    s.push_str("    ZP:   start = $0000, size = $0100, type = rw, file = \"\";\n");
    s.push_str("    OAMM: start = $0200, size = $0100, type = rw, file = \"\";\n");
    s.push_str("    RAM:  start = $0300, size = $0100, type = rw, file = \"\";\n");
    s.push_str("    LVL:  start = $0400, size = $0400, type = rw, file = \"\";\n");
    s.push_str("    SRAM: start = $6000, size = $2000, type = rw, file = \"\";\n");
    s.push_str("    HDR:  start = $0000, size = $0010, type = ro, file = %O, fill = yes;\n");
    for b in 0..switch_8k {
        let _ = writeln!(s, "    PRG{b}: start = $8000, size = $2000, type = ro, file = %O, fill = yes, fillval = $FF;");
    }
    s.push_str("    FIX:  start = $C000, size = $4000, type = ro, file = %O, fill = yes, fillval = $FF;\n");
    let _ = writeln!(s, "    CHR:  start = $0000, size = ${chr_size:04X}, type = ro, file = %O, fill = yes;");
    s.push_str("}\nSEGMENTS {\n");
    s.push_str("    ZEROPAGE: load = ZP,   type = zp;\n");
    s.push_str("    OAM:      load = OAMM, type = bss, align = $100;\n");
    s.push_str("    BSS:      load = RAM,  type = bss;\n");
    s.push_str("    LEVEL:    load = LVL,  type = bss;\n");
    s.push_str("    HEADER:   load = HDR,  type = ro;\n");
    for b in 0..switch_8k {
        let _ = writeln!(s, "    BANK{b}:    load = PRG{b}, type = ro, optional = yes;");
    }
    s.push_str("    CODE:     load = FIX,  type = ro;\n");
    s.push_str("    RODATA:   load = FIX,  type = ro;\n");
    s.push_str("    DMC:      load = FIX,  type = ro, start = $FC00, optional = yes;\n");
    s.push_str("    VECTORS:  load = FIX,  type = ro, start = $FFFA;\n");
    s.push_str("    CHARS:    load = CHR,  type = ro;\n");
    s.push_str("}\n");
    s
}

fn make_banked_chr_ram_cfg(prg_banks: usize) -> String {
    let mut s = String::new();
    s.push_str("MEMORY {\n");
    s.push_str("    ZP:   start = $0000, size = $0100, type = rw, file = \"\";\n");
    s.push_str("    OAMM: start = $0200, size = $0100, type = rw, file = \"\";\n");
    s.push_str("    RAM:  start = $0300, size = $0100, type = rw, file = \"\";\n");
    s.push_str("    LVL:  start = $0400, size = $0400, type = rw, file = \"\";\n");
    s.push_str("    HDR:  start = $0000, size = $0010, type = ro, file = %O, fill = yes;\n");
    for b in 0..prg_banks - 1 {
        let _ = writeln!(s, "    PRG{b}: start = $8000, size = $4000, type = ro, file = %O, fill = yes, fillval = $FF;");
    }
    s.push_str("    FIX:  start = $C000, size = $4000, type = ro, file = %O, fill = yes, fillval = $FF;\n");
    s.push_str("}\nSEGMENTS {\n");
    s.push_str("    ZEROPAGE: load = ZP,   type = zp;\n");
    s.push_str("    OAM:      load = OAMM, type = bss, align = $100;\n");
    s.push_str("    BSS:      load = RAM,  type = bss;\n");
    s.push_str("    LEVEL:    load = LVL,  type = bss;\n");
    s.push_str("    HEADER:   load = HDR,  type = ro;\n");
    s.push_str("    CHRDATA:  load = PRG0, type = ro;\n");
    for b in 0..prg_banks - 1 {
        let _ = writeln!(s, "    BANK{b}:    load = PRG{b}, type = ro, optional = yes;");
    }
    s.push_str("    CODE:     load = FIX,  type = ro;\n");
    s.push_str("    RODATA:   load = FIX,  type = ro;\n");
    s.push_str("    VECTORS:  load = FIX,  type = ro, start = $FFFA;\n");
    s.push_str("}\n");
    s
}

fn emit_data_inc(
    spec: &GameSpec,
    chr: &chr::ChrData,
    level_palettes: &[[u8; 32]],
    levels: &[Level],
    bank_map: Option<&[u8]>,
) -> Result<String, String> {
    let mut s = String::with_capacity(20480);
    let mut title_bytes = spec.title.as_bytes().to_vec();
    title_bytes.push(0);
    format_bytes(&mut s, "TITLE_STR", &title_bytes);
    let mut story_bytes = spec.story_line.as_deref().unwrap_or("").as_bytes().to_vec();
    story_bytes.push(0);
    format_bytes(&mut s, "STORY_STR", &story_bytes);
    let mut npc_bytes = spec.npc_text.as_deref().unwrap_or("SEEK THE KEY AND THE EXIT!").as_bytes().to_vec();
    npc_bytes.push(0);
    format_bytes(&mut s, "NPC_STR", &npc_bytes);
    let mut end_bytes = spec.ending_text.as_deref().unwrap_or("PEACE RETURNS TO THE REALM!").as_bytes().to_vec();
    end_bytes.push(0);
    format_bytes(&mut s, "END_STR", &end_bytes);
    s.push('\n');
    s.push_str(&crate::story::emit_story_inc(spec)?);

    let title_row: u8 = match crate::engine::map_genre(&spec.genre) {
        "platformer" => 8,
        "top-down" | "shmup" => 4,
        _ => 2,
    };
    let title_col: u8 = (32u8.saturating_sub(chr.title_art_w)) / 2;
    let end_row: u8 = 2;
    let end_col: u8 = (32u8.saturating_sub(chr.ending_art_w)) / 2;
    let title_attrs = build_screen_art_attrs(title_col, title_row, chr.title_art_w, chr.title_art_h, &chr.title_art_map);
    let end_attrs = build_screen_art_attrs(end_col, end_row, chr.ending_art_w, chr.ending_art_h, &chr.ending_art_map);
    let _ = writeln!(s, "TITLE_ART_W = {}", chr.title_art_w);
    let _ = writeln!(s, "TITLE_ART_H = {}", chr.title_art_h);
    let _ = writeln!(s, "TITLE_ART_ROW = {title_row}");
    let _ = writeln!(s, "TITLE_ART_COL = {title_col}");
    format_bytes(&mut s, "TITLE_ART_MAP", &chr.title_art_map);
    format_bytes(&mut s, "TITLE_ART_ATTRS", &title_attrs);
    let _ = writeln!(s, "END_ART_W = {}", chr.ending_art_w);
    let _ = writeln!(s, "END_ART_H = {}", chr.ending_art_h);
    let _ = writeln!(s, "END_ART_ROW = {end_row}");
    let _ = writeln!(s, "END_ART_COL = {end_col}");
    format_bytes(&mut s, "END_ART_MAP", &chr.ending_art_map);
    format_bytes(&mut s, "END_ART_ATTRS", &end_attrs);
    s.push('\n');

    let music_spec = match spec.music {
        Some(ref m) => m.clone(),
        None => crate::music::default_music_for_genre(&spec.genre),
    };
    s.push_str(&crate::music::emit_music_inc(&music_spec, &spec.genre)?);
    s.push('\n');

    s.push_str("PALETTES:\n");
    for (i, pal) in level_palettes.iter().enumerate() {
        format_bytes(&mut s, &format!("PALETTES_{i}"), pal);
    }
    format_sym_table(&mut s, "LVL_PAL_LO", level_palettes.len(), "PALETTES_", false);
    format_sym_table(&mut s, "LVL_PAL_HI", level_palettes.len(), "PALETTES_", true);
    s.push('\n');

    format_u8_table(&mut s, "MT_TL", &chr.mt_tl);
    format_u8_table(&mut s, "MT_TR", &chr.mt_tr);
    format_u8_table(&mut s, "MT_BL", &chr.mt_bl);
    format_u8_table(&mut s, "MT_BR", &chr.mt_br);
    format_u8_table(&mut s, "MT_COL", &chr.mt_col);
    format_u8_table(&mut s, "MT_PAL", &chr.mt_pal);
    s.push('\n');

    if let Some(m) = &spec.mechanics {
        let ticks = m.phase_table();
        if !ticks.is_empty() {
            format_bytes(&mut s, "BOSS_TICKS", &ticks);
        }
    }
    let n = levels.len();
    if let Some(songs) = crate::stage::song_table(&spec.stage_overrides, &spec.genre, n) {
        format_u8_table(&mut s, "LVL_SONG", &songs);
    }
    if let Some(goals) = crate::stage::collect_table(&spec.stage_overrides, n) {
        format_u8_table(&mut s, "LVL_COLLECT_GOAL", &goals);
    }
    if let Some(intervals) = crate::stage::enemy_fire_table(&spec.stage_overrides, n) {
        format_u8_table(&mut s, "LVL_ENEMY_FIRE", &intervals);
    }
    let cols: Vec<u8> = levels.iter().map(|l| l.cols() as u8).collect();
    let maxcam_lo: Vec<u8> = levels.iter().map(|l| (((l.cols().saturating_sub(16)) * 16) & 0xFF) as u8).collect();
    let maxcam_hi: Vec<u8> = levels.iter().map(|l| ((((l.cols().saturating_sub(16)) * 16) >> 8) & 0xFF) as u8).collect();
    let start_col: Vec<u8> = levels.iter().map(|l| l.start.0).collect();
    let start_row: Vec<u8> = levels.iter().map(|l| l.start.1).collect();

    if let Some(bm) = bank_map {
        format_u8_table(&mut s, "LVL_BANK", bm);
    }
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
        if let Some(bm) = bank_map {
            let _ = writeln!(s, ".segment \"BANK{}\"", bm[i]);
        }
        format_bytes(&mut s, &format!("LVL_DATA_{i}"), &lv.encode());
        let mut ent_bytes = Vec::with_capacity(lv.ents.len() * 2 + 1);
        for &(c, r) in &lv.ents {
            ent_bytes.push(c);
            ent_bytes.push(spec.mechanics.as_ref().map_or(r, |m| m.spawn(r)));
        }
        ent_bytes.push(0xFF);
        format_bytes(&mut s, &format!("LVL_ENT_{i}"), &ent_bytes);
        s.push('\n');
    }
    if bank_map.is_some() {
        s.push_str(".segment \"RODATA\"\n");
    }
    Ok(s)
}

fn run_tool(bin: &str, args: &[&str], workdir: &Path) -> Result<(), String> {
    let out = Command::new(bin)
        .args(args)
        .current_dir(workdir)
        .output()
        .map_err(|e| format!("failed to run {bin}: {e}"))?;
    if !out.status.success() {
        return Err(format!("{bin} failed:\n{}", String::from_utf8_lossy(&out.stderr)));
    }
    Ok(())
}

pub fn build_rom(
    spec: &GameSpec,
    custom_levels: Option<Vec<Level>>,
    source_dir: Option<&Path>,
) -> Result<BuildOutput, String> {
    build_rom_with_assets(spec, custom_levels, None, source_dir)
}

pub fn build_rom_with_assets(
    spec: &GameSpec,
    custom_levels: Option<Vec<Level>>,
    overrides: Option<&AssetOverrides>,
    source_dir: Option<&Path>,
) -> Result<BuildOutput, String> {
    build_rom_with_tools(spec, custom_levels, overrides, source_dir, "ca65", "ld65")
}

/// Compiler's exact stage selection before stage-specific spawn overrides.
pub(crate) fn resolve_levels(
    spec: &GameSpec, custom_levels: Option<Vec<Level>>,
) -> Result<(Vec<Level>, &'static str), String> {
    spec.validate()?;

    let level_source = if custom_levels.is_some() { "authored" } else { "generated" };
    let levels = match custom_levels {
        Some(ls) => {
            if ls.is_empty() || ls.len() > 16 {
                return Err(format!("custom levels count must be 1..=16, got {}", ls.len()));
            }
            if spec.mapper == "nrom" && ls.len() > 4 {
                return Err("NROM holds at most 4 levels; use mapper 'unrom512' or 'uxrom'".into());
            }
            if spec.genre == "shmup" && ls.iter().any(|l| l.cols() < 32) {
                return Err("shmup levels must be at least 32 columns wide (2 screens)".into());
            }
            ls
        }
        None => (0..spec.levels as usize)
            .map(|i| {
                Level::generate_campaign_level(
                    &spec.genre,
                    spec.seed,
                    i,
                    spec.levels as usize,
                    spec.screens as usize,
                    !spec.enemies.is_empty(),
                )
            })
            .collect(),
    };

    Ok((levels, level_source))
}

pub(crate) struct PreparedCampaign {
    pub levels: Vec<Level>,
    pub level_issues: Vec<String>,
    pub story_issues: Vec<String>,
    pub issues: Vec<crate::level::LevelIssue>,
    pub story_diagnostics: Vec<crate::story::StoryIssue>,
    pub authoring_notes: Vec<String>,
}

/// Shared compiler and MCP preflight diagnostics. No assembler or filesystem writes.
pub(crate) fn prepare_campaign(
    spec: &GameSpec, mut levels: Vec<Level>, level_source: &str,
) -> Result<PreparedCampaign, String> {
    crate::stage::apply_enemy_overrides(&spec.stage_overrides, &mut levels)?;
    let mut issues = crate::level::lint_campaign(
        &levels, &spec.genre, spec.room_cols, spec.rules.as_ref(), spec.mechanics.as_ref(),
    );
    issues.extend(crate::stage::collect_issues(&spec.stage_overrides, &levels));
    // A stage that exceeds the runtime table would silently lose its last spawns.
    if let Some(issue) = issues.iter().find(|issue| matches!(issue.kind, "entity_limit" | "mechanics")) {
        return Err(issue.format_issue());
    }
    let level_issues = issues.iter().map(|issue| issue.format_issue()).collect();
    let max_rooms = levels.iter().map(|l| (l.cols() / 16) as u8).max().unwrap_or(spec.screens);
    let story_diagnostics = crate::story::analyze_story_graph_for_levels(spec, levels.len(), max_rooms);
    let story_issues = story_diagnostics.iter().map(|issue| issue.format_issue()).collect();
    let mut authoring_notes = Vec::new();
    if level_source == "authored" && levels.len() != usize::from(spec.levels) {
        authoring_notes.push(format!("authored level count {} overrides GameSpec.levels {}", levels.len(), spec.levels));
    }
    if spec.level_themes.len() > levels.len() {
        authoring_notes.push("level_themes entries beyond the compiled level count are unused".into());
    }
    if crate::engine::map_genre(&spec.genre) != "top-down" {
        if spec.room_cols.is_some() {
            authoring_notes.push("room_cols is only used by top-down rooms".into());
        }
        if spec.npc_text.is_some() {
            authoring_notes.push("npc_text is only displayed by top-down NPCs".into());
        }
    }
    if spec.genre == "tactics" {
        authoring_notes.push("tactics uses one fixed 16-column grid per stage; screens does not extend it".into());
    }
    if spec.collectibles.len() > 1 {
        authoring_notes.push("only collectibles[0] supplies the item sprite".into());
    }
    if level_source == "authored" && spec.genre == "pseudo3d" {
        authoring_notes.push("pseudo3d uses the engine's procedural road; authored grids do not define road geometry".into());
    }

    Ok(PreparedCampaign { levels, level_issues, story_issues, issues, story_diagnostics, authoring_notes })
}

pub fn build_rom_with_tools(
    spec: &GameSpec,
    custom_levels: Option<Vec<Level>>,
    overrides: Option<&AssetOverrides>,
    source_dir: Option<&Path>,
    ca65_bin: &str,
    ld65_bin: &str,
) -> Result<BuildOutput, String> {
    let (levels, level_source) = resolve_levels(spec, custom_levels)?;
    let PreparedCampaign { levels, level_issues, story_issues, issues, story_diagnostics, authoring_notes } =
        prepare_campaign(spec, levels, level_source)?;

    let chr = chr::build_chr(spec, overrides)?;
    let level_palettes = chr::build_level_palettes(spec, overrides, levels.len())?;
    let (workdir, cleanup) = match source_dir {
        Some(p) => {
            fs::create_dir_all(p).map_err(crate::io_err)?;
            (p.to_path_buf(), false)
        }
        None => (crate::make_private_temp_dir("makenes_build")?, true),
    };

    let asm_src = crate::engine::get(&spec.genre)?.assembly;
    let is_m2 = spec.mapper == "uxrom";
    let is_m30 = spec.mapper == "unrom512";
    let banked_chr_ram = is_m2 || is_m30;
    let is_m4 = spec.mapper == "mmc3";
    let prg_banks = if is_m2 {
        8
    } else if is_m30 {
        choose_prg_banks(levels.len())
    } else if is_m4 {
        4
    } else {
        2
    };
    let chr_banks = if is_m4 { 2usize } else { 1usize };
    let bank_map = if banked_chr_ram {
        Some(level_banks(levels.len()))
    } else if is_m4 {
        Some(mmc3_level_banks(levels.len()))
    } else {
        None
    };
    let cfg_src = if banked_chr_ram {
        make_banked_chr_ram_cfg(prg_banks)
    } else if is_m4 {
        make_mmc3_cfg(prg_banks, chr_banks)
    } else {
        NROM_CFG.to_string()
    };
    let chr_bytes: Vec<u8> = if is_m4 {
        chr::build_mmc3_chr_rom(&chr)?
    } else {
        chr.chr.to_vec()
    };

    let res = (|| -> Result<BuildOutput, String> {
        let mut config_inc = format!(
            "MIRRORING = {}\nNUM_LEVELS = {}\nROOM_COLS = {}\n",
            spec.mirroring_bit(),
            levels.len(),
            spec.room_cols.unwrap_or(0)
        );
        // Export compiler accounting in the ld65 debug map only. These are
        // absolute constants, not data or instructions in the cartridge.
        let _ = writeln!(config_inc, "MN_BUDGET_BG_USED = {}\nMN_BUDGET_BG_LIMIT = {}\nMN_BUDGET_SPR_USED = {}\nMN_BUDGET_OAM_LIMIT = {}", chr.bg_tiles_used, spec.tile_budget, chr.spr_tiles_used, spec.sprite_budget);
        config_inc.push_str(".export MN_BUDGET_BG_USED, MN_BUDGET_BG_LIMIT, MN_BUDGET_SPR_USED, MN_BUDGET_OAM_LIMIT\n");
        if banked_chr_ram || is_m4 {
            let _ = writeln!(config_inc, "PRG_BANKS = {prg_banks}");
        }
        if is_m4 {
            let _ = writeln!(config_inc, "CHR_BANKS = {chr_banks}");
        }
        if crate::engine::map_genre(&spec.genre) == "top-down" {
            let _ = writeln!(config_inc, "MAX_ENT = {}", crate::level::TD_MAX_ENTITIES);
        }
        if spec.stage_overrides.iter().any(|stage| stage.song.is_some()) {
            config_inc.push_str("STAGE_SONGS = 1\n");
        }
        if spec.stage_overrides.iter().any(|stage| stage.collect_goal.is_some()) {
            config_inc.push_str("COLLECT_GOAL = 0\nSTAGE_COLLECT_GOALS = 1\n");
        }
        if spec.stage_overrides.iter().any(|stage| stage.enemy_fire_interval.is_some()) {
            config_inc.push_str("STAGE_ENEMY_FIRE = 1\n");
        }
        if spec.cutscenes.iter().any(|c| c.flag_req.is_some()) {
            config_inc.push_str("CONDITIONAL_CUTSCENES = 1\n");
        }
        config_inc.push_str(&crate::rules::emit_rules_config(spec));
        if let Some(m) = &spec.mechanics {
            m.emit(&mut config_inc);
        }
        let data_inc = emit_data_inc(spec, &chr, &level_palettes, &levels, bank_map.as_deref())?;

        let write = |name: &str, bytes: &[u8]| -> Result<(), String> {
            fs::write(workdir.join(name), bytes).map_err(crate::io_err)
        };
        write("engine.s", asm_src.as_bytes())?;
        if matches!(spec.genre.as_str(), "jrpg" | "tactics" | "run-and-gun") {
            write("topdown.s", include_bytes!("../asm/topdown.s"))?;
            if spec.genre == "jrpg" {
                write("jrpg_runtime.inc", include_bytes!("../asm/jrpg_runtime.inc"))?;
            } else if spec.genre == "tactics" {
                write("tactics_runtime.inc", include_bytes!("../asm/tactics_runtime.inc"))?;
            } else {
                write("rungun_runtime.inc", include_bytes!("../asm/rungun_runtime.inc"))?;
            }
        }
        if spec.genre == "brawler" {
            write("platformer.s", include_bytes!("../asm/platformer.s"))?;
            write("brawler_runtime.inc", include_bytes!("../asm/brawler_runtime.inc"))?;
        }
        write("story_runtime.inc", STORY_RUNTIME_INC.as_bytes())?;
        write("mechanics.inc", MECHANICS_INC.as_bytes())?;
        write("stage_a_common.inc", STAGE_A_COMMON_INC.as_bytes())?;
        write("mmc3_runtime.inc", MMC3_RUNTIME_INC.as_bytes())?;
        write("linker.cfg", cfg_src.as_bytes())?;
        write("chr.bin", &chr_bytes)?;
        write("config.inc", config_inc.as_bytes())?;
        write("data.inc", data_inc.as_bytes())?;

        let ca65_args: Vec<&str> = if is_m2 {
            vec!["-g", "-D", "MAPPER_2=1", "-o", "engine.o", "engine.s"]
        } else if is_m30 {
            vec!["-g", "-D", "MAPPER_30=1", "-o", "engine.o", "engine.s"]
        } else if is_m4 {
            vec!["-g", "-D", "MAPPER_4=1", "-o", "engine.o", "engine.s"]
        } else {
            vec!["-g", "-o", "engine.o", "engine.s"]
        };
        run_tool(ca65_bin, &ca65_args, &workdir)?;
        run_tool(ld65_bin, &["-C", "linker.cfg", "--dbgfile", "game.dbg", "-o", "game.nes", "engine.o"], &workdir)?;

        let rom = fs::read(workdir.join("game.nes")).map_err(crate::io_err)?;
        let dbg = fs::read_to_string(workdir.join("game.dbg")).map_err(crate::io_err)?;
        let sha256 = sha256_hex(&rom);
        Ok(BuildOutput {
            rom,
            dbg,
            sha256,
            bg_tiles: chr.bg_tiles_used,
            spr_tiles: chr.spr_tiles_used,
            levels: levels.len(),
            mapper: spec.mapper.clone(),
            genre: spec.genre.clone(),
            palettes: level_palettes[0],
            level_issues,
            story_issues,
            level_diagnostics: issues,
            story_diagnostics,
            authoring_notes,
            level_widths: levels.iter().map(Level::cols).collect(),
            level_source,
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

    for chunk in msg.as_chunks::<64>().0 {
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


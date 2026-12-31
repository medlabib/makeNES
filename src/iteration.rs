//! Read-only compiler resource accounting and agent preflight.
use crate::{budget::Budget, build, chr, level::Level, music, png_import::AssetOverrides, spec::GameSpec, validate};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// ld65 segment allocations, in bytes. Segment names are kept in lexical order.
pub fn segment_sizes(dbg: &str) -> BTreeMap<String, usize> {
    let mut segments = std::collections::BTreeMap::new();
    for line in dbg.lines().filter(|l| l.starts_with("seg\t")) {
        let mut name = "";
        let mut size = None;
        for field in line.split(',') {
            if let Some(n) = field.strip_prefix("name=") {
                name = n.trim_matches('"');
            }
            if let Some(n) = field.strip_prefix("size=0x") {
                size = usize::from_str_radix(n, 16).ok();
            }
        }
        if let Some(bytes) = size {
            segments.insert(name, bytes);
        }
    }
    segments.into_iter().map(|(name, size)| (name.to_string(), size)).collect()
}

/// Validate exactly the CHR and music compiler inputs without invoking an assembler.
pub fn audit(spec: &GameSpec, overrides: Option<&AssetOverrides>) -> Result<Value, String> {
    let (mut audit, budget) = audit_for_levels(spec, overrides, usize::from(spec.levels), None)?;
    audit["budget"] = json!(budget);
    Ok(audit)
}

pub(crate) fn audit_for_levels(spec: &GameSpec, overrides: Option<&AssetOverrides>, count: usize, maps: Option<&[Level]>) -> Result<(Value, Budget), String> {
    spec.validate()?;
    crate::stage::validate_count(&spec.stage_overrides, count)?;
    // Static campaign checks can describe a smaller authored budget deficit.
    // The standalone audit retains the original strict error contract.
    let mut tile_spec = spec.clone();
    if maps.is_some() {
        tile_spec.tile_budget = 256;
    }
    let chr = chr::build_chr(&tile_spec, overrides)?;
    let budget = Budget::for_spec(spec, count, chr.bg_tiles_used, chr.spr_tiles_used, maps);
    let palettes = chr::build_level_palettes(spec, overrides, count)?;
    let music = spec.music.clone().unwrap_or_else(|| music::default_music_for_genre(&spec.genre));
    let compiled = music::compile_music(&music, &spec.genre)?;
    let stage_songs = crate::stage::song_table(&spec.stage_overrides, &spec.genre, count);
    let stage_goals = crate::stage::collect_table(&spec.stage_overrides, count);
    let stage_enemy_fire = crate::stage::enemy_fire_table(&spec.stage_overrides, count);
    let stage_enemy_fire_bytes = stage_enemy_fire.as_ref().map_or(0, Vec::len);
    let stage_goal_bytes = stage_goals.as_ref().map_or(0, Vec::len);
    let stage_song_bytes = stage_songs.as_ref().map_or(0, Vec::len);
    let music_bytes = stage_song_bytes + 2 * music::NOTE_NAMES.len() + 2 + 3 + 24 + 3 * 4 * 64
        + compiled.win_jingle.len() + compiled.die_jingle.len() + compiled.oneup_jingle.len();
    Ok((json!({
        "passed": chr.bg_tiles_used <= usize::from(spec.tile_budget),
        "genre": spec.genre,
        "mapper": spec.mapper,
        "bg_tiles_used": chr.bg_tiles_used,
        "bg_tile_budget": spec.tile_budget,
        "sprite_tiles_used": chr.spr_tiles_used,
        "sprite_budget_runtime": spec.sprite_budget,
        "palettes": palettes,
        "stage_enemy_fire_intervals": stage_enemy_fire,
        "stage_enemy_fire_table_bytes": stage_enemy_fire_bytes,
        "stage_collect_goals": stage_goals,
        "stage_collect_table_bytes": stage_goal_bytes,
        "stage_collect_extra_zp_bytes": u8::from(stage_goal_bytes > 0),
        "music": {
            "songs": compiled.songs.len(),
            "steps_per_track": 64,
            "tempos": compiled.songs.map(|song| song.tempo),
            "table_bytes": music_bytes,
            "stage_song_table_bytes": stage_song_bytes,
            "stage_songs": stage_songs
        }
    }), budget))
}

/// Inspect a linked ROM and page through symbol names usable by replay watches.
/// The debug map is caller-supplied; its SHA identifies it but does not prove provenance.
pub fn inspect(rom: &[u8], dbg: &str, prefix: &str, offset: usize, limit: usize) -> Result<Value, String> {
    let checks = validate::validate_static(rom, Some(dbg), None, None);
    if checks[0].status != "pass" {
        return Err(checks[0].detail.clone());
    }
    let segments = segment_sizes(dbg);
    if segments.len() > 64 || segments.keys().any(|name| name.len() > 64) {
        return Err("debug map exceeds inspector segment limits".into());
    }
    let symbols = validate::parse_dbg_symbols(dbg);
    let matching: Vec<_> = symbols.iter().filter(|(name, addr)| {
        **addr < 0x800 && name.starts_with(prefix) && validate::valid_watch_symbol(name)
    }).collect();
    let page: Vec<_> = matching.iter().skip(offset).take(limit)
        .map(|(name, addr)| json!({"name":name,"address":addr})).collect();
    let next_offset = offset.saturating_add(page.len());
    Ok(json!({
        "sha256": build::sha256_hex(rom),
        "dbg_sha256": build::sha256_hex(dbg.as_bytes()),
        "rom_bytes": rom.len(),
        "mapper": (rom[6] >> 4) | (rom[7] & 0xf0),
        "prg_bytes": usize::from(rom[4]) * 16384,
        "chr_rom_bytes": usize::from(rom[5]) * 8192,
        "genre": validate::infer_genre_from_dbg(dbg),
        "linked_segment_bytes": segments,
        "budget": Budget::for_rom(rom, Some(dbg)),
        "checks": checks,
        "symbols": page,
        "matching_symbols": matching.len(),
        "next_offset": (next_offset < matching.len()).then_some(next_offset)
    }))
}


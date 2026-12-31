//! Agent-facing resource ledger; observations never change cartridge contents.
use crate::{build, iteration, level::Level, spec::GameSpec, validate};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const VERSION: u8 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Resource {
    pub unit: String,
    pub limit: u32,
    pub used: Option<u32>,
    /// Negative values are deficits; unknown and lower-bound usage have no exact margin.
    pub remaining: Option<i64>,
    pub evidence: String,
    pub status: String,
    pub recommendation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Budget {
    pub version: u8,
    pub mapper: u8,
    pub prg_banks_16k: u8,
    pub rom_sha256: Option<String>,
    pub dbg_sha256: Option<String>,
    pub replay_sha256: Option<String>,
    pub replay_complete: Option<bool>,
    pub replay_frames: Option<u32>,
    pub min_vblank_slack_dots: Option<i32>,
    pub resources: BTreeMap<String, Resource>,
}

fn resource(used: Option<u32>, limit: u32, unit: &str, evidence: &str, advice: &str) -> Resource {
    let remaining = used.filter(|_| evidence != "lower_bound")
        .map(|n| i64::from(limit) - i64::from(n));
    let status = match used {
        None => "unknown",
        Some(n) if n > limit => "over",
        Some(n) if limit > 0 && u64::from(n) * 5 >= u64::from(limit) * 4 => "tight",
        Some(_) if evidence == "lower_bound" => "lower_bound",
        Some(_) => "ok",
    };
    Resource {
        unit: unit.into(), limit, used, remaining, evidence: if used.is_some() { evidence } else { "unknown" }.into(),
        status: status.into(), recommendation: matches!(status, "tight" | "over").then(|| advice.into()),
    }
}

const BG_ADVICE: &str = "Reuse existing background patterns or simplify title, ending and tilesheet art; audit again.";
const SPR_ADVICE: &str = "Reuse sprite patterns or frames; these are fixed-layout patterns, not freely allocatable slots.";
const ZP_ADVICE: &str = "For native engine changes, reuse scratch bytes or move noncritical state out of zero page; link-probe again.";
const BSS_ADVICE: &str = "For native engine changes, reuse mutually exclusive state or reduce fixed entity buffers; link-probe again.";
const LEVEL_ADVICE: &str = "The native level buffer is reserved. Use the existing map format; do not allocate additional RAM here.";
const OAM_RAM_ADVICE: &str = "The hardware DMA page is reserved; it cannot be reclaimed as general RAM.";
const PRG_ADVICE: &str = "Reduce tables, story or optional native mechanics; a mapper change may help stage data but not fixed code capacity.";
const BANK_ADVICE: &str = "Reduce stage/entity data or stage count; check this mapper's bank assignment again.";
const SCAN_ADVICE: &str = "Space enemies and projectiles vertically or reduce simultaneous metasprites; replay the crowded scene.";
const OAM_ADVICE: &str = "Reduce simultaneously visible actors, effects or metasprite sizes; replay the crowded scene.";
const LOGIC_ADVICE: &str = "Reduce simultaneous actor, collision and effect work; replay the busiest scene.";
const NMI_ADVICE: &str = "Reduce per-frame PPU or palette updates; replay the worst rendered NMI.";
const LAG_ADVICE: &str = "Reduce busiest-frame work and repeat the controller replay; zero cumulative lag is required.";

impl Budget {
    fn new(mapper: u8, prg_banks_16k: u8) -> Self {
        let mut b = Self { version: VERSION, mapper, prg_banks_16k, rom_sha256: None, dbg_sha256: None,
            replay_sha256: None, replay_complete: None, replay_frames: None, min_vblank_slack_dots: None,
            resources: BTreeMap::new() };
        b.resources.insert("background_tiles".into(), resource(None, 256, "tiles", "unknown", BG_ADVICE));
        b.resources.insert("sprite_pattern_tiles".into(), resource(None, 256, "tiles", "unknown", SPR_ADVICE));
        b.resources.insert("zero_page_bytes".into(), resource(None, 256, "bytes", "unknown", ZP_ADVICE));
        b.resources.insert("bss_bytes".into(), resource(None, 256, "bytes", "unknown", BSS_ADVICE));
        b.resources.insert("level_ram_bytes".into(), resource(None, 1024, "bytes", "unknown", LEVEL_ADVICE));
        b.resources.insert("oam_ram_bytes".into(), resource(None, 256, "bytes", "unknown", OAM_RAM_ADVICE));
        b.resources.insert("fixed_prg_bytes".into(), resource(None, b.fixed_limit(), "bytes", "unknown", PRG_ADVICE));
        for i in 0..b.switch_banks() {
            b.resources.insert(format!("prg_bank_{i}_bytes"), resource(None, b.bank_limit(), "bytes", "unknown", BANK_ADVICE));
        }
        b.resources.insert("logic_cycles".into(), resource(None, validate::NTSC_FRAME_CYCLES, "cycles", "unknown", LOGIC_ADVICE));
        b.resources.insert("nmi_cycles".into(), resource(None, validate::NTSC_VBLANK_CYCLES, "cycles", "unknown", NMI_ADVICE));
        b.resources.insert("sprites_per_scanline".into(), resource(None, 8, "sprites", "unknown", SCAN_ADVICE));
        b.resources.insert("visible_oam_sprites".into(), resource(None, 64, "sprites", "unknown", OAM_ADVICE));
        b.resources.insert("lag_nmis".into(), resource(None, 0, "frames", "unknown", LAG_ADVICE));
        b
    }

    fn fixed_limit(&self) -> u32 {
        match self.mapper {
            0 => 0x7ffa, // reserve hardware vectors
            4 => 0x3c00, // reserve DMC area and vectors
            _ => 0x3ffa,
        }
    }

    fn bank_limit(&self) -> u32 {
        if self.mapper == 4 { 8192 } else { 16384 }
    }

    fn switch_banks(&self) -> u8 {
        match self.mapper {
            0 => 0,
            4 => self.prg_banks_16k * 2 - 2,
            _ => self.prg_banks_16k - 1,
        }
    }

    pub fn for_spec(spec: &GameSpec, count: usize, bg: usize, spr: usize, maps: Option<&[Level]>) -> Self {
        let (mapper, banks) = match spec.mapper.as_str() {
            "uxrom" => (2, 8),
            "unrom512" => (30, build::choose_prg_banks(count) as u8),
            "mmc3" => (4, 4),
            _ => (0, 2),
        };
        let mut b = Self::new(mapper, banks);
        b.resources.insert("background_tiles".into(), resource(Some(bg as u32), u32::from(spec.tile_budget), "tiles", "compiled", BG_ADVICE));
        b.resources.insert("sprite_pattern_tiles".into(), resource(Some(spr as u32), 256, "tiles", "compiled", SPR_ADVICE));
        b.resources.insert("visible_oam_sprites".into(), resource(None, u32::from(spec.sprite_budget), "sprites", "unknown", OAM_ADVICE));
        // All native engines reserve these two entire regions; stack is reserved separately.
        b.resources.insert("level_ram_bytes".into(), resource(Some(1024), 1024, "bytes", "reserved", LEVEL_ADVICE));
        b.resources.insert("oam_ram_bytes".into(), resource(Some(256), 256, "bytes", "reserved", OAM_RAM_ADVICE));
        let assignments = if mapper == 4 { build::mmc3_level_banks(count) } else { build::level_banks(count) };
        let mut payloads = vec![0u32; usize::from(b.switch_banks()).max(1)];
        if matches!(mapper, 2 | 30) {
            payloads[0] = 8192; // CHR upload data occupies bank zero
        }
        for (i, bank) in assignments.iter().enumerate() {
            let dest = if mapper == 0 { 0 } else { usize::from(*bank) };
            // Native encoding uses exactly 1024 bytes; entity pairs end in a sentinel.
            payloads[dest] += 1025 + maps.map_or(0, |levels| levels[i].ents.len() as u32 * 2);
        }
        if mapper == 0 {
            b.resources.insert("fixed_prg_bytes".into(), resource(Some(payloads[0]), b.fixed_limit(), "bytes", "lower_bound", PRG_ADVICE));
        } else {
            for (i, used) in payloads.into_iter().enumerate() {
                let evidence = if maps.is_some() { "estimated" } else { "lower_bound" };
                b.resources.insert(format!("prg_bank_{i}_bytes"), resource(Some(used), b.bank_limit(), "bytes", evidence, BANK_ADVICE));
            }
        }
        b
    }

    /// Only a structurally valid makeNES cartridge header yields a linked ledger.
    pub fn for_rom(rom: &[u8], dbg: Option<&str>) -> Option<Self> {
        if validate::validate_static(rom, None, None, None)[0].status != "pass" {
            return None;
        }
        let mapper = (rom[6] >> 4) | (rom[7] & 0xf0);
        if (mapper == 4 && (rom[4] != 4 || rom[5] != 2)) || (mapper == 30 && !matches!(rom[4], 4 | 8 | 16 | 32)) {
            return None;
        }
        let mut b = Self::new(mapper, rom[4]);
        b.rom_sha256 = Some(build::sha256_hex(rom));
        if let Some(dbg) = dbg {
            b.apply_link(rom, dbg);
        }
        Some(b)
    }

    /// Authored OAM ceiling carried in an exported debug-only constant.
    pub fn authored_oam_limit(dbg: &str) -> Option<u8> {
        validate::parse_dbg_symbols(dbg).get("MN_BUDGET_OAM_LIMIT").copied()
            .filter(|n| (1..=64).contains(n)).map(|n| n as u8)
    }

    /// ld65's supplied debug map is descriptive, not proof of provenance.
    pub fn apply_link(&mut self, rom: &[u8], dbg: &str) {
        self.rom_sha256 = Some(build::sha256_hex(rom));
        self.dbg_sha256 = Some(build::sha256_hex(dbg.as_bytes()));
        let symbols = validate::parse_dbg_symbols(dbg);
        if let Some((used, limit)) = symbols.get("MN_BUDGET_BG_USED").copied().zip(symbols.get("MN_BUDGET_BG_LIMIT").copied())
            .filter(|(used, limit)| *used <= 256 && (1..=256).contains(limit)) {
            self.resources.insert("background_tiles".into(), resource(Some(used), limit, "tiles", "compiled", BG_ADVICE));
        }
        if let Some(used) = symbols.get("MN_BUDGET_SPR_USED").copied().filter(|n| *n <= 256) {
            self.resources.insert("sprite_pattern_tiles".into(), resource(Some(used), 256, "tiles", "compiled", SPR_ADVICE));
        }
        if let Some(limit) = Self::authored_oam_limit(dbg) {
            self.resources.insert("visible_oam_sprites".into(), resource(None, u32::from(limit), "sprites", "unknown", OAM_ADVICE));
        }
        let segments = iteration::segment_sizes(dbg);
        let size = |name: &str| segments.get(name).and_then(|n| u32::try_from(*n).ok());
        for (key, name, limit, advice) in [
            ("zero_page_bytes", "ZEROPAGE", 256, ZP_ADVICE),
            ("bss_bytes", "BSS", 256, BSS_ADVICE),
            ("level_ram_bytes", "LEVEL", 1024, LEVEL_ADVICE),
            ("oam_ram_bytes", "OAM", 256, OAM_RAM_ADVICE),
        ] {
            self.resources.insert(key.into(), resource(size(name), limit, "bytes", "linked", advice));
        }
        let fixed = size("CODE").zip(size("RODATA")).map(|(a,b)| a.saturating_add(b));
        self.resources.insert("fixed_prg_bytes".into(), resource(fixed, self.fixed_limit(), "bytes", "linked", PRG_ADVICE));
        // Missing optional BANK segments mean empty only in a minimally complete map.
        let complete = fixed.is_some() && size("HEADER") == Some(16) && size("VECTORS") == Some(6);
        for i in 0..self.switch_banks() {
            let mut used = complete.then(|| size(&format!("BANK{i}")).unwrap_or(0));
            if i == 0 && matches!(self.mapper, 2 | 30) {
                used = used.zip(size("CHRDATA")).map(|(a,b)| a.saturating_add(b));
            }
            self.resources.insert(format!("prg_bank_{i}_bytes"), resource(used, self.bank_limit(), "bytes", "linked", BANK_ADVICE));
        }
    }

    pub fn apply_replay(&mut self, metrics: Option<&validate::ReplayMetrics>, replay: &validate::ReplaySpec) {
        self.replay_sha256 = Some(build::sha256_hex(&serde_json::to_vec(replay).unwrap()));
        let m = metrics.filter(|m| m.frames == m.requested_frames && m.frames == replay.frames);
        self.replay_complete = Some(m.is_some());
        self.replay_frames = metrics.map(|m| m.frames);
        self.min_vblank_slack_dots = m.and_then(|m| (m.runtime.rendered_nmi_samples > 0).then_some(m.runtime.min_vblank_slack_dots).flatten());
        let samples = |n: u32, peak: Option<u32>| (n > 0).then_some(peak).flatten();
        self.resources.insert("logic_cycles".into(), resource(m.and_then(|m| samples(m.runtime.logic_samples, m.runtime.max_logic_cycles)), replay.expect.max_logic_cycles.unwrap_or(validate::NTSC_FRAME_CYCLES).min(validate::NTSC_FRAME_CYCLES), "cycles", "measured", LOGIC_ADVICE));
        self.resources.insert("nmi_cycles".into(), resource(m.and_then(|m| samples(m.runtime.nmi_samples, m.runtime.max_nmi_cycles)), replay.expect.max_nmi_cycles.unwrap_or(validate::NTSC_VBLANK_CYCLES).min(validate::NTSC_VBLANK_CYCLES), "cycles", "measured", NMI_ADVICE));
        self.resources.insert("sprites_per_scanline".into(), resource(m.and_then(|m| samples(m.runtime.sprite_samples, Some(u32::from(m.max_scanline_sprites)))), u32::from(replay.expect.max_sprites.unwrap_or(8).min(8)), "sprites", "measured", SCAN_ADVICE));
        self.resources.insert("visible_oam_sprites".into(), resource(m.and_then(|m| samples(m.runtime.sprite_samples, m.runtime.max_visible_sprites.map(u32::from))), u32::from(replay.expect.max_oam.unwrap_or(64).min(64)).min(self.resources["visible_oam_sprites"].limit), "sprites", "measured", OAM_ADVICE));
        self.resources.insert("lag_nmis".into(), resource(m.and_then(|m| samples(m.runtime.nmi_samples, m.lag)), 0, "frames", "measured", LAG_ADVICE));
    }
}

/// Compare caller-supplied ledgers without inventing deltas between unlike evidence.
pub fn compare(before: &Budget, after: &Budget) -> Result<Value, String> {
    if before.version != VERSION || after.version != VERSION || before.mapper != after.mapper
        || before.prg_banks_16k != after.prg_banks_16k {
        return Err("budget versions and mapper layouts must match".into());
    }
    if before.resources.len() > 64 || after.resources.len() > 64
        || before.resources.keys().chain(after.resources.keys()).any(|k| k.len() > 64) {
        return Err("budget comparison exceeds resource limits".into());
    }
    let same_replay = before.replay_sha256.is_some() && before.replay_sha256 == after.replay_sha256
        && before.replay_complete == Some(true) && after.replay_complete == Some(true);
    let mut rows = BTreeMap::new();
    for (name, new) in &after.resources {
        let Some(old) = before.resources.get(name) else { continue; };
        let same = old.unit == new.unit && old.evidence == new.evidence
            && ["compiled", "reserved", "estimated", "linked", "measured"].contains(&old.evidence.as_str())
            && (old.evidence != "measured" || same_replay);
        let delta = old.used.zip(new.used).filter(|_| same).map(|(a,b)| i64::from(b) - i64::from(a));
        let remaining_delta = delta.map(|d| i64::from(new.limit) - i64::from(old.limit) - d);
        rows.insert(name, json!({"comparable":delta.is_some(), "unit":new.unit, "evidence":new.evidence,
            "before_used":old.used,"after_used":new.used,"before_limit":old.limit,"after_limit":new.limit,
            "used_delta":delta,"remaining_delta":remaining_delta}));
    }
    Ok(json!({"verification":"caller-supplied-comparison","same_replay":same_replay,
        "before_rom_sha256":before.rom_sha256,"after_rom_sha256":after.rom_sha256,"resources":rows}))
}

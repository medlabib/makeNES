//! Static ROM validator (NROM, UNROM 512, MMC3) and genre-aware headless Mesen 2 validator.
use crate::hardware::check_crt_safety;
use crate::palette::is_legal_color;
use crate::spec::GameSpec;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Serialize, Clone, Debug)]
pub struct CheckResult {
    pub name: String,
    pub status: String, // "pass" | "warn" | "fail"
    pub detail: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub samples: Vec<ReplaySample>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replay_metrics: Option<ReplayMetrics>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub assertion_results: Vec<AssertionResult>,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct EmuMetrics {
    pub frames: u32,
    pub hit_main_loop: bool,
    /// Peak elapsed CPU cycles from main_loop through the frame-ready handshake during active play.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_logic_cycles: Option<u32>,
    /// Peak NMI service time including interrupt entry, OAM DMA and RTI.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_nmi_cycles: Option<u32>,
    /// Minimum NTSC PPU dots left before pre-render at completed rendered NMI.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_vblank_slack_dots: Option<i32>,
    pub rendered_nmi_samples: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_play: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x0: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y0: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x_right: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x_left: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y_down: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y_up: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_y_jump: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cam0: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cam_right: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shots_fired: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interact_cnt: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame_cnt: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lag_cnt: Option<u8>,
    pub max_scanline_sprites: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_visible_sprites: Option<u8>,
    pub bad_palette: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_colors: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sig_title: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sig_start: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sig_play: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sig_end: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub apu_writes: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joy2_seen: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fight_hits: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub road_dist: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub irq_hits: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dmc_writes: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ball_max_z: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shot_meter_max: Option<u8>,
}

#[derive(Serialize, Clone, Debug)]
pub struct ValidationReport {
    pub passed: bool,
    pub checks: Vec<CheckResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metrics: Option<EmuMetrics>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screenshot: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
}

pub(crate) fn check(name: &str, status: &str, detail: impl Into<String>) -> CheckResult {
    CheckResult { name: name.into(), status: status.into(), detail: detail.into(), samples: Vec::new(), replay_metrics: None, assertion_results: Vec::new() }
}

/// Parse ld65 `.dbg` symbols into a name -> address map.
pub fn parse_dbg_symbols(dbg: &str) -> BTreeMap<String, u32> {
    let mut map = BTreeMap::new();
    for line in dbg.lines() {
        if !line.starts_with("sym\t") {
            continue;
        }
        let mut name = None;
        let mut val = None;
        for field in line[4..].split(',') {
            if let Some(rest) = field.strip_prefix("name=\"") {
                name = rest.strip_suffix('"');
            } else if let Some(rest) = field.strip_prefix("val=0x") {
                val = u32::from_str_radix(rest, 16).ok();
            }
        }
        if let (Some(n), Some(v)) = (name, val) {
            map.entry(n.to_string()).or_insert(v);
        }
    }
    map
}

/// Infer the ROM genre from unique engine RAM symbols in an `ld65` `.dbg` file.
pub fn infer_genre_from_dbg(dbg: &str) -> Option<&'static str> {
    let syms = parse_dbg_symbols(dbg);
    if syms.contains_key("brawl_hits") {
        return Some("brawler");
    }
    if syms.contains_key("rg_shots_p2") {
        return Some("run-and-gun");
    }
    if syms.contains_key("tactics_turns") {
        return Some("tactics");
    }
    if syms.contains_key("jrpg_battle_frame") {
        return Some("jrpg");
    }
    if syms.contains_key("road_dist") {
        return Some("pseudo3d");
    }
    if syms.contains_key("race_lap") {
        return Some("racing");
    }
    if syms.contains_key("fight_hp1") {
        return Some("fighting");
    }
    if syms.contains_key("fb_down") {
        return Some("football");
    }
    if syms.contains_key("bb_owner") {
        return Some("basketball");
    }
    match (
        syms.contains_key("coyote"),
        syms.contains_key("interact_cnt"),
        syms.contains_key("shots_fired"),
    ) {
        (true, false, false) => Some("platformer"),
        (false, true, false) => Some("top-down"),
        (false, false, true) => Some("shmup"),
        _ => None,
    }
}

/// Extract the 32-byte PALETTES table from a ROM using the `.dbg` symbol address.
pub fn extract_rom_palettes(rom: &[u8], dbg: &str) -> Option<[u8; 32]> {
    let syms = parse_dbg_symbols(dbg);
    let addr = *syms.get("PALETTES")?;
    let mapper = (rom.get(6)? >> 4) | (rom.get(7)? & 0xF0);
    let off = if matches!(mapper, 2 | 4 | 30) && addr >= 0xC000 {
        let prg_banks = rom[4] as usize;
        if prg_banks < 2 {
            return None;
        }
        16 + (prg_banks - 1) * 16384 + (addr as usize - 0xC000)
    } else if mapper == 0 && addr >= 0x8000 {
        16 + (addr as usize - 0x8000)
    } else {
        return None;
    };
    let slice = rom.get(off..off.checked_add(32)?)?;
    let mut pal = [0u8; 32];
    pal.copy_from_slice(slice);
    Some(pal)
}

pub fn validate_static(rom: &[u8], dbg: Option<&str>, spec: Option<&GameSpec>, bg_tiles: Option<usize>) -> Vec<CheckResult> {
    let mut checks = Vec::new();
    if rom.len() < 16 || &rom[0..4] != b"NES\x1a" {
        checks.push(check("ines_header", "fail", format!("missing iNES magic or truncated ROM ({} bytes)", rom.len())));
        return checks;
    }
    let prg = rom[4];
    let chr = rom[5];
    let mapper = (rom[6] >> 4) | (rom[7] & 0xF0);
    let mirroring = rom[6] & 1;
    let battery = (rom[6] & 0x02) != 0;
    let nes2 = (rom[7] & 0x0C) == 0x08;

    let vec_base = if mapper == 0 {
        let expected = 16 + 32768 + 8192;
        if rom.len() != expected || prg != 2 || chr != 1 {
            checks.push(check("ines_header", "fail", format!("NROM mismatch: len={} prg={prg} chr={chr}", rom.len())));
            return checks;
        }
        checks.push(check("ines_header", "pass", format!("iNES NROM-256, 32K PRG, 8K CHR, mapper 0, mirroring={mirroring}")));
        16usize
    } else if mapper == 2 {
        let expected = 16 + 8 * 16384;
        if prg != 8 || chr != 0 || rom[6] & 0x0E != 0 || rom[7] != 0 || rom.len() != expected {
            checks.push(check(
                "ines_header",
                "fail",
                format!("UxROM mismatch: prg={prg} chr={chr} flags={:02X}/{:02X} len={} expected={expected}", rom[6], rom[7], rom.len()),
            ));
            return checks;
        }
        checks.push(check("ines_header", "pass", format!("iNES UxROM, 128K PRG, 8K CHR-RAM, mapper 2, mirroring={mirroring}")));
        16 + 6 * 16384
    } else if mapper == 4 {
        let prg_n = prg as usize;
        let chr_n = chr as usize;
        let expected = 16 + prg_n * 16384 + chr_n * 8192;
        if prg_n < 2 || !prg_n.is_power_of_two() || chr_n < 1 || !chr_n.is_power_of_two() || rom.len() != expected {
            checks.push(check(
                "ines_header",
                "fail",
                format!("MMC3 mismatch: prg={prg_n} chr={chr_n} len={} expected={expected}", rom.len()),
            ));
            return checks;
        }
        checks.push(check(
            "ines_header",
            "pass",
            format!("iNES MMC3 (Mapper 4), {}K PRG, {}K CHR-ROM, battery={battery}, mirroring={mirroring}", prg_n * 16, chr_n * 8),
        ));
        16 + (prg_n - 2) * 16384
    } else if mapper == 30 {
        let prg_n = prg as usize;
        let expected = 16 + prg_n * 16384;
        let chrram = rom[11];
        if !nes2 || chr != 0 || chrram == 0 || prg_n < 2 || !prg_n.is_power_of_two() || rom.len() != expected {
            checks.push(check(
                "ines_header",
                "fail",
                format!("UNROM 512 mismatch: nes2={nes2} prg={prg_n} chr={chr} chrram={chrram} len={} expected={expected}", rom.len()),
            ));
            return checks;
        }
        checks.push(check(
            "ines_header",
            "pass",
            format!("NES 2.0 UNROM 512, {}K PRG, CHR-RAM ({}), mapper 30, mirroring={mirroring}", prg_n * 16, chrram),
        ));
        16 + (prg_n - 2) * 16384
    } else {
        checks.push(check("ines_header", "fail", format!("unsupported mapper {mapper}")));
        return checks;
    };

    checks.push(check("rom_sha256", "pass", crate::build::sha256_hex(rom)));

    if let Some(sp) = spec {
        let expected_m = sp.mirroring_bit();
        if mirroring == expected_m {
            checks.push(check("mirroring", "pass", format!("ROM mirroring={mirroring} matches spec ({})", sp.mirroring)));
        } else {
            checks.push(check("mirroring", "fail", format!("ROM mirroring={mirroring} != spec ({})", sp.mirroring)));
        }
    }

    let u16_le = |off: usize| u16::from_le_bytes([rom[off], rom[off + 1]]);
    let nmi = u16_le(vec_base + 0x7FFA);
    let reset = u16_le(vec_base + 0x7FFC);
    let irq = u16_le(vec_base + 0x7FFE);
    let min_vec = if matches!(mapper, 2 | 4 | 30) { 0xC000 } else { 0x8000 };
    if nmi >= min_vec && reset >= min_vec && irq >= min_vec {
        checks.push(check("vectors", "pass", format!("NMI=${nmi:04X} RESET=${reset:04X} IRQ=${irq:04X}")));
    } else {
        checks.push(check("vectors", "fail", format!("out of fixed PRG: NMI=${nmi:04X} RESET=${reset:04X} IRQ=${irq:04X}")));
    }

    if let Some(dbg_text) = dbg {
        if let Some(pal) = extract_rom_palettes(rom, dbg_text) {
            let bad: Vec<(usize, u8)> = pal
                .iter()
                .enumerate()
                .filter(|(_, &c)| !is_legal_color(c))
                .map(|(i, &c)| (i, c))
                .collect();
            if bad.is_empty() {
                let crt = check_crt_safety(&pal, 11, 16, 218);
                checks.extend(crt.checks);
            } else {
                checks.push(check("palette_rom", "fail", format!("illegal palette bytes: {bad:?}")));
            }
        }
    }

    if let (Some(sp), Some(used)) = (spec, bg_tiles) {
        let limit = (sp.tile_budget as usize).min(256);
        if used <= limit {
            checks.push(check("tile_budget", "pass", format!("{used}/{limit} BG tiles used")));
        } else {
            checks.push(check("tile_budget", "fail", format!("{used} BG tiles exceeds budget {limit}")));
        }
    }
    checks
}

pub fn find_mesen() -> Option<PathBuf> {
    let env_bin = std::env::var("MESEN_BIN").ok();
    let home = std::env::var("HOME").ok();
    let path_env = std::env::var_os("PATH");
    find_mesen_with(env_bin.as_deref(), home.as_deref(), path_env.as_deref())
}

pub fn find_mesen_with(mesen_bin: Option<&str>, home: Option<&str>, path_env: Option<&std::ffi::OsStr>) -> Option<PathBuf> {
    if let Some(p) = mesen_bin {
        let path = PathBuf::from(p);
        if path.is_file() {
            return Some(path);
        }
    }
    if let Some(paths) = path_env {
        for dir in std::env::split_paths(paths) {
            for name in ["Mesen", "mesen"] {
                let candidate = dir.join(name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    if let Some(h) = home {
        let p = PathBuf::from(h).join("tools/mesen/Mesen");
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

/// Configure Mesen 2 `--testrunner` with an isolated `XDG_CONFIG_HOME` so user config is never modified.
pub fn mesen_command(mesen: &Path, rom: &Path, lua: &Path, xdg_config_home: &Path) -> Command {
    let ld_preload_set = std::env::var_os("LD_PRELOAD").is_some();
    mesen_command_with_config(mesen, rom, lua, xdg_config_home, ld_preload_set)
}

pub fn mesen_command_with_config(
    mesen: &Path,
    rom: &Path,
    lua: &Path,
    xdg_config_home: &Path,
    ld_preload_set: bool,
) -> Command {
    mesen_runner(mesen, rom, lua, xdg_config_home, ld_preload_set, 30)
}

fn mesen_runner(
    mesen: &Path,
    rom: &Path,
    lua: &Path,
    xdg_config_home: &Path,
    ld_preload_set: bool,
    timeout_secs: u32,
) -> Command {
    let cfg_dir = xdg_config_home.join("Mesen2");
    let cfg_file = cfg_dir.join("settings.json");
    if !cfg_file.exists() {
        let _ = fs::create_dir_all(&cfg_dir);
        let _ = fs::write(&cfg_file, "{}\n");
    }
    let mut cmd = Command::new(mesen);
    cmd.args([
        "--testrunner",
        &format!("--timeout={timeout_secs}"),
        "--debug.scriptWindow.allowIoOsAccess=true",
        "--nes.port1.type=NesController",
        "--nes.port2.type=NesController",
    ])
    .arg(rom)
    .arg(lua)
    .env("XDG_CONFIG_HOME", xdg_config_home);
    let libstdcxx = Path::new("/lib/x86_64-linux-gnu/libstdc++.so.6");
    if !ld_preload_set && libstdcxx.is_file() {
        cmd.env("LD_PRELOAD", libstdcxx);
    }
    cmd
}

// Both smoke runs and full campaigns use the same cycle boundaries. The
// observer is read-only and also accounts for the actual NTSC PPU phase.
fn append_timing_observer(lua: &mut String, syms: &BTreeMap<String, u32>) {
    lua.push_str(r#"local logic_start, logic_stage, nmi_start, lag_before
local logic_samples, nmi_samples = 0, 0
local logic_peak, logic_peak_frame, nmi_peak, nmi_peak_frame
local lag_total, first_lag_frame = 0, nil
local played_levels_mask = 0
local stage_updates
local rendered_nmi_samples = 0
local nmi_entry_dots, min_vblank_slack_dots, vblank_peak_frame
local function clock() return emu.getState().masterClock end
"#);
    // Only complete, matching engine maps can provide timing evidence. The ready
    // label is after any HUD preparation in wait_frame and before the handshake.
    if let (Some(main), Some(ready), Some(off), Some(nmi), Some(ret), Some(state), Some(mask), Some(lag), Some(level)) = (
        syms.get("main_loop"), syms.get("frame_wait_ready"), syms.get("ppu_off"),
        syms.get("nmi"), syms.get("nmi_return"), syms.get("state"),
        syms.get("mask_sh"), syms.get("lag_count"), syms.get("level"),
    ) {
        let _ = writeln!(lua, r#"stage_updates = {{}}
for i = 1, 16 do stage_updates[i] = 0 end
local function playing() return rb({state}) == 1 and (rb({mask}) & 0x18) ~= 0 end
emu.addMemoryCallback(function()
  logic_start = playing() and clock() or nil
  logic_stage = rb({level})
end, emu.callbackType.exec, {main})
-- Deliberate rendering-off work (level/room loads, menus) is not per-frame logic.
emu.addMemoryCallback(function() logic_start = nil end, emu.callbackType.exec, {off})
emu.addMemoryCallback(function()
  if logic_start and playing() then
    local cycles = clock() - logic_start + 3
    logic_samples = logic_samples + 1
    -- The ending path may increment level before switching state. Count only
    -- complete updates that began and ended in the same rendered stage.
    if logic_stage == rb({level}) and logic_stage < 16 then
      played_levels_mask = played_levels_mask | (1 << logic_stage)
      stage_updates[logic_stage + 1] = stage_updates[logic_stage + 1] + 1
    end
    if not logic_peak or cycles > logic_peak then
      logic_peak = cycles; logic_peak_frame = f + 1
    end
  end
  logic_start = nil
end, emu.callbackType.exec, {ready})
emu.addMemoryCallback(function()
  local timing = emu.getState()
  nmi_start = timing.masterClock; lag_before = rb({lag})
  -- Mesen 2.1.1 serializes the PPU's real scanline and dot. Only check
  -- already-rendering NMIs; forced-blank initialization may enable NMI late.
  nmi_entry_dots = nil
  if timing.region == "Ntsc" and (timing["ppu.mask.backgroundEnabled"] or timing["ppu.mask.spritesEnabled"]) then
    local line, dot = timing["ppu.scanline"], timing["ppu.cycle"]
    if type(line) == "number" and type(dot) == "number" then
      -- Pre-render scanline begins after scanline 260. Three PPU dots
      -- elapse per CPU cycle (including stalls). Reject entry outside vblank.
      nmi_entry_dots = (line >= 241 and line <= 260) and ((261 - line) * 341 - dot) or -1
    end
  end
end, emu.callbackType.exec, {nmi})
emu.addMemoryCallback(function()
  if nmi_start then
    local elapsed = clock() - nmi_start
    local cycles = elapsed + 7 + 6
    if nmi_entry_dots then
      -- Entry latency is already reflected in the PPU position. Add the
      -- six RTI cycles to the measured elapsed span for a conservative deadline.
      local slack = nmi_entry_dots - 3 * (elapsed + 6)
      rendered_nmi_samples = rendered_nmi_samples + 1
      if not min_vblank_slack_dots or slack < min_vblank_slack_dots then
        min_vblank_slack_dots = slack; vblank_peak_frame = f + 1
      end
    end
    nmi_samples = nmi_samples + 1
    if not nmi_peak or cycles > nmi_peak then
      nmi_peak = cycles; nmi_peak_frame = f + 1
    end
    -- Sample the byte around each NMI, so 255 -> 0 is one missed update.
    local delta = (rb({lag}) - lag_before) % 256
    if delta > 0 and not first_lag_frame then first_lag_frame = f + 1 end
    lag_total = lag_total + delta
    nmi_start = nil
  end
end, emu.callbackType.exec, {ret})"#);
    }
}

fn generate_lua(syms: &BTreeMap<String, u32>, genre: &str, metrics_path: &Path, screenshot_path: Option<&Path>) -> String {
    let has_game_syms = ["state", "px_lo", "px_hi", "py", "cam_lo", "cam_hi", "frame", "lag_count"]
        .iter()
        .all(|k| syms.contains_key(*k));
    let total_frames = if has_game_syms { 180 } else { 120 };
    let shot_frame = if has_game_syms { 95 } else { 60 };
    let mut lua = String::new();

    let _ = writeln!(lua, "local f = 0");
    let _ = writeln!(lua, "local hit_main = false");
    let _ = writeln!(lua, "local max_spr = 0
local max_oam = 0");
    let _ = writeln!(lua, "local bad_pal = false");
    let _ = writeln!(lua, "local apu_writes = 0");
    let _ = writeln!(lua, "local dmc_writes = 0");
    let _ = writeln!(lua, "local metrics_file = \"{}\"", crate::lua_escape(&metrics_path.to_string_lossy()));
    match screenshot_path {
        Some(p) => {
            let _ = writeln!(lua, "local shot_file = \"{}\"", crate::lua_escape(&p.to_string_lossy()));
        }
        None => {
            let _ = writeln!(lua, "local shot_file = nil");
        }
    }

    let _ = writeln!(
        lua,
        "emu.addMemoryCallback(function() apu_writes = apu_writes + 1 end, emu.callbackType.write, 0x4000, 0x400F)"
    );
    let _ = writeln!(
        lua,
        "emu.addMemoryCallback(function() dmc_writes = dmc_writes + 1 end, emu.callbackType.write, 0x4012, 0x4013)"
    );
    if let Some(&main_addr) = syms.get("main_loop") {
        let _ = writeln!(
            lua,
            "emu.addMemoryCallback(function() hit_main = true end, emu.callbackType.exec, 0x{main_addr:04X})"
        );
    }

    lua.push_str("local function rb(a) return emu.read(a, emu.memType.nesInternalRam) end\n");
    append_timing_observer(&mut lua, syms);

    let input_body = match genre {
        "brawler" => r#"  if f >= 15 and f <= 20 then inp.start = true end
  if f >= 35 and f <= 95 then inp.right = true end
  if f >= 35 and f <= 95 and f % 12 == 0 then inp.b = true end
  if f >= 105 and f <= 125 then inp.a = true end
  if f >= 145 and f <= 170 then inp.left = true end"#,
        "run-and-gun" => r#"  if f >= 8 and f <= 10 then inp.select = true end
  if f >= 15 and f <= 20 then inp.start = true end
  if f >= 35 and f <= 95 then inp.right = true; inp.a = true end
  if f >= 105 and f <= 135 then inp.down = true; inp.a = true end
  if f >= 145 then inp.left = true; inp.a = true end"#,
        "tactics" => r#"  if f >= 15 and f <= 20 then inp.start = true end
  if f >= 35 and f <= 95 and f % 8 == 0 then inp.right = true end
  if f >= 35 and f % 8 == 4 then inp.a = true end
  if f >= 110 and f <= 140 and f % 8 == 0 then inp.down = true end
  if f >= 145 and f % 8 == 0 then inp.left = true end"#,
        "jrpg" => r#"  if f >= 15 and f <= 20 then inp.start = true end
  if f >= 35 and f <= 60 then inp.right = true end
  if f >= 65 and f <= 95 then inp.down = true end
  if f >= 105 and f <= 130 then inp.left = true end
  if f >= 135 then inp.up = true end
  if f >= 35 and f % 8 == 0 then inp.select = true end
  if f >= 35 and f % 8 == 4 then inp.a = true end"#,
        "top-down" => r#"  if f >= 15 and f <= 20 then inp.start = true end
  if f >= 35 and f <= 60 then inp.right = true end
  if f >= 65 and f <= 95 then inp.down = true end
  if f >= 105 and f <= 130 then inp.left = true end
  if f >= 135 and f <= 170 then inp.up = true end
  if f >= 172 and f <= 176 then inp.a = true end"#,
        "shmup" => r#"  if f >= 15 and f <= 20 then inp.start = true end
  if f >= 35 and f <= 95 then inp.right = true; inp.down = true; inp.a = true end
  if f >= 110 and f <= 150 then inp.left = true; inp.up = true; inp.a = true end"#,
        "racing" => r#"  if f >= 15 and f <= 20 then inp.start = true end
  if f >= 35 and f <= 95 then inp.a = true end
  if f >= 96 and f <= 135 then inp.a = true; inp.left = true end
  if f >= 136 and f <= 175 then inp.a = true end"#,
        "pseudo3d" => r#"  if f >= 15 and f <= 20 then inp.start = true end
  if f >= 35 and f <= 95 then inp.a = true; inp.right = true end
  if f >= 96 and f <= 175 then inp.a = true; inp.left = true end"#,
        "fighting" => r#"  if f >= 15 and f <= 20 then inp.start = true end
  if f >= 35 and f <= 58 then inp.right = true end
  if f >= 62 and f <= 66 then inp.b = true end
  if f >= 80 and f <= 83 then inp.down = true end
  if f >= 84 and f <= 88 then inp.right = true; inp.a = true end
  if f >= 106 and f <= 114 then inp.up = true end
  if f >= 145 and f <= 165 then inp.left = true end"#,
        "football" => r#"  if f >= 15 and f <= 20 then inp.start = true end
  if f >= 29 and f <= 33 then inp.a = true end
  if f >= 40 and f <= 95 then inp.right = true end
  if f >= 98 and f <= 104 then inp.b = true end
  if f >= 120 and f <= 160 then inp.right = true; inp.up = true end"#,
        "basketball" => r#"  if f >= 15 and f <= 20 then inp.start = true end
  if f >= 35 and f <= 95 then inp.right = true end
  if f >= 100 and f <= 118 then inp.a = true end
  if f >= 135 and f <= 140 then inp.b = true end
  if f >= 145 and f <= 170 then inp.left = true end"#,
        _ => r#"  if f >= 15 and f <= 20 then inp.start = true end
  if f >= 35 and f <= 95 then inp.right = true end
  if f >= 105 and f <= 125 then inp.a = true end
  if f >= 145 and f <= 170 then inp.left = true end"#,
    };

    if has_game_syms {
        let _ = writeln!(lua, "local ST={}", syms["state"]);
        let _ = writeln!(lua, "local PX_LO={}", syms["px_lo"]);
        let _ = writeln!(lua, "local PX_HI={}", syms["px_hi"]);
        let _ = writeln!(lua, "local PY={}", syms["py"]);
        let _ = writeln!(lua, "local CAM_LO={}", syms["cam_lo"]);
        let _ = writeln!(lua, "local CAM_HI={}", syms["cam_hi"]);
        let _ = writeln!(lua, "local FRAME={}", syms["frame"]);
        let _ = writeln!(lua, "local LAG={}", syms["lag_count"]);
        if let Some(&sf) = syms.get("shots_fired") {
            let _ = writeln!(lua, "local SHOTS={sf}");
        } else {
            let _ = writeln!(lua, "local SHOTS=nil");
        }
        if let Some(&ic) = syms.get("interact_cnt") {
            let _ = writeln!(lua, "local INTERACT={ic}");
        } else {
            let _ = writeln!(lua, "local INTERACT=nil");
        }
        if let Some(&j2) = syms.get("joy2_cur") {
            let _ = writeln!(lua, "local JOY2_RAM={j2}");
        } else {
            let _ = writeln!(lua, "local JOY2_RAM=nil");
        }
        if let Some(&fh) = syms.get("fight_hits") {
            let _ = writeln!(lua, "local FHITS={fh}");
        } else {
            let _ = writeln!(lua, "local FHITS=nil");
        }
        if let Some(&rd) = syms.get("road_dist") {
            let _ = writeln!(lua, "local RDIST={rd}");
        } else {
            let _ = writeln!(lua, "local RDIST=nil");
        }
        if let Some(&iq) = syms.get("irq_count") {
            let _ = writeln!(lua, "local IRQC={iq}");
        } else {
            let _ = writeln!(lua, "local IRQC=nil");
        }
        if let Some(&bz) = syms.get("ball_z") {
            let _ = writeln!(lua, "local BALLZ={bz}");
        } else {
            let _ = writeln!(lua, "local BALLZ=nil");
        }
        if let Some(&sm) = syms.get("bb_shot_meter") {
            let _ = writeln!(lua, "local SMETER={sm}");
        } else {
            let _ = writeln!(lua, "local SMETER=nil");
        }

        let _ = write!(
            lua,
            r#"
local state_play, x0, y0, cam0, x_right, cam_right, x_left, y_down, y_up, min_y, shots, interact, frame_cnt, lag_cnt, fhits, rdist, irqc
local joy2_seen = 0
local ball_max_z = 0
local smeter_max = 0
local function rb(a) return emu.read(a, emu.memType.nesInternalRam) end
local function rpx() return rb(PX_LO) + rb(PX_HI) * 256 end
local function rcam() return rb(CAM_LO) + rb(CAM_HI) * 256 end
"#
        );
    }

    let _ = write!(
        lua,
        r#"
local title_colors, sig_title, sig_start, sig_play, sig_end

local function frame_sig()
  local buf = emu.getScreenBuffer()
  local h = 2166136261
  local seen = {{}}
  local u = 0
  for i = 1, #buf, 17 do
    local p = buf[i] & 0xFFFFFF
    if not seen[p] then seen[p] = true; u = u + 1 end
    h = ((h ~ p) * 16777619) & 0xFFFFFFFF
  end
  return h, u
end

emu.addEventCallback(function()
  local inp = {{}}
{input_body}
  if ST ~= nil and f >= 18 and f <= 26 and (f % 2 == 0) and rb(ST) >= 6 then inp.a = true end
  emu.setInput(inp, 0, 0)
  local inp2 = {{}}
  if f >= 40 and f <= 70 then inp2.a = true; inp2.right = true end
  emu.setInput(inp2, 0, 1)
end, emu.eventType.inputPolled)

local function check_ppu()
  local line = {{}}
  local active = 0
  for i = 0, 63 do
    local y = emu.read(i * 4, emu.memType.nesSpriteRam)
    if y < 239 then
      active = active + 1
      for dy = 1, 8 do
        local sy = y + dy
        if sy < 240 then
          local c = (line[sy] or 0) + 1
          line[sy] = c
          if c > max_spr then max_spr = c end
        end
      end
    end
  end
  if active > max_oam then max_oam = active end
  for i = 0, 31 do
    local v = emu.read(i, emu.memType.nesPaletteRam)
    if v == 0x0D or v > 0x3F then bad_pal = true end
  end
end

local function write_metrics()
  local out = io.open(metrics_file, "w")
  if not out then return end
  out:write("frames=" .. tostring(f) .. "\n")
  out:write("hit_main=" .. tostring(hit_main) .. "\n")
  if logic_peak then out:write("logic_cycles=" .. tostring(logic_peak) .. "\n") end
  if nmi_peak then out:write("nmi_cycles=" .. tostring(nmi_peak) .. "\n") end
  out:write("rendered_nmi_samples=" .. tostring(rendered_nmi_samples) .. "\n")
  if min_vblank_slack_dots then out:write("min_vblank_slack_dots=" .. tostring(min_vblank_slack_dots) .. "\n") end
  out:write("max_spr=" .. tostring(max_spr) .. "\n")
  out:write("max_oam=" .. tostring(max_oam) .. "\n")
  out:write("bad_pal=" .. tostring(bad_pal) .. "\n")
  out:write("apu_writes=" .. tostring(apu_writes) .. "\n")
  out:write("dmc_writes=" .. tostring(dmc_writes) .. "\n")
  if title_colors ~= nil then out:write("title_colors=" .. tostring(title_colors) .. "\n") end
  if sig_title ~= nil then out:write("sig_title=" .. tostring(sig_title) .. "\n") end
  if sig_start ~= nil then out:write("sig_start=" .. tostring(sig_start) .. "\n") end
  if sig_play ~= nil then out:write("sig_play=" .. tostring(sig_play) .. "\n") end
  if sig_end ~= nil then out:write("sig_end=" .. tostring(sig_end) .. "\n") end
"#
    );

    if has_game_syms {
        lua.push_str(
            r#"  if state_play ~= nil then out:write("state_play=" .. tostring(state_play) .. "\n") end
  if x0 ~= nil then out:write("x0=" .. tostring(x0) .. "\n") end
  if y0 ~= nil then out:write("y0=" .. tostring(y0) .. "\n") end
  if cam0 ~= nil then out:write("cam0=" .. tostring(cam0) .. "\n") end
  if x_right ~= nil then out:write("x_right=" .. tostring(x_right) .. "\n") end
  if cam_right ~= nil then out:write("cam_right=" .. tostring(cam_right) .. "\n") end
  if x_left ~= nil then out:write("x_left=" .. tostring(x_left) .. "\n") end
  if y_down ~= nil then out:write("y_down=" .. tostring(y_down) .. "\n") end
  if y_up ~= nil then out:write("y_up=" .. tostring(y_up) .. "\n") end
  if min_y ~= nil then out:write("min_y=" .. tostring(min_y) .. "\n") end
  if shots ~= nil then out:write("shots=" .. tostring(shots) .. "\n") end
  if interact ~= nil then out:write("interact=" .. tostring(interact) .. "\n") end
  if frame_cnt ~= nil then out:write("frame_cnt=" .. tostring(frame_cnt) .. "\n") end
  if lag_cnt ~= nil then out:write("lag_cnt=" .. tostring(lag_cnt) .. "\n") end
  if joy2_seen ~= 0 then out:write("joy2_seen=" .. tostring(joy2_seen) .. "\n") end
  if fhits ~= nil then out:write("fhits=" .. tostring(fhits) .. "\n") end
  if rdist ~= nil then out:write("rdist=" .. tostring(rdist) .. "\n") end
  if irqc ~= nil then out:write("irqc=" .. tostring(irqc) .. "\n") end
  if BALLZ ~= nil then out:write("ball_max_z=" .. tostring(ball_max_z) .. "\n") end
  if SMETER ~= nil then out:write("shot_meter_max=" .. tostring(smeter_max) .. "\n") end
"#,
        );
    }

    let ppu_gate = if has_game_syms { "rb(FRAME) >= 1" } else { "f >= 10" };
    let _ = write!(
        lua,
        r#"  out:close()
end

emu.addEventCallback(function()
  f = f + 1
  if {ppu_gate} then check_ppu() end
  if f == 10 then
    sig_title, title_colors = frame_sig()
  end
  if f == 28 then
    sig_start = frame_sig()
  end
  if f == 95 then
    sig_play = frame_sig()
  end
"#
    );

    if has_game_syms {
        lua.push_str(
            r#"  if f == 28 then
    state_play = rb(ST)
    x0 = rpx()
    y0 = rb(PY)
    cam0 = rcam()
  end
  if JOY2_RAM ~= nil and f >= 45 and f <= 65 then
    local j2 = rb(JOY2_RAM)
    if j2 ~= 0 then joy2_seen = j2 end
  end
  if BALLZ ~= nil and f >= 30 and f <= 175 then
    local bz = rb(BALLZ)
    if bz > ball_max_z then ball_max_z = bz end
  end
  if SMETER ~= nil and f >= 30 and f <= 175 then
    local sm = rb(SMETER)
    if sm > smeter_max then smeter_max = sm end
  end
  if f == 95 then
    x_right = rpx()
    y_down = rb(PY)
    cam_right = rcam()
  end
  if f >= 105 and f <= 135 then
    local y = rb(PY)
    if min_y == nil or y < min_y then min_y = y end
  end
  if f == 180 then
    x_left = rpx()
    y_up = rb(PY)
    if SHOTS ~= nil then shots = rb(SHOTS) end
    if INTERACT ~= nil then interact = rb(INTERACT) end
    if FHITS ~= nil then fhits = rb(FHITS) end
    if RDIST ~= nil then rdist = rb(RDIST) end
    if IRQC ~= nil then irqc = rb(IRQC) end
    frame_cnt = rb(FRAME)
    lag_cnt = rb(LAG)
  end
"#,
        );
    }

    let _ = write!(
        lua,
        r#"  if f == {shot_frame} and shot_file ~= nil then
    local png = emu.takeScreenshot()
    local sf = io.open(shot_file, "wb")
    if sf then sf:write(png); sf:close() end
  end
  if f >= {total_frames} then
    sig_end = frame_sig()
    write_metrics()
    emu.stop(0)
  end
end, emu.eventType.endFrame)
"#
    );
    lua
}

pub fn parse_metrics(text: &str) -> EmuMetrics {
    let mut m = EmuMetrics::default();
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else { continue };
        match k {
            "frames" => m.frames = v.parse().unwrap_or(0),
            "hit_main" => m.hit_main_loop = v == "true",
            "logic_cycles" => m.max_logic_cycles = v.parse().ok(),
            "nmi_cycles" => m.max_nmi_cycles = v.parse().ok(),
            "rendered_nmi_samples" => m.rendered_nmi_samples = v.parse().unwrap_or(0),
            "min_vblank_slack_dots" => m.min_vblank_slack_dots = v.parse().ok(),
            "max_spr" => m.max_scanline_sprites = v.parse().unwrap_or(0),
            "max_oam" => m.max_visible_sprites = v.parse().ok(),
            "bad_pal" => m.bad_palette = v == "true",
            "title_colors" => m.title_colors = v.parse().ok(),
            "sig_title" => m.sig_title = v.parse().ok(),
            "sig_start" => m.sig_start = v.parse().ok(),
            "sig_play" => m.sig_play = v.parse().ok(),
            "sig_end" => m.sig_end = v.parse().ok(),
            "state_play" => m.state_play = v.parse().ok(),
            "x0" => m.x0 = v.parse().ok(),
            "y0" => m.y0 = v.parse().ok(),
            "cam0" => m.cam0 = v.parse().ok(),
            "x_right" => m.x_right = v.parse().ok(),
            "cam_right" => m.cam_right = v.parse().ok(),
            "x_left" => m.x_left = v.parse().ok(),
            "y_down" => m.y_down = v.parse().ok(),
            "y_up" => m.y_up = v.parse().ok(),
            "min_y" => m.min_y_jump = v.parse().ok(),
            "shots" => m.shots_fired = v.parse().ok(),
            "interact" => m.interact_cnt = v.parse().ok(),
            "frame_cnt" => m.frame_cnt = v.parse().ok(),
            "lag_cnt" => m.lag_cnt = v.parse().ok(),
            "apu_writes" => m.apu_writes = v.parse().ok(),
            "joy2_seen" => m.joy2_seen = v.parse().ok(),
            "fhits" => m.fight_hits = v.parse().ok(),
            "rdist" => m.road_dist = v.parse().ok(),
            "irqc" => m.irq_hits = v.parse().ok(),
            "dmc_writes" => m.dmc_writes = v.parse().ok(),
            "ball_max_z" => m.ball_max_z = v.parse().ok(),
            "shot_meter_max" => m.shot_meter_max = v.parse().ok(),
            _ => {}
        }
    }
    m
}

/// Require an emulator run with makeNES game symbols and fail any warning.
pub fn enforce_strict_validation(report: &mut ValidationReport) {
    for result in &mut report.checks {
        if result.status == "warn" {
            result.status = "fail".into();
        }
    }
    if !report.checks.iter().any(|result| result.name == "emu_start") {
        report.checks.push(check("runtime_coverage", "fail", "strict validation requires Mesen 2 and matching game debug symbols"));
    }
    report.passed = report.checks.iter().all(|result| result.status == "pass");
}

pub fn validate_rom(
    rom_path: &Path,
    dbg: Option<&str>,
    spec: Option<&GameSpec>,
    bg_tiles: Option<usize>,
    screenshot: Option<&Path>,
) -> Result<ValidationReport, String> {
    let genre = spec.map(|s| s.genre.as_str()).unwrap_or("platformer");
    validate_rom_with_mesen(rom_path, dbg, spec, bg_tiles, genre, screenshot, find_mesen().as_deref())
}

pub fn validate_rom_with_mesen(
    rom_path: &Path,
    dbg: Option<&str>,
    spec: Option<&GameSpec>,
    bg_tiles: Option<usize>,
    genre: &str,
    screenshot: Option<&Path>,
    mesen_opt: Option<&Path>,
) -> Result<ValidationReport, String> {
    let rom = crate::read_bytes_bounded(rom_path, crate::MAX_ROM_FILE_BYTES)?;
    let mut checks = validate_static(&rom, dbg, spec, bg_tiles);

    if checks.iter().any(|c| c.name == "ines_header" && c.status == "fail") {
        return Ok(ValidationReport { passed: false, checks, metrics: None, screenshot: None, commit: None });
    }

    let Some(mesen) = mesen_opt else {
        checks.push(check(
            "emulator",
            "warn",
            "Mesen 2 not found (set MESEN_BIN or install to ~/tools/mesen/Mesen); skipped dynamic checks",
        ));
        let passed = checks.iter().all(|c| c.status != "fail");
        return Ok(ValidationReport { passed, checks, metrics: None, screenshot: None, commit: None });
    };

    let syms = dbg.map(parse_dbg_symbols).unwrap_or_default();
    let has_main = syms.contains_key("main_loop");
    let has_game_syms = ["state", "px_lo", "px_hi", "py", "cam_lo", "cam_hi", "frame", "lag_count"]
        .iter()
        .all(|k| syms.contains_key(*k));

    let abs_rom = fs::canonicalize(rom_path).map_err(crate::io_err)?;
    let tmpdir = crate::make_private_temp_dir("makenes_val")?;
    let xdg_dir = tmpdir.join("xdg");
    let metrics_path = tmpdir.join("metrics.txt");
    let lua_path = tmpdir.join("validate.lua");
    let tmp_shot = screenshot.map(|_| tmpdir.join("shot.png"));
    let lua_src = generate_lua(&syms, genre, &metrics_path, tmp_shot.as_deref());
    fs::write(&lua_path, lua_src).map_err(crate::io_err)?;

    let out = mesen_command(mesen, &abs_rom, &lua_path, &xdg_dir)
        .output()
        .map_err(crate::io_err)?;

    let metrics_text = fs::read_to_string(&metrics_path).ok();
    let mut shot_copied = false;
    if let (Some(dst), Some(src)) = (screenshot, tmp_shot.as_ref()) {
        crate::ensure_parent(dst)?;
        shot_copied = fs::copy(src, dst).is_ok();
    }
    let _ = fs::remove_dir_all(&tmpdir);

    let Some(text) = metrics_text else {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        checks.push(check(
            "emu_boot",
            "fail",
            format!("Mesen 2 exited with {:?} without writing metrics; stdout={stdout} stderr={stderr}", out.status.code()),
        ));
        return Ok(ValidationReport { passed: false, checks, metrics: None, screenshot: None, commit: None });
    };

    let m = parse_metrics(&text);
    let booted = if has_main {
        m.hit_main_loop && m.frame_cnt.map(|fc| fc > 0).unwrap_or(true)
    } else {
        m.frames > 0
    };
    checks.push(check(
        "emu_boot",
        if booted { "pass" } else { "fail" },
        format!("frames={} hit_main_loop={} frame_cnt={:?}", m.frames, m.hit_main_loop, m.frame_cnt),
    ));

    if has_game_syms {
        checks.push(check(
            "emu_start",
            if m.state_play == Some(1) { "pass" } else { "fail" },
            format!("state after Start = {:?} (expected 1 = ST_PLAY)", m.state_play),
        ));
        let moved_r = matches!((m.x0, m.x_right), (Some(a), Some(b)) if b > a);
        checks.push(check(
            "emu_move_right",
            if moved_r { "pass" } else { "fail" },
            format!("x: {:?} -> {:?}, cam: {:?} -> {:?}", m.x0, m.x_right, m.cam0, m.cam_right),
        ));
        if matches!(genre, "platformer" | "brawler") {
            let jumped = matches!((m.y0, m.min_y_jump), (Some(a), Some(b)) if b < a);
            checks.push(check(
                "emu_jump",
                if jumped { "pass" } else { "fail" },
                format!("y0={:?} min_y_jump={:?}", m.y0, m.min_y_jump),
            ));
            let moved_l = matches!((m.x_right, m.x_left), (Some(a), Some(b)) if b < a);
            checks.push(check(
                "emu_move_left",
                if moved_l { "pass" } else { "fail" },
                format!("x: {:?} -> {:?}", m.x_right, m.x_left),
            ));
            if genre == "brawler" {
                let swung = m.interact_cnt.unwrap_or(0) > 0;
                checks.push(check("emu_melee_action", if swung { "pass" } else { "fail" }, format!("swings={:?}", m.interact_cnt)));
            }
        } else if genre == "run-and-gun" {
            let fired = m.shots_fired.unwrap_or(0) > 0;
            checks.push(check("emu_fire", if fired { "pass" } else { "fail" }, format!("shots={:?}", m.shots_fired)));
            let p2_ok = m.joy2_seen.unwrap_or(0) != 0;
            checks.push(check("emu_2p_input", if p2_ok { "pass" } else { "fail" }, format!("joy2_seen={:?}", m.joy2_seen)));
        } else if genre == "tactics" {
            let aligned = m.x_right.is_some_and(|x| x % 16 == 0)
                && m.y_down.is_some_and(|y| y % 16 == 0);
            checks.push(check("emu_grid_alignment", if aligned { "pass" } else { "fail" },
                format!("x={:?}, y={:?}", m.x_right, m.y_down)));
        } else if genre == "jrpg" {
            // The controller campaign proves turns and victories; smoke only samples
            // exploration because authored encounters can legitimately halt movement.
            let encountered = m.interact_cnt.unwrap_or(0) > 0;
            let traveled = matches!((m.y0, m.y_down), (Some(a), Some(b)) if b != a) || encountered;
            checks.push(check("emu_explore_or_encounter", if traveled { "pass" } else { "fail" },
                format!("y={:?} -> {:?}, interactions={:?}", m.y0, m.y_down, m.interact_cnt)));
        } else if genre == "top-down" {
            let moved_d = matches!((m.y0, m.y_down), (Some(a), Some(b)) if b > a);
            checks.push(check(
                "emu_move_down",
                if moved_d { "pass" } else { "fail" },
                format!("y: {:?} -> {:?}", m.y0, m.y_down),
            ));
            let moved_l = matches!((m.x_right, m.x_left), (Some(a), Some(b)) if b < a);
            checks.push(check(
                "emu_move_left",
                if moved_l { "pass" } else { "fail" },
                format!("x: {:?} -> {:?}", m.x_right, m.x_left),
            ));
            let moved_u = matches!((m.y_down, m.y_up), (Some(a), Some(b)) if b < a);
            checks.push(check(
                "emu_move_up",
                if moved_u { "pass" } else { "fail" },
                format!("y: {:?} -> {:?}", m.y_down, m.y_up),
            ));
            let interacted = m.interact_cnt.unwrap_or(0) > 0;
            checks.push(check(
                "emu_interact",
                if interacted { "pass" } else { "fail" },
                format!("interact_cnt={:?}", m.interact_cnt),
            ));
        } else if genre == "racing" {
            let steered = matches!((m.y_down, m.y_up), (Some(a), Some(b)) if b != a);
            checks.push(check(
                "emu_steer",
                if steered { "pass" } else { "fail" },
                format!("y: {:?} -> {:?}", m.y_down, m.y_up),
            ));
            let p2_ok = m.joy2_seen.unwrap_or(0) != 0;
            checks.push(check(
                "emu_2p_input",
                if p2_ok { "pass" } else { "fail" },
                format!("joy2_seen={:?}", m.joy2_seen),
            ));
        } else if genre == "pseudo3d" {
            let advanced = m.road_dist.unwrap_or(0) > 0;
            checks.push(check(
                "emu_road_advance",
                if advanced { "pass" } else { "fail" },
                format!("road_dist={:?}", m.road_dist),
            ));
            let irq_ok = m.irq_hits.unwrap_or(0) > 0;
            checks.push(check(
                "emu_mmc3_irq",
                if irq_ok { "pass" } else { "fail" },
                format!("irq_hits={:?}", m.irq_hits),
            ));
            let dmc_ok = m.dmc_writes.unwrap_or(0) > 0;
            checks.push(check(
                "emu_dmc_audio",
                if dmc_ok { "pass" } else { "fail" },
                format!("dmc_writes={:?}", m.dmc_writes),
            ));
        } else if genre == "fighting" {
            let jumped = matches!((m.y0, m.min_y_jump), (Some(a), Some(b)) if b < a);
            checks.push(check(
                "emu_jump",
                if jumped { "pass" } else { "fail" },
                format!("y0={:?} min_y_jump={:?}", m.y0, m.min_y_jump),
            ));
            let attacked = m.fight_hits.unwrap_or(0) > 0;
            checks.push(check(
                "emu_attack",
                if attacked { "pass" } else { "fail" },
                format!("fight_hits={:?}", m.fight_hits),
            ));
            let p2_ok = m.joy2_seen.unwrap_or(0) != 0;
            checks.push(check(
                "emu_2p_input",
                if p2_ok { "pass" } else { "fail" },
                format!("joy2_seen={:?}", m.joy2_seen),
            ));
        } else if genre == "football" {
            let flight = m.ball_max_z.unwrap_or(0) > 0;
            checks.push(check(
                "emu_ball_flight",
                if flight { "pass" } else { "fail" },
                format!("ball_max_z={:?}", m.ball_max_z),
            ));
            let p2_ok = m.joy2_seen.unwrap_or(0) != 0;
            checks.push(check(
                "emu_2p_input",
                if p2_ok { "pass" } else { "fail" },
                format!("joy2_seen={:?}", m.joy2_seen),
            ));
            if syms.contains_key("play_dmc") {
                let dmc_ok = m.dmc_writes.unwrap_or(0) > 0;
                checks.push(check(
                    "emu_dmc_audio",
                    if dmc_ok { "pass" } else { "fail" },
                    format!("dmc_writes={:?}", m.dmc_writes),
                ));
            }
        } else if genre == "basketball" {
            let arc = m.ball_max_z.unwrap_or(0) > 0 && m.shot_meter_max.unwrap_or(0) > 0;
            checks.push(check(
                "emu_shot_arc",
                if arc { "pass" } else { "fail" },
                format!("ball_max_z={:?} shot_meter_max={:?}", m.ball_max_z, m.shot_meter_max),
            ));
            let p2_ok = m.joy2_seen.unwrap_or(0) != 0;
            checks.push(check(
                "emu_2p_input",
                if p2_ok { "pass" } else { "fail" },
                format!("joy2_seen={:?}", m.joy2_seen),
            ));
            if syms.contains_key("play_dmc") {
                let dmc_ok = m.dmc_writes.unwrap_or(0) > 0;
                checks.push(check(
                    "emu_dmc_audio",
                    if dmc_ok { "pass" } else { "fail" },
                    format!("dmc_writes={:?}", m.dmc_writes),
                ));
            }
        } else {
            let scrolled = matches!((m.cam0, m.cam_right), (Some(a), Some(b)) if b > a);
            checks.push(check(
                "emu_scroll",
                if scrolled { "pass" } else { "fail" },
                format!("cam: {:?} -> {:?}", m.cam0, m.cam_right),
            ));
            let fired = m.shots_fired.unwrap_or(0) > 0;
            checks.push(check(
                "emu_fire",
                if fired { "pass" } else { "fail" },
                format!("shots_fired={:?}", m.shots_fired),
            ));
        }
        // NTSC frame and vblank ceilings, rounded down to whole CPU cycles.
        // https://www.nesdev.org/wiki/Cycle_reference_chart
        for (name, peak, limit) in [
            ("emu_logic_cycles", m.max_logic_cycles, NTSC_FRAME_CYCLES),
            ("emu_nmi_cycles", m.max_nmi_cycles, NTSC_VBLANK_CYCLES),
        ] {
            let measured = peak.unwrap_or(0);
            let status = if (1..=limit).contains(&measured) { "pass" } else { "warn" };
            let detail = if measured == 0 {
                "no samples; rebuild the ROM and matching debug symbols".to_string()
            } else {
                format!("peak {measured} CPU cycles, NTSC ceiling {limit}")
            };
            checks.push(check(name, status, detail));
        }
        checks.push(check(
            "emu_vblank_deadline",
            if m.rendered_nmi_samples > 0 && m.min_vblank_slack_dots.is_some_and(|dots| dots >= 0) { "pass" } else { "warn" },
            format!("minimum PPU dots before pre-render={:?}, rendered NMI samples={}", m.min_vblank_slack_dots, m.rendered_nmi_samples),
        ));
        let lag = m.lag_cnt.unwrap_or(0);
        checks.push(check("emu_lag_frames", if lag == 0 { "pass" } else { "warn" }, format!("{lag} lag frames")));
        let apu = m.apu_writes.unwrap_or(0);
        checks.push(check("emu_audio", if apu > 0 { "pass" } else { "fail" }, format!("apu_writes={apu}")));
    }

    checks.push(check(
        "emu_sprite_limit",
        if m.max_scanline_sprites <= 8 { "pass" } else { "warn" },
        format!("max sprites on any scanline = {}", m.max_scanline_sprites),
    ));
    if let Some(sp) = spec {
        checks.push(check(
            "emu_oam_budget",
            if m.max_visible_sprites.is_some_and(|n| n <= sp.sprite_budget) { "pass" } else { "fail" },
            format!("peak visible OAM sprites={:?}, budget={}", m.max_visible_sprites, sp.sprite_budget),
        ));
    }
    checks.push(check(
        "emu_palette_ram",
        if !m.bad_palette { "pass" } else { "fail" },
        if !m.bad_palette { "all palette RAM entries valid" } else { "illegal palette byte ($0D or >$3F) detected" },
    ));
    let title_cols = m.title_colors.unwrap_or(0);
    checks.push(check(
        "emu_screen_rendered",
        if title_cols >= 2 { "pass" } else { "fail" },
        format!("sampled {title_cols} distinct colors on frame 10"),
    ));
    let start_changed = matches!((m.sig_title, m.sig_start), (Some(a), Some(b)) if a != b);
    let play_changed = matches!((m.sig_start, m.sig_play), (Some(a), Some(b)) if a != b);
    let end_changed = matches!((m.sig_play, m.sig_end), (Some(a), Some(b)) if a != b);
    let visual_ok = start_changed && play_changed && end_changed;
    checks.push(check(
        "emu_visual_response",
        if visual_ok { "pass" } else if has_game_syms { "fail" } else { "warn" },
        format!("title->start={start_changed} start->play={play_changed} play->end={end_changed}"),
    ));

    let passed = checks.iter().all(|c| c.status != "fail");
    let shot_str = screenshot
        .filter(|_| shot_copied)
        .map(|p| p.to_string_lossy().into_owned());
    Ok(ValidationReport { passed, checks, metrics: Some(m), screenshot: shot_str, commit: None })
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ReplaySegment {
    pub from: u32,
    pub to: u32,
    pub buttons: Vec<String>,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ReplayExpect {
    pub min_score: Option<u32>,
    pub level_at_least: Option<u8>,
    pub state_in: Option<Vec<u8>>,
    /// Cumulative lag NMIs, not the final wrapping engine byte.
    pub max_lag: Option<u32>,
    pub max_sprites: Option<u8>,
    pub max_oam: Option<u8>,
    pub max_logic_cycles: Option<u32>,
    pub max_nmi_cycles: Option<u32>,
    pub min_apu_writes: Option<u32>,
    pub visual_change: Option<bool>,
    pub min_unique_frames: Option<u32>,
    pub min_distinct_colors: Option<u32>,
    /// Optional per-stage bounds on complete rendered gameplay updates.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stage_updates: Vec<StageUpdateExpectation>,
}

/// Stage indices are zero-based, and retries accumulate within each stage.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct StageUpdateExpectation {
    pub stage: u8,
    pub min: u32,
    pub max: u32,
}

/// Read-only assertion against a one-byte debug symbol in NES internal RAM.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ReplayAssertion {
    pub frame: u32,
    pub symbol: String,
    pub equals: u8,
}

/// Expected and observed RAM byte at a particular end-frame boundary.
#[derive(Serialize, Clone, Debug)]
pub struct AssertionResult {
    pub frame: u32,
    pub symbol: String,
    pub expected: u8,
    pub actual: Option<u8>,
    pub passed: bool,
}

/// NTSC whole-cycle ceilings. Rendering-off initialization is not gameplay.
pub const NTSC_FRAME_CYCLES: u32 = 29_780;
pub const NTSC_VBLANK_CYCLES: u32 = 2_273;

impl ReplayExpect {
    /// Strict CLI/MCP runs may tighten, but never relax, the hardware ceilings.
    pub fn require_hardware(&mut self, sprite_budget: u8) {
        self.max_lag = Some(0);
        self.max_sprites = Some(self.max_sprites.unwrap_or(8).min(8));
        self.max_oam = Some(self.max_oam.unwrap_or(sprite_budget).min(sprite_budget));
        self.max_logic_cycles = Some(self.max_logic_cycles.unwrap_or(NTSC_FRAME_CYCLES).min(NTSC_FRAME_CYCLES));
        self.max_nmi_cycles = Some(self.max_nmi_cycles.unwrap_or(NTSC_VBLANK_CYCLES).min(NTSC_VBLANK_CYCLES));
    }
}

/// Runtime evidence from the same replay, never a separate smoke run.
/// Missing peaks mean there were no samples; zero is not a measured pass.
#[derive(Serialize, Clone, Debug, Default)]
pub struct ReplayRuntime {
    pub ppu_samples: u32,
    pub sprite_samples: u32,
    pub max_visible_sprites: Option<u8>,
    pub sprite_peak_frame: Option<u32>,
    pub oam_peak_frame: Option<u32>,
    pub play_frames: u32,
    /// Bit i is set when stage i completes a measured rendered logic update (zero based).
    pub played_levels_mask: u16,
    /// Counts from the frame-ready observer. None means no complete symbol map.
    pub stage_updates: Option<[u32; 16]>,
    pub logic_samples: u32,
    pub max_logic_cycles: Option<u32>,
    pub logic_peak_frame: Option<u32>,
    pub nmi_samples: u32,
    pub max_nmi_cycles: Option<u32>,
    pub nmi_peak_frame: Option<u32>,
    /// Signed PPU-dot margin to the start of NTSC pre-render after the entire NMI.
    pub min_vblank_slack_dots: Option<i32>,
    pub rendered_nmi_samples: u32,
    pub vblank_peak_frame: Option<u32>,
    pub first_lag_frame: Option<u32>,
}

/// Structured observations from a completed deterministic replay.
#[derive(Serialize, Clone, Debug)]
pub struct ReplayMetrics {
    pub frames: u32,
    pub requested_frames: u32,
    pub score: Option<u32>,
    pub level: Option<u8>,
    pub state: Option<u8>,
    /// Total lag NMIs observed, including wraps of the engine counter.
    pub lag: Option<u32>,
    pub lag_counter: Option<u8>,
    pub runtime: ReplayRuntime,
    pub max_scanline_sprites: u8,
    pub bad_palette: bool,
    pub apu_writes: u32,
    pub unique_frames: u32,
    pub max_colors: u32,
}

/// A read-only byte request. Values come from the debug symbol map, never Lua source.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ReplayWatch {
    pub frame: u32,
    pub symbol: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct ReplaySample {
    pub frame: u32,
    pub symbol: String,
    pub value: u8,
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ReplaySpec {
    pub frames: u32,
    #[serde(default)]
    pub inputs: Vec<ReplaySegment>,
    /// Optional second controller timeline; both ports are explicitly set each frame.
    #[serde(default)]
    pub inputs_p2: Vec<ReplaySegment>,
    /// Optional intermediate observations for progression and gameplay regression tests.
    #[serde(default)]
    pub assertions: Vec<ReplayAssertion>,
    #[serde(default)]
    pub watch: Vec<ReplayWatch>,
    #[serde(default)]
    pub expect: ReplayExpect,
}

const VALID_BUTTONS: &[&str] = &["a", "b", "select", "start", "up", "down", "left", "right"];

/// Verify that every replay button name is an allowed NES button before Lua code generation.
pub fn validate_replay_buttons(replay: &ReplaySpec) -> Result<(), String> {
    for (port, segments) in [(1, &replay.inputs), (2, &replay.inputs_p2)] {
        if segments.len() > 1024 {
            return Err(format!("replay port {port} supports at most 1024 input segments"));
        }
        for (i, seg) in segments.iter().enumerate() {
            if seg.buttons.len() > 8 {
                return Err(format!("replay port {port} segment {i} supports at most 8 buttons"));
            }
            for b in &seg.buttons {
                if !VALID_BUTTONS.contains(&b.as_str()) {
                    return Err(format!("invalid replay button '{b}' in port {port} segment {i}"));
                }
            }
        }
    }
    Ok(())
}

/// Verify a ROM file is bounded and starts with the iNES magic before launching Mesen 2.
pub fn check_rom_magic(rom_path: &Path) -> Result<(), String> {
    let rom = crate::read_bytes_bounded(rom_path, crate::MAX_ROM_FILE_BYTES)?;
    if rom.len() < 16 || &rom[0..4] != b"NES\x1a" {
        return Err(format!("invalid iNES header in {}", rom_path.display()));
    }
    Ok(())
}

/// Parse and validate a deterministic Mesen 2 input replay JSON document.
pub fn parse_replay(raw: &str) -> Result<ReplaySpec, String> {
    parse_replay_bounded(raw, 7200)
}

/// Local build and validation runs can cover a three-minute campaign.
/// Keep sandboxed MCP requests and preview capture on the shorter budget.
pub fn parse_campaign_replay(raw: &str) -> Result<ReplaySpec, String> {
    parse_replay_bounded(raw, 10_800)
}

fn parse_replay_bounded(raw: &str, max_frames: u32) -> Result<ReplaySpec, String> {
    let mut spec: ReplaySpec = serde_json::from_str(raw).map_err(|e| format!("invalid replay JSON: {e}"))?;
    if spec.frames == 0 || spec.frames > max_frames {
        return Err(format!("replay frames must be 1..={max_frames}, got {}", spec.frames));
    }
    for (port, segments) in [(1, &mut spec.inputs), (2, &mut spec.inputs_p2)] {
        for (i, seg) in segments.iter_mut().enumerate() {
            if seg.from > seg.to || seg.to > spec.frames {
                return Err(format!("replay port {port} segment {i} range {}..={} exceeds 0..={}", seg.from, seg.to, spec.frames));
            }
            for b in &mut seg.buttons {
                *b = b.to_ascii_lowercase();
            }
        }
    }
    validate_replay_buttons(&spec)?;
    validate_replay_assertions(&spec)?;
    Ok(spec)
}

fn replay_requests(replay: &ReplaySpec) -> impl Iterator<Item = (u32, &str)> {
    replay.assertions.iter().map(|a| (a.frame, a.symbol.as_str()))
        .chain(replay.watch.iter().map(|w| (w.frame, w.symbol.as_str())))
}

/// Bound the amount of scripted observation and reject unreachable frame numbers.
fn validate_replay_assertions(replay: &ReplaySpec) -> Result<(), String> {
    let mut seen = 0u16;
    for bounds in &replay.expect.stage_updates {
        if bounds.stage >= 16 || bounds.min > bounds.max || bounds.max > replay.frames {
            return Err("stage_updates requires stage 0..=15 and 0 <= min <= max <= replay frames".into());
        }
        let bit = 1u16 << bounds.stage;
        if seen & bit != 0 {
            return Err(format!("duplicate stage_updates expectation for stage {}", bounds.stage));
        }
        seen |= bit;
    }
    if replay.assertions.len() + replay.watch.len() > 128 {
        return Err("replay supports at most 128 assertions and watches combined".into());
    }
    for (frame, symbol) in replay_requests(replay) {
        if frame == 0 || frame > replay.frames {
            return Err(format!("observation frame {frame} is outside 1..={}", replay.frames));
        }
        if !valid_watch_symbol(symbol) {
            return Err("expected a 1..=64 byte ASCII symbol using letters, digits or underscores".into());
        }
    }
    Ok(())
}

pub(crate) fn valid_watch_symbol(symbol: &str) -> bool {
    !symbol.is_empty() && symbol.len() <= 64 && symbol.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Generate input-poll code shared by replay validation and preview capture.
pub(crate) fn replay_input_lua(replay: &ReplaySpec) -> String {
    let mut lua = String::new();
    for (name, segments) in [("inp", &replay.inputs), ("inp2", &replay.inputs_p2)] {
        for seg in segments {
            let sets: String = seg.buttons.iter().map(|b| format!("{name}.{b}=true;")).collect();
            let _ = writeln!(lua, "  if f >= {} and f <= {} then {sets} end", seg.from, seg.to);
        }
    }
    lua
}

fn generate_replay_lua(syms: &BTreeMap<String, u32>, replay: &ReplaySpec, metrics_path: &Path, snapshots: &[(u32, PathBuf)]) -> Result<String, String> {
    validate_replay_buttons(replay)?;
    validate_replay_assertions(replay)?;
    let first_frame = replay.frames.min(10);
    let mut lua = String::new();
    let _ = writeln!(lua, "local f = 0");
    let _ = writeln!(lua, "local max_spr = 0");
    let _ = writeln!(lua, "local bad_pal = false");
    let _ = writeln!(lua, "local apu_writes = 0");
    let _ = writeln!(lua, "local sig_first, sig_last");
    let _ = writeln!(lua, "local seen_sigs = {{}}");
    let _ = writeln!(lua, "local unique_frames = 0");
    let _ = writeln!(lua, "local max_colors = 0");
    let _ = writeln!(lua, "local observations = {{}}");
    let _ = writeln!(lua, "local metrics_file = \"{}\"", crate::lua_escape(&metrics_path.to_string_lossy()));
    let _ = writeln!(
        lua,
        "emu.addMemoryCallback(function() apu_writes = apu_writes + 1 end, emu.callbackType.write, 0x4000, 0x400F)"
    );
    let _ = writeln!(lua, "local function rb(a) return emu.read(a, emu.memType.nesInternalRam) end");
    lua.push_str(r#"local initialized, oam_ready = false, false
local ppu_samples, sprite_samples, max_oam = 0, 0, 0
local sprite_peak_frame, oam_peak_frame
local play_frames = 0
-- Power-on OAM is undefined until the engine publishes its first DMA.
emu.addMemoryCallback(function() oam_ready = true end, emu.callbackType.write, 0x4014)
"#);
    if let Some(main) = syms.get("main_loop") {
        let _ = writeln!(lua, "emu.addMemoryCallback(function() initialized = true end, emu.callbackType.exec, {main})");
    }
    append_timing_observer(&mut lua, syms);
    let _ = write!(
        lua,
        r#"local function frame_sig()
  local buf = emu.getScreenBuffer()
  local h = 2166136261
  local seen = {{}}
  local u = 0
  for i = 1, #buf, 17 do
    local p = buf[i] & 0xFFFFFF
    if not seen[p] then seen[p] = true; u = u + 1 end
    h = ((h ~ p) * 16777619) & 0xFFFFFFFF
  end
  return h, u
end
emu.addEventCallback(function()
  local inp = {{}}
  local inp2 = {{}}
"#
    );
    lua.push_str(&replay_input_lua(replay));
    // Avoid using the wrapping engine frame byte as an initialization sentinel.
    let ppu_gate = if syms.contains_key("main_loop") { "initialized".to_string() } else { format!("f >= {first_frame}") };
    let sprite_gate = syms.get("mask_sh").map_or_else(|| "oam_ready".into(), |addr| format!("oam_ready and (rb({addr}) & 0x10) ~= 0"));
    let play_gate = match (syms.get("state"), syms.get("mask_sh")) {
        (Some(state), Some(mask)) => format!(r#"  if initialized and rb({state}) == 1 and (rb({mask}) & 0x18) ~= 0 then
    play_frames = play_frames + 1
  end"#),
        _ => String::new(),
    };
    let _ = write!(
        lua,
        r#"  emu.setInput(inp, 0, 0)
  emu.setInput(inp2, 0, 1)
end, emu.eventType.inputPolled)
emu.addEventCallback(function()
  -- Mesen stop is asynchronous: never overwrite completed evidence.
  if f >= {} then return end
  f = f + 1
"#,
        replay.frames
    );
    for (i, (frame, symbol)) in replay_requests(replay).enumerate() {
        let addr = syms.get(symbol).copied().filter(|&a| a < 0x800)
            .ok_or_else(|| format!("replay requires a matching internal RAM symbol '{symbol}'"))?;
        let _ = writeln!(lua, "  if f == {frame} then observations[{i}] = rb({addr}) end");
    }
    for (frame, path) in snapshots {
        let _ = writeln!(lua, r#"  if f == {frame} then
    local sf = io.open("{}", "wb")
    if sf then sf:write(emu.takeScreenshot()); sf:close() end
  end"#, crate::lua_escape(&path.to_string_lossy()));
    }
    let _ = write!(lua, r#"{play_gate}
  if {ppu_gate} then
    ppu_samples = ppu_samples + 1
    if {sprite_gate} then
      sprite_samples = sprite_samples + 1
      local line = {{}}
      local active, peak = 0, 0
      for i = 0, 63 do
        local y = emu.read(i * 4, emu.memType.nesSpriteRam)
        if y < 239 then
          active = active + 1
          for dy = 1, 8 do
            local sy = y + dy
            if sy < 240 then
              local c = (line[sy] or 0) + 1
              line[sy] = c
              if c > peak then peak = c end
            end
          end
        end
      end
      if not sprite_peak_frame or peak > max_spr then max_spr = peak; sprite_peak_frame = f end
      if not oam_peak_frame or active > max_oam then max_oam = active; oam_peak_frame = f end
    end
    for i = 0, 31 do
      local v = emu.read(i, emu.memType.nesPaletteRam)
      if v == 0x0D or v > 0x3F then bad_pal = true end
    end
  end
  if f == {first_frame} or (f % 30 == 0) then
    local sig, u = frame_sig()
    if f == {first_frame} then sig_first = sig end
    if u > max_colors then max_colors = u end
    if not seen_sigs[sig] then seen_sigs[sig] = true; unique_frames = unique_frames + 1 end
  end
  if f >= {} then
    local sig, u = frame_sig()
    sig_last = sig
    if u > max_colors then max_colors = u end
    if not seen_sigs[sig] then seen_sigs[sig] = true; unique_frames = unique_frames + 1 end
    local out = io.open(metrics_file, "w")
    if out then
      out:write("frames=" .. tostring(f) .. "\n")
      out:write("max_spr=" .. tostring(max_spr) .. "\n")
      out:write("ppu_samples=" .. tostring(ppu_samples) .. "\n")
      out:write("sprite_samples=" .. tostring(sprite_samples) .. "\n")
      out:write("play_frames=" .. tostring(play_frames) .. "\n")
      out:write("played_levels_mask=" .. tostring(played_levels_mask) .. "\n")
      if stage_updates then out:write("stage_updates=" .. table.concat(stage_updates, ",") .. "\n") end
      out:write("logic_samples=" .. tostring(logic_samples) .. "\n")
      out:write("nmi_samples=" .. tostring(nmi_samples) .. "\n")
      if sprite_samples > 0 then
        out:write("max_oam=" .. tostring(max_oam) .. "\n")
        out:write("sprite_peak_frame=" .. tostring(sprite_peak_frame) .. "\n")
        out:write("oam_peak_frame=" .. tostring(oam_peak_frame) .. "\n")
      end
      if logic_peak then
        out:write("logic_cycles=" .. tostring(logic_peak) .. "\n")
        out:write("logic_peak_frame=" .. tostring(logic_peak_frame) .. "\n")
      end
      if nmi_peak then
        out:write("nmi_cycles=" .. tostring(nmi_peak) .. "\n")
        out:write("nmi_peak_frame=" .. tostring(nmi_peak_frame) .. "\n")
        out:write("lag=" .. tostring(lag_total) .. "\n")
      end
      out:write("rendered_nmi_samples=" .. tostring(rendered_nmi_samples) .. "\n")
      if min_vblank_slack_dots then
        out:write("min_vblank_slack_dots=" .. tostring(min_vblank_slack_dots) .. "\n")
        out:write("vblank_peak_frame=" .. tostring(vblank_peak_frame) .. "\n")
      end
      if first_lag_frame then out:write("first_lag_frame=" .. tostring(first_lag_frame) .. "\n") end
      out:write("bad_pal=" .. tostring(bad_pal) .. "\n")
      out:write("apu_writes=" .. tostring(apu_writes) .. "\n")
      out:write("unique_frames=" .. tostring(unique_frames) .. "\n")
      out:write("max_colors=" .. tostring(max_colors) .. "\n")
      if sig_first ~= nil then out:write("sig_first=" .. tostring(sig_first) .. "\n") end
      if sig_last ~= nil then out:write("sig_last=" .. tostring(sig_last) .. "\n") end
"#,
        replay.frames
    );
    if let Some(&a) = syms.get("score") {
        let _ = writeln!(
            lua,
            "      local sc = rb({a})*1000 + rb({a}+1)*100 + rb({a}+2)*10 + rb({a}+3); out:write(\"score=\" .. tostring(sc) .. \"\\n\")"
        );
    }
    if let Some(&a) = syms.get("level") {
        let _ = writeln!(lua, "      out:write(\"level=\" .. tostring(rb({a})) .. \"\\n\")");
    }
    if let Some(&a) = syms.get("state") {
        let _ = writeln!(lua, "      out:write(\"state=\" .. tostring(rb({a})) .. \"\\n\")");
    }
    if let Some(&a) = syms.get("lag_count") {
        let _ = writeln!(lua, "      out:write(\"lag_counter=\" .. tostring(rb({a})) .. \"\\n\")");
    }
    for i in 0..replay.assertions.len() + replay.watch.len() {
        let _ = writeln!(lua, "      if observations[{i}] ~= nil then out:write(\"assertion_{i}=\" .. tostring(observations[{i}]) .. \"\\n\") end");
    }
    lua.push_str("      out:close()\n    end\n    emu.stop(0)\n  end\nend, emu.eventType.endFrame)\n");
    Ok(lua)
}

/// Run a deterministic input replay against a ROM using the discovered Mesen 2 binary.
pub fn validate_replay(rom_path: &Path, dbg: Option<&str>, replay: &ReplaySpec) -> Result<CheckResult, String> {
    validate_replay_with_mesen(rom_path, dbg, replay, find_mesen().as_deref())
}

/// Run a deterministic input replay against a ROM in headless Mesen 2 and evaluate expectations.
pub fn validate_replay_with_mesen(
    rom_path: &Path,
    dbg: Option<&str>,
    replay: &ReplaySpec,
    mesen_opt: Option<&Path>,
) -> Result<CheckResult, String> {
    run_replay_with_snapshots(rom_path, dbg, replay, mesen_opt, &[])
}

/// Snapshots and observations are taken in the same end-frame callback.
/// Paths refer to a trusted local caller's output destinations; MCP resolves them before calling.
pub fn run_replay_with_snapshots(
    rom_path: &Path,
    dbg: Option<&str>,
    replay: &ReplaySpec,
    mesen_opt: Option<&Path>,
    snapshots: &[(u32, PathBuf)],
) -> Result<CheckResult, String> {
    let Some(mesen) = mesen_opt else {
        return Ok(check("emu_replay", "warn", "Mesen 2 not found; skipped replay check"));
    };
    if snapshots.len() > 8 || snapshots.iter().any(|(frame, _)| !(1..=replay.frames).contains(frame)) {
        return Err("snapshots require at most 8 frames within the replay".into());
    }
    check_rom_magic(rom_path)?;
    let syms = dbg.map(parse_dbg_symbols).unwrap_or_default();
    let abs_rom = fs::canonicalize(rom_path).map_err(crate::io_err)?;
    let tmpdir = crate::make_private_temp_dir("makenes_replay")?;
    let xdg_dir = tmpdir.join("xdg");
    let metrics_path = tmpdir.join("replay_metrics.txt");
    let lua_path = tmpdir.join("replay.lua");
    let temporary_snapshots: Vec<_> = snapshots.iter().enumerate()
        .map(|(i, (frame, _))| (*frame, tmpdir.join(format!("snapshot-{i}.png")))).collect();
    let lua_src = match generate_replay_lua(&syms, replay, &metrics_path, &temporary_snapshots) {
        Ok(lua) => lua,
        Err(error) => {
            let _ = fs::remove_dir_all(&tmpdir);
            return Err(error);
        }
    };
    fs::write(&lua_path, lua_src).map_err(crate::io_err)?;

    // Cycle callbacks add overhead. Scale the bounded wall-clock allowance with
    // the replay length, including the longer local-only campaign budget.
    let timeout = if replay.frames > 7200 { 150 } else if replay.frames > 1800 { 90 } else { 30 };
    let preload = std::env::var_os("LD_PRELOAD").is_some();
    let out = mesen_runner(mesen, &abs_rom, &lua_path, &xdg_dir, preload, timeout)
        .output()
        .map_err(crate::io_err)?;
    let metrics_text = fs::read_to_string(&metrics_path).ok();
    // Capture into private files first; a stale output from an earlier run is never evidence.
    let captured = (|| -> Result<(), String> {
        if metrics_text.is_none() {
            return Ok(());
        }
        for ((frame, output), (_, source)) in snapshots.iter().zip(&temporary_snapshots) {
            let png = crate::read_bytes_bounded(source, 1024 * 1024)
                .map_err(|err| format!("snapshot frame {frame}: {err}"))?;
            crate::ensure_parent(output)?;
            fs::write(output, png).map_err(crate::io_err)?;
        }
        Ok(())
    })();
    let _ = fs::remove_dir_all(&tmpdir);

    let Some(text) = metrics_text else {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        return Ok(check(
            "emu_replay",
            "fail",
            format!("Mesen 2 exited with {:?} without replay metrics; stdout={stdout} stderr={stderr}", out.status.code()),
        ));
    };

    captured?;
    let mut completed_frames = 0u32;
    let mut runtime = ReplayRuntime::default();
    let mut max_spr = None::<u8>;
    let mut bad_pal = None::<bool>;
    let mut apu = 0u32;
    let mut unique_frames = 0u32;
    let mut max_colors = 0u32;
    let mut sig_first = None::<u32>;
    let mut sig_last = None::<u32>;
    let mut score = None::<u32>;
    let mut level = None::<u8>;
    let mut state = None::<u8>;
    let mut lag = None::<u32>;
    let mut lag_counter = None::<u8>;
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else { continue };
        match k {
            "frames" => completed_frames = v.parse().unwrap_or(0),
            "max_spr" => max_spr = v.parse().ok(),
            "bad_pal" => bad_pal = v.parse().ok(),
            "ppu_samples" => runtime.ppu_samples = v.parse().unwrap_or(0),
            "sprite_samples" => runtime.sprite_samples = v.parse().unwrap_or(0),
            "max_oam" => runtime.max_visible_sprites = v.parse().ok(),
            "sprite_peak_frame" => runtime.sprite_peak_frame = v.parse().ok(),
            "oam_peak_frame" => runtime.oam_peak_frame = v.parse().ok(),
            "play_frames" => runtime.play_frames = v.parse().unwrap_or(0),
            "played_levels_mask" => runtime.played_levels_mask = v.parse().unwrap_or(0),
            "stage_updates" => runtime.stage_updates = v.split(',').map(str::parse::<u32>)
                .collect::<Result<Vec<_>, _>>().ok().and_then(|values| values.try_into().ok()),
            "logic_samples" => runtime.logic_samples = v.parse().unwrap_or(0),
            "logic_cycles" => runtime.max_logic_cycles = v.parse().ok(),
            "logic_peak_frame" => runtime.logic_peak_frame = v.parse().ok(),
            "nmi_samples" => runtime.nmi_samples = v.parse().unwrap_or(0),
            "nmi_cycles" => runtime.max_nmi_cycles = v.parse().ok(),
            "nmi_peak_frame" => runtime.nmi_peak_frame = v.parse().ok(),
            "rendered_nmi_samples" => runtime.rendered_nmi_samples = v.parse().unwrap_or(0),
            "min_vblank_slack_dots" => runtime.min_vblank_slack_dots = v.parse().ok(),
            "vblank_peak_frame" => runtime.vblank_peak_frame = v.parse().ok(),
            "first_lag_frame" => runtime.first_lag_frame = v.parse().ok(),
            "apu_writes" => apu = v.parse().unwrap_or(0),
            "unique_frames" => unique_frames = v.parse().unwrap_or(0),
            "max_colors" => max_colors = v.parse().unwrap_or(0),
            "sig_first" => sig_first = v.parse().ok(),
            "sig_last" => sig_last = v.parse().ok(),
            "score" => score = v.parse().ok(),
            "level" => level = v.parse().ok(),
            "state" => state = v.parse().ok(),
            "lag" => lag = v.parse().ok(),
            "lag_counter" => lag_counter = v.parse().ok(),
            _ => {}
        }
    }

    let mut fails = Vec::new();
    if !out.status.success() {
        fails.push(format!("Mesen exited unsuccessfully ({:?})", out.status.code()));
    }
    if completed_frames != replay.frames {
        fails.push(format!("incomplete replay: observed {completed_frames} of {} frames", replay.frames));
    }
    if bad_pal == Some(true) {
        fails.push("illegal palette byte detected".into());
    }
    if max_spr.is_none() || bad_pal.is_none() {
        fails.push("missing or malformed PPU metrics".into());
    }
    let max_spr = max_spr.unwrap_or(0);
    let bad_pal = bad_pal.unwrap_or(false);
    let ex = &replay.expect;
    if let Some(min_sc) = ex.min_score {
        if score.is_none_or(|s| s < min_sc) {
            fails.push(format!("score={score:?} < min_score={min_sc}"));
        }
    }
    if let Some(min_lv) = ex.level_at_least {
        if level.is_none_or(|l| l < min_lv) {
            fails.push(format!("level={level:?} < level_at_least={min_lv}"));
        }
    }
    if let Some(ref allowed) = ex.state_in {
        if !state.is_some_and(|s| allowed.contains(&s)) {
            fails.push(format!("state={state:?} not in {allowed:?}"));
        }
    }
    if let Some(max_l) = ex.max_lag {
        if runtime.nmi_samples == 0 || lag.is_none_or(|n| n > max_l) {
            fails.push(format!("lag={lag:?} > max_lag={max_l} or missing NMI samples (first lag frame {:?})", runtime.first_lag_frame));
        }
    }
    if let Some(max_s) = ex.max_sprites {
        if runtime.sprite_samples == 0 || max_spr > max_s {
            fails.push(format!("max_spr={max_spr} > max_sprites={max_s} or missing sprite samples (peak frame {:?})", runtime.sprite_peak_frame));
        }
    }
    if let Some(max_oam) = ex.max_oam {
        if runtime.sprite_samples == 0 || runtime.max_visible_sprites.is_none_or(|n| n > max_oam) {
            fails.push(format!("max_oam={:?} > max_oam={max_oam} or missing sprite samples (peak frame {:?})", runtime.max_visible_sprites, runtime.oam_peak_frame));
        }
    }
    for (name, limit, measured, samples, frame) in [
        ("logic_cycles", ex.max_logic_cycles, runtime.max_logic_cycles, runtime.logic_samples, runtime.logic_peak_frame),
        ("nmi_cycles", ex.max_nmi_cycles, runtime.max_nmi_cycles, runtime.nmi_samples, runtime.nmi_peak_frame),
    ] {
        if let Some(limit) = limit {
            if samples == 0 || measured.is_none_or(|cycles| cycles == 0 || cycles > limit) {
                fails.push(format!("{name}={measured:?} exceeds {limit} or missing timing samples (peak frame {frame:?})"));
            }
        }
    }
    if ex.max_nmi_cycles.is_some()
        && (runtime.rendered_nmi_samples == 0 || runtime.min_vblank_slack_dots.is_none_or(|dots| dots < 0))
    {
        fails.push(format!("vblank_deadline: minimum PPU dots={:?}, rendered NMI samples={}, worst frame {:?} (negative or missing margin)", runtime.min_vblank_slack_dots, runtime.rendered_nmi_samples, runtime.vblank_peak_frame));
    }
    if !ex.stage_updates.is_empty() {
        let observed = runtime.stage_updates.filter(|counts| {
            // Counts and coverage bits come from the same completed update.
            let mask = counts.iter().enumerate().fold(0u16, |mask, (stage, &count)| {
                mask | (u16::from(count > 0) << stage)
            });
            let sum: u64 = counts.iter().copied().map(u64::from).sum();
            runtime.logic_samples > 0 && mask == runtime.played_levels_mask && sum <= u64::from(runtime.logic_samples)
        });
        if let Some(counts) = observed {
            for bounds in &ex.stage_updates {
                let count = counts[bounds.stage as usize];
                if !(bounds.min..=bounds.max).contains(&count) {
                    fails.push(format!("stage_updates[{}]={count} outside {}..={}", bounds.stage, bounds.min, bounds.max));
                }
            }
        } else {
            fails.push("stage_updates: missing or inconsistent rendered gameplay evidence".into());
        }
    }
    if let Some(min_a) = ex.min_apu_writes {
        if apu < min_a {
            fails.push(format!("apu_writes={apu} < min_apu_writes={min_a}"));
        }
    }
    if let Some(want) = ex.visual_change {
        let changed = matches!((sig_first, sig_last), (Some(a), Some(b)) if a != b);
        if changed != want {
            fails.push(format!("visual_change={changed} != {want}"));
        }
    }
    if let Some(min_u) = ex.min_unique_frames {
        if unique_frames < min_u {
            fails.push(format!("unique_frames={unique_frames} < min_unique_frames={min_u}"));
        }
    }
    if let Some(min_c) = ex.min_distinct_colors {
        if max_colors < min_c {
            fails.push(format!("max_colors={max_colors} < min_distinct_colors={min_c}"));
        }
    }

    let observed: BTreeMap<_, _> = text.lines().filter_map(|line| line.split_once('=')).collect();
    let mut assertion_results = Vec::with_capacity(replay.assertions.len());
    for (i, assertion) in replay.assertions.iter().enumerate() {
        let key = format!("assertion_{i}");
        let actual = observed.get(key.as_str()).and_then(|v| v.parse::<u8>().ok());
        let passed = actual == Some(assertion.equals);
        if !passed {
            fails.push(format!("frame {}: {}={actual:?}, expected {}", assertion.frame, assertion.symbol, assertion.equals));
        }
        assertion_results.push(AssertionResult {
            frame: assertion.frame, symbol: assertion.symbol.clone(),
            expected: assertion.equals, actual, passed,
        });
    }

    let mut samples = Vec::with_capacity(replay.watch.len());
    for (i, watch) in replay.watch.iter().enumerate() {
        let key = format!("assertion_{}", i + replay.assertions.len());
        if let Some(value) = observed.get(key.as_str()).and_then(|v| v.parse::<u8>().ok()) {
            samples.push(ReplaySample { frame: watch.frame, symbol: watch.symbol.clone(), value });
        } else {
            fails.push(format!("frame {}: missing sample for {}", watch.frame, watch.symbol));
        }
    }
    let mut result = if fails.is_empty() {
        check(
            "emu_replay",
            "pass",
            format!(
                "frames={completed_frames} score={score:?} level={level:?} state={state:?} lag={lag:?} max_spr={max_spr} OAM={:?} logic={:?} NMI={:?} apu={apu} unique_frames={unique_frames} colors={max_colors} assertions={}",
                runtime.max_visible_sprites, runtime.max_logic_cycles, runtime.max_nmi_cycles, replay.assertions.len()
            ),
        )
    } else {
        check("emu_replay", "fail", fails.join("; "))
    };
    result.samples = samples;
    result.assertion_results = assertion_results;
    result.replay_metrics = Some(ReplayMetrics {
        frames: completed_frames, requested_frames: replay.frames, score, level, state, lag, lag_counter, runtime,
        max_scanline_sprites: max_spr, bad_palette: bad_pal, apu_writes: apu, unique_frames, max_colors,
    });
    Ok(result)
}

/// Attach static reachability/placement lint results (all genres) to a validation report.
pub fn append_level_lint(rep: &mut ValidationReport, issues: &[String]) {
    if issues.is_empty() {
        rep.checks.push(check("level_lint", "pass", "all levels pass reachability and placement checks"));
    } else {
        rep.checks.push(check("level_lint", "fail", issues.join("; ")));
        rep.passed = false;
    }
}

/// Attach story graph lint results (unreachable dialogues/endings, unused flags, duplicate cutscenes).
pub fn append_story_lint(rep: &mut ValidationReport, issues: &[String]) {
    if issues.is_empty() {
        rep.checks.push(check("story_lint", "pass", "story graph has no unreachable or duplicate beats"));
    } else {
        rep.checks.push(check("story_lint", "fail", issues.join("; ")));
        rep.passed = false;
    }
}

pub fn format_markdown(report: &ValidationReport) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "# makeNES Validation Report\n\nResult: **{}**\n", if report.passed { "PASS" } else { "FAIL" });
    if let Some(ref c) = report.commit {
        let _ = writeln!(s, "Commit: `{c}`\n");
    }
    s.push_str("| Check | Status | Detail |\n|-------|--------|--------|\n");
    for c in &report.checks {
        let _ = writeln!(s, "| {} | {} | {} |", c.name, c.status.to_uppercase(), c.detail);
    }
    for c in &report.checks {
        if let Some(m) = &c.replay_metrics {
            let r = &m.runtime;
            let _ = writeln!(s, "\n### Replay runtime evidence\n\nObserved {} / {} frames, {} PPU samples, {} sprite samples, {} rendered play frames (stage mask `0x{:04X}`).\n\n| Metric | Peak / total | Replay frame |\n|---|---:|---:|\n| Logic CPU cycles ({} samples) | {:?} | {:?} |\n| NMI CPU cycles ({} samples) | {:?} | {:?} |\n| NTSC pre-render margin ({} rendered NMIs, PPU dots) | {:?} | {:?} |\n| Scanline sprites | {} | {:?} |\n| Visible OAM entries | {:?} | {:?} |\n| Cumulative lag NMIs | {:?} | {:?} (first) |",
                m.frames, m.requested_frames, r.ppu_samples, r.sprite_samples, r.play_frames, r.played_levels_mask,
                r.logic_samples, r.max_logic_cycles, r.logic_peak_frame, r.nmi_samples, r.max_nmi_cycles, r.nmi_peak_frame,
                r.rendered_nmi_samples, r.min_vblank_slack_dots, r.vblank_peak_frame,
                m.max_scanline_sprites, r.sprite_peak_frame, r.max_visible_sprites, r.oam_peak_frame, m.lag, r.first_lag_frame);
            if let Some(updates) = r.stage_updates {
                let _ = writeln!(s, "\nCompleted gameplay updates by stage (0–15): {updates:?}.");
            } else {
                let _ = writeln!(s, "\nCompleted gameplay updates by stage: unavailable (matching debug map required).");
            }
        }
        if !c.samples.is_empty() {
            s.push_str("\n| Frame | RAM symbol | Value |\n|---:|---|---:|\n");
            for sample in &c.samples {
                let _ = writeln!(s, "| {} | {} | {} |", sample.frame, sample.symbol, sample.value);
            }
        }
    }
    if let Some(ref p) = report.screenshot {
        let _ = writeln!(s, "\nScreenshot: `{p}`");
    }
    s
}

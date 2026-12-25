//! Static ROM validator and headless Mesen 2 emulator validator.
use crate::spec::GameSpec;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static VAL_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Serialize, Clone, Debug)]
pub struct CheckResult {
    pub name: String,
    pub status: String, // "pass" | "warn" | "fail"
    pub detail: String,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct EmuMetrics {
    pub frames: u32,
    pub hit_main_loop: bool,
    pub state_play: Option<u8>,
    pub x0: Option<u16>,
    pub y0: Option<u8>,
    pub x_right: Option<u16>,
    pub x_left: Option<u16>,
    pub min_y_jump: Option<u8>,
    pub cam0: Option<u16>,
    pub cam_right: Option<u16>,
    pub frame_cnt: Option<u8>,
    pub lag_cnt: Option<u8>,
    pub max_scanline_sprites: u8,
    pub bad_palette: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct ValidationReport {
    pub passed: bool,
    pub checks: Vec<CheckResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metrics: Option<EmuMetrics>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screenshot: Option<String>,
}

fn check(name: &str, status: &str, detail: impl Into<String>) -> CheckResult {
    CheckResult { name: name.into(), status: status.into(), detail: detail.into() }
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

pub fn validate_static(rom: &[u8], dbg: Option<&str>, spec: Option<&GameSpec>, bg_tiles: Option<usize>) -> Vec<CheckResult> {
    let mut checks = Vec::new();
    let expected_len = 16 + 32768 + 8192;
    if rom.len() != expected_len {
        checks.push(check("ines_header", "fail", format!("ROM size {} bytes, expected {expected_len}", rom.len())));
        return checks;
    }
    let magic_ok = &rom[0..4] == b"NES\x1a";
    let prg = rom[4];
    let chr = rom[5];
    let mapper = (rom[6] >> 4) | (rom[7] & 0xF0);
    let mirroring = rom[6] & 1;
    if magic_ok && prg == 2 && chr == 1 && mapper == 0 && mirroring == 1 {
        checks.push(check("ines_header", "pass", "iNES NROM-256, 32K PRG, 8K CHR, mapper 0, vertical mirroring"));
    } else {
        checks.push(check(
            "ines_header",
            "fail",
            format!("magic={magic_ok} prg={prg} chr={chr} mapper={mapper} mirroring={mirroring}"),
        ));
    }

    let u16_le = |off: usize| u16::from_le_bytes([rom[off], rom[off + 1]]);
    let nmi = u16_le(16 + 0x7FFA);
    let reset = u16_le(16 + 0x7FFC);
    let irq = u16_le(16 + 0x7FFE);
    let in_prg = |v: u16| v >= 0x8000;
    if in_prg(nmi) && in_prg(reset) && in_prg(irq) {
        checks.push(check("vectors", "pass", format!("NMI=${nmi:04X} RESET=${reset:04X} IRQ=${irq:04X}")));
    } else {
        checks.push(check("vectors", "fail", format!("out of PRG: NMI=${nmi:04X} RESET=${reset:04X} IRQ=${irq:04X}")));
    }

    if let Some(dbg_text) = dbg {
        let syms = parse_dbg_symbols(dbg_text);
        if let Some(&pal_addr) = syms.get("PALETTES") {
            if (0x8000..=0xFFE0).contains(&pal_addr) {
                let off = 16 + (pal_addr as usize - 0x8000);
                let pal = &rom[off..off + 32];
                let bad: Vec<(usize, u8)> = pal
                    .iter()
                    .enumerate()
                    .filter(|(_, &c)| c == 0x0D || c > 0x3F)
                    .map(|(i, &c)| (i, c))
                    .collect();
                if bad.is_empty() {
                    checks.push(check("palette_rom", "pass", "32 palette bytes valid (no $0D, all <= $3F)"));
                } else {
                    checks.push(check("palette_rom", "fail", format!("illegal palette bytes: {bad:?}")));
                }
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
    if let Ok(p) = std::env::var("MESEN_BIN") {
        let path = PathBuf::from(p);
        if path.is_file() {
            return Some(path);
        }
    }
    for name in ["Mesen", "mesen"] {
        if let Ok(out) = Command::new("which").arg(name).output() {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    return Some(PathBuf::from(s));
                }
            }
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let p = PathBuf::from(home).join("tools/mesen/Mesen");
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn lua_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn generate_lua(syms: &BTreeMap<String, u32>, metrics_path: &Path, screenshot_path: Option<&Path>) -> String {
    let has_game_syms = ["state", "px_lo", "px_hi", "py", "cam_lo", "cam_hi", "frame", "lag_count"]
        .iter()
        .all(|k| syms.contains_key(*k));
    let total_frames = if has_game_syms { 175 } else { 120 };
    let shot_frame = if has_game_syms { 95 } else { 60 };
    let mut lua = String::new();

    let _ = writeln!(lua, "local f = 0");
    let _ = writeln!(lua, "local hit_main = false");
    let _ = writeln!(lua, "local max_spr = 0");
    let _ = writeln!(lua, "local bad_pal = false");
    let _ = writeln!(lua, "local metrics_file = \"{}\"", lua_escape(&metrics_path.to_string_lossy()));
    match screenshot_path {
        Some(p) => {
            let _ = writeln!(lua, "local shot_file = \"{}\"", lua_escape(&p.to_string_lossy()));
        }
        None => {
            let _ = writeln!(lua, "local shot_file = nil");
        }
    }

    if let Some(&main_addr) = syms.get("main_loop") {
        let _ = writeln!(
            lua,
            "emu.addMemoryCallback(function() hit_main = true end, emu.callbackType.exec, 0x{main_addr:04X})"
        );
    }

    if has_game_syms {
        let _ = writeln!(lua, "local ST={}", syms["state"]);
        let _ = writeln!(lua, "local PX_LO={}", syms["px_lo"]);
        let _ = writeln!(lua, "local PX_HI={}", syms["px_hi"]);
        let _ = writeln!(lua, "local PY={}", syms["py"]);
        let _ = writeln!(lua, "local CAM_LO={}", syms["cam_lo"]);
        let _ = writeln!(lua, "local CAM_HI={}", syms["cam_hi"]);
        let _ = writeln!(lua, "local FRAME={}", syms["frame"]);
        let _ = writeln!(lua, "local LAG={}", syms["lag_count"]);
        lua.push_str(
            r#"
local state_play, x0, y0, cam0, x_right, cam_right, x_left, min_y, frame_cnt, lag_cnt
local function rb(a) return emu.read(a, emu.memType.nesInternalRam) end
local function rpx() return rb(PX_LO) + rb(PX_HI) * 256 end
local function rcam() return rb(CAM_LO) + rb(CAM_HI) * 256 end

emu.addEventCallback(function()
  local inp = {}
  if f >= 15 and f <= 20 then inp.start = true end
  if f >= 35 and f <= 95 then inp.right = true end
  if f >= 105 and f <= 125 then inp.a = true end
  if f >= 145 and f <= 170 then inp.left = true end
  emu.setInput(inp, 0)
end, emu.eventType.inputPolled)
"#,
        );
    }

    let _ = write!(
        lua,
        r#"
local function check_ppu()
  local line = {{}}
  for i = 0, 63 do
    local y = emu.read(i * 4, emu.memType.nesSpriteRam)
    if y < 239 then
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
  out:write("max_spr=" .. tostring(max_spr) .. "\n")
  out:write("bad_pal=" .. tostring(bad_pal) .. "\n")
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
  if min_y ~= nil then out:write("min_y=" .. tostring(min_y) .. "\n") end
  if frame_cnt ~= nil then out:write("frame_cnt=" .. tostring(frame_cnt) .. "\n") end
  if lag_cnt ~= nil then out:write("lag_cnt=" .. tostring(lag_cnt) .. "\n") end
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
  if f == 95 then
    x_right = rpx()
    cam_right = rcam()
  end
  if f >= 105 and f <= 135 then
    local y = rb(PY)
    if min_y == nil or y < min_y then min_y = y end
  end
  if f == 175 then
    x_left = rpx()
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
    write_metrics()
    emu.stop(0)
  end
end, emu.eventType.endFrame)
"#
    );
    lua
}

fn parse_metrics(text: &str) -> EmuMetrics {
    let mut m = EmuMetrics::default();
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else { continue };
        match k {
            "frames" => m.frames = v.parse().unwrap_or(0),
            "hit_main" => m.hit_main_loop = v == "true",
            "max_spr" => m.max_scanline_sprites = v.parse().unwrap_or(0),
            "bad_pal" => m.bad_palette = v == "true",
            "state_play" => m.state_play = v.parse().ok(),
            "x0" => m.x0 = v.parse().ok(),
            "y0" => m.y0 = v.parse().ok(),
            "cam0" => m.cam0 = v.parse().ok(),
            "x_right" => m.x_right = v.parse().ok(),
            "cam_right" => m.cam_right = v.parse().ok(),
            "x_left" => m.x_left = v.parse().ok(),
            "min_y" => m.min_y_jump = v.parse().ok(),
            "frame_cnt" => m.frame_cnt = v.parse().ok(),
            "lag_cnt" => m.lag_cnt = v.parse().ok(),
            _ => {}
        }
    }
    m
}

pub fn validate_rom(
    rom_path: &Path,
    dbg: Option<&str>,
    spec: Option<&GameSpec>,
    bg_tiles: Option<usize>,
    screenshot: Option<&Path>,
) -> Result<ValidationReport, String> {
    let rom = fs::read(rom_path).map_err(|e| format!("read {}: {e}", rom_path.display()))?;
    let mut checks = validate_static(&rom, dbg, spec, bg_tiles);

    let Some(mesen) = find_mesen() else {
        checks.push(check(
            "emulator",
            "warn",
            "Mesen 2 not found (set MESEN_BIN or install to ~/tools/mesen/Mesen); skipped dynamic checks",
        ));
        let passed = checks.iter().all(|c| c.status != "fail");
        return Ok(ValidationReport { passed, checks, metrics: None, screenshot: None });
    };

    let syms = dbg.map(parse_dbg_symbols).unwrap_or_default();
    let has_main = syms.contains_key("main_loop");
    let has_game_syms = ["state", "px_lo", "px_hi", "py", "cam_lo", "cam_hi", "frame", "lag_count"]
        .iter()
        .all(|k| syms.contains_key(*k));

    let abs_rom = fs::canonicalize(rom_path).map_err(|e| format!("canonicalize {}: {e}", rom_path.display()))?;
    let abs_shot = match screenshot {
        Some(p) => {
            if let Some(parent) = p.parent() {
                if !parent.as_os_str().is_empty() {
                    fs::create_dir_all(parent).map_err(|e| format!("create screenshot dir: {e}"))?;
                }
            }
            let base = if p.is_absolute() {
                p.to_path_buf()
            } else {
                std::env::current_dir().map_err(|e| e.to_string())?.join(p)
            };
            Some(base)
        }
        None => None,
    };

    let id = VAL_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmpdir = std::env::temp_dir().join(format!("nes_forge_val_{}_{id}", std::process::id()));
    let _ = fs::remove_dir_all(&tmpdir);
    fs::create_dir_all(&tmpdir).map_err(|e| format!("create val temp dir: {e}"))?;

    let metrics_path = tmpdir.join("metrics.txt");
    let lua_path = tmpdir.join("validate.lua");
    let lua_src = generate_lua(&syms, &metrics_path, abs_shot.as_deref());
    fs::write(&lua_path, lua_src).map_err(|e| format!("write validate.lua: {e}"))?;

    // Mesen 2 blocks on its first-run GUI wizard unless settings.json exists.
    if let Ok(home) = std::env::var("HOME") {
        let cfg_dir = PathBuf::from(home).join(".config/Mesen2");
        let cfg_file = cfg_dir.join("settings.json");
        if !cfg_file.exists() {
            let _ = fs::create_dir_all(&cfg_dir);
            let _ = fs::write(&cfg_file, "{}\n");
        }
    }

    let mut cmd = Command::new(&mesen);
    cmd.args([
        "--testrunner",
        "--timeout=30",
        "--debug.scriptWindow.allowIoOsAccess=true",
        "--nes.port1.type=NesController",
    ])
    .arg(&abs_rom)
    .arg(&lua_path);

    // Work around std::bad_cast in MesenCore.so 2.1.1 static regex init on newer distros.
    let libstdcxx = Path::new("/lib/x86_64-linux-gnu/libstdc++.so.6");
    if std::env::var_os("LD_PRELOAD").is_none() && libstdcxx.is_file() {
        cmd.env("LD_PRELOAD", libstdcxx);
    }

    let out = cmd
        .output()
        .map_err(|e| format!("failed to launch Mesen 2 ({}): {e}", mesen.display()))?;

    let metrics_text = fs::read_to_string(&metrics_path).ok();
    let _ = fs::remove_dir_all(&tmpdir);

    let Some(text) = metrics_text else {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        checks.push(check(
            "emu_boot",
            "fail",
            format!("Mesen 2 exited with {:?} without writing metrics; stdout={stdout} stderr={stderr}", out.status.code()),
        ));
        return Ok(ValidationReport { passed: false, checks, metrics: None, screenshot: None });
    };

    let m = parse_metrics(&text);

    // Boot check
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
        let lag = m.lag_cnt.unwrap_or(0);
        checks.push(check(
            "emu_lag_frames",
            if lag == 0 { "pass" } else { "warn" },
            format!("{lag} lag frames"),
        ));
    }

    checks.push(check(
        "emu_sprite_limit",
        if m.max_scanline_sprites <= 8 { "pass" } else { "warn" },
        format!("max sprites on any scanline = {}", m.max_scanline_sprites),
    ));
    checks.push(check(
        "emu_palette_ram",
        if !m.bad_palette { "pass" } else { "fail" },
        if !m.bad_palette { "all palette RAM entries valid" } else { "illegal palette byte ($0D or >$3F) detected" },
    ));

    let passed = checks.iter().all(|c| c.status != "fail");
    let shot_str = abs_shot.filter(|p| p.is_file()).map(|p| p.to_string_lossy().into_owned());
    Ok(ValidationReport { passed, checks, metrics: Some(m), screenshot: shot_str })
}

pub fn format_markdown(report: &ValidationReport) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "# NES Forge Validation Report\n\nResult: **{}**\n", if report.passed { "PASS" } else { "FAIL" });
    s.push_str("| Check | Status | Detail |\n|-------|--------|--------|\n");
    for c in &report.checks {
        let _ = writeln!(s, "| {} | {} | {} |", c.name, c.status.to_uppercase(), c.detail);
    }
    if let Some(ref p) = report.screenshot {
        let _ = writeln!(s, "\nScreenshot: `{p}`");
    }
    s
}

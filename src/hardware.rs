//! CRT safety checks (palette, outline contrast, overscan) and flash-cart guides.
use crate::palette::{is_legal_color, luminance};
use crate::validate::{check, CheckResult};
use serde::Serialize;
use std::fmt::Write as _;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FlashTarget {
    EverDrive,
    InlRetro,
    PowerPak,
    NesMaker,
}

impl FlashTarget {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.to_lowercase().as_str() {
            "everdrive" => Ok(Self::EverDrive),
            "inlretro" | "inl" => Ok(Self::InlRetro),
            "powerpak" => Ok(Self::PowerPak),
            "nesmaker" => Ok(Self::NesMaker),
            other => Err(format!("unknown flash target '{other}' (supported: everdrive, inlretro, powerpak, nesmaker)")),
        }
    }
}

#[derive(Serialize, Clone, Debug)]
pub struct CrtReport {
    pub passed: bool,
    pub checks: Vec<CheckResult>,
}

#[derive(Serialize, Clone, Debug)]
pub struct FlashGuide {
    pub rom: String,
    pub sha256: String,
    pub hardware_status: String,
    pub hardware_checklist: Vec<String>,
    pub target: FlashTarget,
    pub mapper: u8,
    pub prg_kb: usize,
    pub chr_kb: usize,
    pub nes2: bool,
    pub compatible: bool,
    pub warnings: Vec<String>,
    pub steps: Vec<String>,
    pub crt: CrtReport,
}

/// Evaluate CRT-safe palette rules, sprite outline contrast against backdrop, and HUD overscan bounds.
pub fn check_crt_safety(palettes: &[u8; 32], hud_y: u8, hud_x_min: u8, hud_x_max: u8) -> CrtReport {
    let mut checks = Vec::new();
    let bad: Vec<(usize, u8)> = palettes
        .iter()
        .enumerate()
        .filter(|(_, &c)| !is_legal_color(c))
        .map(|(i, &c)| (i, c))
        .collect();
    if bad.is_empty() {
        checks.push(check("crt_palette", "pass", "all 32 palette bytes are CRT-safe (no $0D, <= $3F)"));
    } else {
        checks.push(check("crt_palette", "fail", format!("illegal CRT palette bytes: {bad:?}")));
    }

    let bg_luma = luminance(palettes[0]);
    let mut low_contrast = Vec::new();
    for (slot, label) in [(16usize, "player"), (20usize, "enemy")] {
        let best_diff = palettes[slot + 1..slot + 4]
            .iter()
            .map(|&c| (luminance(c) - bg_luma).abs())
            .fold(0.0f32, f32::max);
        if best_diff < 40.0 {
            low_contrast.push(format!("{label} (max Δluma={best_diff:.1})"));
        }
    }
    if low_contrast.is_empty() {
        checks.push(check("crt_contrast", "pass", "player and enemy palettes have strong outline contrast"));
    } else {
        checks.push(check("crt_contrast", "warn", format!("low sprite/backdrop contrast: {}", low_contrast.join(", "))));
    }

    if (8..=224).contains(&hud_y) && hud_x_min >= 8 && hud_x_max <= 240 {
        checks.push(check("crt_overscan", "pass", format!("HUD sprites within title-safe area (y={hud_y}, x={hud_x_min}..={hud_x_max})")));
    } else {
        checks.push(check("crt_overscan", "fail", format!("HUD sprites outside title-safe area (y={hud_y}, x={hud_x_min}..={hud_x_max})")));
    }

    let passed = checks.iter().all(|c| c.status != "fail");
    CrtReport { passed, checks }
}

/// Inspect a ROM header and produce flashing steps and hardware compatibility notes.
pub fn flash_plan(rom_path: &Path, target: FlashTarget, dbg_palettes: Option<&[u8; 32]>) -> Result<FlashGuide, String> {
    let rom = crate::read_bytes_bounded(rom_path, crate::MAX_ROM_FILE_BYTES)?;
    if rom.len() < 16 || &rom[0..4] != b"NES\x1a" {
        return Err("invalid iNES/NES 2.0 header".into());
    }
    let prg_kb = (rom[4] as usize) * 16;
    let chr_kb = (rom[5] as usize) * 8;
    let mapper = (rom[6] >> 4) | (rom[7] & 0xF0);
    let nes2 = (rom[7] & 0x0C) == 0x08;
    let mut warnings = Vec::new();
    let mut compatible = true;

    if !matches!(mapper, 0 | 2 | 4 | 30) {
        compatible = false;
        warnings.push(format!("mapper {mapper} is outside makeNES supported targets (0, 2, 4, or 30)"));
    }

    let steps = match target {
        FlashTarget::EverDrive => vec![
            format!("Copy {} into /EDFC/games/ (or /EDN8/) on the microSD card.", rom_path.display()),
            "Insert the microSD card into the EverDrive N8 / N8 Pro and power on the NES/Famicom.".into(),
            "Select the ROM from the menu and press Start.".into(),
        ],
        FlashTarget::InlRetro => {
            if mapper == 2 {
                vec![
                    format!("Use a matching UNROM/UxROM board (128 KiB PRG, 8 KiB CHR-RAM) and the board vendor's programming instructions for {}.", rom_path.display()),
                    "Confirm hardwired mirroring matches the ROM header and verify the programmed PRG bytes.".into(),
                ]
            } else if mapper == 30 {
                vec![
                    format!("inlretro -s scripts/inlretro2.lua -c NES -m unrom512 -x {prg_kb} -w {}", rom_path.display()),
                    "Verify flash erase/write completes cleanly, then test on console.".into(),
                ]
            } else if mapper == 4 {
                vec![
                    format!("inlretro -s scripts/inlretro2.lua -c NES -m mmc3 -x {prg_kb} -y {chr_kb} -w {}", rom_path.display()),
                    "Verify MMC3 PRG/CHR flash and battery PRG-RAM save slot on console.".into(),
                ]
            } else {
                warnings.push("INLretro flashable boards primarily target Mapper 30 or MMC3; use NROM-256 repro board or convert to UNROM 512".into());
                vec![
                    format!("Program PRG ({prg_kb} KB) and CHR ({chr_kb} KB) onto an NROM-256 board, or rebuild with --mapper unrom512."),
                ]
            }
        }
        FlashTarget::PowerPak => {
            if mapper == 30 {
                compatible = false;
                warnings.push("stock PowerPak firmware lacks built-in Mapper 30 (UNROM 512); install community mapper pack or use EverDrive N8 Pro".into());
            }
            vec![
                format!("Copy {} onto the CompactFlash card under /POWERPAK/GAMES/.", rom_path.display()),
                "Boot the PowerPak menu and launch the ROM.".into(),
            ]
        }
        FlashTarget::NesMaker => {
            if mapper != 30 {
                compatible = false;
                warnings.push("NESmaker flasher expects Mapper 30 (UNROM 512); rebuild with --mapper unrom512".into());
                vec!["Rebuild for UNROM 512 before using the Mapper 30 flash profile.".into()]
            } else {
                vec![
                    "Connect the INL/NESmaker flasher board over USB.".into(),
                    format!("Flash {} using the Mapper 30 (32 KB CHR-RAM) profile.", rom_path.display()),
                    "Insert cartridge into console with the power off, then power on.".into(),
                ]
            }
        }
    };

    let crt = match dbg_palettes {
        Some(pal) => check_crt_safety(pal, 11, 16, 218),
        None => {
            warnings.push("no .dbg symbol file provided; skipped static palette and contrast CRT checks".into());
            CrtReport {
                passed: true,
                checks: vec![
                    check("crt_palette", "warn", "skipped (provide --dbg <file.dbg> to inspect ROM palettes)"),
                    check("crt_contrast", "warn", "skipped (provide --dbg <file.dbg> to inspect sprite/backdrop contrast)"),
                    check("crt_overscan", "pass", "HUD sprites within title-safe area (y=11, x=16..=218)"),
                ],
            }
        }
    };

    let mut hardware_checklist = vec![
        "Record console region/model, cartridge/firmware, display, date and ROM SHA-256.".into(),
        "Cold boot, reset and start; verify input, audio, palette and HUD on the actual display.".into(),
        "Play through stage transitions and ending; record any corruption, slowdown or freezes.".into(),
    ];
    if matches!(mapper, 2 | 30) {
        hardware_checklist.push("For a campaign with 7+ stages, cross from stage 6 to 7 to exercise PRG bank switching.".into());
    }
    if mapper == 4 {
        hardware_checklist.push("Power cycle after a checkpoint and verify battery save/resume.".into());
    }
    warnings.push("Compatibility is a header-based guide, not a physical-console test result; confirm board/firmware support.".into());

    Ok(FlashGuide {
        rom: rom_path.to_string_lossy().into_owned(),
        sha256: crate::build::sha256_hex(&rom),
        hardware_status: "unverified".into(),
        hardware_checklist,
        target,
        mapper,
        prg_kb,
        chr_kb,
        nes2,
        compatible,
        warnings,
        steps,
        crt,
    })
}

pub fn format_flash_guide(g: &FlashGuide) -> String {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "Flash guide for {} (mapper {}, {} KB PRG, {} KB CHR, NES 2.0: {})",
        g.rom, g.mapper, g.prg_kb, g.chr_kb, g.nes2
    );
    let _ = writeln!(s, "Target: {:?} | Compatible: {}", g.target, if g.compatible { "YES" } else { "NO" });
    for w in &g.warnings {
        let _ = writeln!(s, "  [WARN] {w}");
    }
    let _ = writeln!(s, "ROM SHA-256: {} | Physical hardware: {}", g.sha256, g.hardware_status);
    s.push_str("Steps:\n");
    for (i, step) in g.steps.iter().enumerate() {
        let _ = writeln!(s, "  {}. {step}", i + 1);
    }
    s.push_str("Physical hardware checklist:\n");
    for step in &g.hardware_checklist {
        let _ = writeln!(s, "  - {step}");
    }
    s.push_str("CRT Checks:\n");
    for c in &g.crt.checks {
        let _ = writeln!(s, "  [{}] {}: {}", c.status.to_uppercase(), c.name, c.detail);
    }
    s
}

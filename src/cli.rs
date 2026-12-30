//! CLI command parsing and dispatch (separated from `main.rs` for full test coverage).
use crate::{art, art_gen, build, hardware, level, mcp, png_import, preview, spec, story, validate};
use clap::{Parser, Subcommand};
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(name = "makenes", version, about = "Deterministic NES ROM compiler, pixel-art pipeline, and Mesen 2 validator")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Starter keyword/rule planner: draft a GameSpec JSON from a short idea
    Plan {
        #[arg(long)]
        idea: String,
        #[arg(long)]
        genre: Option<String>,
        #[arg(long)]
        seed: Option<u64>,
        #[arg(long, short)]
        output: Option<PathBuf>,
    },
    /// Build a playable iNES/NES 2.0 (.nes) ROM from an idea or GameSpec JSON
    Build {
        #[arg(long, conflicts_with = "spec")]
        idea: Option<String>,
        #[arg(long, conflicts_with = "idea")]
        spec: Option<PathBuf>,
        #[arg(long)]
        assets: Option<PathBuf>,
        #[arg(long)]
        levels: Option<PathBuf>,
        #[arg(long)]
        music: Option<PathBuf>,
        #[arg(long)]
        replay: Option<PathBuf>,
        #[arg(long, short, default_value = "out.nes")]
        output: PathBuf,
        #[arg(long)]
        dbg: Option<PathBuf>,
        #[arg(long)]
        genre: Option<String>,
        #[arg(long)]
        mapper: Option<String>,
        #[arg(long)]
        seed: Option<u64>,
        #[arg(long)]
        source: Option<PathBuf>,
        #[arg(long)]
        validate: bool,
        /// Require runtime verification with no validation warnings.
        #[arg(long)]
        strict: bool,
        #[arg(long)]
        screenshot: Option<PathBuf>,
        #[arg(long)]
        report: Option<PathBuf>,
        #[arg(long)]
        commit: Option<String>,
    },
    /// Validate an existing .nes ROM (static checks, CRT checks, headless Mesen 2)
    Validate {
        rom: PathBuf,
        #[arg(long)]
        dbg: Option<PathBuf>,
        #[arg(long, default_value = "platformer")]
        genre: String,
        /// Require runtime verification with no validation warnings.
        #[arg(long)]
        strict: bool,
        #[arg(long)]
        replay: Option<PathBuf>,
        #[arg(long)]
        screenshot: Option<PathBuf>,
        #[arg(long)]
        report: Option<PathBuf>,
        #[arg(long)]
        commit: Option<String>,
    },
    /// Capture a PNG screenshot, animated GIF, or contact-sheet strip from a ROM via Mesen 2
    Preview {
        rom: PathBuf,
        #[arg(long, short)]
        output: PathBuf,
        #[arg(long)]
        format: Option<String>,
        #[arg(long, default_value = "platformer")]
        genre: String,
        #[arg(long)]
        replay: Option<PathBuf>,
        #[arg(long, default_value_t = 12)]
        frames: usize,
    },
    /// Generate flash-cart instructions and CRT safety checks for real NES hardware
    Flash {
        rom: PathBuf,
        #[arg(long, default_value = "everdrive")]
        target: String,
        #[arg(long)]
        dbg: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Normalize, preview, or audit NES pixel-art sprites and tile sheets
    Art {
        input: PathBuf,
        #[arg(long, short)]
        output: Option<PathBuf>,
        #[arg(long, default_value_t = 16)]
        width: u32,
        #[arg(long, default_value_t = 16)]
        height: u32,
        #[arg(long, default_value_t = 1)]
        frames: usize,
        #[arg(long)]
        strip_bg: bool,
        #[arg(long, default_value = "bottom")]
        anchor: String,
        #[arg(long)]
        dither: bool,
        #[arg(long)]
        palette: Option<String>,
        #[arg(long)]
        backdrop: Option<String>,
        #[arg(long)]
        preview: Option<PathBuf>,
        #[arg(long, default_value_t = 6)]
        scale: u32,
        #[arg(long)]
        audit_only: bool,
    },
    /// Lint GameSpec story graphs, wrap 26x3 dialog text, or emit starter story templates
    Story {
        #[arg(long)]
        spec: Option<PathBuf>,
        #[arg(long)]
        template: Option<String>,
        #[arg(long, default_value_t = 3)]
        levels: u8,
        #[arg(long)]
        wrap: Option<String>,
        #[arg(long, short)]
        output: Option<PathBuf>,
    },
    /// Generate multi-stage ASCII/JSON level campaigns or lint existing level files
    Level {
        #[arg(long, conflicts_with = "spec")]
        genre: Option<String>,
        /// Read genre, room layout and platformer physics from this GameSpec.
        #[arg(long)]
        spec: Option<PathBuf>,
        #[arg(long, default_value_t = 3)]
        levels: u8,
        #[arg(long, default_value_t = 4)]
        screens: u8,
        #[arg(long)]
        room_cols: Option<u8>,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        #[arg(long, default_value = "txt")]
        format: String,
        #[arg(long)]
        lint: Option<PathBuf>,
        #[arg(long, short)]
        output: Option<PathBuf>,
    },
    /// Run the JSON-RPC 2.0 MCP server over stdio
    Mcp {
        #[arg(long)]
        root: Option<PathBuf>,
    },
}

fn read_text(path: &Path) -> Result<String, String> {
    crate::read_text_bounded(path, crate::MAX_TEXT_FILE_BYTES)
}

fn validate_genre(genre: &str) -> Result<(), String> {
    if ["platformer", "top-down", "shmup", "racing", "fighting", "pseudo3d", "football", "basketball"].contains(&genre) {
        Ok(())
    } else {
        Err(format!("unknown genre '{genre}' (expected platformer, top-down, shmup, racing, fighting, pseudo3d, football, or basketball)"))
    }
}

fn print_level_lint_issues(issues: &[level::LevelIssue]) {
    for issue in issues {
        println!("  [FAIL] {}", issue.format_issue());
    }
}

fn write_bytes(path: &Path, data: &[u8]) -> Result<(), String> {
    crate::ensure_parent(path)?;
    fs::write(path, data).map_err(crate::io_err)
}

fn write_report(path: &Path, rep: &validate::ValidationReport) -> Result<(), String> {
    let content = if path.extension().and_then(|s| s.to_str()) == Some("md") {
        validate::format_markdown(rep)
    } else {
        serde_json::to_string_pretty(rep).unwrap()
    };
    write_bytes(path, content.as_bytes())
}

fn print_report(rep: &validate::ValidationReport) {
    println!("Validation: {}", if rep.passed { "PASS" } else { "FAIL" });
    for c in &rep.checks {
        println!("  [{}] {}: {}", c.status.to_uppercase(), c.name, c.detail);
        for sample in &c.samples {
            println!("    frame {} {}={}", sample.frame, sample.symbol, sample.value);
        }
    }
    if let Some(ref p) = rep.screenshot {
        println!("  Screenshot: {p}");
    }
}

pub fn run_args(args: &[OsString]) -> Result<bool, String> {
    let cli = Cli::try_parse_from(args).map_err(|e| e.to_string())?;
    match cli.command {
        Commands::Plan { idea, genre, seed, output } => {
            let sp = match genre {
                Some(g) => spec::plan_for_genre(&idea, seed, &g)?,
                None => spec::plan(&idea, seed),
            };
            let json = serde_json::to_string_pretty(&sp).unwrap();
            match output {
                Some(path) => {
                    write_bytes(&path, format!("{json}\n").as_bytes())?;
                    println!("Wrote GameSpec to {}", path.display());
                }
                None => println!("{json}"),
            }
            Ok(true)
        }
        Commands::Build { idea, spec: spec_path, assets, levels, music, replay, output, dbg, genre, mapper, seed, source, validate: do_val, strict, screenshot, report, commit } => {
            let from_idea = idea.is_some();
            let mut sp = match (idea, spec_path) {
                (Some(ref i), None) => match genre.as_deref() {
                    Some(g) => spec::plan_for_genre(i, seed, g)?,
                    None => spec::plan(i, seed),
                },
                (None, Some(ref p)) => {
                    let raw = read_text(p)?;
                    let mut parsed: spec::GameSpec = serde_json::from_str(&raw).map_err(|e| format!("parse {}: {e}", p.display()))?;
                    if let Some(sd) = seed {
                        parsed.seed = sd;
                    }
                    parsed
                }
                _ => return Err("provide either --idea or --spec".into()),
            };
            if let (false, Some(g)) = (from_idea, genre) {
                sp.genre = g;
                sp.mirroring = if sp.genre == "top-down" { "horizontal" } else { "vertical" }.into();
            }
            if let Some(m) = mapper {
                sp.mapper = m;
            }
            if let Some(ref mp) = music {
                let raw = read_text(mp)?;
                let mspec: crate::music::MusicSpec =
                    serde_json::from_str(&raw).map_err(|e| format!("parse {}: {e}", mp.display()))?;
                sp.music = Some(mspec);
            }
            for note in &sp.notes {
                eprintln!("note: {note}");
            }

            let backdrop = art::find(art::THEMES, &sp.theme, |t| t.name).map(|t| t.backdrop).unwrap_or(0x0F);
            let ov = match assets {
                Some(ref p) => Some(png_import::load_assets(p, backdrop)?),
                None => None,
            };
            let custom_levels = match levels {
                Some(ref p) => Some(level::Level::parse_many(&read_text(p)?, &sp.genre)?),
                None => None,
            };

            let out = build::build_rom_with_assets(&sp, custom_levels, ov.as_ref(), source.as_deref())?;
            write_bytes(&output, &out.rom)?;
            let dbg_path = dbg.or_else(|| crate::dbg_path_for(&output)).expect("ROM output path has a filename");
            write_bytes(&dbg_path, out.dbg.as_bytes())?;

            let enemy_str = sp.enemies.first().map(|s| s.as_str()).unwrap_or("none");
            println!(
                "Built {} ({} bytes, {} / {})\n  title: {}\n  cast: {} / {} / {} ({} theme)\n  levels: {}, BG tiles: {}/256, sprite tiles: {}\n  sha256: {}",
                output.display(),
                out.rom.len(),
                out.genre,
                out.mapper,
                sp.title,
                sp.player.sprite,
                sp.collectibles[0],
                enemy_str,
                sp.theme,
                out.levels,
                out.bg_tiles,
                out.spr_tiles,
                out.sha256
            );

            println!("  level source: {}, widths: {:?}", out.level_source, out.level_widths);
            for note in &out.authoring_notes {
                eprintln!("note: {note}");
            }
            for issue in out.level_issues.iter().chain(&out.story_issues) {
                eprintln!("warning: {issue}");
            }
            if let Some(m) = &sp.mechanics {
                println!("  mechanics_usage: {}", m.usage(&out.dbg));
            }

            if do_val || strict || replay.is_some() || screenshot.is_some() || report.is_some() {
                let mut rep = validate::validate_rom(&output, Some(&out.dbg), Some(&sp), Some(out.bg_tiles), screenshot.as_deref())?;
                rep.commit = commit;
                validate::append_level_lint(&mut rep, &out.level_issues);
                validate::append_story_lint(&mut rep, &out.story_issues);
                if let Some(ref rp_path) = replay {
                    let mut rspec = validate::parse_campaign_replay(&read_text(rp_path)?)?;
                    if strict {
                        rspec.expect.require_hardware(sp.sprite_budget);
                    }
                    let rchk = validate::validate_replay(&output, Some(&out.dbg), &rspec)?;
                    if rchk.status == "fail" {
                        rep.passed = false;
                    }
                    rep.checks.push(rchk);
                }
                if strict {
                    validate::enforce_strict_validation(&mut rep);
                }
                print_report(&rep);
                if let Some(ref rp) = report {
                    write_report(rp, &rep)?;
                }
                return Ok(rep.passed);
            }
            Ok(true)
        }
        Commands::Validate { rom, dbg, genre, strict, replay, screenshot, report, commit } => {
            let dbg_text = match dbg {
                Some(ref p) => Some(read_text(p)?),
                None => crate::dbg_path_for(&rom).and_then(|p| read_text(&p).ok()),
            };
            let mut rep = validate::validate_rom_with_mesen(
                &rom,
                dbg_text.as_deref(),
                None,
                None,
                &genre,
                screenshot.as_deref(),
                validate::find_mesen().as_deref(),
            )?;
            rep.commit = commit;
            if let Some(ref rp_path) = replay {
                let mut rspec = validate::parse_campaign_replay(&read_text(rp_path)?)?;
                if strict {
                    rspec.expect.require_hardware(64);
                }
                let rchk = validate::validate_replay(&rom, dbg_text.as_deref(), &rspec)?;
                if rchk.status == "fail" {
                    rep.passed = false;
                }
                rep.checks.push(rchk);
            }
            if strict {
                validate::enforce_strict_validation(&mut rep);
            }
            print_report(&rep);
            if let Some(ref rp) = report {
                write_report(rp, &rep)?;
            }
            Ok(rep.passed)
        }
        Commands::Preview { rom, output, format, genre, replay, frames } => {
            let fmt = preview::PreviewFormat::from_arg(format.as_deref(), &output)?;
            let rspec = match replay {
                Some(ref rp) => Some(validate::parse_replay(&read_text(rp)?)?),
                None => None,
            };
            let prev = preview::capture_preview_with_replay(
                &rom,
                &output,
                fmt,
                &genre,
                frames,
                rspec.as_ref(),
                validate::find_mesen().as_deref(),
            )?;
            println!("Wrote preview {} ({} frame(s), {} bytes)", prev.path.display(), prev.frames, prev.bytes);
            Ok(true)
        }
        Commands::Flash { rom, target, dbg, json } => {
            let tgt = hardware::FlashTarget::parse(&target)?;
            let dbg_text = match dbg {
                Some(ref p) => Some(read_text(p)?),
                None => crate::dbg_path_for(&rom).and_then(|p| read_text(&p).ok()),
            };
            let raw_rom = crate::read_bytes_bounded(&rom, crate::MAX_ROM_FILE_BYTES).ok();
            let pals = match (raw_rom.as_deref(), dbg_text.as_deref()) {
                (Some(r), Some(d)) => validate::extract_rom_palettes(r, d),
                _ => None,
            };
            let guide = hardware::flash_plan(&rom, tgt, pals.as_ref())?;
            if json {
                println!("{}", serde_json::to_string_pretty(&guide).unwrap());
            } else {
                print!("{}", hardware::format_flash_guide(&guide));
            }
            Ok(guide.compatible && guide.crt.passed)
        }
        Commands::Art { input, output, width, height, frames, strip_bg, anchor, dither, palette, backdrop, preview: preview_path, scale, audit_only } => {
            let anchor_val = art_gen::Anchor::parse(&anchor)?;
            if audit_only {
                let (w, h, rgba) = png_import::load_png_rgba(&input)?;
                if frames == 0 || (w as usize) < frames {
                    return Err(format!("invalid frame count {frames} for {w}x{h} image"));
                }
                let audit = art_gen::audit_rgba(w, h, frames, &rgba, anchor_val);
                if let Some(ref p) = preview_path {
                    art_gen::write_preview_png(p, w, h, &rgba, scale)?;
                }
                let cols: Vec<String> = audit.nes_colors.iter().map(|c| format!("${c:02X}")).collect();
                println!(
                    "Audit {} ({w}x{h}, {frames} frame(s)): colors=[{}], fill={:.1}%, grounded={}, orphans={}, seamless={}",
                    input.display(),
                    cols.join(","),
                    audit.fill_ratio * 100.0,
                    audit.grounded,
                    audit.orphan_pixels,
                    audit.seamless_edges
                );
                for warn in &audit.warnings {
                    println!("  [WARN] {warn}");
                }
                return Ok(audit.warnings.is_empty());
            }
            let out_path = output.ok_or("provide --output (-o) or pass --audit-only")?;
            let forced_palette = palette.as_deref().map(art_gen::parse_palette_hex).transpose()?;
            let backdrop_byte = backdrop
                .as_deref()
                .map(|s| {
                    let t = s.trim();
                    let clean = t
                        .strip_prefix('$')
                        .or_else(|| t.strip_prefix("0x"))
                        .or_else(|| t.strip_prefix("0X"))
                        .unwrap_or(t);
                    let v = u8::from_str_radix(clean, 16).map_err(|_| format!("invalid backdrop hex '{s}'"))?;
                    if !crate::palette::is_legal_color(v) {
                        return Err(format!("illegal NES backdrop color ${v:02X}"));
                    }
                    Ok(v)
                })
                .transpose()?;
            let opts = art_gen::ArtOptions {
                width,
                height,
                frames,
                strip_bg,
                anchor: anchor_val,
                dither,
                forced_palette,
                backdrop: backdrop_byte,
            };
            let res = art_gen::process_png(&input, &opts)?;
            art_gen::write_rgba_png(&out_path, res.width, res.height, &res.rgba)?;
            if let Some(ref p) = preview_path {
                art_gen::write_preview_png(p, res.width, res.height, &res.rgba, scale)?;
            }
            println!(
                "Wrote {} ({}x{}, {} frame(s), palette=[${:02X},${:02X},${:02X}], fill={:.1}%, grounded={}, orphans={})",
                out_path.display(),
                res.width,
                res.height,
                res.audit.frames,
                res.palette[0],
                res.palette[1],
                res.palette[2],
                res.audit.fill_ratio * 100.0,
                res.audit.grounded,
                res.audit.orphan_pixels
            );
            for warn in &res.audit.warnings {
                println!("  [WARN] {warn}");
            }
            Ok(true)
        }
        Commands::Story { spec: spec_path, template, levels, wrap, output } => {
            if let Some(txt) = wrap {
                let bytes = story::encode_wrapped_dialog(&txt, story::DIALOG_BOX_WIDTH, story::DIALOG_BOX_LINES)?;
                let mut page = 1usize;
                println!("--- page {page} ---");
                for &b in &bytes {
                    match b {
                        story::TOK_END => {}
                        story::TOK_NEWLINE => println!(),
                        story::TOK_PAGE => {
                            page += 1;
                            println!("\n--- page {page} ---");
                        }
                        ch => print!("{}", ch as char),
                    }
                }
                println!();
                return Ok(true);
            }
            if let Some(genre) = template {
                validate_genre(&genre)?;
                let tmpl = story::template_story(&genre, levels);
                let json = serde_json::to_string_pretty(&tmpl).unwrap();
                match output {
                    Some(ref p) => write_bytes(p, format!("{json}\n").as_bytes())?,
                    None => println!("{json}"),
                }
                return Ok(true);
            }
            let sp_path = spec_path.ok_or("provide --spec, --template, or --wrap")?;
            let sp: spec::GameSpec = serde_json::from_str(&read_text(&sp_path)?)
                .map_err(|e| format!("invalid spec JSON: {e}"))?;
            sp.validate()?;
            let issues = story::analyze_story_graph(&sp);
            for issue in &issues {
                println!("  [FAIL] {}", issue.format_issue());
            }
            println!("Story lint: {} ({} issue(s))", if issues.is_empty() { "PASS" } else { "FAIL" }, issues.len());
            Ok(issues.is_empty())
        }
        Commands::Level { genre, spec: spec_path, levels, screens, room_cols, seed, format, lint, output } => {
            let (genre, room_cols, rules, mechanics, stages) = if let Some(path) = spec_path {
                let sp: spec::GameSpec = serde_json::from_str(&read_text(&path)?)
                    .map_err(|e| format!("invalid spec JSON: {e}"))?;
                sp.validate()?;
                (sp.genre, room_cols.or(sp.room_cols), sp.rules, sp.mechanics, sp.stage_overrides)
            } else {
                (genre.unwrap_or_else(|| "platformer".into()), room_cols, None, None, vec![])
            };
            validate_genre(&genre)?;
            if let Some(ref lp) = lint {
                let parsed = level::Level::parse_many(&read_text(lp)?, &genre)?;
                let issues = level::lint_campaign_with_stages(&parsed, &genre, room_cols, rules.as_ref(), mechanics.as_ref(), &stages)?;
                print_level_lint_issues(&issues);
                println!("Level lint: {} ({} level(s), {} issue(s))", if issues.is_empty() { "PASS" } else { "FAIL" }, parsed.len(), issues.len());
                return Ok(issues.is_empty());
            }
            let count = (levels.clamp(1, 16)) as usize;
            let generated: Vec<level::Level> = (0..count)
                .map(|i| level::Level::generate_campaign_level(&genre, seed, i, count, screens as usize, true))
                .collect();
            let issues = level::lint_campaign_with_stages(&generated, &genre, room_cols, rules.as_ref(), mechanics.as_ref(), &stages)?;
            print_level_lint_issues(&issues);
            let body = if format == "json" {
                let objs: Vec<level::LevelJson> = generated.iter().map(|lv| lv.to_json_obj()).collect();
                serde_json::to_string_pretty(&objs).unwrap() + "\n"
            } else if format == "txt" {
                generated.iter().map(|lv| lv.to_ascii(&genre)).collect::<Vec<_>>().join("---\n")
            } else {
                return Err(format!("unknown level format '{format}' (expected txt or json)"));
            };
            match output {
                Some(ref p) => write_bytes(p, body.as_bytes())?,
                None => print!("{body}"),
            }
            Ok(issues.is_empty())
        }
        Commands::Mcp { root } => {
            let root_dir = match root {
                Some(r) => r,
                None => std::env::current_dir().map_err(crate::io_err)?,
            };
            let stdin = io::stdin();
            let stdout = io::stdout();
            mcp::serve_in_root(&mut stdin.lock(), &mut stdout.lock(), &root_dir)?;
            Ok(true)
        }
    }
}


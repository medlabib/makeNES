use clap::{Parser, Subcommand};
use nes_forge::{build, level, spec, validate};
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "nes-forge", version, about = "Generate playable NES ROMs from a one-line idea")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Convert a natural-language idea into a deterministic GameSpec JSON
    Plan {
        #[arg(long)]
        idea: String,
        #[arg(long)]
        seed: Option<u64>,
        #[arg(long, short)]
        output: Option<PathBuf>,
    },
    /// Build a playable iNES (.nes) ROM from an idea or GameSpec JSON
    Build {
        #[arg(long, conflicts_with = "spec")]
        idea: Option<String>,
        #[arg(long, conflicts_with = "idea")]
        spec: Option<PathBuf>,
        #[arg(long)]
        levels: Option<PathBuf>,
        #[arg(long, short, default_value = "out.nes")]
        output: PathBuf,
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
        #[arg(long)]
        screenshot: Option<PathBuf>,
        #[arg(long)]
        report: Option<PathBuf>,
    },
    /// Validate an existing .nes ROM (static checks + headless Mesen 2 if installed)
    Validate {
        rom: PathBuf,
        #[arg(long)]
        dbg: Option<PathBuf>,
        #[arg(long)]
        screenshot: Option<PathBuf>,
        #[arg(long)]
        report: Option<PathBuf>,
    },
}

fn write_report(path: &PathBuf, rep: &validate::ValidationReport) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| format!("create report dir: {e}"))?;
        }
    }
    let content = if path.extension().and_then(|s| s.to_str()) == Some("md") {
        validate::format_markdown(rep)
    } else {
        serde_json::to_string_pretty(rep).map_err(|e| format!("serialize report: {e}"))?
    };
    fs::write(path, content).map_err(|e| format!("write {}: {e}", path.display()))
}

fn print_report(rep: &validate::ValidationReport) {
    println!("Validation: {}", if rep.passed { "PASS" } else { "FAIL" });
    for c in &rep.checks {
        println!("  [{}] {}: {}", c.status.to_uppercase(), c.name, c.detail);
    }
    if let Some(ref p) = rep.screenshot {
        println!("  Screenshot: {p}");
    }
}

fn run() -> Result<bool, String> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Plan { idea, seed, output } => {
            let sp = spec::plan(&idea, seed);
            let json = serde_json::to_string_pretty(&sp).map_err(|e| e.to_string())?;
            match output {
                Some(path) => {
                    fs::write(&path, format!("{json}\n")).map_err(|e| format!("write {}: {e}", path.display()))?;
                    println!("Wrote GameSpec to {}", path.display());
                }
                None => println!("{json}"),
            }
            Ok(true)
        }
        Commands::Build { idea, spec: spec_path, levels, output, genre, mapper, seed, source, validate: do_val, screenshot, report } => {
            let mut sp = match (idea, spec_path) {
                (Some(ref i), None) => spec::plan(i, seed),
                (None, Some(ref p)) => {
                    let raw = fs::read_to_string(p).map_err(|e| format!("read {}: {e}", p.display()))?;
                    let mut parsed: spec::GameSpec = serde_json::from_str(&raw).map_err(|e| format!("parse {}: {e}", p.display()))?;
                    if let Some(sd) = seed {
                        parsed.seed = sd;
                    }
                    parsed
                }
                _ => return Err("provide either --idea or --spec".into()),
            };
            if let Some(g) = genre {
                sp.genre = g;
            }
            if let Some(m) = mapper {
                sp.mapper = m;
            }
            for note in &sp.notes {
                eprintln!("note: {note}");
            }

            let custom_levels = match levels {
                Some(ref p) => {
                    let text = fs::read_to_string(p).map_err(|e| format!("read {}: {e}", p.display()))?;
                    Some(vec![level::Level::parse(&text)?])
                }
                None => None,
            };

            let out = build::build_rom(&sp, custom_levels, source.as_deref())?;
            if let Some(parent) = output.parent() {
                if !parent.as_os_str().is_empty() {
                    fs::create_dir_all(parent).map_err(|e| format!("create output dir: {e}"))?;
                }
            }
            fs::write(&output, &out.rom).map_err(|e| format!("write {}: {e}", output.display()))?;

            let enemy_str = if sp.enemies.is_empty() { "none" } else { sp.enemies[0].as_str() };
            println!(
                "Built {} ({} bytes)\n  title: {}\n  cast: {} / {} / {} ({} theme)\n  levels: {}, BG tiles: {}/256, sprite tiles: {}\n  sha256: {}",
                output.display(),
                out.rom.len(),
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

            if do_val || screenshot.is_some() || report.is_some() {
                let rep = validate::validate_rom(&output, Some(&out.dbg), Some(&sp), Some(out.bg_tiles), screenshot.as_deref())?;
                print_report(&rep);
                if let Some(ref rp) = report {
                    write_report(rp, &rep)?;
                }
                return Ok(rep.passed);
            }
            Ok(true)
        }
        Commands::Validate { rom, dbg, screenshot, report } => {
            let dbg_text = match dbg {
                Some(ref p) => Some(fs::read_to_string(p).map_err(|e| format!("read {}: {e}", p.display()))?),
                None => {
                    let guess = rom.with_extension("dbg");
                    fs::read_to_string(guess).ok()
                }
            };
            let rep = validate::validate_rom(&rom, dbg_text.as_deref(), None, None, screenshot.as_deref())?;
            print_report(&rep);
            if let Some(ref rp) = report {
                write_report(rp, &rep)?;
            }
            Ok(rep.passed)
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

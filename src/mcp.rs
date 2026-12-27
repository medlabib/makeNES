//! JSON-RPC 2.0 stdio MCP server exposing plan, build, validate, and preview tools.
use crate::{build, level, png_import, preview, spec, story, validate};
use serde_json::{json, Value};
use std::fs;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

pub const MAX_MCP_LINE_BYTES: usize = 1024 * 1024;
pub const MAX_INLINE_IMAGE_BYTES: usize = 32 * 1024;

/// Resolve a tool path inside `root`, rejecting escapes, NULs, and symlinks on write targets.
pub fn resolve_in_root(root: &Path, raw: &str, must_exist: bool) -> Result<PathBuf, String> {
    if raw.is_empty() || raw.contains('\0') {
        return Err("path must be non-empty and contain no NUL bytes".into());
    }
    if !must_exist && (raw.ends_with('/') || raw.ends_with('\\')) {
        return Err(format!("invalid output path '{raw}'"));
    }
    let canon_root = fs::canonicalize(root).map_err(crate::io_err)?;
    let p = Path::new(raw);
    let candidate = if p.is_absolute() { p.to_path_buf() } else { canon_root.join(p) };

    let resolved = if must_exist {
        fs::canonicalize(&candidate).map_err(|e| format!("{raw}: {e}"))?
    } else {
        let mut cur = candidate.as_path();
        let mut tail = Vec::new();
        loop {
            if fs::symlink_metadata(cur).is_ok_and(|m| m.file_type().is_symlink()) {
                return Err(format!("refusing to write through symlink '{raw}'"));
            }
            if cur.exists() {
                break;
            }
            let name = cur
                .file_name()
                .ok_or_else(|| format!("invalid output path '{raw}'"))?;
            tail.push(name.to_os_string());
            cur = cur.parent().unwrap();
        }
        // Every tail component was already checked by the loop above, so a plain join is safe.
        let mut base = fs::canonicalize(cur).map_err(crate::io_err)?;
        base.extend(tail.into_iter().rev());
        base
    };

    if !resolved.starts_with(&canon_root) {
        return Err(format!("path '{raw}' escapes sandbox root {}", canon_root.display()));
    }
    if !must_exist && resolved == canon_root {
        return Err(format!("invalid output path '{raw}'"));
    }
    Ok(resolved)
}

/// Pure-Rust standard Base64 encoder (for returning preview images in MCP tool responses).
pub fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(n & 63) as usize] as char } else { '=' });
    }
    out
}

pub const MCP_LATEST_VERSION: &str = "2026-07-28";
pub const MCP_LEGACY_VERSION: &str = "2025-11-25";
pub const MCP_SUPPORTED_VERSIONS: &[&str] = &[
    "2026-07-28",
    "2025-11-25",
    "2025-06-18",
    "2025-03-26",
    "2024-11-05",
];

fn tool_definitions() -> Value {
    let game_schema: Value = serde_json::from_str(include_str!("../docs/game-spec.schema.json")).unwrap();
    let mut replay_schema: Value = serde_json::from_str(include_str!("../docs/replay.schema.json")).unwrap();
    replay_schema["properties"]["frames"]["maximum"] = json!(7200);
    json!({
        "tools": [
            {
                "name": "makenes_plan",
                "description": "Deterministic keyword/rule starter planner that drafts a GameSpec JSON from a short idea. For custom games, author GameSpec JSON directly and pass it to makenes_build.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "idea": { "type": "string" },
                        "seed": { "type": "integer" }
                    },
                    "required": ["idea"]
                }
            },
            {
                "name": "makenes_build",
                "description": "Build a deterministic iNES/NES 2.0/MMC3 ROM from a GameSpec JSON (preferred; supports mechanics, rules, dialogues, cutscenes, endings) or starter-planner idea, with optional PNG assets (incl. title.png/ending.png) and levels. Surfaces level_issues and story_issues when present.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "idea": { "type": "string" },
                        "spec": game_schema,
                        "assets": { "type": "string" },
                        "levels": { "type": "string" },
                        "music": { "type": "string" },
                        "output": { "type": "string" }
                    },
                    "required": ["output"],
                    "additionalProperties": false,
                    "oneOf": [
                        { "required": ["idea"] },
                        { "required": ["spec"] }
                    ]
                }
            },
            {
                "name": "makenes_validate",
                "description": "Validate a generated NES ROM statically and in headless Mesen 2. Set strict=true to require runtime verification with no warnings. Provide 'genre' unless a sibling .dbg file allows reliable inference.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "rom": { "type": "string" },
                        "dbg": { "type": "string" },
                        "genre": {
                            "type": "string",
                            "enum": ["platformer", "top-down", "shmup", "racing", "fighting", "pseudo3d", "football", "basketball"]
                        },
                        "replay": { "oneOf": [
                            { "type": "string", "description": "Replay path under the MCP root" },
                            replay_schema
                        ] },
                        "strict": { "type": "boolean", "default": false },
                        "screenshot": { "type": "string" }
                    },
                    "required": ["rom"]
                }
            },
            {
                "name": "makenes_preview",
                "description": "Capture a PNG screenshot, animated GIF, or compact contact-sheet strip from a NES ROM via headless Mesen 2. Provide 'genre' unless a sibling .dbg file allows reliable inference.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "rom": { "type": "string" },
                        "output": { "type": "string" },
                        "format": { "type": "string", "enum": ["png", "gif", "strip"] },
                        "genre": {
                            "type": "string",
                            "enum": ["platformer", "top-down", "shmup", "racing", "fighting", "pseudo3d", "football", "basketball"]
                        },
                        "replay": { "oneOf": [
                            { "type": "string", "description": "Replay path under the MCP root" },
                            replay_schema
                        ] },
                        "frames": { "type": "integer" },
                        "inline_image": { "type": "boolean" }
                    },
                    "required": ["rom", "output"]
                }
            },
            {
                "name": "makenes_audit",
                "description": "Preflight an authored GameSpec with the same CHR and music compilers as build, without assembling a ROM. Reports tile counts, palettes and music table bytes.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "spec": game_schema,
                        "assets": {"type":"string"},
                        "music": {"type":"string"}
                    },
                    "required": ["spec"],
                    "additionalProperties": false
                }
            },
            {
                "name": "makenes_inspect",
                "description": "Inspect a linked ROM and matching debug map. Report static checks, hashes, segment sizes, mapper and a page of internal RAM symbol candidates for replay watches.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "rom": {"type":"string"},
                        "dbg": {"type":"string"},
                        "prefix": {"type":"string","maxLength":64},
                        "offset": {"type":"integer","minimum":0},
                        "limit": {"type":"integer","minimum":1,"maximum":128}
                    },
                    "required":["rom"],
                    "additionalProperties": false
                }
            },
            {
                "name": "makenes_playtest",
                "description": "Run a bounded deterministic two-controller replay with assertions, RAM watches, strict cumulative lag, OAM, scanline, CPU and NMI limits, structured metrics and exact-frame PNG snapshots from that run. Requires Mesen 2 and debug map.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "rom": {"type":"string"},
                        "dbg": {"type":"string"},
                        "expected_sha256": {"type":"string"},
                        "expected_dbg_sha256": {"type":"string"},
                        "replay": {"oneOf":[{"type":"string"},replay_schema]},
                        "snapshots": {"type":"array","maxItems":8,"items":{
                            "type":"object","properties":{"frame":{"type":"integer","minimum":1,"maximum":7200},"output":{"type":"string"}},
                            "required":["frame","output"],"additionalProperties":false
                        }}
                    },
                    "required":["rom","replay"],
                    "additionalProperties": false
                }
            },
            {
                "name": "makenes_story",
                "description": "Lint a GameSpec story graph, wrap 26x3 NES dialog text, or emit a starter StoryTemplate JSON.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "spec": game_schema,
                        "template": {
                            "type": "string",
                            "enum": ["platformer", "top-down", "shmup", "racing", "fighting", "pseudo3d", "football", "basketball"]
                        },
                        "levels": { "type": "integer" },
                        "wrap": { "type": "string" }
                    }
                }
            },
            {
                "name": "makenes_level",
                "description": "Generate paced ASCII/JSON multi-stage levels or lint an existing levels file across all 8 genres.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "genre": {
                            "type": "string",
                            "enum": ["platformer", "top-down", "shmup", "racing", "fighting", "pseudo3d", "football", "basketball"]
                        },
                        "levels": { "type": "integer" },
                        "screens": { "type": "integer" },
                        "room_cols": { "type": "integer" },
                        "spec": game_schema,
                        "seed": { "type": "integer" },
                        "format": { "type": "string", "enum": ["txt", "json"] },
                        "lint": { "type": "string" },
                        "output": { "type": "string" }
                    }
                }
            }
        ]
    })
}

fn resolve_tool_genre(raw: Option<&Value>, dbg_text: Option<&str>) -> Result<String, String> {
    if let Some(v) = raw {
        let g = v
            .as_str()
            .ok_or_else(|| "field 'genre' must be a string ('platformer', 'top-down', 'shmup', 'racing', 'fighting', 'pseudo3d', 'football', or 'basketball')".to_string())?;
        if !["platformer", "top-down", "shmup", "racing", "fighting", "pseudo3d", "football", "basketball"].contains(&g) {
            return Err(format!("invalid genre '{g}' (expected platformer, top-down, shmup, racing, fighting, pseudo3d, football, or basketball)"));
        }
        return Ok(g.to_string());
    }
    dbg_text
        .and_then(validate::infer_genre_from_dbg)
        .map(String::from)
        .ok_or_else(|| "missing required 'genre' (platformer, top-down, shmup, racing, fighting, pseudo3d, football, or basketball); could not infer genre from .dbg metadata".into())
}

fn ok_text(val: Value) -> Value {
    json!({
        "content": [{ "type": "text", "text": serde_json::to_string(&val).unwrap() }],
        "isError": false
    })
}

fn err_text(msg: String) -> Value {
    json!({
        "content": [{ "type": "text", "text": msg }],
        "isError": true
    })
}

// Inline and file-based replays use the same bounded, button-only parser.
fn replay_argument(root: &Path, args: &Value) -> Result<Option<validate::ReplaySpec>, String> {
    let raw = match args.get("replay") {
        None => return Ok(None),
        Some(Value::String(path)) => {
            let path = resolve_in_root(root, path, true)?;
            crate::read_text_bounded(&path, crate::MAX_TEXT_FILE_BYTES)?
        }
        Some(value @ Value::Object(_)) => value.to_string(),
        Some(_) => return Err("replay must be a workspace path or replay object".into()),
    };
    validate::parse_replay(&raw).map(Some)
}

fn load_music_override(root: &Path, path: Option<&str>, sp: &mut spec::GameSpec) -> Result<(), String> {
    if let Some(p) = path {
        let path = resolve_in_root(root, p, true)?;
        let raw = crate::read_text_bounded(&path, crate::MAX_TEXT_FILE_BYTES)?;
        sp.music = Some(serde_json::from_str(&raw).map_err(|e| format!("invalid music: {e}"))?);
    }
    Ok(())
}

fn load_asset_overrides(root: &Path, path: Option<&str>, sp: &spec::GameSpec) -> Result<Option<png_import::AssetOverrides>, String> {
    let Some(path) = path else { return Ok(None) };
    let theme_bg = crate::art::find(crate::art::THEMES, &sp.theme, |t| t.name)
        .map(|t| t.backdrop).unwrap_or(0x0F);
    let rp = resolve_in_root(root, path, true)?;
    if rp.is_dir() {
        for name in [
            "player.png", "enemy.png", "flyer.png", "boss.png",
            "item.png", "tiles.png", "title.png", "ending.png",
        ] {
            let child = rp.join(name);
            if fs::symlink_metadata(&child).is_ok() {
                resolve_in_root(root, &child.to_string_lossy(), true)?;
            }
        }
    }
    png_import::load_assets(&rp, theme_bg).map(Some)
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct AuditArgs {
    spec: spec::GameSpec,
    assets: Option<String>,
    music: Option<String>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct InspectArgs {
    rom: String,
    dbg: Option<String>,
    #[serde(default)]
    prefix: String,
    #[serde(default)]
    offset: usize,
    limit: Option<usize>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SnapshotArg {
    frame: u32,
    output: String,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct PlaytestArgs {
    rom: String,
    dbg: Option<String>,
    replay: Value,
    #[serde(default)]
    snapshots: Vec<SnapshotArg>,
    expected_sha256: Option<String>,
    expected_dbg_sha256: Option<String>,
}

struct LinkedInputs {
    rom_path: PathBuf,
    dbg_path: PathBuf,
    rom: Vec<u8>,
    dbg: String,
}

fn load_rom_and_dbg(root: &Path, rom: &str, dbg: Option<&str>) -> Result<LinkedInputs, String> {
    let rom_path = resolve_in_root(root, rom, true)?;
    let dbg_path = if let Some(path) = dbg {
        resolve_in_root(root, path, true)?
    } else {
        let path = crate::dbg_path_for(&rom_path).ok_or("cannot derive debug path")?;
        resolve_in_root(root, &path.to_string_lossy(), true)?
    };
    let bytes = crate::read_bytes_bounded(&rom_path, crate::MAX_ROM_FILE_BYTES)?;
    let debug = crate::read_text_bounded(&dbg_path, crate::MAX_TEXT_FILE_BYTES)?;
    Ok(LinkedInputs { rom_path, dbg_path, rom: bytes, dbg: debug })
}

fn audit_tool(root: &Path, args: &Value) -> Result<Value, String> {
    let mut req: AuditArgs = serde_json::from_value(args.clone()).map_err(|e| format!("invalid arguments: {e}"))?;
    load_music_override(root, req.music.as_deref(), &mut req.spec)?;
    let assets = load_asset_overrides(root, req.assets.as_deref(), &req.spec)?;
    crate::iteration::audit(&req.spec, assets.as_ref())
}

fn inspect_tool(root: &Path, args: &Value) -> Result<Value, String> {
    let req: InspectArgs = serde_json::from_value(args.clone()).map_err(|e| format!("invalid arguments: {e}"))?;
    let limit = req.limit.unwrap_or(64);
    if !(1..=128).contains(&limit) || req.prefix.len() > 64 {
        return Err("inspect limit must be 1..=128 and prefix at most 64 bytes".into());
    }
    let LinkedInputs { rom, dbg, .. } = load_rom_and_dbg(root, &req.rom, req.dbg.as_deref())?;
    crate::iteration::inspect(&rom, &dbg, &req.prefix, req.offset, limit)
}

fn playtest_tool(root: &Path, args: &Value) -> Result<Value, String> {
    let req: PlaytestArgs = serde_json::from_value(args.clone()).map_err(|e| format!("invalid arguments: {e}"))?;
    let LinkedInputs { rom_path, dbg_path, rom, dbg } = load_rom_and_dbg(root, &req.rom, req.dbg.as_deref())?;
    let sha = build::sha256_hex(&rom);
    let dbg_sha = build::sha256_hex(dbg.as_bytes());
    if req.expected_sha256.as_ref().is_some_and(|expected| *expected != sha)
        || req.expected_dbg_sha256.as_ref().is_some_and(|expected| *expected != dbg_sha) {
        return Err("ROM or debug SHA-256 changed since inspection".into());
    }
    let checks = validate::validate_static(&rom, Some(&dbg), None, None);
    if let Some(failed) = checks.iter().find(|check| check.status == "fail") {
        return Err(format!("static validation failed: {}", failed.detail));
    }
    let mut replay = replay_argument(root, &json!({"replay":req.replay}))?.ok_or("replay is required")?;
    // The playtest tool always checks hardware limits, even without user expectations.
    replay.expect.require_hardware(64);
    if req.snapshots.len() > 8 {
        return Err("playtest supports at most 8 snapshots".into());
    }
    let mut snapshots = Vec::with_capacity(req.snapshots.len());
    for snap in &req.snapshots {
        let path = resolve_in_root(root, &snap.output, false)?;
        if path == rom_path || path == dbg_path || snapshots.iter().any(|(_, p)| *p == path) {
            return Err("snapshot outputs must be distinct and cannot replace the ROM or debug map".into());
        }
        snapshots.push((snap.frame, path));
    }
    let mesen = validate::find_mesen().ok_or("Mesen 2 is required for playtest")?;
    // Run the exact bytes we hashed, in a fresh location without prior battery saves.
    let run_dir = crate::make_private_temp_dir("makenes_playtest")?;
    let run_rom = run_dir.join("game.nes");
    let result = fs::write(&run_rom, &rom).map_err(crate::io_err)
        .and_then(|()| validate::run_replay_with_snapshots(&run_rom, Some(&dbg), &replay, Some(&mesen), &snapshots));
    let _ = fs::remove_dir_all(run_dir);
    let result = result?;
    let mut captures = Vec::new();
    if result.replay_metrics.is_some() {
        for (snap, (_, path)) in req.snapshots.iter().zip(&snapshots) {
            let bytes = crate::read_bytes_bounded(path, 1024 * 1024)?;
            captures.push(json!({"frame":snap.frame,"output":snap.output,"bytes":bytes.len(),"sha256":build::sha256_hex(&bytes)}));
        }
    }
    Ok(json!({"passed":result.status == "pass","sha256":sha,"dbg_sha256":dbg_sha,
        "check":result,"snapshots":captures}))
}

fn call_tool(name: &str, args: &Value, root: &Path) -> Value {
    match name {
        "makenes_audit" => audit_tool(root, args).map_or_else(err_text, ok_text),
        "makenes_inspect" => inspect_tool(root, args).map_or_else(err_text, ok_text),
        "makenes_playtest" => playtest_tool(root, args).map_or_else(err_text, ok_text),
        "makenes_plan" => {
            let Some(idea) = args.get("idea").and_then(|v| v.as_str()) else {
                return err_text("missing required string field 'idea'".into());
            };
            let seed = args.get("seed").and_then(|v| v.as_u64());
            ok_text(serde_json::to_value(spec::plan(idea, seed)).unwrap())
        }
        "makenes_build" => {
            let Some(output) = args.get("output").and_then(|v| v.as_str()) else {
                return err_text("missing required string field 'output'".into());
            };
            let out_path = match resolve_in_root(root, output, false) {
                Ok(p) => p,
                Err(e) => return err_text(e),
            };
            let dbg_path = match resolve_in_root(root, &out_path.with_extension("dbg").to_string_lossy(), false) {
                Ok(p) => p,
                Err(e) => return err_text(e),
            };
            if dbg_path == out_path {
                return err_text("ROM and debug output paths must differ".into());
            }
            // The required string-valued output above guarantees an object.
            for key in args.as_object().unwrap().keys() {
                if !["output", "spec", "idea", "assets", "levels", "music"].contains(&key.as_str()) {
                    return err_text(format!("unknown build field '{key}'"));
                }
            }
            for key in ["assets", "levels", "music"] {
                if args.get(key).is_some_and(|v| !v.is_string()) {
                    return err_text(format!("field '{key}' must be a string"));
                }
            }
            let mut sp = match (args.get("spec"), args.get("idea")) {
                (Some(_), Some(_)) => return err_text("provide either 'spec' or 'idea', not both".into()),
                (Some(sv), None) => match serde_json::from_value::<spec::GameSpec>(sv.clone()) {
                    Ok(s) => s,
                    Err(e) => return err_text(format!("invalid spec: {e}")),
                },
                (None, Some(iv)) => match iv.as_str() {
                    Some(idea) => spec::plan(idea, None),
                    None => return err_text("field 'idea' must be a string".into()),
                },
                (None, None) => return err_text("provide either 'spec' or 'idea'".into()),
            };
            if let Err(e) = load_music_override(root, args.get("music").and_then(Value::as_str), &mut sp) {
                return err_text(e);
            }
            let ov = match load_asset_overrides(root, args.get("assets").and_then(Value::as_str), &sp) {
                Ok(ov) => ov,
                Err(e) => return err_text(e),
            };
            let custom_levels = match args.get("levels").and_then(|v| v.as_str()) {
                Some(p) => match resolve_in_root(root, p, true)
                    .and_then(|rp| crate::read_text_bounded(&rp, crate::MAX_TEXT_FILE_BYTES))
                    .and_then(|t| level::Level::parse_many(&t, &sp.genre))
                {
                    Ok(ls) => Some(ls),
                    Err(e) => return err_text(e),
                },
                None => None,
            };
            match build::build_rom_with_assets(&sp, custom_levels, ov.as_ref(), None) {
                Ok(out) => {
                    if let Err(e) = crate::ensure_parent(&out_path).and_then(|()| fs::write(&out_path, &out.rom).map_err(crate::io_err)) {
                        return err_text(format!("write {output}: {e}"));
                    }
                    if let Err(e) = fs::write(&dbg_path, &out.dbg) {
                        return err_text(format!("write {}: {e}", dbg_path.display()));
                    }
                    let mut payload = json!({
                        "output": output,
                        "bytes": out.rom.len(),
                        "sha256": out.sha256,
                        "mapper": out.mapper,
                        "genre": out.genre,
                        "levels": out.levels,
                        "bg_tiles": out.bg_tiles,
                        "spr_tiles": out.spr_tiles,
                        "level_source": out.level_source,
                        "level_widths": out.level_widths,
                        "authoring_notes": out.authoring_notes,
                        "level_diagnostics": out.level_diagnostics,
                        "story_diagnostics": out.story_diagnostics
                    });
                    if let Some(m) = &sp.mechanics {
                        payload["mechanics_usage"] = m.usage(&out.dbg);
                    }
                    if !out.level_issues.is_empty() {
                        payload["level_issues"] = json!(out.level_issues);
                    }
                    if !out.story_issues.is_empty() {
                        payload["story_issues"] = json!(out.story_issues);
                    }
                    ok_text(payload)
                }
                Err(e) => err_text(e),
            }
        }
        "makenes_validate" => {
            let Some(rom_str) = args.get("rom").and_then(|v| v.as_str()) else {
                return err_text("missing required string field 'rom'".into());
            };
            let rom_path = match resolve_in_root(root, rom_str, true) {
                Ok(p) => p,
                Err(e) => return err_text(e),
            };
            let dbg_text = match args.get("dbg").and_then(|v| v.as_str()) {
                Some(p) => match resolve_in_root(root, p, true).and_then(|rp| crate::read_text_bounded(&rp, crate::MAX_TEXT_FILE_BYTES)) {
                    Ok(t) => Some(t),
                    Err(e) => return err_text(e),
                },
                None => crate::dbg_path_for(&rom_path)
                    .and_then(|p| resolve_in_root(root, &p.to_string_lossy(), true).ok())
                    .and_then(|p| crate::read_text_bounded(&p, crate::MAX_TEXT_FILE_BYTES).ok()),
            };
            let genre = match resolve_tool_genre(args.get("genre"), dbg_text.as_deref()) {
                Ok(g) => g,
                Err(e) => return err_text(e),
            };
            let shot = match args.get("screenshot").and_then(|v| v.as_str()) {
                Some(p) => match resolve_in_root(root, p, false) {
                    Ok(rp) => Some(rp),
                    Err(e) => return err_text(e),
                },
                None => None,
            };
            let mut replay_spec = match replay_argument(root, args) {
                Ok(r) => r,
                Err(e) => return err_text(e),
            };
            let strict = args.get("strict").and_then(Value::as_bool).unwrap_or(false);
            if strict {
                if let Some(ref mut replay) = replay_spec {
                    replay.expect.require_hardware(64);
                }
            }
            match validate::validate_rom_with_mesen(
                &rom_path,
                dbg_text.as_deref(),
                None,
                None,
                &genre,
                shot.as_deref(),
                validate::find_mesen().as_deref(),
            )
            .and_then(|mut rep| {
                if let Some(ref rs) = replay_spec {
                    let rchk = validate::validate_replay(&rom_path, dbg_text.as_deref(), rs)?;
                    if rchk.status == "fail" {
                        rep.passed = false;
                    }
                    rep.checks.push(rchk);
                }
                if strict {
                    validate::enforce_strict_validation(&mut rep);
                }
                Ok(rep)
            }) {
                Ok(rep) => ok_text(serde_json::to_value(rep).unwrap()),
                Err(e) => err_text(e),
            }
        }
        "makenes_preview" => {
            let (Some(rom_str), Some(out_str)) = (
                args.get("rom").and_then(|v| v.as_str()),
                args.get("output").and_then(|v| v.as_str()),
            ) else {
                return err_text("missing required string fields 'rom' and 'output'".into());
            };
            let rom_path = match resolve_in_root(root, rom_str, true) {
                Ok(p) => p,
                Err(e) => return err_text(e),
            };
            let out_path = match resolve_in_root(root, out_str, false) {
                Ok(p) => p,
                Err(e) => return err_text(e),
            };
            let fmt = match preview::PreviewFormat::from_arg(args.get("format").and_then(|v| v.as_str()), &out_path) {
                Ok(f) => f,
                Err(e) => return err_text(e),
            };
            let dbg_text = crate::dbg_path_for(&rom_path)
                .and_then(|p| resolve_in_root(root, &p.to_string_lossy(), true).ok())
                .and_then(|p| crate::read_text_bounded(&p, crate::MAX_TEXT_FILE_BYTES).ok());
            let genre = match resolve_tool_genre(args.get("genre"), dbg_text.as_deref()) {
                Ok(g) => g,
                Err(e) => return err_text(e),
            };
            let replay_spec = match replay_argument(root, args) {
                Ok(r) => r,
                Err(e) => return err_text(e),
            };
            let frames = args.get("frames").and_then(|v| v.as_u64()).unwrap_or(12) as usize;
            let inline_image = args.get("inline_image").and_then(|v| v.as_bool());
            match preview::capture_preview_with_replay(
                &rom_path,
                &out_path,
                fmt,
                &genre,
                frames,
                replay_spec.as_ref(),
                validate::find_mesen().as_deref(),
            ) {
                Ok(prev) => {
                    let include_img = inline_image.unwrap_or(prev.bytes <= MAX_INLINE_IMAGE_BYTES);
                    if !include_img {
                        return ok_text(json!({
                            "output": out_str,
                            "frames": prev.frames,
                            "bytes": prev.bytes,
                            "image_omitted": true
                        }));
                    }
                    let mime = if fmt == preview::PreviewFormat::Gif { "image/gif" } else { "image/png" };
                    let b64 = fs::read(&prev.path).map(|b| base64_encode(&b)).unwrap_or_default();
                    json!({
                        "content": [
                            { "type": "text", "text": serde_json::to_string(&json!({ "output": out_str, "frames": prev.frames, "bytes": prev.bytes })).unwrap() },
                            { "type": "image", "data": b64, "mimeType": mime }
                        ],
                        "isError": false
                    })
                }
                Err(e) => err_text(e),
            }
        }
        "makenes_story" => {
            if let Some(txt) = args.get("wrap").and_then(|v| v.as_str()) {
                return match story::encode_wrapped_dialog(txt, story::DIALOG_BOX_WIDTH, story::DIALOG_BOX_LINES) {
                    Ok(bytes) => {
                        let mut pages: Vec<String> = vec![String::new()];
                        for &b in &bytes {
                            match b {
                                story::TOK_END => {}
                                story::TOK_NEWLINE => pages.last_mut().unwrap().push('\n'),
                                story::TOK_PAGE => pages.push(String::new()),
                                ch => pages.last_mut().unwrap().push(ch as char),
                            }
                        }
                        ok_text(json!({ "pages": pages, "bytes": bytes.len() }))
                    }
                    Err(e) => err_text(e),
                };
            }
            if let Some(genre) = args.get("template").and_then(|v| v.as_str()) {
                if let Err(e) = resolve_tool_genre(Some(&json!(genre)), None) {
                    return err_text(e);
                }
                let levels = args.get("levels").and_then(|v| v.as_u64()).unwrap_or(3).clamp(1, 16) as u8;
                return ok_text(serde_json::to_value(story::template_story(genre, levels)).unwrap());
            }
            let Some(sv) = args.get("spec") else {
                return err_text("provide 'spec', 'template', or 'wrap'".into());
            };
            let sp: spec::GameSpec = match serde_json::from_value(sv.clone()) {
                Ok(s) => s,
                Err(e) => return err_text(format!("invalid spec: {e}")),
            };
            if let Err(e) = sp.validate() {
                return err_text(e);
            }
            let issues: Vec<String> = story::analyze_story_graph(&sp)
                .into_iter()
                .map(|i| i.format_issue())
                .collect();
            ok_text(json!({ "passed": issues.is_empty(), "issues": issues }))
        }
        "makenes_level" => {
            let room_cols = args.get("room_cols").and_then(|v| v.as_u64()).map(|n| n.clamp(1, 4) as u8);
            let (genre, room_cols, rules, mechanics, stages) = match (args.get("spec"), args.get("genre")) {
                (Some(_), Some(_)) => return err_text("choose either 'spec' or 'genre'".into()),
                (Some(value), None) => {
                    let sp = match serde_json::from_value::<spec::GameSpec>(value.clone()) {
                        Ok(s) => s,
                        Err(e) => return err_text(format!("invalid spec: {e}")),
                    };
                    if let Err(e) = sp.validate() {
                        return err_text(e);
                    }
                    (sp.genre, room_cols.or(sp.room_cols), sp.rules, sp.mechanics, sp.stage_overrides)
                }
                (None, Some(v)) => match resolve_tool_genre(Some(v), None) {
                    Ok(g) => (g, room_cols, None, None, vec![]),
                    Err(e) => return err_text(e),
                },
                (None, None) => ("platformer".into(), room_cols, None, None, vec![]),
            };
            if let Some(lp) = args.get("lint").and_then(|v| v.as_str()) {
                return match resolve_in_root(root, lp, true)
                    .and_then(|rp| crate::read_text_bounded(&rp, crate::MAX_TEXT_FILE_BYTES))
                    .and_then(|t| level::Level::parse_many(&t, &genre))
                {
                    Ok(parsed) => {
                        match format_level_issues(&parsed, &genre, room_cols, rules.as_ref(), mechanics.as_ref(), &stages) {
                            Ok(issues) => ok_text(json!({ "passed": issues.is_empty(), "levels": parsed.len(), "issues": issues })),
                            Err(e) => err_text(e),
                        }
                    }
                    Err(e) => err_text(e),
                };
            }
            let count = args.get("levels").and_then(|v| v.as_u64()).unwrap_or(3).clamp(1, 16) as usize;
            let screens = args.get("screens").and_then(|v| v.as_u64()).unwrap_or(4).clamp(2, 8) as usize;
            let seed = args.get("seed").and_then(|v| v.as_u64()).unwrap_or(1);
            let format = args.get("format").and_then(|v| v.as_str()).unwrap_or("txt");
            let generated: Vec<level::Level> = (0..count)
                .map(|i| level::Level::generate_campaign_level(&genre, seed, i, count, screens, true))
                .collect();
            let issues = match format_level_issues(&generated, &genre, room_cols, rules.as_ref(), mechanics.as_ref(), &stages) {
                Ok(issues) => issues,
                Err(e) => return err_text(e),
            };
            let body = if format == "json" {
                let objs: Vec<level::LevelJson> = generated.iter().map(|lv| lv.to_json_obj()).collect();
                serde_json::to_string_pretty(&objs).unwrap() + "\n"
            } else if format == "txt" {
                generated.iter().map(|lv| lv.to_ascii(&genre)).collect::<Vec<_>>().join("---\n")
            } else {
                return err_text(format!("unknown level format '{format}' (expected txt or json)"));
            };
            if let Some(out_str) = args.get("output").and_then(|v| v.as_str()) {
                let out_path = match resolve_in_root(root, out_str, false) {
                    Ok(p) => p,
                    Err(e) => return err_text(e),
                };
                if let Err(e) = crate::ensure_parent(&out_path).and_then(|()| fs::write(&out_path, body.as_bytes()).map_err(crate::io_err)) {
                    return err_text(format!("write {out_str}: {e}"));
                }
                return ok_text(json!({ "output": out_str, "levels": count, "format": format, "issues": issues }));
            }
            ok_text(json!({ "levels": count, "format": format, "content": body, "issues": issues }))
        }
        other => err_text(format!("unknown tool '{other}'")),
    }
}

fn format_level_issues(
    levels: &[level::Level], genre: &str, room_cols: Option<u8>,
    rules: Option<&crate::rules::GameRules>, mechanics: Option<&crate::mechanics::Mechanics>,
    stages: &[crate::stage::StageOverride],
) -> Result<Vec<String>, String> {
    Ok(level::lint_campaign_with_stages(levels, genre, room_cols, rules, mechanics, stages)?
        .into_iter()
        .map(|i| i.format_issue())
        .collect())
}

fn rpc_ok(id: Value, result: Value) -> String {
    serde_json::to_string(&json!({ "jsonrpc": "2.0", "id": id, "result": result })).unwrap()
}

fn rpc_err(id: Value, code: i32, msg: &str) -> String {
    serde_json::to_string(&json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": msg } })).unwrap()
}

fn rpc_err_data(id: Value, code: i32, msg: &str, data: Value) -> String {
    serde_json::to_string(&json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": msg, "data": data } })).unwrap()
}

fn wrap_modern(mut result: Value, modern: bool, cacheable: bool) -> Value {
    if modern {
        let obj = result.as_object_mut().expect("MCP tool result is a JSON object");
        obj.insert("resultType".into(), json!("complete"));
        if cacheable {
            obj.insert("ttlMs".into(), json!(3_600_000));
            obj.insert("cacheScope".into(), json!("public"));
        }
    }
    result
}

/// Process a single JSON-RPC 2.0 line using `root` as the file sandbox directory.
/// Supports both modern MCP `2026-07-28` (`server/discover` + per-request `_meta`) and
/// legacy handshake clients (`2024-11-05` through `2025-11-25`).
pub fn handle_line_in_root(line: &str, root: &Path) -> Option<String> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    let req: Value = match serde_json::from_str(trimmed) {
        Ok(v) => v,
        Err(e) => return Some(rpc_err(Value::Null, -32700, &format!("parse error: {e}"))),
    };
    let id = req.get("id").cloned();
    let method = req.get("method").and_then(|v| v.as_str()).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or(Value::Null);

    let meta_ver = params
        .get("_meta")
        .and_then(|m| m.get("io.modelcontextprotocol/protocolVersion"))
        .and_then(|v| v.as_str());
    if let Some(ver) = meta_ver {
        if !MCP_SUPPORTED_VERSIONS.contains(&ver) {
            return id.map(|i| {
                rpc_err_data(
                    i,
                    -32022,
                    &format!("unsupported protocol version: {ver}"),
                    json!({ "supportedVersions": MCP_SUPPORTED_VERSIONS }),
                )
            });
        }
    }
    let is_modern = meta_ver == Some(MCP_LATEST_VERSION);

    match method {
        "notifications/initialized" => None,
        "server/discover" => id.map(|i| {
            rpc_ok(
                i,
                json!({
                    "resultType": "complete",
                    "supportedVersions": MCP_SUPPORTED_VERSIONS,
                    "capabilities": { "tools": {} },
                    "_meta": {
                        "io.modelcontextprotocol/serverInfo": {
                            "name": "makenes",
                            "version": env!("CARGO_PKG_VERSION")
                        }
                    },
                    "instructions": "Deterministic NES ROM compiler, pixel-art/level validator, and Mesen 2 preview server. makenes_plan is a keyword/rule starter planner; pass authored GameSpec JSON to makenes_build for custom games.",
                    "ttlMs": 3_600_000,
                    "cacheScope": "public"
                }),
            )
        }),
        "initialize" => id.map(|i| {
            let negotiated = params
                .get("protocolVersion")
                .and_then(|v| v.as_str())
                .filter(|v| MCP_SUPPORTED_VERSIONS.contains(v) && *v != MCP_LATEST_VERSION)
                .unwrap_or(MCP_LEGACY_VERSION);
            rpc_ok(
                i,
                json!({
                    "protocolVersion": negotiated,
                    "capabilities": { "tools": {} },
                    "serverInfo": { "name": "makenes", "version": env!("CARGO_PKG_VERSION") }
                }),
            )
        }),
        "ping" => id.map(|i| rpc_ok(i, wrap_modern(json!({}), is_modern, false))),
        "tools/list" => id.map(|i| rpc_ok(i, wrap_modern(tool_definitions(), is_modern, true))),
        "tools/call" => {
            let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            id.map(|i| rpc_ok(i, wrap_modern(call_tool(name, &args, root), is_modern, false)))
        }
        other => id.map(|i| rpc_err(i, -32601, &format!("method not found: {other}"))),
    }
}

/// Process a single JSON-RPC 2.0 line sandboxed to the current working directory.
pub fn handle_line(line: &str) -> Option<String> {
    let cwd = std::env::current_dir().ok();
    handle_line_in_root(line, cwd.as_deref().unwrap_or(Path::new(".")))
}

fn read_line_bounded(reader: &mut dyn BufRead, max_bytes: usize) -> Result<Option<String>, String> {
    let mut buf = Vec::new();
    let mut total = 0usize;
    loop {
        let avail = reader.fill_buf().map_err(crate::io_err)?;
        if avail.is_empty() {
            break;
        }
        if let Some(pos) = avail.iter().position(|&b| b == b'\n') {
            let chunk_len = pos + 1;
            total += chunk_len;
            if total <= max_bytes {
                buf.extend_from_slice(&avail[..chunk_len]);
            }
            reader.consume(chunk_len);
            if total > max_bytes {
                return Err(format!("MCP request exceeds max line size of {max_bytes} bytes"));
            }
            return String::from_utf8(buf).map(Some).map_err(|e| format!("invalid UTF-8: {e}"));
        }
        let len = avail.len();
        total += len;
        if total <= max_bytes {
            buf.extend_from_slice(avail);
        }
        reader.consume(len);
    }
    if total == 0 {
        Ok(None)
    } else if total > max_bytes {
        Err(format!("MCP request exceeds max line size of {max_bytes} bytes"))
    } else {
        String::from_utf8(buf).map(Some).map_err(|e| format!("invalid UTF-8: {e}"))
    }
}

/// Run the stdio JSON-RPC loop sandboxed to `root` with a custom maximum line size.
pub fn serve_in_root_with_limit(
    reader: &mut dyn BufRead,
    writer: &mut dyn Write,
    root: &Path,
    max_line_bytes: usize,
) -> Result<(), String> {
    while let Some(line) = read_line_bounded(reader, max_line_bytes)? {
        if let Some(resp) = handle_line_in_root(&line, root) {
            writeln!(writer, "{resp}").map_err(crate::io_err)?;
            writer.flush().map_err(crate::io_err)?;
        }
    }
    Ok(())
}

/// Run the stdio JSON-RPC loop sandboxed to `root`.
pub fn serve_in_root(reader: &mut dyn BufRead, writer: &mut dyn Write, root: &Path) -> Result<(), String> {
    serve_in_root_with_limit(reader, writer, root, MAX_MCP_LINE_BYTES)
}

/// Run the stdio JSON-RPC loop sandboxed to the current working directory.
pub fn serve(reader: &mut dyn BufRead, writer: &mut dyn Write) -> Result<(), String> {
    let root = std::env::current_dir().map_err(crate::io_err)?;
    serve_in_root(reader, writer, &root)
}


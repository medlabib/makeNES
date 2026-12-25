//! JSON-RPC 2.0 stdio MCP server exposing plan, build, validate, and preview tools.
use crate::{build, level, png_import, preview, spec, validate};
use serde_json::{json, Value};
use std::fs;
use std::io::{BufRead, Write};
use std::path::Path;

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

fn tool_definitions() -> Value {
    json!({
        "tools": [
            {
                "name": "nes_forge_plan",
                "description": "Convert a natural-language game idea into a deterministic NES Forge GameSpec JSON.",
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
                "name": "nes_forge_build",
                "description": "Build a deterministic iNES/NES 2.0 ROM from a GameSpec (or idea) with optional assets and levels.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "idea": { "type": "string" },
                        "spec": { "type": "object" },
                        "assets": { "type": "string" },
                        "levels": { "type": "string" },
                        "output": { "type": "string" }
                    },
                    "required": ["output"]
                }
            },
            {
                "name": "nes_forge_validate",
                "description": "Validate a generated NES ROM statically and in headless Mesen 2.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "rom": { "type": "string" },
                        "dbg": { "type": "string" },
                        "genre": { "type": "string" },
                        "screenshot": { "type": "string" }
                    },
                    "required": ["rom"]
                }
            },
            {
                "name": "nes_forge_preview",
                "description": "Capture a PNG screenshot or animated GIF preview from a NES ROM via headless Mesen 2.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "rom": { "type": "string" },
                        "output": { "type": "string" },
                        "format": { "type": "string", "enum": ["png", "gif"] },
                        "genre": { "type": "string" },
                        "frames": { "type": "integer" }
                    },
                    "required": ["rom", "output"]
                }
            }
        ]
    })
}

fn ok_text(val: Value) -> Value {
    json!({
        "content": [{ "type": "text", "text": serde_json::to_string_pretty(&val).unwrap() }],
        "isError": false
    })
}

fn err_text(msg: String) -> Value {
    json!({
        "content": [{ "type": "text", "text": msg }],
        "isError": true
    })
}

fn call_tool(name: &str, args: &Value) -> Value {
    match name {
        "nes_forge_plan" => {
            let Some(idea) = args.get("idea").and_then(|v| v.as_str()) else {
                return err_text("missing required string field 'idea'".into());
            };
            let seed = args.get("seed").and_then(|v| v.as_u64());
            ok_text(serde_json::to_value(spec::plan(idea, seed)).unwrap())
        }
        "nes_forge_build" => {
            let Some(output) = args.get("output").and_then(|v| v.as_str()) else {
                return err_text("missing required string field 'output'".into());
            };
            let sp = if let Some(sv) = args.get("spec") {
                match serde_json::from_value::<spec::GameSpec>(sv.clone()) {
                    Ok(s) => s,
                    Err(e) => return err_text(format!("invalid spec: {e}")),
                }
            } else if let Some(idea) = args.get("idea").and_then(|v| v.as_str()) {
                spec::plan(idea, None)
            } else {
                return err_text("provide either 'spec' or 'idea'".into());
            };
            let theme_bg = crate::art::find(crate::art::THEMES, &sp.theme, |t| t.name)
                .map(|t| t.backdrop)
                .unwrap_or(0x0F);
            let ov = match args.get("assets").and_then(|v| v.as_str()) {
                Some(p) => match png_import::load_assets(Path::new(p), theme_bg) {
                    Ok(a) => Some(a),
                    Err(e) => return err_text(e),
                },
                None => None,
            };
            let custom_levels = match args.get("levels").and_then(|v| v.as_str()) {
                Some(p) => match fs::read_to_string(p).map_err(|e| e.to_string()).and_then(|t| level::Level::parse_many(&t, &sp.genre)) {
                    Ok(ls) => Some(ls),
                    Err(e) => return err_text(e),
                },
                None => None,
            };
            match build::build_rom_with_assets(&sp, custom_levels, ov.as_ref(), None) {
                Ok(out) => {
                    let out_path = Path::new(output);
                    if let Err(e) = fs::write(out_path, &out.rom) {
                        return err_text(format!("write {output}: {e}"));
                    }
                    let _ = fs::write(out_path.with_extension("dbg"), &out.dbg);
                    ok_text(json!({
                        "output": output,
                        "bytes": out.rom.len(),
                        "sha256": out.sha256,
                        "mapper": out.mapper,
                        "genre": out.genre,
                        "levels": out.levels,
                        "bg_tiles": out.bg_tiles,
                        "spr_tiles": out.spr_tiles
                    }))
                }
                Err(e) => err_text(e),
            }
        }
        "nes_forge_validate" => {
            let Some(rom_str) = args.get("rom").and_then(|v| v.as_str()) else {
                return err_text("missing required string field 'rom'".into());
            };
            let rom_path = Path::new(rom_str);
            let dbg_text = args
                .get("dbg")
                .and_then(|v| v.as_str())
                .map(|p| fs::read_to_string(p).ok())
                .unwrap_or_else(|| fs::read_to_string(rom_path.with_extension("dbg")).ok());
            let genre = args.get("genre").and_then(|v| v.as_str()).unwrap_or("platformer");
            let shot = args.get("screenshot").and_then(|v| v.as_str()).map(Path::new);
            match validate::validate_rom_with_mesen(
                rom_path,
                dbg_text.as_deref(),
                None,
                None,
                genre,
                shot,
                validate::find_mesen().as_deref(),
            ) {
                Ok(rep) => ok_text(serde_json::to_value(rep).unwrap()),
                Err(e) => err_text(e),
            }
        }
        "nes_forge_preview" => {
            let (Some(rom_str), Some(out_str)) = (
                args.get("rom").and_then(|v| v.as_str()),
                args.get("output").and_then(|v| v.as_str()),
            ) else {
                return err_text("missing required string fields 'rom' and 'output'".into());
            };
            let out_path = Path::new(out_str);
            let fmt = match preview::PreviewFormat::from_arg(args.get("format").and_then(|v| v.as_str()), out_path) {
                Ok(f) => f,
                Err(e) => return err_text(e),
            };
            let genre = args.get("genre").and_then(|v| v.as_str()).unwrap_or("platformer");
            let frames = args.get("frames").and_then(|v| v.as_u64()).unwrap_or(12) as usize;
            match preview::capture_preview(Path::new(rom_str), out_path, fmt, genre, frames, None) {
                Ok(prev) => {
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
        other => err_text(format!("unknown tool '{other}'")),
    }
}

fn rpc_ok(id: Value, result: Value) -> String {
    serde_json::to_string(&json!({ "jsonrpc": "2.0", "id": id, "result": result })).unwrap()
}

fn rpc_err(id: Value, code: i32, msg: &str) -> String {
    serde_json::to_string(&json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": msg } })).unwrap()
}

/// Process a single JSON-RPC 2.0 line and return an optional JSON response line.
pub fn handle_line(line: &str) -> Option<String> {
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

    match method {
        "notifications/initialized" => None,
        "initialize" => id.map(|i| {
            rpc_ok(
                i,
                json!({
                    "protocolVersion": "2024-11-05",
                    "capabilities": { "tools": {} },
                    "serverInfo": { "name": "nes-forge", "version": env!("CARGO_PKG_VERSION") }
                }),
            )
        }),
        "ping" => id.map(|i| rpc_ok(i, json!({}))),
        "tools/list" => id.map(|i| rpc_ok(i, tool_definitions())),
        "tools/call" => {
            let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            id.map(|i| rpc_ok(i, call_tool(name, &args)))
        }
        other => id.map(|i| rpc_err(i, -32601, &format!("method not found: {other}"))),
    }
}

/// Run the stdio JSON-RPC loop over arbitrary `BufRead` / `Write` streams.
pub fn serve(reader: &mut dyn BufRead, writer: &mut dyn Write) -> Result<(), String> {
    for line in reader.lines() {
        let line = line.map_err(crate::io_err)?;
        if let Some(resp) = handle_line(&line) {
            writeln!(writer, "{resp}").map_err(crate::io_err)?;
            writer.flush().map_err(crate::io_err)?;
        }
    }
    Ok(())
}

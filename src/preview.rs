//! PNG screenshot, animated GIF, and contact-sheet strip capture via headless Mesen 2.
use crate::png_import::load_png_rgba;
use crate::validate::{check_rom_magic, find_mesen, mesen_command, replay_input_lua, validate_replay_buttons, ReplaySpec};
use gif::{Encoder, Frame, Repeat};
use std::fmt::Write as _;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewFormat {
    Png,
    Gif,
    Strip,
}

impl PreviewFormat {
    pub fn from_arg(fmt: Option<&str>, output: &Path) -> Result<Self, String> {
        let key = fmt
            .map(|s| s.to_lowercase())
            .or_else(|| output.extension().and_then(|e| e.to_str()).map(|s| s.to_lowercase()))
            .unwrap_or_else(|| "png".into());
        match key.as_str() {
            "png" => Ok(Self::Png),
            "gif" => Ok(Self::Gif),
            "strip" => Ok(Self::Strip),
            other => Err(format!("unsupported preview format '{other}' (supported: png, gif, strip)")),
        }
    }
}

#[derive(Clone, Debug)]
pub struct PreviewOutput {
    pub path: PathBuf,
    pub format: PreviewFormat,
    pub frames: usize,
    pub bytes: usize,
}

fn build_preview_lua(
    out_dir: &Path,
    genre: &str,
    count: usize,
    replay: Option<&ReplaySpec>,
    state_addr: Option<u32>,
) -> Result<String, String> {
    let (start_cap, step, end_frame, input_body, preamble) = if let Some(rep) = replay {
        validate_replay_buttons(rep)?;
        let total = rep.frames as usize;
        let sc = if total < 36 { total.clamp(1, 10) } else { 36usize };
        let span = total.saturating_sub(sc);
        let st = (span / count.max(1)).max(1);
        let inp = replay_input_lua(rep);
        (sc, st, total.max(sc + 1), inp, String::new())
    } else {
        let sc = 36usize;
        let move_input = match genre {
            "brawler" => "if f >= 32 then inp.right = true end\n  if f >= 32 and f % 12 == 0 then inp.b = true end",
            "run-and-gun" => "if f >= 32 then inp.right = true; inp.a = true end",
            "tactics" => "if f >= 32 and f % 8 == 0 then inp.right = true end\n  if f >= 32 and f % 8 == 4 then inp.a = true end",
            "jrpg" => "if f >= 32 then inp.right = true end\n  if f >= 32 and f % 8 == 0 then inp.select = true end\n  if f >= 32 and f % 8 == 4 then inp.a = true end",
            "top-down" => "if f >= 32 and f <= 60 then inp.right = true end\n  if f >= 61 then inp.down = true end",
            "shmup" => "if f >= 32 then inp.right = true; inp.a = true end",
            "racing" => "if f >= 30 then inp.a = true end\n  if f >= 60 and f <= 74 then inp.left = true end",
            "pseudo3d" => "if f >= 30 then inp.a = true end\n  if f >= 45 and f <= 65 then inp.right = true end",
            "fighting" => "if f >= 32 and f <= 52 then inp.right = true end\n  if f >= 54 and f <= 60 then inp.b = true end\n  if f >= 68 and f <= 74 then inp.a = true end",
            "football" => "if f >= 28 and f <= 33 then inp.a = true end\n  if f >= 40 and f <= 70 then inp.right = true end\n  if f >= 72 and f <= 76 then inp.b = true end",
            "basketball" => "if f >= 32 and f <= 65 then inp.right = true end\n  if f >= 68 and f <= 85 then inp.a = true end",
            _ => "if f >= 32 then inp.right = true end\n  if f >= 46 and f <= 62 then inp.a = true end",
        };
        let (pre, dismiss) = match state_addr {
            Some(st) => (
                format!("local ST = {st}\nlocal function rb(a) return emu.read(a, emu.memType.nesInternalRam) end\n"),
                "  if f >= 18 and f <= 28 and (f % 2 == 0) and rb(ST) >= 6 then inp.a = true end\n",
            ),
            None => (String::new(), ""),
        };
        let body = format!("  if f >= 15 and f <= 20 then inp.start = true end\n{dismiss}  {move_input}\n");
        (sc, 4usize, sc + count * 4 + 2, body, pre)
    };
    let mut lua = String::new();
    let _ = writeln!(lua, "local f = 0");
    let _ = writeln!(lua, "local n = 0");
    let _ = writeln!(lua, "local dir = \"{}\"", crate::lua_escape(&out_dir.to_string_lossy()));
    lua.push_str(&preamble);
    let _ = write!(
        lua,
        r#"emu.addEventCallback(function()
  local inp = {{}}
  local inp2 = {{}}
{input_body}  emu.setInput(inp, 0, 0)
  emu.setInput(inp2, 0, 1)
end, emu.eventType.inputPolled)

emu.addEventCallback(function()
  f = f + 1
  if f >= {start_cap} and ((f - {start_cap}) % {step} == 0) and n < {count} then
    local png = emu.takeScreenshot()
    local sf = io.open(string.format("%s/f%03d.png", dir, n), "wb")
    if sf then sf:write(png); sf:close() end
    n = n + 1
  end
  if f >= {end_frame} then
    emu.stop(0)
  end
end, emu.eventType.endFrame)
"#
    );
    Ok(lua)
}

fn gif_err(e: gif::EncodingError) -> String {
    e.to_string()
}

pub fn encode_gif_to(frame_paths: &[PathBuf], writer: &mut dyn std::io::Write) -> Result<(), String> {
    let first = frame_paths.first().ok_or("no frames to encode")?;
    let (w, h, first_rgba) = load_png_rgba(first)?;
    let mut encoder = Encoder::new(writer, w as u16, h as u16, &[]).map_err(gif_err)?;
    encoder.set_repeat(Repeat::Infinite).map_err(gif_err)?;
    for (idx, fp) in frame_paths.iter().enumerate() {
        let rgba = if idx == 0 {
            first_rgba.clone()
        } else {
            let (fw, fh, px) = load_png_rgba(fp)?;
            if (fw, fh) != (w, h) {
                return Err(format!("frame {idx} size {fw}x{fh} does not match {w}x{h}"));
            }
            px
        };
        let mut flat: Vec<u8> = rgba.into_iter().flatten().collect();
        let mut frame = Frame::from_rgba_speed(w as u16, h as u16, &mut flat, 10);
        frame.delay = 7; // ~70ms per frame (~14 fps)
        encoder.write_frame(&frame).map_err(gif_err)?;
    }
    Ok(())
}

/// Pack captured frames into a 4-column nearest-neighbor 2x downscaled PNG contact sheet.
pub fn encode_strip_to(frame_paths: &[PathBuf], output_path: &Path) -> Result<(), String> {
    let first = frame_paths.first().ok_or("no frames to encode")?;
    let (w, h, first_rgba) = load_png_rgba(first)?;
    let cw = (w / 2).max(1) as usize;
    let ch = (h / 2).max(1) as usize;
    let border = 2usize;
    let cols = frame_paths.len().min(4);
    let rows = frame_paths.len().div_ceil(4);
    let out_w = cols * cw + (cols + 1) * border;
    let out_h = rows * ch + (rows + 1) * border;
    let mut canvas = vec![[16u8, 16, 24, 255]; out_w * out_h];
    for (idx, fp) in frame_paths.iter().enumerate() {
        let rgba = if idx == 0 {
            first_rgba.clone()
        } else {
            let (fw, fh, px) = load_png_rgba(fp)?;
            if (fw, fh) != (w, h) {
                return Err(format!("frame {idx} size {fw}x{fh} does not match {w}x{h}"));
            }
            px
        };
        let col = idx % 4;
        let row = idx / 4;
        let ox = border + col * (cw + border);
        let oy = border + row * (ch + border);
        for sy in 0..ch {
            let src_y = (sy * 2).min(h as usize - 1);
            for sx in 0..cw {
                let src_x = (sx * 2).min(w as usize - 1);
                canvas[(oy + sy) * out_w + (ox + sx)] = rgba[src_y * w as usize + src_x];
            }
        }
    }
    crate::art_gen::write_rgba_png(output_path, out_w as u32, out_h as u32, &canvas)
}

pub fn capture_preview(
    rom_path: &Path,
    output_path: &Path,
    format: PreviewFormat,
    genre: &str,
    frames: usize,
    mesen_override: Option<&Path>,
) -> Result<PreviewOutput, String> {
    let mesen = mesen_override.map(Path::to_path_buf).or_else(find_mesen);
    capture_preview_with_replay(rom_path, output_path, format, genre, frames, None, mesen.as_deref())
}

pub fn capture_preview_with(
    rom_path: &Path,
    output_path: &Path,
    format: PreviewFormat,
    genre: &str,
    frames: usize,
    mesen: Option<&Path>,
) -> Result<PreviewOutput, String> {
    capture_preview_with_replay(rom_path, output_path, format, genre, frames, None, mesen)
}

pub fn capture_preview_with_replay(
    rom_path: &Path,
    output_path: &Path,
    format: PreviewFormat,
    genre: &str,
    frames: usize,
    replay: Option<&ReplaySpec>,
    mesen: Option<&Path>,
) -> Result<PreviewOutput, String> {
    let mesen = mesen.ok_or_else(|| "Mesen 2 not found (set MESEN_BIN or install to ~/tools/mesen/Mesen)".to_string())?;
    check_rom_magic(rom_path)?;
    let count = match format {
        PreviewFormat::Png => 1,
        PreviewFormat::Gif => frames.clamp(2, 60),
        PreviewFormat::Strip => frames.clamp(2, 16),
    };
    let abs_rom = fs::canonicalize(rom_path).map_err(crate::io_err)?;
    crate::ensure_parent(output_path)?;

    let tmpdir = crate::make_private_temp_dir("makenes_prev")?;
    let lua_path = tmpdir.join("preview.lua");
    let xdg_dir = tmpdir.join("xdg");
    let state_addr = crate::dbg_path_for(&abs_rom)
        .and_then(|p| crate::read_text_bounded(&p, crate::MAX_TEXT_FILE_BYTES).ok())
        .and_then(|dbg| crate::validate::parse_dbg_symbols(&dbg).get("state").copied());
    let lua_src = build_preview_lua(&tmpdir, genre, count, replay, state_addr)?;
    fs::write(&lua_path, lua_src).map_err(crate::io_err)?;

    let run = mesen_command(mesen, &abs_rom, &lua_path, &xdg_dir)
        .output()
        .map_err(crate::io_err);

    let res = (|| -> Result<PreviewOutput, String> {
        let out = run?;
        let mut frame_paths = Vec::new();
        for i in 0..count {
            let fp = tmpdir.join(format!("f{i:03}.png"));
            if fp.is_file() {
                frame_paths.push(fp);
            }
        }
        if frame_paths.is_empty() {
            return Err(format!(
                "Mesen 2 produced no preview frames (exit {:?}, stderr={})",
                out.status.code(),
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        match format {
            PreviewFormat::Png => {
                fs::copy(&frame_paths[0], output_path).map_err(crate::io_err)?;
            }
            PreviewFormat::Gif => {
                let mut file = File::create(output_path).map_err(crate::io_err)?;
                encode_gif_to(&frame_paths, &mut file)?;
            }
            PreviewFormat::Strip => {
                encode_strip_to(&frame_paths, output_path)?;
            }
        }
        let bytes = fs::metadata(output_path).map_err(crate::io_err)?.len() as usize;
        Ok(PreviewOutput { path: output_path.to_path_buf(), format, frames: frame_paths.len(), bytes })
    })();

    let _ = fs::remove_dir_all(&tmpdir);
    res
}

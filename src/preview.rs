//! PNG screenshot and animated GIF preview capture via headless Mesen 2.
use crate::png_import::load_png_rgba;
use crate::validate::{find_mesen, mesen_command};
use gif::{Encoder, Frame, Repeat};
use std::fmt::Write as _;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewFormat {
    Png,
    Gif,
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
            other => Err(format!("unsupported preview format '{other}' (supported: png, gif)")),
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

fn build_preview_lua(out_dir: &Path, genre: &str, count: usize) -> String {
    let start_cap = 36usize;
    let step = 4usize;
    let end_frame = start_cap + count * step + 2;
    let move_input = match genre {
        "top-down" => "if f >= 32 and f <= 60 then inp.right = true end\n  if f >= 61 then inp.down = true end",
        "shmup" => "if f >= 32 then inp.right = true; inp.a = true end",
        "racing" => "if f >= 30 then inp.a = true end\n  if f >= 60 and f <= 74 then inp.left = true end",
        "pseudo3d" => "if f >= 30 then inp.a = true end\n  if f >= 45 and f <= 65 then inp.right = true end",
        "fighting" => "if f >= 32 and f <= 52 then inp.right = true end\n  if f >= 54 and f <= 60 then inp.b = true end\n  if f >= 68 and f <= 74 then inp.a = true end",
        _ => "if f >= 32 then inp.right = true end\n  if f >= 46 and f <= 62 then inp.a = true end",
    };
    let mut lua = String::new();
    let _ = writeln!(lua, "local f = 0");
    let _ = writeln!(lua, "local n = 0");
    let _ = writeln!(lua, "local dir = \"{}\"", crate::lua_escape(&out_dir.to_string_lossy()));
    let _ = write!(
        lua,
        r#"emu.addEventCallback(function()
  local inp = {{}}
  if f >= 15 and f <= 20 then inp.start = true end
  {move_input}
  emu.setInput(inp, 0)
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
    lua
}

fn gif_err(e: gif::EncodingError) -> String {
    e.to_string()
}

pub fn encode_gif_to(frame_paths: &[PathBuf], writer: &mut dyn std::io::Write) -> Result<(), String> {
    let (w, h, _) = load_png_rgba(&frame_paths[0])?;
    let mut encoder = Encoder::new(writer, w as u16, h as u16, &[]).map_err(gif_err)?;
    encoder.set_repeat(Repeat::Infinite).map_err(gif_err)?;
    for fp in frame_paths {
        let (_, _, rgba) = load_png_rgba(fp)?;
        let mut flat: Vec<u8> = rgba.into_iter().flatten().collect();
        let mut frame = Frame::from_rgba_speed(w as u16, h as u16, &mut flat, 10);
        frame.delay = 7; // ~70ms per frame (~14 fps)
        encoder.write_frame(&frame).map_err(gif_err)?;
    }
    Ok(())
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
    capture_preview_with(rom_path, output_path, format, genre, frames, mesen.as_deref())
}

pub fn capture_preview_with(
    rom_path: &Path,
    output_path: &Path,
    format: PreviewFormat,
    genre: &str,
    frames: usize,
    mesen: Option<&Path>,
) -> Result<PreviewOutput, String> {
    let mesen = mesen.ok_or_else(|| "Mesen 2 not found (set MESEN_BIN or install to ~/tools/mesen/Mesen)".to_string())?;
    let count = match format {
        PreviewFormat::Png => 1,
        PreviewFormat::Gif => frames.clamp(2, 60),
    };
    let abs_rom = fs::canonicalize(rom_path).map_err(crate::io_err)?;
    crate::ensure_parent(output_path)?;

    let tmpdir = crate::make_private_temp_dir("nes_forge_prev")?;
    let lua_path = tmpdir.join("preview.lua");
    let xdg_dir = tmpdir.join("xdg");
    fs::write(&lua_path, build_preview_lua(&tmpdir, genre, count)).map_err(crate::io_err)?;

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
        }
        let bytes = fs::metadata(output_path).map_err(crate::io_err)?.len() as usize;
        Ok(PreviewOutput { path: output_path.to_path_buf(), format, frames: frame_paths.len(), bytes })
    })();

    let _ = fs::remove_dir_all(&tmpdir);
    res
}

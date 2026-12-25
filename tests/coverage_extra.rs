use nes_forge::{build, cli, hardware, level, mcp, png_import, preview, spec, validate};
use serde_json::json;
use std::ffi::OsString;
use std::fs;
use std::io::{self, BufRead, Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

static EX_ID: AtomicU64 = AtomicU64::new(0);

fn tmp_dir(tag: &str) -> PathBuf {
    let id = EX_ID.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("nes_forge_ex_{tag}_{}_{id}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn os(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

struct FailingWrite;
impl Write for FailingWrite {
    fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("disk full"))
    }
    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::other("flush failed"))
    }
}

struct FailingBufRead;
impl Read for FailingBufRead {
    fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::other("read failed"))
    }
}
impl BufRead for FailingBufRead {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        Err(io::Error::other("read failed"))
    }
    fn consume(&mut self, _amt: usize) {}
}

#[test]
fn build_bank_math_and_tool_errors() {
    assert_eq!(build::choose_prg_banks(1), 4);
    assert_eq!(build::choose_prg_banks(6), 4);
    assert_eq!(build::choose_prg_banks(30), 4);
    assert_eq!(build::choose_prg_banks(31), 8);
    assert_eq!(build::choose_prg_banks(79), 16);
    assert_eq!(build::choose_prg_banks(1000), 32);
    assert_eq!(build::level_banks(8), vec![0, 0, 0, 0, 0, 0, 1, 1]);

    // 7-level UNROM 512 build exercises BANK1 generation and linking.
    let sp = spec::plan("platformer with a cat 7 levels", Some(1));
    let out = build::build_rom(&sp, None, None).unwrap();
    assert_eq!(out.levels, 7);
    assert_eq!(out.mapper, "unrom512");

    // Nonexistent ca65 and failing ca65 / ld65.
    let sp_small = spec::plan("simple platformer with a cat", Some(1));
    assert!(build::build_rom_with_tools(&sp_small, None, None, None, "/nonexistent/ca65", "ld65").is_err());
    assert!(build::build_rom_with_tools(&sp_small, None, None, None, "/bin/false", "ld65").is_err());
    assert!(build::build_rom_with_tools(&sp_small, None, None, None, "ca65", "/bin/false").is_err());
}

#[test]
fn spec_all_number_words_and_level_no_enemies() {
    let cases = [
        ("one level", 1),
        ("single level", 1),
        ("a level", 1),
        ("two levels", 2),
        ("three levels", 3),
        ("four levels", 4),
        ("five levels", 5),
        ("six levels", 6),
        ("seven levels", 7),
        ("eight levels", 8),
        ("nine levels", 9),
        ("ten levels", 10),
    ];
    for (phrase, expected) in cases {
        let s = spec::plan(&format!("platformer {phrase}"), Some(1));
        assert_eq!(s.levels, expected, "{phrase}");
    }
    let non_num = spec::plan("cool level", Some(1));
    assert_eq!(non_num.levels, 2);

    // Exercise shmup generator with enemies = false.
    let sh = level::Level::generate_for_genre("shmup", 1, 0, 2, false);
    assert!(sh.ents.is_empty());
    assert_eq!(sh.cols(), 32);
}

#[test]
fn validate_helpers_and_edge_cases() {
    let dir = tmp_dir("val");
    let fake_mesen = dir.join("tools/mesen/Mesen");
    fs::create_dir_all(fake_mesen.parent().unwrap()).unwrap();
    fs::write(&fake_mesen, "#!/bin/sh\n").unwrap();

    // MESEN_BIN hit, PATH hit, HOME hit, miss -> None.
    assert_eq!(validate::find_mesen_with(Some(fake_mesen.to_str().unwrap()), None, None), Some(fake_mesen.clone()));
    let path_env = OsString::from(fake_mesen.parent().unwrap());
    assert_eq!(validate::find_mesen_with(None, None, Some(&path_env)), Some(fake_mesen.clone()));
    assert_eq!(validate::find_mesen_with(Some("/no/such/mesen"), Some(dir.to_str().unwrap()), None), Some(fake_mesen.clone()));
    assert_eq!(validate::find_mesen_with(None, Some("/no/such/home"), Some(Path::new("/no/such/dir").as_os_str())), None);
    assert_eq!(validate::find_mesen_with(None, None, None), None);

    // Creates isolated XDG_CONFIG_HOME/Mesen2/settings.json cleanly, and handles ld_preload_set=true.
    let xdg_dir = dir.join("xdg");
    let _cmd = validate::mesen_command_with_config(&fake_mesen, Path::new("a.nes"), Path::new("a.lua"), &xdg_dir, false);
    assert!(xdg_dir.join("Mesen2/settings.json").is_file());
    let _cmd2 = validate::mesen_command_with_config(&fake_mesen, Path::new("a.nes"), Path::new("a.lua"), &xdg_dir, true);

    // Shared helpers in lib.rs: lua_escape, dbg_path_for, read_text_bounded.
    assert_eq!(nes_forge::lua_escape("a\\b\"c\nd\re\0f"), "a\\\\b\\\"c\\nd\\re\\000f");
    assert_eq!(nes_forge::dbg_path_for(Path::new("foo/game.nes")), Some(PathBuf::from("foo/game.dbg")));
    assert_eq!(nes_forge::dbg_path_for(Path::new("foo/.nes")), Some(PathBuf::from("foo/.nes.dbg")));
    assert_eq!(nes_forge::dbg_path_for(Path::new("/")), None);
    let small_txt = dir.join("small.txt");
    fs::write(&small_txt, "hello").unwrap();
    assert_eq!(nes_forge::read_text_bounded(&small_txt, 5).unwrap(), "hello");
    assert!(nes_forge::read_text_bounded(&small_txt, 4).is_err());
    assert!(nes_forge::read_text_bounded(&dir.join("missing.txt"), 10).is_err());

    // parse_dbg_symbols missing val=0x, validate_static without PALETTES, unknown metric key, failed markdown without screenshot.
    assert!(validate::parse_dbg_symbols("sym\tname=\"ONLY_NAME\"\n").is_empty());
    let sp = spec::plan("simple platformer with a cat", Some(1));
    let out = build::build_rom(&sp, None, None).unwrap();
    let _ = validate::validate_static(&out.rom, Some("sym\tname=\"OTHER\",val=0x8000\n"), None, None);
    assert!(validate::extract_rom_palettes(&out.rom, "sym\tname=\"PALETTES\",val=0x1000\n").is_none());
    let _ = validate::parse_metrics("unknown_key=123\n");
    let fail_rep = validate::ValidationReport { passed: false, checks: vec![], metrics: None, screenshot: None };
    assert!(validate::format_markdown(&fail_rep).contains("FAIL"));

    // Launching nonexistent Mesen binary errors cleanly.
    let rom_path = dir.join("cat.nes");
    fs::write(&rom_path, &out.rom).unwrap();
    assert!(validate::validate_rom_with_mesen(
        &rom_path,
        Some(&out.dbg),
        Some(&sp),
        Some(out.bg_tiles),
        "platformer",
        Some(Path::new("rel_val_shot.png")),
        Some(Path::new("/nonexistent/mesen")),
    )
    .is_err());
    let _ = fs::remove_file("rel_val_shot.png");

    // Truncated PNG (valid signature + IHDR, corrupt IDAT) triggers next_frame error.
    let valid_png = fs::read("examples/cat_sprite.png").unwrap();
    let trunc_path = dir.join("trunc.png");
    fs::write(&trunc_path, &valid_png[..valid_png.len() - 20]).unwrap();
    assert!(png_import::load_png_rgba(&trunc_path).is_err());

    // Preview edge cases: no extension, shmup, missing Mesen, nonexistent Mesen, failing GIF writer.
    let shmup_sp = spec::plan("space shmup shooter with a ship", Some(1));
    let shmup_out = build::build_rom(&shmup_sp, None, None).unwrap();
    let shmup_rom = dir.join("shmup.nes");
    fs::write(&shmup_rom, &shmup_out.rom).unwrap();
    assert_eq!(preview::PreviewFormat::from_arg(None, Path::new("noext")).unwrap(), preview::PreviewFormat::Png);
    let sprev = preview::capture_preview(&shmup_rom, &dir.join("sh.png"), preview::PreviewFormat::Png, "shmup", 1, None).unwrap();
    assert!(sprev.bytes > 100);
    assert!(preview::capture_preview_with(&shmup_rom, &dir.join("x.png"), preview::PreviewFormat::Png, "shmup", 1, None).is_err());
    assert!(preview::capture_preview(&shmup_rom, &dir.join("x.png"), preview::PreviewFormat::Png, "shmup", 1, Some(Path::new("/nonexistent/mesen"))).is_err());
    assert!(preview::encode_gif_to(&[PathBuf::from("examples/cat_sprite.png")], &mut FailingWrite).is_err());

    // Hardware missing ROM error.
    assert!(hardware::flash_plan(Path::new("/nonexistent.nes"), hardware::FlashTarget::EverDrive, None).is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn mcp_extra_branches_and_binary_stdio() {
    let dir = tmp_dir("mcp");
    let sp = spec::plan("simple platformer with a cat", Some(1));
    let rom_path = dir.join("m.nes");
    let dbg_path = dir.join("m.dbg");
    let shot_path = dir.join("m.png");
    let gif_path = dir.join("m.gif");

    let r = mcp::handle_line_in_root(
        &json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": {
                "name": "nes_forge_build",
                "arguments": { "spec": sp, "output": "m.nes" }
            }
        })
        .to_string(),
        &dir,
    )
    .unwrap();
    assert!(r.contains("\"isError\":false"));
    assert!(rom_path.is_file() && dbg_path.is_file());

    // Write failure (output points to an existing directory inside root).
    let is_dir = dir.join("is_dir");
    fs::create_dir_all(&is_dir).unwrap();
    let r_wr = mcp::handle_line_in_root(
        &json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": {
                "name": "nes_forge_build",
                "arguments": { "idea": "cat", "output": "is_dir" }
            }
        })
        .to_string(),
        &dir,
    )
    .unwrap();
    assert!(r_wr.contains("\"isError\":true"));

    // Build validation failure (invalid genre in spec).
    let mut bad_sp = sp.clone();
    bad_sp.genre = "chess".into();
    let r_b = mcp::handle_line_in_root(
        &json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "nes_forge_build",
                "arguments": { "spec": bad_sp, "output": "m.nes" }
            }
        })
        .to_string(),
        &dir,
    )
    .unwrap();
    assert!(r_b.contains("\"isError\":true"));

    // Validate with explicit dbg, genre, screenshot + missing ROM error.
    let r_v = mcp::handle_line_in_root(
        &json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": {
                "name": "nes_forge_validate",
                "arguments": { "rom": "m.nes", "dbg": "m.dbg", "genre": "platformer", "screenshot": "m.png" }
            }
        })
        .to_string(),
        &dir,
    )
    .unwrap();
    assert!(r_v.contains("\"isError\":false") && shot_path.is_file());
    let r_ve = mcp::handle_line_in_root(
        &json!({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "tools/call",
            "params": {
                "name": "nes_forge_validate",
                "arguments": { "rom": "missing.nes" }
            }
        })
        .to_string(),
        &dir,
    )
    .unwrap();
    assert!(r_ve.contains("\"isError\":true"));

    // Preview GIF with explicit genre and frames + missing ROM error.
    let r_pg = mcp::handle_line_in_root(
        &json!({
            "jsonrpc": "2.0",
            "id": 6,
            "method": "tools/call",
            "params": {
                "name": "nes_forge_preview",
                "arguments": { "rom": "m.nes", "output": "m.gif", "format": "gif", "genre": "platformer", "frames": 3 }
            }
        })
        .to_string(),
        &dir,
    )
    .unwrap();
    assert!(r_pg.contains("image/gif") && gif_path.is_file());
    let r_pe = mcp::handle_line_in_root(
        &json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "tools/call",
            "params": {
                "name": "nes_forge_preview",
                "arguments": { "rom": "missing.nes", "output": "x.png" }
            }
        })
        .to_string(),
        &dir,
    )
    .unwrap();
    assert!(r_pe.contains("\"isError\":true"));

    // Sandbox traversal & symlink rejection across all path arguments.
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("/tmp/does_not_exist_target", dir.join("dangling")).unwrap();
        std::os::unix::fs::symlink("/etc/hosts", dir.join("link_hosts")).unwrap();
        assert!(mcp::resolve_in_root(&dir, "dangling/out.nes", false).is_err());
        assert!(mcp::resolve_in_root(&dir, "link_hosts", false).is_err());
    }
    assert!(mcp::resolve_in_root(&dir, "", false).is_err());
    assert!(mcp::resolve_in_root(&dir, "a\0b", false).is_err());
    assert!(mcp::resolve_in_root(&dir, "/etc/passwd", true).is_err());
    assert!(mcp::resolve_in_root(&dir, "/nonexistent_escape/out.nes", false).is_err());
    assert!(mcp::resolve_in_root(&dir, "nonexistent/..", false).is_err());
    assert!(mcp::resolve_in_root(&dir, "../escape.nes", false).is_err());
    assert!(mcp::resolve_in_root(&dir, &rom_path.to_string_lossy(), true).is_ok());

    for (tool, args) in [
        ("nes_forge_build", json!({"idea": "cat", "output": "../out.nes"})),
        ("nes_forge_validate", json!({"rom": "m.nes", "dbg": "../bad.dbg"})),
        ("nes_forge_validate", json!({"rom": "m.nes", "screenshot": "../bad.png"})),
        ("nes_forge_validate", json!({"rom": "is_dir", "genre": "platformer"})),
        ("nes_forge_preview", json!({"rom": "m.nes", "output": "../bad.png"})),
        ("nes_forge_preview", json!({"rom": "is_dir", "output": "dir_prev.png", "genre": "platformer"})),
    ] {
        let resp = mcp::handle_line_in_root(
            &json!({"jsonrpc":"2.0","id":99,"method":"tools/call","params":{"name":tool,"arguments":args}}).to_string(),
            &dir,
        )
        .unwrap();
        assert!(resp.contains("\"isError\":true"), "{tool} {args}");
    }

    // Build with a symlinked sibling .dbg skips writing through the symlink.
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("/tmp/no_dbg_write", dir.join("sym.dbg")).unwrap();
        let resp = mcp::handle_line_in_root(
            &json!({"jsonrpc":"2.0","id":100,"method":"tools/call","params":{"name":"nes_forge_build","arguments":{"idea":"cat","output":"sym.nes"}}}).to_string(),
            &dir,
        )
        .unwrap();
        assert!(resp.contains("\"isError\":false"));
    }

    // tools/call without arguments field + CWD wrappers.
    let r_noargs = mcp::handle_line(
        &json!({"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"nes_forge_plan"}}).to_string(),
    )
    .unwrap();
    assert!(r_noargs.contains("\"isError\":true"));

    // serve with empty line + notification + CRLF + EOF without newline + failing reader/writer.
    let mut ok_out = Vec::new();
    let mut ok_in = Cursor::new("\r\n{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}");
    mcp::serve(&mut ok_in, &mut ok_out).unwrap();
    assert!(String::from_utf8_lossy(&ok_out).contains("\"result\":{}"));
    assert!(mcp::serve(&mut FailingBufRead, &mut ok_out).is_err());
    let mut ping_in = Cursor::new("{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n");
    assert!(mcp::serve(&mut ping_in, &mut FailingWrite).is_err());

    // Bounded line-length & UTF-8 checks.
    assert!(mcp::serve_in_root_with_limit(&mut Cursor::new("1234567890\n"), &mut ok_out, &dir, 5).is_err());
    assert!(mcp::serve_in_root_with_limit(&mut Cursor::new("1234567890"), &mut ok_out, &dir, 5).is_err());
    assert!(mcp::serve_in_root_with_limit(&mut Cursor::new(b"\xFF\xFE\n".as_slice()), &mut ok_out, &dir, 64).is_err());
    assert!(mcp::serve_in_root_with_limit(&mut Cursor::new(b"\xFF\xFE".as_slice()), &mut ok_out, &dir, 64).is_err());

    // Spawn real `nes-forge mcp --root <dir>` and `nes-forge mcp` binaries and verify full MCP lifecycle.
    let bin = env!("CARGO_BIN_EXE_nes-forge");
    let session = concat!(
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"server/discover\",\"params\":{\"_meta\":{\"io.modelcontextprotocol/protocolVersion\":\"2026-07-28\"}}}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-11-25\"}}\n",
        "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/list\"}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"tools/call\",\"params\":{\"name\":\"nes_forge_plan\",\"arguments\":{\"idea\":\"cat\"}}}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":5,\"method\":\"tools/call\",\"params\":{\"name\":\"nes_forge_validate\",\"arguments\":{}}}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":6,\"method\":\"ping\"}\n"
    );
    for args in [vec!["mcp", "--root", dir.to_str().unwrap()], vec!["mcp"]] {
        let mut child = Command::new(bin)
            .args(&args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.as_mut().unwrap().write_all(session.as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success());
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(stdout.contains("\"supportedVersions\""));
        assert!(stdout.contains("\"protocolVersion\":\"2025-11-25\""));
        assert!(stdout.contains("\"nes_forge_build\""));
        assert!(stdout.contains("\"isError\":false"));
        assert!(stdout.contains("\"isError\":true"));
        assert!(stdout.contains("\"result\":{}"));
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn cli_remaining_branches_and_exit_failure() {
    let dir = tmp_dir("cli");
    let m30_rom = dir.join("m30.nes");
    let m30_dbg = dir.join("m30.dbg");
    let td_rom = dir.join("td.nes");
    let bad_spec = dir.join("bad_spec.json");
    let good_spec = dir.join("good_spec.json");
    fs::write(&bad_spec, "{bad").unwrap();
    fs::write(&good_spec, serde_json::to_string(&spec::GameSpec::default()).unwrap()).unwrap();

    // Parse error, missing read, unwritable parent, write-to-dir, bad spec JSON.
    assert!(cli::run_args(&os(&["nes-forge", "--bad-flag"])).is_err());
    assert!(cli::run_args(&os(&["nes-forge", "validate", "x.nes", "--dbg", dir.join("missing.dbg").to_str().unwrap()])).is_err());
    assert!(cli::run_args(&os(&["nes-forge", "plan", "--idea", "cat", "-o", "/dev/null/sub/x.json"])).is_err());
    assert!(cli::run_args(&os(&["nes-forge", "plan", "--idea", "cat", "-o", dir.to_str().unwrap()])).is_err());
    assert!(cli::run_args(&os(&["nes-forge", "build", "--spec", bad_spec.to_str().unwrap()])).is_err());

    // Single-segment filename (ensure_parent empty parent branch), immediately cleaned up.
    let rel = format!("nes_forge_rel_{}.json", std::process::id());
    assert!(cli::run_args(&os(&["nes-forge", "plan", "--idea", "cat", "-o", &rel])).unwrap());
    let _ = fs::remove_file(&rel);

    // Build via --spec without --seed and with --validate without --report.
    let sp_rom = dir.join("sp.nes");
    assert!(cli::run_args(&os(&[
        "nes-forge", "build", "--spec", good_spec.to_str().unwrap(),
        "-o", sp_rom.to_str().unwrap(), "--validate",
    ]))
    .unwrap());
    assert!(dir.join("sp.dbg").is_file());

    // Build via --idea with notes (6 levels -> unrom512), auto-emitting m30.dbg, plus top-down genre override.
    assert!(cli::run_args(&os(&[
        "nes-forge", "build", "--idea", "platformer with a cat 6 levels", "-o", m30_rom.to_str().unwrap(),
    ]))
    .unwrap());
    assert!(m30_dbg.is_file());

    assert!(cli::run_args(&os(&[
        "nes-forge", "build", "--idea", "cat", "--genre", "top-down", "-o", td_rom.to_str().unwrap(), "--validate",
    ]))
    .unwrap());
    let sh_rom = dir.join("sh.nes");
    assert!(cli::run_args(&os(&[
        "nes-forge", "build", "--idea", "space shmup shooter with a ship", "-o", sh_rom.to_str().unwrap(), "--validate",
    ]))
    .unwrap());

    // Flash with --dbg and PowerPak + Mapper 30 returns Ok(false) -> ExitCode::FAILURE in main.rs.
    assert!(!cli::run_args(&os(&[
        "nes-forge", "flash", m30_rom.to_str().unwrap(), "--dbg", m30_dbg.to_str().unwrap(), "--target", "powerpak",
    ]))
    .unwrap());
    // Flash without .dbg warns honestly.
    let nodbg_rom = dir.join("nodbg.nes");
    fs::copy(&m30_rom, &nodbg_rom).unwrap();
    assert!(!cli::run_args(&os(&[
        "nes-forge", "flash", nodbg_rom.to_str().unwrap(), "--target", "powerpak",
    ]))
    .unwrap());

    let bin = env!("CARGO_BIN_EXE_nes-forge");
    let st = Command::new(bin)
        .args(["flash", m30_rom.to_str().unwrap(), "--target", "powerpak"])
        .status()
        .unwrap();
    assert!(!st.success());

    let _ = level::Level::parse_many("..P..X..\n########\n---\n\n---\n..P..X..\n########\n", "platformer").unwrap();
    let _ = hardware::FlashTarget::parse("inlretro").unwrap();

    let _ = fs::remove_dir_all(&dir);
}

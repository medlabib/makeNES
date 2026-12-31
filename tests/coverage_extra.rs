use makenes::{build, chr, cli, hardware, level, mcp, music, png_import, preview, spec, story, validate};
use serde_json::json;
use std::ffi::OsString;
use std::fs;
use std::io::{self, BufRead, Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

#[path = "support/contracts.rs"]
mod contracts;
#[path = "support/runtime.rs"]
mod runtime;
#[path = "support/creative.rs"]
mod creative;

static EX_ID: AtomicU64 = AtomicU64::new(0);

fn tmp_dir(tag: &str) -> PathBuf {
    let id = EX_ID.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("makenes_ex_{tag}_{}_{id}", std::process::id()));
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
    assert_eq!(makenes::lua_escape("a\\b\"c\nd\re\0f"), "a\\\\b\\\"c\\nd\\re\\000f");
    assert_eq!(makenes::dbg_path_for(Path::new("foo/game.nes")), Some(PathBuf::from("foo/game.dbg")));
    assert_eq!(makenes::dbg_path_for(Path::new("foo/.nes")), Some(PathBuf::from("foo/.nes.dbg")));
    assert_eq!(makenes::dbg_path_for(Path::new("/")), None);
    let small_txt = dir.join("small.txt");
    fs::write(&small_txt, "hello").unwrap();
    assert_eq!(makenes::read_text_bounded(&small_txt, 5).unwrap(), "hello");
    assert!(makenes::read_text_bounded(&small_txt, 4).is_err());
    assert!(makenes::read_text_bounded(&dir.join("missing.txt"), 10).is_err());

    // parse_dbg_symbols missing val=0x, validate_static without PALETTES, unknown metric key, failed markdown without screenshot.
    assert!(validate::parse_dbg_symbols("sym\tname=\"ONLY_NAME\"\n").is_empty());
    let sp = spec::plan("simple platformer with a cat", Some(1));
    let out = build::build_rom(&sp, None, None).unwrap();
    let _ = validate::validate_static(&out.rom, Some("sym\tname=\"OTHER\",val=0x8000\n"), None, None);
    assert!(validate::extract_rom_palettes(&out.rom, "sym\tname=\"PALETTES\",val=0x1000\n").is_none());
    let _ = validate::parse_metrics("unknown_key=123\n");
    let fail_rep = validate::ValidationReport { passed: false, checks: vec![], metrics: None, screenshot: None, commit: None };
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

    // Static-only validation remains available, but strict mode cannot pass without Mesen.
    let mut static_only = validate::validate_rom_with_mesen(
        &rom_path, Some(&out.dbg), Some(&sp), Some(out.bg_tiles), "platformer", None, None,
    ).unwrap();
    assert!(static_only.passed);
    validate::enforce_strict_validation(&mut static_only);
    assert!(!static_only.passed);
    assert!(static_only.checks.iter().any(|c| c.name == "emulator" && c.status == "fail"));
    assert!(static_only.checks.iter().any(|c| c.name == "runtime_coverage" && c.status == "fail"));

    // Validate the user-requested OAM budget against the actual peak visible sprites.
    let mut constrained = sp.clone();
    constrained.sprite_budget = 1;
    let report = validate::validate_rom(&rom_path, Some(&out.dbg), Some(&constrained), Some(out.bg_tiles), None).unwrap();
    assert!(!report.passed);
    assert!(report.checks.iter().any(|c| c.name == "emu_oam_budget" && c.status == "fail"));
    let metrics = report.metrics.unwrap();
    assert!(metrics.max_visible_sprites.unwrap() > 1);
    assert!((1..=29_780).contains(&metrics.max_logic_cycles.unwrap()));
    // At minimum the rendered NMI incurs a full 256-byte OAM DMA.
    assert!((513..=2_273).contains(&metrics.max_nmi_cycles.unwrap()));
    assert!(metrics.rendered_nmi_samples > 0);
    assert!(metrics.min_vblank_slack_dots.unwrap() >= 0);
    let old_symbols = out.dbg.replace("nmi_return", "legacy_return");
    let mut legacy = validate::validate_rom(&rom_path, Some(&old_symbols), Some(&sp), Some(out.bg_tiles), None).unwrap();
    assert!(legacy.passed);
    assert!(legacy.checks.iter().any(|c| c.name == "emu_nmi_cycles" && c.status == "warn"));
    validate::enforce_strict_validation(&mut legacy);
    assert!(!legacy.passed);
    for bad in [0, 65] {
        constrained.sprite_budget = bad;
        assert!(constrained.validate().is_err());
    }
    constrained.sprite_budget = 64;
    for bad in [0, 257] {
        constrained.tile_budget = bad;
        assert!(constrained.validate().is_err());
    }

    // Grounded jumping still works with either of the optional assistance windows disabled.
    for (coyote, buffer) in [(0, 6), (6, 0), (0, 0)] {
        let mut tuned = sp.clone();
        tuned.rules = Some(makenes::rules::GameRules {
            coyote_frames: Some(coyote), jump_buffer_frames: Some(buffer), ..Default::default()
        });
        let tuned_rom = build::build_rom(&tuned, None, None).unwrap();
        fs::write(&rom_path, &tuned_rom.rom).unwrap();
        let report = validate::validate_rom(&rom_path, Some(&tuned_rom.dbg), Some(&tuned), Some(tuned_rom.bg_tiles), None).unwrap();
        assert!(report.checks.iter().any(|c| c.name == "emu_jump" && c.status == "pass"), "coyote={coyote}, buffer={buffer}: {report:?}");
    }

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
                "name": "makenes_build",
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
                "name": "makenes_build",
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
                "name": "makenes_build",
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
                "name": "makenes_validate",
                "arguments": { "rom": "m.nes", "dbg": "m.dbg", "genre": "platformer", "screenshot": "m.png", "strict": true }
            }
        })
        .to_string(),
        &dir,
    )
    .unwrap();
    assert!(r_v.contains("\"isError\":false") && shot_path.is_file());
    let parsed: serde_json::Value = serde_json::from_str(&r_v).unwrap();
    let report: serde_json::Value = serde_json::from_str(parsed["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(report["passed"], true, "{report}");
    let r_ve = mcp::handle_line_in_root(
        &json!({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "tools/call",
            "params": {
                "name": "makenes_validate",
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
                "name": "makenes_preview",
                "arguments": { "rom": "m.nes", "output": "m.gif", "format": "gif", "genre": "platformer", "frames": 3 }
            }
        })
        .to_string(),
        &dir,
    )
    .unwrap();
    assert!(r_pg.contains("image/gif") && gif_path.is_file());
    let r_po = mcp::handle_line_in_root(
        &json!({"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"makenes_preview",
            "arguments":{"rom":"m.nes","output":"m2.gif","format":"gif","genre":"platformer","frames":3,"inline_image":false}}})
        .to_string(),
        &dir,
    )
    .unwrap();
    assert!(r_po.contains("image_omitted") && !r_po.contains("image/gif"), "{r_po}");
    let r_pe = mcp::handle_line_in_root(
        &json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "tools/call",
            "params": {
                "name": "makenes_preview",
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
        ("makenes_build", json!({"idea": "cat", "output": "../out.nes"})),
        ("makenes_validate", json!({"rom": "m.nes", "dbg": "../bad.dbg"})),
        ("makenes_validate", json!({"rom": "m.nes", "screenshot": "../bad.png"})),
        ("makenes_validate", json!({"rom": "is_dir", "genre": "platformer"})),
        ("makenes_preview", json!({"rom": "m.nes", "output": "../bad.png"})),
        ("makenes_preview", json!({"rom": "is_dir", "output": "dir_prev.png", "genre": "platformer"})),
    ] {
        let resp = mcp::handle_line_in_root(
            &json!({"jsonrpc":"2.0","id":99,"method":"tools/call","params":{"name":tool,"arguments":args}}).to_string(),
            &dir,
        )
        .unwrap();
        assert!(resp.contains("\"isError\":true"), "{tool} {args}");
    }

    // Build with a symlinked sibling .dbg fails rather than returning an incomplete build.
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("/tmp/no_dbg_write", dir.join("sym.dbg")).unwrap();
        let resp = mcp::handle_line_in_root(
            &json!({"jsonrpc":"2.0","id":100,"method":"tools/call","params":{"name":"makenes_build","arguments":{"idea":"cat","output":"sym.nes"}}}).to_string(),
            &dir,
        )
        .unwrap();
        assert!(resp.contains("\"isError\":true"));
        assert!(!dir.join("sym.nes").exists());
    }

    // tools/call without arguments field + CWD wrappers.
    let r_noargs = mcp::handle_line(
        &json!({"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"makenes_plan"}}).to_string(),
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

    // Spawn real `makenes mcp --root <dir>` and `makenes mcp` binaries and verify full MCP lifecycle.
    let bin = env!("CARGO_BIN_EXE_makenes");
    let session = concat!(
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"server/discover\",\"params\":{\"_meta\":{\"io.modelcontextprotocol/protocolVersion\":\"2026-07-28\"}}}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-11-25\"}}\n",
        "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/list\"}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"tools/call\",\"params\":{\"name\":\"makenes_plan\",\"arguments\":{\"idea\":\"cat\"}}}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":5,\"method\":\"tools/call\",\"params\":{\"name\":\"makenes_validate\",\"arguments\":{}}}\n",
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
        assert!(stdout.contains("\"makenes_build\""));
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
    assert!(cli::run_args(&os(&["makenes", "--bad-flag"])).is_err());
    assert!(cli::run_args(&os(&["makenes", "validate", "x.nes", "--dbg", dir.join("missing.dbg").to_str().unwrap()])).is_err());
    assert!(cli::run_args(&os(&["makenes", "plan", "--idea", "cat", "-o", "/dev/null/sub/x.json"])).is_err());
    assert!(cli::run_args(&os(&["makenes", "plan", "--idea", "cat", "-o", dir.to_str().unwrap()])).is_err());
    assert!(cli::run_args(&os(&["makenes", "build", "--spec", bad_spec.to_str().unwrap()])).is_err());

    // Single-segment filename (ensure_parent empty parent branch), immediately cleaned up.
    let rel = format!("makenes_rel_{}.json", std::process::id());
    assert!(cli::run_args(&os(&["makenes", "plan", "--idea", "cat", "-o", &rel])).unwrap());
    let _ = fs::remove_file(&rel);

    // Build via --spec without --seed and with --validate without --report.
    let sp_rom = dir.join("sp.nes");
    assert!(cli::run_args(&os(&[
        "makenes", "build", "--spec", good_spec.to_str().unwrap(),
        "-o", sp_rom.to_str().unwrap(), "--strict",
    ]))
    .unwrap());
    assert!(dir.join("sp.dbg").is_file());
    assert!(cli::run_args(&os(&["makenes", "validate", sp_rom.to_str().unwrap(), "--strict"])).unwrap());

    // Build via --idea with notes (6 levels -> unrom512), auto-emitting m30.dbg, plus top-down genre override.
    assert!(cli::run_args(&os(&[
        "makenes", "build", "--idea", "platformer with a cat 6 levels", "-o", m30_rom.to_str().unwrap(),
    ]))
    .unwrap());
    assert!(m30_dbg.is_file());

    assert!(cli::run_args(&os(&[
        "makenes", "build", "--idea", "cat", "--genre", "top-down", "-o", td_rom.to_str().unwrap(), "--validate",
    ]))
    .unwrap());
    let sh_rom = dir.join("sh.nes");
    assert!(cli::run_args(&os(&[
        "makenes", "build", "--idea", "space shmup shooter with a ship", "-o", sh_rom.to_str().unwrap(), "--validate",
    ]))
    .unwrap());

    // Flash with --dbg and PowerPak + Mapper 30 returns Ok(false) -> ExitCode::FAILURE in main.rs.
    assert!(!cli::run_args(&os(&[
        "makenes", "flash", m30_rom.to_str().unwrap(), "--dbg", m30_dbg.to_str().unwrap(), "--target", "powerpak",
    ]))
    .unwrap());
    // Flash without .dbg warns honestly.
    let nodbg_rom = dir.join("nodbg.nes");
    fs::copy(&m30_rom, &nodbg_rom).unwrap();
    assert!(!cli::run_args(&os(&[
        "makenes", "flash", nodbg_rom.to_str().unwrap(), "--target", "powerpak",
    ]))
    .unwrap());

    let bin = env!("CARGO_BIN_EXE_makenes");
    let st = Command::new(bin)
        .args(["flash", m30_rom.to_str().unwrap(), "--target", "powerpak"])
        .status()
        .unwrap();
    assert!(!st.success());

    let _ = level::Level::parse_many("..P..X..\n########\n---\n\n---\n..P..X..\n########\n", "platformer").unwrap();
    let _ = hardware::FlashTarget::parse("inlretro").unwrap();

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn phase6_music_story_rooms_replay_and_cli_mcp_coverage() {
    let dir = tmp_dir("phase6");

    // 1. src/music.rs: sharp/flat aliases, invalid tokens, 32-step auto-tiling, bad lengths/tempo/jingles.
    for (tok, expect) in [
        ("D#3", 3u8),
        ("G#3", 7),
        ("A#3", 9),
        ("D#4", 13),
        ("Gb4", 16),
        ("G#4", 18),
        ("A#4", 20),
        ("D#5", 24),
        ("-", 0),
    ] {
        assert_eq!(music::parse_note(tok).unwrap(), expect, "note {tok}");
    }
    assert!(music::parse_note("Z9").is_err());
    assert!(music::parse_drum("X").is_err());

    let short_song = music::SongSpec {
        tempo: 8,
        lead: vec!["C4".into(); 31],
        harm: vec!["-".into(); 32],
        bass: vec!["C3".into(); 32],
        drum: vec!["K".into(); 32],
    };
    assert!(music::compile_song(&short_song, "short").is_err());
    let bad_tempo = music::SongSpec { tempo: 2, lead: vec!["-".into(); 32], ..short_song.clone() };
    assert!(music::compile_song(&bad_tempo, "tempo").is_err());
    let ok_32 = music::SongSpec { tempo: 8, lead: vec!["C4".into(); 32], ..short_song };
    let compiled_32 = music::compile_song(&ok_32, "ok32").unwrap();
    assert_eq!(compiled_32.lead[0], compiled_32.lead[32]);

    let bad_jingle = music::MusicSpec {
        main: ok_32.clone(),
        alt: None,
        boss: None,
        win_jingle: Some(vec![]),
        die_jingle: None,
    };
    assert!(music::compile_music(&bad_jingle, "platformer").is_err());
    let default_jingles = music::MusicSpec {
        main: ok_32.clone(),
        alt: None,
        boss: None,
        win_jingle: None,
        die_jingle: None,
    };
    assert!(music::compile_music(&default_jingles, "platformer").is_ok());

    let good_music = music::MusicSpec {
        main: ok_32,
        alt: None,
        boss: None,
        win_jingle: Some(vec!["C4".into(), "E4".into()]),
        die_jingle: Some(vec!["E4".into(), "C4".into()]),
    };

    // 2. src/spec.rs + src/build.rs custom music + src/png_import.rs boss.png + src/chr.rs boss_frames.
    let mut sp = spec::plan("cat platformer", Some(7));
    sp.mt_palettes = Some(vec![0; 9]);
    assert!(sp.validate().is_err());
    sp.mt_palettes = Some(vec![0; 13]);
    sp.music = Some(good_music.clone());
    sp.story_line = Some("SAVE THE STARS".into());
    sp.npc_text = Some("FIND THE KEY!".into());
    sp.ending_text = Some("PEACE RETURNS.".into());
    sp.room_cols = Some(2);
    assert!(sp.validate().is_ok());

    let mut bad_sp = sp.clone();
    bad_sp.room_cols = Some(0);
    assert!(bad_sp.validate().is_err());
    bad_sp.room_cols = Some(5);
    assert!(bad_sp.validate().is_err());
    bad_sp.room_cols = Some(2);
    bad_sp.npc_text = Some("".into());
    assert!(bad_sp.validate().is_err());
    bad_sp.npc_text = Some("A".repeat(29));
    assert!(bad_sp.validate().is_err());
    bad_sp.npc_text = Some("OK, REALLY?".into());
    assert!(bad_sp.validate().is_ok());
    bad_sp.npc_text = Some("BAD;SEMI".into());
    assert!(bad_sp.validate().is_err());

    let asset_dir = dir.join("assets");
    fs::create_dir_all(&asset_dir).unwrap();
    fs::copy("games/crypt_of_embers/assets/boss.png", asset_dir.join("boss.png")).unwrap();
    let ov = png_import::load_assets(&asset_dir, 0x0F).unwrap();
    assert!(ov.boss_frames.is_some());
    let built_chr = chr::build_chr(&sp, Some(&ov)).unwrap();
    assert!(built_chr.spr_tiles_used > 0);
    let built = build::build_rom_with_assets(&sp, None, Some(&ov), None).unwrap();
    assert!(built.rom.len() == 40976);

    // 3. src/level.rs: JSON kinds 2..=4, mt 10..=12, ASCII ?/U/C/J/G/M, 2D top-down BFS edges.
    let lj = level::LevelJson {
        width: 16,
        height: 1,
        grid: vec![vec![0, 10, 11, 12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]],
        entities: vec![
            level::EntityJson { col: 4, row: 0, kind: 2 },
            level::EntityJson { col: 5, row: 0, kind: 3 },
            level::EntityJson { col: 6, row: 0, kind: 4 },
        ],
        start: level::EntityJson { col: 0, row: 0, kind: 0 },
    };
    let parsed_j = level::Level::from_json(&lj).unwrap();
    assert_eq!(parsed_j.ents.len(), 3);

    let plat_ascii = "................\n..P.?UC.J.G.M.X.\n################\n";
    assert_eq!(level::Level::parse_for_genre(plat_ascii, "platformer").unwrap().ents.len(), 3);
    let td_ascii = "################\n#P..C..J..G...X#\n################\n";
    assert_eq!(level::Level::parse_for_genre(td_ascii, "top-down").unwrap().ents.len(), 2);

    // 2x2 top-down grid (64 cols) with open seam between col 31 & 32 AND open north/south doorways.
    let mut g2d = vec![[makenes::art::TD_WALL; level::ROWS]; 64];
    for col in &mut g2d {
        for cell in &mut col[1..14] {
            *cell = 0;
        }
    }
    // Open south of room 0 (col 7, row 14) -> north of room 2 (col 39, row 0),
    // and south of room 1 (col 23, row 14) -> north of room 3 (col 55, row 0).
    g2d[7][14] = 0;
    g2d[39][0] = 0;
    g2d[23][14] = 0;
    g2d[55][0] = 0;
    g2d[58][7] = makenes::art::TD_EXIT;
    let lv2d = level::Level { grid: g2d.clone(), ents: vec![], start: (3, 7) };
    assert!(level::lint_topdown_with_rooms(&lv2d, 0, Some(2)).is_empty());
    // Also traverse south-to-north (room 2 -> room 0) and cover room 1 -> room 3 transition.
    g2d[5][7] = makenes::art::TD_EXIT;
    let lv2d_north = level::Level { grid: g2d, ents: vec![], start: (39, 7) };
    assert!(level::lint_topdown_with_rooms(&lv2d_north, 0, Some(2)).is_empty());

    // 4. src/validate.rs: parse_replay errors + validate_replay_with_mesen branches.
    assert!(validate::parse_replay("{bad").is_err());
    assert!(validate::parse_replay(r#"{"frames":0}"#).is_err());
    assert!(validate::parse_replay(r#"{"frames":7200}"#).is_ok());
    assert!(validate::parse_replay(r#"{"frames":7201}"#).is_err());
    assert!(validate::parse_campaign_replay(r#"{"frames":10800}"#).is_ok());
    assert!(validate::parse_campaign_replay(r#"{"frames":10801}"#).is_err());
    assert!(validate::parse_replay(r#"{"frames":10,"inputs":[{"from":6,"to":5,"buttons":["a"]}]}"#).is_err());
    assert!(validate::parse_replay(r#"{"frames":10,"inputs":[{"from":0,"to":12,"buttons":["a"]}]}"#).is_err());
    assert!(validate::parse_replay(r#"{"frames":10,"inputs":[{"from":0,"to":5,"buttons":["turbo"]}]}"#).is_err());
    let valid_rep = validate::parse_replay(
        r#"{"frames":20,"inputs":[{"from":1,"to":5,"buttons":["START"]}],"expect":{"max_lag":0,"max_sprites":8,"min_apu_writes":1,"visual_change":true}}"#,
    )
    .unwrap();
    assert_eq!(valid_rep.inputs[0].buttons, vec!["start"]);
    let two_port = validate::parse_replay(r#"{"frames":20,"inputs_p2":[{"from":1,"to":5,"buttons":["RIGHT"]}]}"#).unwrap();
    assert_eq!(two_port.inputs_p2[0].buttons, vec!["right"]);
    assert!(validate::parse_replay(r#"{"frames":10,"inputs_p2":[{"from":1,"to":11,"buttons":["a"]}]}"#).is_err());
    assert!(validate::parse_replay(r#"{"frames":10,"inputs_p2":[{"from":1,"to":5,"buttons":["turbo"]}]}"#).is_err());

    let rom_path = dir.join("p6.nes");
    let dbg_path = dir.join("p6.dbg");
    fs::write(&rom_path, &built.rom).unwrap();
    fs::write(&dbg_path, &built.dbg).unwrap();

    // Mesen absent -> warn.
    let warn_chk = validate::validate_replay_with_mesen(&rom_path, Some(&built.dbg), &valid_rep, None).unwrap();
    assert_eq!(warn_chk.status, "warn");

    // Fake script exiting with no metrics -> fail.
    let fake_empty = dir.join("fake_empty.sh");
    fs::write(&fake_empty, "#!/bin/sh\nexit 1\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&fake_empty, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let empty_chk = validate::validate_replay_with_mesen(&rom_path, Some(&built.dbg), &valid_rep, Some(&fake_empty)).unwrap();
    assert_eq!(empty_chk.status, "fail");
    assert!(empty_chk.detail.contains("without replay metrics"));

    // Fake script writing failing metrics for every single ReplayExpect field + bad_pal + unknown key.
    let fake_fail = dir.join("fake_fail.sh");
    fs::write(
        &fake_fail,
        "#!/bin/sh\nMF=$(grep '^local metrics_file' \"$7\" | cut -d'\"' -f2)\nprintf 'max_spr=12\\nbad_pal=true\\napu_writes=2\\nsig_first=1\\nsig_last=1\\nscore=0\\nlevel=0\\nstate=9\\nlag=3\\nunknown=1\\nignored\\n' > \"$MF\"\nexit 0\n",
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&fake_fail, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let strict_rep = validate::ReplaySpec {
        frames: 20,
        inputs: vec![],
        inputs_p2: vec![],
        assertions: vec![],
        watch: vec![validate::ReplayWatch { frame: 10, symbol: "state".into() }],
        expect: validate::ReplayExpect {
            min_score: Some(10),
            level_at_least: Some(1),
            state_in: Some(vec![1]),
            max_lag: Some(0),
            max_sprites: Some(8),
            min_apu_writes: Some(10),
            visual_change: Some(true),
            min_unique_frames: None,
            min_distinct_colors: None,
            ..Default::default()
        },
    };
    let fail_chk = validate::validate_replay_with_mesen(&rom_path, Some(&built.dbg), &strict_rep, Some(&fake_fail)).unwrap();
    assert_eq!(fail_chk.status, "fail");
    assert!(fail_chk.detail.contains("missing sample for state"));
    for needle in ["illegal palette", "score=", "level=", "state=", "lag=", "max_spr=", "apu_writes=", "visual_change="] {
        assert!(fail_chk.detail.contains(needle), "missing {needle} in {}", fail_chk.detail);
    }

    // Real Mesen 2 pass with and without .dbg (including min_score=0 and level_at_least=0 pass arms).
    let pass_dbg = validate::validate_replay(&rom_path, Some(&built.dbg), &validate::parse_replay(r#"{"frames":60,"inputs":[{"from":15,"to":20,"buttons":["start"]}],"expect":{"min_score":0,"level_at_least":0,"max_lag":0,"max_sprites":8,"min_apu_writes":1,"visual_change":true,"state_in":[1]}}"#).unwrap()).unwrap();
    assert_eq!(pass_dbg.status, "pass", "{pass_dbg:?}");
    let pass_nodbg = validate::validate_replay(&rom_path, None, &validate::parse_replay(r#"{"frames":20}"#).unwrap()).unwrap();
    assert_eq!(pass_nodbg.status, "pass", "{pass_nodbg:?}");

    // 5. src/cli.rs: --music (ok + invalid JSON) and --replay (pass + fail) on Build & Validate.
    let music_path = dir.join("music.json");
    let bad_music_path = dir.join("bad_music.json");
    let pass_rp = dir.join("pass_replay.json");
    let fail_rp = dir.join("fail_replay.json");
    let cli_rom = dir.join("cli_p6.nes");
    fs::write(&music_path, serde_json::to_string(&good_music).unwrap()).unwrap();
    fs::write(&bad_music_path, "{not-json").unwrap();
    fs::write(&pass_rp, r#"{"frames":60,"inputs":[{"from":15,"to":20,"buttons":["start"]}],"expect":{"max_lag":0,"max_sprites":8,"min_apu_writes":1}}"#).unwrap();
    fs::write(&fail_rp, r#"{"frames":30,"expect":{"min_score":9999}}"#).unwrap();

    assert!(cli::run_args(&os(&[
        "makenes", "build", "--idea", "cat platformer", "--music", bad_music_path.to_str().unwrap(),
        "-o", cli_rom.to_str().unwrap(),
    ]))
    .is_err());
    assert!(cli::run_args(&os(&[
        "makenes", "build", "--idea", "cat platformer", "--music", music_path.to_str().unwrap(),
        "--replay", pass_rp.to_str().unwrap(), "--strict", "-o", cli_rom.to_str().unwrap(),
    ]))
    .unwrap());
    assert!(!cli::run_args(&os(&[
        "makenes", "build", "--idea", "cat platformer", "--music", music_path.to_str().unwrap(),
        "--replay", fail_rp.to_str().unwrap(), "-o", cli_rom.to_str().unwrap(),
    ]))
    .unwrap());
    assert!(cli::run_args(&os(&[
        "makenes", "validate", cli_rom.to_str().unwrap(), "--genre", "platformer",
        "--replay", pass_rp.to_str().unwrap(), "--strict",
    ]))
    .unwrap());
    assert!(!cli::run_args(&os(&[
        "makenes", "validate", cli_rom.to_str().unwrap(), "--genre", "platformer",
        "--replay", fail_rp.to_str().unwrap(),
    ]))
    .unwrap());

    // 6. src/mcp.rs: music (ok + invalid JSON + escape err) and replay (pass + fail + err).
    let r_bm_ok = mcp::handle_line_in_root(
        &json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"makenes_build","arguments":{"idea":"cat","music":"music.json","output":"mcp_m.nes"}}}).to_string(),
        &dir,
    )
    .unwrap();
    assert!(r_bm_ok.contains("\"isError\":false"), "{r_bm_ok}");
    let r_bm_bad = mcp::handle_line_in_root(
        &json!({"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"makenes_build","arguments":{"idea":"cat","music":"bad_music.json","output":"mcp_m3.nes"}}}).to_string(),
        &dir,
    )
    .unwrap();
    assert!(r_bm_bad.contains("\"isError\":true"), "{r_bm_bad}");
    let r_bm_err = mcp::handle_line_in_root(
        &json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"makenes_build","arguments":{"idea":"cat","music":"../nope.json","output":"mcp_m2.nes"}}}).to_string(),
        &dir,
    )
    .unwrap();
    assert!(r_bm_err.contains("\"isError\":true"), "{r_bm_err}");
    let r_vr_ok = mcp::handle_line_in_root(
        &json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"makenes_validate","arguments":{"rom":"mcp_m.nes","replay":"pass_replay.json","strict":true}}}).to_string(),
        &dir,
    )
    .unwrap();
    assert!(r_vr_ok.contains("\"isError\":false") && r_vr_ok.contains("emu_replay"), "{r_vr_ok}");
    let r_vr_fail = mcp::handle_line_in_root(
        &json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"makenes_validate","arguments":{"rom":"mcp_m.nes","replay":"fail_replay.json"}}}).to_string(),
        &dir,
    )
    .unwrap();
    assert!(r_vr_fail.contains("\\\"passed\\\":false") || r_vr_fail.contains("\"passed\":false"), "{r_vr_fail}");
    let r_vr_err = mcp::handle_line_in_root(
        &json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"makenes_validate","arguments":{"rom":"mcp_m.nes","replay":"../nope.json"}}}).to_string(),
        &dir,
    )
    .unwrap();
    assert!(r_vr_err.contains("\"isError\":true"), "{r_vr_err}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn stage_a_storytelling_coverage() {
    let dir = tmp_dir("story");

    // 1. Word-wrap & encoding unit tests covering tokens ($FE, $FD, $00) and error branches.
    assert!(story::encode_wrapped_dialog("HI", 0, 3).is_err());
    assert!(story::encode_wrapped_dialog("HI", 26, 0).is_err());
    assert!(story::encode_wrapped_dialog("   ", 26, 3).is_err());
    assert!(story::encode_wrapped_dialog("BAD;CHAR", 26, 3).is_err());
    assert!(story::encode_wrapped_dialog("SUPERLONGWORDTHATCANTFITONONE26LINE", 26, 3).is_err());
    assert!(story::encode_wrapped_dialog(&"WORD ".repeat(60), 26, 3).is_err());

    let multi = story::encode_wrapped_dialog(
        "GREETINGS, HERO? TAKE THE IRON KEY TO THE NORTH GATE! THE CRYPT LORD WAITS BEYOND THE HALLS OF EMBER.",
        26,
        3,
    )
    .unwrap();
    assert!(multi.contains(&story::TOK_NEWLINE));
    assert!(multi.contains(&story::TOK_PAGE));
    assert_eq!(*multi.last().unwrap(), story::TOK_END);

    // Deserialize defaults for DialogueEntry (room defaults to 255).
    let d_def: story::DialogueEntry = serde_json::from_str(r#"{"text":"HELLO, HERO?"}"#).unwrap();
    assert_eq!(d_def.room, 0xFF);
    assert_eq!(d_def.flag_req, None);
    assert_eq!(d_def.flag_set, None);

    // 2. Spec validation error branches for dialogues, cutscenes, and endings.
    let mut sp = spec::plan("top-down dungeon knight", Some(7));
    sp.dialogues = vec![d_def.clone(); story::MAX_DIALOGUES + 1];
    assert!(sp.validate().is_err());
    sp.dialogues = vec![story::DialogueEntry { room: 8, flag_req: None, flag_set: None, text: "HI".into() }];
    assert!(sp.validate().is_err());
    sp.dialogues = vec![story::DialogueEntry { room: 0, flag_req: Some(64), flag_set: None, text: "HI".into() }];
    assert!(sp.validate().is_err());
    sp.dialogues = vec![story::DialogueEntry { room: 0, flag_req: None, flag_set: Some(64), text: "HI".into() }];
    assert!(sp.validate().is_err());
    sp.dialogues = vec![story::DialogueEntry { room: 0, flag_req: None, flag_set: None, text: "".into() }];
    assert!(sp.validate().is_err());
    sp.dialogues.clear();

    let good_cut = story::CutsceneBeat {
        after_level: 1,
        flag_req: None,
        speaker: Some("ELDER".into()),
        song: Some(1),
        flag_set: None,
        text: "YOU SURVIVED, KNIGHT? NOW DESCEND INTO THE INNER VAULT!".into(),
    };
    sp.cutscenes = vec![good_cut.clone(); story::MAX_CUTSCENES + 1];
    assert!(sp.validate().is_err());
    sp.cutscenes = vec![story::CutsceneBeat { after_level: 17, ..good_cut.clone() }];
    assert!(sp.validate().is_err());
    sp.cutscenes = vec![story::CutsceneBeat { song: Some(3), ..good_cut.clone() }];
    assert!(sp.validate().is_err());
    sp.cutscenes = vec![story::CutsceneBeat { speaker: Some("".into()), ..good_cut.clone() }];
    assert!(sp.validate().is_err());
    sp.cutscenes = vec![story::CutsceneBeat { speaker: Some("BAD;SPK".into()), ..good_cut.clone() }];
    assert!(sp.validate().is_err());
    sp.cutscenes = vec![story::CutsceneBeat { text: "".into(), ..good_cut.clone() }];
    assert!(sp.validate().is_err());
    sp.cutscenes.clear();

    let good_end = story::EndingVariant {
        min_score_thousands: 1,
        flag_req: Some(0),
        text: "TRUE HERO OF THE REALM!".into(),
    };
    sp.endings = vec![good_end.clone(); story::MAX_ENDINGS + 1];
    assert!(sp.validate().is_err());
    sp.endings = vec![story::EndingVariant { min_score_thousands: 10, ..good_end.clone() }];
    assert!(sp.validate().is_err());
    sp.endings = vec![story::EndingVariant { flag_req: Some(64), ..good_end.clone() }];
    assert!(sp.validate().is_err());
    sp.endings = vec![story::EndingVariant { text: "".into(), ..good_end.clone() }];
    assert!(sp.validate().is_err());
    sp.endings = vec![story::EndingVariant { text: "BAD;END".into(), ..good_end.clone() }];
    assert!(sp.validate().is_err());

    // 3. Full build + headless Mesen 2 verification with multi-page dialogues, flags, cutscenes, endings.
    sp.dialogues = vec![
        story::DialogueEntry {
            room: 0,
            flag_req: None,
            flag_set: Some(0),
            text: "WELCOME, KNIGHT? FIND THE IRON KEY IN THIS HALL, THEN UNLOCK THE EAST GATE TO FACE THE LORD!".into(),
        },
        story::DialogueEntry {
            room: 0,
            flag_req: Some(0),
            flag_set: Some(1),
            text: "YOU HAVE MY BLESSING, GO!".into(),
        },
    ];
    sp.cutscenes = vec![
        good_cut,
        story::CutsceneBeat {
            after_level: 2,
            flag_req: None,
            speaker: None,
            song: None,
            flag_set: None,
            text: "THE FINAL GATE FALLS SILENT.".into(),
        },
    ];
    sp.endings = vec![
        good_end,
        story::EndingVariant { min_score_thousands: 0, flag_req: None, text: "THE CRYPT SLEEPS AGAIN.".into() },
    ];
    assert!(sp.validate().is_ok());

    let out = build::build_rom(&sp, None, None).unwrap();
    let rom_path = dir.join("story_td.nes");
    fs::write(&rom_path, &out.rom).unwrap();
    let rep = validate::validate_rom(&rom_path, Some(&out.dbg), Some(&sp), Some(out.bg_tiles), None).unwrap();
    assert!(rep.passed, "story top-down validation failed: {:?}", rep.checks);

    // Verify story_flags, NPC_TEXT_LO, and ST_CUTSCENE symbols exist in .dbg
    let syms = validate::parse_dbg_symbols(&out.dbg);
    assert!(syms.contains_key("story_flags"));
    assert!(syms.contains_key("NPC_TEXT_LO"));
    assert!(syms.contains_key("CUTSCENE_LVL"));
    assert!(syms.contains_key("ENDING_LO"));

    // Also build platformer and shmup with cutscenes + multi-endings to verify all 3 engines assemble cleanly.
    for genre in ["platformer", "shmup"] {
        let mut gsp = spec::plan(genre, Some(3));
        gsp.cutscenes = sp.cutscenes.clone();
        gsp.endings = sp.endings.clone();
        let gout = build::build_rom(&gsp, None, None).unwrap();
        let gp = dir.join(format!("story_{genre}.nes"));
        fs::write(&gp, &gout.rom).unwrap();
        let grep = validate::validate_rom(&gp, Some(&gout.dbg), Some(&gsp), Some(gout.bg_tiles), None).unwrap();
        assert!(grep.passed, "{genre} story validation failed: {:?}", grep.checks);
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn stage_a_and_b_genres_and_mmc3_coverage() {
    let dir = tmp_dir("stage_ab");

    // 1. Planner keyword detection and validation rules for Stage A & Stage B genres/mapper.
    let rc_sp = spec::plan("top-down racing car circuit", Some(11));
    assert_eq!(rc_sp.genre, "racing");
    assert_eq!(rc_sp.player.sprite, "car");
    assert!(rc_sp.validate().is_ok());

    let fg_sp = spec::plan("1v1 fighting karate duel", Some(12));
    assert_eq!(fg_sp.genre, "fighting");
    assert_eq!(fg_sp.player.sprite, "fighter");
    assert!(fg_sp.validate().is_ok());

    let p3d_sp = spec::plan("rad racer pseudo-3d highway", Some(13));
    assert_eq!(p3d_sp.genre, "pseudo3d");
    assert_eq!(p3d_sp.mapper, "mmc3");
    assert_eq!(p3d_sp.player.sprite, "car");
    assert!(p3d_sp.validate().is_ok());

    let mut bad_p3d = p3d_sp.clone();
    bad_p3d.mapper = "nrom".into();
    assert!(bad_p3d.validate().is_err());

    let mmc3_plat = spec::plan("cat platformer with mmc3 battery save", Some(14));
    assert_eq!(mmc3_plat.mapper, "mmc3");
    assert!(mmc3_plat.validate().is_ok());

    // 2. Level ASCII parsers and procedural generators for racing, fighting, and pseudo3d.
    let rc_ascii = "WWWWWWWWWWWWWWWW\nW..P..>..O..F..W\nW..#..C..E.....W\nWWWWWWWWWWWWWWWW\n";
    let rc_lvl = level::Level::parse_for_genre(rc_ascii, "racing").unwrap();
    assert_eq!(rc_lvl.ents.len(), 1);
    let fg_ascii = "................\n..B..=..P..E....\n################\n";
    let fg_lvl = level::Level::parse_for_genre(fg_ascii, "fighting").unwrap();
    assert_eq!(fg_lvl.ents.len(), 1);
    for s in 0..4u64 {
        let _ = level::Level::generate_for_genre("fighting", s, 0, 2, true);
    }
    let _ = level::Level::generate_for_genre("racing", 5, 0, 2, true);
    let _ = level::Level::generate_for_genre("pseudo3d", 5, 0, 2, true);
    assert_eq!(build::mmc3_level_banks(8), vec![0, 0, 0, 0, 0, 0, 0, 1]);

    // 3. Stage A Top-Down Racing: build, Mesen 2 validate (emu_steer + emu_2p_input), .dbg infer, preview.
    let rc_out = build::build_rom(&rc_sp, None, None).unwrap();
    let rc_path = dir.join("racing.nes");
    fs::write(&rc_path, &rc_out.rom).unwrap();
    assert_eq!(validate::infer_genre_from_dbg(&rc_out.dbg), Some("racing"));
    let rc_rep = validate::validate_rom(&rc_path, Some(&rc_out.dbg), Some(&rc_sp), Some(rc_out.bg_tiles), None).unwrap();
    assert!(rc_rep.passed, "racing validation failed: {:?}", rc_rep.checks);
    assert!(rc_rep.checks.iter().any(|c| c.name == "emu_steer" && c.status == "pass"));
    assert!(rc_rep.checks.iter().any(|c| c.name == "emu_2p_input" && c.status == "pass"));
    let rc_prev = dir.join("racing.png");
    preview::capture_preview(&rc_path, &rc_prev, preview::PreviewFormat::Png, "racing", 1, None).unwrap();
    assert!(rc_prev.is_file());

    // 4. Stage A 1v1 Fighting: build (NROM & MMC3), Mesen 2 validate (emu_jump + emu_attack + emu_2p_input), preview.
    let fg_out = build::build_rom(&fg_sp, None, None).unwrap();
    let fg_path = dir.join("fighting.nes");
    fs::write(&fg_path, &fg_out.rom).unwrap();
    assert_eq!(validate::infer_genre_from_dbg(&fg_out.dbg), Some("fighting"));
    let fg_rep = validate::validate_rom(&fg_path, Some(&fg_out.dbg), Some(&fg_sp), Some(fg_out.bg_tiles), None).unwrap();
    assert!(fg_rep.passed, "fighting validation failed: {:?}", fg_rep.checks);
    assert!(fg_rep.checks.iter().any(|c| c.name == "emu_attack" && c.status == "pass"));
    assert!(fg_rep.checks.iter().any(|c| c.name == "emu_jump" && c.status == "pass"));
    assert!(fg_rep.checks.iter().any(|c| c.name == "emu_2p_input" && c.status == "pass"));
    let fg_prev = dir.join("fighting.png");
    preview::capture_preview(&fg_path, &fg_prev, preview::PreviewFormat::Png, "fighting", 1, None).unwrap();
    assert!(fg_prev.is_file());

    let mut fg_mmc3 = fg_sp.clone();
    fg_mmc3.mapper = "mmc3".into();
    let fg_m4_out = build::build_rom(&fg_mmc3, None, None).unwrap();
    assert_eq!(fg_m4_out.rom.len(), 81936);
    let fg_m4_path = dir.join("fighting_mmc3.nes");
    fs::write(&fg_m4_path, &fg_m4_out.rom).unwrap();
    let fg_m4_rep = validate::validate_rom(&fg_m4_path, Some(&fg_m4_out.dbg), Some(&fg_mmc3), Some(fg_m4_out.bg_tiles), None).unwrap();
    assert!(fg_m4_rep.passed, "fighting mmc3 validation failed: {:?}", fg_m4_rep.checks);

    // 5. Stage B Pseudo-3D MMC3 Racing: build, Mesen 2 validate (emu_road_advance + emu_mmc3_irq + emu_dmc_audio), preview.
    let p3d_out = build::build_rom(&p3d_sp, None, None).unwrap();
    assert_eq!(p3d_out.rom.len(), 81936);
    let p3d_path = dir.join("pseudo3d.nes");
    fs::write(&p3d_path, &p3d_out.rom).unwrap();
    assert_eq!(validate::infer_genre_from_dbg(&p3d_out.dbg), Some("pseudo3d"));
    let p3d_rep = validate::validate_rom(&p3d_path, Some(&p3d_out.dbg), Some(&p3d_sp), Some(p3d_out.bg_tiles), None).unwrap();
    assert!(p3d_rep.passed, "pseudo3d validation failed: {:?}", p3d_rep.checks);
    assert!(p3d_rep.checks.iter().any(|c| c.name == "emu_road_advance" && c.status == "pass"));
    assert!(p3d_rep.checks.iter().any(|c| c.name == "emu_mmc3_irq" && c.status == "pass"));
    assert!(p3d_rep.checks.iter().any(|c| c.name == "emu_dmc_audio" && c.status == "pass"));
    let p3d_prev = dir.join("pseudo3d.png");
    preview::capture_preview(&p3d_path, &p3d_prev, preview::PreviewFormat::Png, "pseudo3d", 1, None).unwrap();
    assert!(p3d_prev.is_file());

    // 6. MMC3 static header error, unsupported mapper static error, and MMC3 flash guides across all 4 targets.
    let mut bad_m4 = p3d_out.rom.clone();
    bad_m4.pop();
    let m4_err_checks = validate::validate_static(&bad_m4, None, None, None);
    assert!(m4_err_checks.iter().any(|c| c.name == "ines_header" && c.status == "fail"));

    let mut bad_m5 = rc_out.rom.clone();
    bad_m5[6] = 0x50;
    let m5_err_checks = validate::validate_static(&bad_m5, None, None, None);
    assert!(m5_err_checks.iter().any(|c| c.name == "ines_header" && c.status == "fail"));

    for target in [
        hardware::FlashTarget::EverDrive,
        hardware::FlashTarget::InlRetro,
        hardware::FlashTarget::PowerPak,
        hardware::FlashTarget::NesMaker,
    ] {
        let guide = hardware::flash_plan(&p3d_path, target, None).unwrap();
        assert_eq!(guide.mapper, 4);
        assert!(hardware::format_flash_guide(&guide).contains("Flash guide"));
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn showcase_games_regression() {
    let dir = tmp_dir("showcase_reg");
    let games = [
        ("starlight_paws", true),
        ("crypt_of_embers", true),
        ("solar_drift", true),
        ("turbo_drift", true),
        ("iron_fist_dojo", true),
        ("neon_horizon", false),
        ("gridiron_blitz", true),
        ("hoop_dynasty", true),
        ("moonbound", true),
        ("metro_heat", true),
    ];
    for (name, has_levels) in games {
        let base = Path::new("games").join(name);
        let spec_path = base.join("spec.json");
        let assets_path = base.join("assets");
        let music_path = base.join("music.json");
        let replay_path = base.join("replay.json");
        let rom_out = dir.join(format!("{name}.nes"));

        let mut args: Vec<String> = vec![
            "makenes".into(),
            "build".into(),
            "--spec".into(),
            spec_path.to_str().unwrap().into(),
            "--assets".into(),
            assets_path.to_str().unwrap().into(),
            "--music".into(),
            music_path.to_str().unwrap().into(),
            "--replay".into(),
            replay_path.to_str().unwrap().into(),
            "-o".into(),
            rom_out.to_str().unwrap().into(),
            "--strict".into(),
        ];
        if has_levels {
            args.push("--levels".into());
            args.push(base.join("levels.txt").to_str().unwrap().into());
        }
        let os_args: Vec<OsString> = args.iter().map(OsString::from).collect();
        let ok = cli::run_args(&os_args).unwrap_or_else(|e| panic!("showcase {name} build failed: {e}"));
        assert!(ok, "showcase {name} validation or replay failed");

        // Run the longer campaign on the actual showcase ROM, including its assets,
        // level data and dialogue. Keep the existing short replay for previews.
        let raw = fs::read_to_string(base.join("campaign.json")).unwrap();
        let campaign = validate::parse_campaign_replay(&raw).unwrap();
        let dbg = fs::read_to_string(rom_out.with_extension("dbg")).unwrap();
        let result = validate::validate_replay(&rom_out, Some(&dbg), &campaign).unwrap();
        assert_eq!(result.status, "pass", "{name} campaign: {result:?}");
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn milestone1_qa_strip_and_commit_coverage() {
    let dir = tmp_dir("m1_qa");
    let rom = dir.join("p.nes");
    let dbg = dir.join("p.dbg");
    let sp = spec::plan("platformer cat coin", Some(3));
    let out = build::build_rom(&sp, None, None).unwrap();
    fs::write(&rom, &out.rom).unwrap();
    fs::write(&dbg, &out.dbg).unwrap();

    // Commit field in format_markdown.
    let rep_c = validate::ValidationReport {
        passed: true,
        checks: vec![],
        metrics: None,
        screenshot: None,
        commit: Some("abc1234".into()),
    };
    assert!(validate::format_markdown(&rep_c).contains("Commit: `abc1234`"));

    // Replay min_unique_frames & min_distinct_colors pass + fail.
    let rp_ok = validate::parse_replay(
        r#"{"frames":90,"inputs":[{"from":15,"to":20,"buttons":["start"]},{"from":35,"to":80,"buttons":["right"]}],"assertions":[{"frame":30,"symbol":"state","equals":1}],"watch":[{"frame":10,"symbol":"state"},{"frame":40,"symbol":"state"}],"expect":{"min_unique_frames":2,"min_distinct_colors":2}}"#,
    )
    .unwrap();
    let chk_ok = validate::validate_replay(&rom, Some(&out.dbg), &rp_ok).unwrap();
    assert_eq!(chk_ok.status, "pass", "{}", chk_ok.detail);
    assert_eq!(chk_ok.samples.len(), 2);
    assert_eq!(chk_ok.samples[0].value, 0);
    assert_eq!(chk_ok.samples[1].value, 1);
    assert!(validate::parse_replay(r#"{"frames":10,"watch":[{"frame":1,"symbol":"bad|name"}]}"#).is_err());
    assert!(validate::parse_replay(r#"{"frames":10,"watch":[{"frame":11,"symbol":"state"}]}"#).is_err());
    let mut no_ram = rp_ok.clone();
    no_ram.watch[0].symbol = "main_loop".into();
    assert!(validate::validate_replay(&rom, Some(&out.dbg), &no_ram).is_err());

    let rp_bad = validate::parse_replay(
        r#"{"frames":60,"inputs":[{"from":15,"to":20,"buttons":["start"]}],"expect":{"min_unique_frames":999,"min_distinct_colors":999}}"#,
    )
    .unwrap();
    let chk_bad = validate::validate_replay(&rom, Some(&out.dbg), &rp_bad).unwrap();
    assert_eq!(chk_bad.status, "fail");
    assert!(chk_bad.detail.contains("unique_frames="));
    assert!(chk_bad.detail.contains("max_colors="));

    // PreviewFormat::Strip + replay preview capture (CLI + library).
    assert_eq!(preview::PreviewFormat::from_arg(Some("strip"), Path::new("s.png")).unwrap(), preview::PreviewFormat::Strip);
    let rp_path = dir.join("rp.json");
    fs::write(&rp_path, serde_json::to_string(&rp_ok).unwrap()).unwrap();
    let strip_path = dir.join("strip.png");
    let cli_ok = cli::run_args(&[
        OsString::from("makenes"),
        OsString::from("preview"),
        rom.clone().into_os_string(),
        OsString::from("-o"),
        strip_path.clone().into_os_string(),
        OsString::from("--format"),
        OsString::from("strip"),
        OsString::from("--genre"),
        OsString::from("platformer"),
        OsString::from("--replay"),
        rp_path.clone().into_os_string(),
        OsString::from("--frames"),
        OsString::from("6"),
    ])
    .unwrap();
    assert!(cli_ok && strip_path.is_file());

    // CLI validate --commit + MCP makenes_preview with strip & replay (ok + bad replay).
    let rep_path = dir.join("val.md");
    let val_ok = cli::run_args(&[
        OsString::from("makenes"),
        OsString::from("validate"),
        rom.clone().into_os_string(),
        OsString::from("--genre"),
        OsString::from("platformer"),
        OsString::from("--commit"),
        OsString::from("deadbeef"),
        OsString::from("--replay"),
        rp_path.clone().into_os_string(),
        OsString::from("--report"),
        rep_path.clone().into_os_string(),
    ])
    .unwrap();
    assert!(val_ok);
    assert!(fs::read_to_string(&rep_path).unwrap().contains("Commit: `deadbeef`"));
    assert!(fs::read_to_string(&rep_path).unwrap().contains("| 40 | state | 1 |"));

    let inline = |replay: serde_json::Value| {
        let req = json!({"jsonrpc":"2.0","id":42,"method":"tools/call","params":{
            "name":"makenes_validate","arguments":{"rom":"p.nes","replay":replay}
        }});
        let reply = mcp::handle_line_in_root(&req.to_string(), &dir).unwrap();
        serde_json::from_str::<serde_json::Value>(&reply).unwrap()["result"].clone()
    };
    let data = inline(json!(rp_ok));
    let report: serde_json::Value = serde_json::from_str(data["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(report["checks"].as_array().unwrap().last().unwrap()["samples"][1],
        json!({"frame":40,"symbol":"state","value":1}));
    for bad in [json!(true), json!({"frames":0}), json!("../outside.json"),
        json!({"frames":20,"inputs_p2":[{"from":1,"to":4,"buttons":["invalid"]}]})] {
        assert_eq!(inline(bad)["isError"], true);
    }

    let mcp_ok = mcp::handle_line_in_root(
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"makenes_preview","arguments":{"rom":"p.nes","output":"mcp_strip.png","format":"strip","replay":"rp.json","frames":4}}}"#,
        &dir,
    )
    .unwrap();
    assert!(mcp_ok.contains("\"isError\":false"), "{mcp_ok}");
    let mcp_bad = mcp::handle_line_in_root(
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"makenes_preview","arguments":{"rom":"p.nes","output":"bad.png","format":"strip","replay":"missing.json"}}}"#,
        &dir,
    )
    .unwrap();
    assert!(mcp_bad.contains("\"isError\":true"), "{mcp_bad}");

    // Bad replay file error in CLI preview.
    assert!(cli::run_args(&[
        OsString::from("makenes"),
        OsString::from("preview"),
        rom.into_os_string(),
        OsString::from("-o"),
        dir.join("x.png").into_os_string(),
        OsString::from("--replay"),
        dir.join("missing.json").into_os_string(),
    ])
    .is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn stage_c_sports_coverage() {
    let dir = tmp_dir("stage_c_sports");

    // 1. Planner keyword detection & mirroring validation for football and basketball.
    let fb_sp = spec::plan("arcade football touchdown game", Some(21));
    assert_eq!(fb_sp.genre, "football");
    assert_eq!(fb_sp.mapper, "mmc3");
    assert_eq!(fb_sp.player.sprite, "footballer");
    assert!(fb_sp.validate().is_ok());
    let mut bad_fb = fb_sp.clone();
    bad_fb.mirroring = "horizontal".into();
    assert!(bad_fb.validate().is_err());

    let bb_sp = spec::plan("arcade basketball dunk game", Some(22));
    assert_eq!(bb_sp.genre, "basketball");
    assert_eq!(bb_sp.mapper, "mmc3");
    assert_eq!(bb_sp.player.sprite, "hooper");
    assert!(bb_sp.validate().is_ok());
    let mut bad_bb = bb_sp.clone();
    bad_bb.mirroring = "horizontal".into();
    assert!(bad_bb.validate().is_err());

    // 2. ASCII parsers (every token + default player starts) and procedural generators.
    let fb_ascii = "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW\n\
                    #Z.|.-.G.M.X....................\n\
                    WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW\n";
    let fb_lvl = level::Level::parse_for_genre(fb_ascii, "football").unwrap();
    assert_eq!(fb_lvl.start, (8, 7));
    let _ = level::Level::generate_for_genre("football", 7, 0, 2, true);

    let bb_ascii = "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW\n\
                    #.K.|.H.X.......................\n\
                    WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW\n";
    let bb_lvl = level::Level::parse_for_genre(bb_ascii, "basketball").unwrap();
    assert_eq!(bb_lvl.start, (6, 8));
    let _ = level::Level::generate_for_genre("basketball", 8, 0, 2, true);
    let fg_def = level::Level::parse_for_genre("................\n################\n", "fighting").unwrap();
    assert_eq!(fg_def.start, (4, 11));

    // 3. Football MMC3: build, infer genre, validate (ball flight + 2P + DMC), preview PNG.
    let fb_out = build::build_rom(&fb_sp, None, None).unwrap();
    assert_eq!(fb_out.rom.len(), 81936);
    let fb_path = dir.join("football.nes");
    fs::write(&fb_path, &fb_out.rom).unwrap();
    assert_eq!(validate::infer_genre_from_dbg(&fb_out.dbg), Some("football"));
    let fb_rep = validate::validate_rom(&fb_path, Some(&fb_out.dbg), Some(&fb_sp), Some(fb_out.bg_tiles), None).unwrap();
    assert!(fb_rep.passed, "football validation failed: {:?}", fb_rep.checks);
    assert!(fb_rep.checks.iter().any(|c| c.name == "emu_ball_flight" && c.status == "pass"));
    assert!(fb_rep.checks.iter().any(|c| c.name == "emu_2p_input" && c.status == "pass"));
    assert!(fb_rep.checks.iter().any(|c| c.name == "emu_dmc_audio" && c.status == "pass"));
    let fb_prev = dir.join("football.png");
    preview::capture_preview(&fb_path, &fb_prev, preview::PreviewFormat::Png, "football", 1, None).unwrap();
    assert!(fb_prev.is_file());

    // 4. Basketball MMC3: build, infer genre, validate (shot arc + 2P + DMC), preview PNG.
    let bb_out = build::build_rom(&bb_sp, None, None).unwrap();
    assert_eq!(bb_out.rom.len(), 81936);
    let bb_path = dir.join("basketball.nes");
    fs::write(&bb_path, &bb_out.rom).unwrap();
    assert_eq!(validate::infer_genre_from_dbg(&bb_out.dbg), Some("basketball"));
    let bb_rep = validate::validate_rom(&bb_path, Some(&bb_out.dbg), Some(&bb_sp), Some(bb_out.bg_tiles), None).unwrap();
    assert!(bb_rep.passed, "basketball validation failed: {:?}", bb_rep.checks);
    assert!(bb_rep.checks.iter().any(|c| c.name == "emu_shot_arc" && c.status == "pass"));
    assert!(bb_rep.checks.iter().any(|c| c.name == "emu_2p_input" && c.status == "pass"));
    assert!(bb_rep.checks.iter().any(|c| c.name == "emu_dmc_audio" && c.status == "pass"));
    let bb_prev = dir.join("basketball.png");
    preview::capture_preview(&bb_path, &bb_prev, preview::PreviewFormat::Png, "basketball", 1, None).unwrap();
    assert!(bb_prev.is_file());

    // 5. NROM builds for football & basketball (exercises non-DMC branches in validate.rs).
    for (name, mut sp) in [("football_nrom", fb_sp), ("basketball_nrom", bb_sp)] {
        sp.mapper = "nrom".into();
        let out = build::build_rom(&sp, None, None).unwrap();
        assert_eq!(out.rom.len(), 40976);
        let p = dir.join(format!("{name}.nes"));
        fs::write(&p, &out.rom).unwrap();
        let rep = validate::validate_rom(&p, Some(&out.dbg), Some(&sp), Some(out.bg_tiles), None).unwrap();
        assert!(rep.passed, "{name} validation failed: {:?}", rep.checks);
        assert!(!rep.checks.iter().any(|c| c.name == "emu_dmc_audio"));
    }

    // 6. MCP preview tool accepts football and basketball genres.
    let mcp_fb = mcp::handle_line_in_root(
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"makenes_preview","arguments":{"rom":"football.nes","output":"mcp_fb.png","format":"png","genre":"football","frames":1}}}"#,
        &dir,
    )
    .unwrap();
    assert!(mcp_fb.contains("\"isError\":false"), "{mcp_fb}");
    let mcp_bb = mcp::handle_line_in_root(
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"makenes_preview","arguments":{"rom":"basketball.nes","output":"mcp_bb.png","format":"png","genre":"basketball","frames":1}}}"#,
        &dir,
    )
    .unwrap();
    assert!(mcp_bb.contains("\"isError\":false"), "{mcp_bb}");

    let _ = fs::remove_dir_all(&dir);
}



#[cfg(unix)]
#[test]
fn security_and_hardening_coverage() {
    use std::os::unix::fs::symlink;
    let dir = tmp_dir("harden");
    let outside = tmp_dir("harden_outside");
    fs::create_dir_all(dir.join("real")).unwrap();
    symlink(&outside, dir.join("link")).unwrap();

    // resolve_in_root: trailing slash, root itself, and symlink parents are all rejected on writes.
    for raw in ["new/", "new\\", ".", "link/x.nes", "link/sub/x.nes"] {
        assert!(mcp::resolve_in_root(&dir, raw, false).is_err(), "{raw}");
    }
    assert!(mcp::resolve_in_root(&dir, "real/deep/x.nes", false).is_ok());

    // Bounded reads.
    let big = dir.join("big.bin");
    fs::write(&big, [0u8; 64]).unwrap();
    assert!(makenes::read_bytes_bounded(&big, 16).unwrap_err().contains("exceeds size limit"));
    assert_eq!(makenes::read_bytes_bounded(&big, 64).unwrap().len(), 64);

    // assets/ child symlink that points outside the sandbox is rejected.
    let assets = dir.join("assets");
    fs::create_dir_all(&assets).unwrap();
    fs::write(outside.join("p.png"), b"x").unwrap();
    symlink(outside.join("p.png"), assets.join("player.png")).unwrap();
    let resp = mcp::handle_line_in_root(
        &json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"makenes_build",
            "arguments":{"idea":"cat platformer","output":"a.nes","assets":"assets"}}})
        .to_string(),
        &dir,
    )
    .unwrap();
    assert!(resp.contains("\"isError\":true"), "{resp}");

    // An assets dir with no PNG children walks the whole child loop.
    fs::create_dir_all(dir.join("assets_empty")).unwrap();
    let _ = mcp::handle_line_in_root(
        &json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"makenes_build",
            "arguments":{"idea":"cat platformer","output":"b.nes","assets":"assets_empty"}}})
        .to_string(),
        &dir,
    )
    .unwrap();

    // Bad ROM bytes: static check fails before Mesen runs, and the magic check rejects them.
    let bad = dir.join("bad.nes");
    fs::write(&bad, [7u8; 64]).unwrap();
    let rep = validate::validate_rom_with_mesen(&bad, None, None, None, "platformer", None, Some(Path::new("/bin/false"))).unwrap();
    assert!(!rep.passed && rep.metrics.is_none());
    assert!(validate::check_rom_magic(&bad).is_err());

    // Replay button validation.
    let replay = validate::parse_replay(r#"{"segments":[{"frames":2,"buttons":["Z"]}],"expect":{}}"#);
    println!("replay parse: {:?}", replay.as_ref().map(|_| ()));

    // Mismatched or empty frames are rejected by the encoders.
    let a = dir.join("a.png");
    let b = dir.join("b.png");
    makenes::art_gen::write_preview_png(&a, 2, 2, &[[0, 0, 0, 255]; 4], 1).unwrap();
    makenes::art_gen::write_preview_png(&b, 4, 4, &[[0, 0, 0, 255]; 16], 1).unwrap();
    let mut sink = Vec::new();
    assert!(preview::encode_gif_to(&[], &mut sink).is_err());
    assert!(preview::encode_gif_to(&[a.clone(), b.clone()], &mut sink).is_err());
    assert!(preview::encode_strip_to(&[a, b], &dir.join("s.png")).is_err());

    // CLI art: bad frame count and illegal backdrop.
    let png = dir.join("sheet.png");
    makenes::art_gen::write_preview_png(&png, 4, 4, &[[0, 0, 0, 255]; 16], 1).unwrap();
    assert!(cli::run_args(&os(&["makenes", "art", png.to_str().unwrap(), "--audit-only", "--frames", "99"])).is_err());
    assert!(cli::run_args(&os(&["makenes", "art", png.to_str().unwrap(), "-o", dir.join("o.png").to_str().unwrap(), "--backdrop", "0X0D"])).is_err());
}

#[test]
fn engines_story_level_art_and_rules_coverage() {
    use makenes::{art, chr, rules};
    let dir = tmp_dir("engines");

    // 1. Rules engine: validation bounds, presets, BCD, config.inc emission, and ROM build.
    assert_eq!(rules::to_bcd(0), 0x00);
    assert_eq!(rules::to_bcd(45), 0x45);
    assert_eq!(rules::to_bcd(99), 0x99);
    let mut sp = spec::plan("cat platformer", Some(10));
    sp.rules = Some(rules::GameRules {
        difficulty: Some("easy".into()),
        lives: Some(5),
        player_hp: Some(4),
        win_score_thousands: Some(2),
        gravity: Some(0x50),
        jump_power: Some("low".into()),
        coyote_frames: Some(8),
        jump_buffer_frames: Some(8),
        speed_preset: Some("slow".into()),
        fire_cooldown: Some(8),
        total_laps: Some(2),
        top_speed: Some(44),
        fighter_hp: Some(20),
        round_seconds: Some(60),
        ai_skill: Some("calm".into()),
        shot_clock: Some(18),
        td_points: Some(6),
        match_points: None,
        enemy_hp: None,
        starting_tonics: None,
    });
    assert!(sp.validate().unwrap_err().contains("speed_preset"));
    let cfg_easy = rules::emit_rules_config(&sp);
    assert!(cfg_easy.contains("START_LIVES = 5") && cfg_easy.contains("ROUND_TIME_BCD = $60"));

    sp.rules = Some(rules::GameRules {
        difficulty: Some("hard".into()),
        jump_power: Some("high".into()),
        speed_preset: Some("fast".into()),
        ai_skill: Some("fierce".into()),
        ..Default::default()
    });
    let cfg_hard = rules::emit_rules_config(&sp);
    assert!(cfg_hard.contains("START_LIVES = 2") && cfg_hard.contains("AI_PUNCH_CD = 14"));

    sp.rules = Some(rules::GameRules {
        difficulty: Some("normal".into()),
        jump_power: Some("moon".into()),
        speed_preset: Some("normal".into()),
        ai_skill: Some("normal".into()),
        ..Default::default()
    });
    let cfg_moon = rules::emit_rules_config(&sp);
    assert!(cfg_moon.contains("GRAV_HOLD = $18") && cfg_moon.contains("START_LIVES = 3"));

    // Invalid rules: bad enums, out-of-range numbers, and low jump + high gravity combination.
    for bad in [
        rules::GameRules { difficulty: Some("insane".into()), ..Default::default() },
        rules::GameRules { lives: Some(0), ..Default::default() },
        rules::GameRules { lives: Some(10), ..Default::default() },
        rules::GameRules { player_hp: Some(6), ..Default::default() },
        rules::GameRules { win_score_thousands: Some(0), ..Default::default() },
        rules::GameRules { gravity: Some(0x10), ..Default::default() },
        rules::GameRules { jump_power: Some("turbo".into()), ..Default::default() },
        rules::GameRules { coyote_frames: Some(20), ..Default::default() },
        rules::GameRules { jump_buffer_frames: Some(20), ..Default::default() },
        rules::GameRules { speed_preset: Some("warp".into()), ..Default::default() },
        rules::GameRules { fire_cooldown: Some(2), ..Default::default() },
        rules::GameRules { total_laps: Some(9), ..Default::default() },
        rules::GameRules { top_speed: Some(90), ..Default::default() },
        rules::GameRules { fighter_hp: Some(4), ..Default::default() },
        rules::GameRules { round_seconds: Some(10), ..Default::default() },
        rules::GameRules { ai_skill: Some("godlike".into()), ..Default::default() },
        rules::GameRules { shot_clock: Some(40), ..Default::default() },
        rules::GameRules { td_points: Some(2), ..Default::default() },
        rules::GameRules { jump_power: Some("low".into()), gravity: Some(0x70), ..Default::default() },
    ] {
        sp.rules = Some(bad);
        assert!(rules::validate_rules(&sp).is_err());
    }
    sp.rules = Some(rules::GameRules {
        difficulty: Some("normal".into()),
        coyote_frames: Some(7),
        jump_buffer_frames: Some(7),
        ..Default::default()
    });

    // 2. Story engine: intro cutscene (after_level 0) with flag_set, graph lint (all 7 issue kinds), templates.
    sp.rules = None;
    sp.genre = "top-down".into();
    sp.screens = 2;
    sp.levels = 2;
    sp.dialogues = vec![
        story::DialogueEntry { room: 0, flag_req: Some(9), flag_set: Some(10), text: "LOCKED".into() },
        story::DialogueEntry { room: 5, flag_req: None, flag_set: None, text: "ORPHAN".into() },
    ];
    sp.cutscenes = vec![
        story::CutsceneBeat { after_level: 0, flag_req: None, speaker: Some("GUIDE".into()), song: Some(0), flag_set: Some(11), text: "BEGIN!".into() },
        story::CutsceneBeat { after_level: 0, flag_req: None, speaker: None, song: None, flag_set: None, text: "DUP!".into() },
        story::CutsceneBeat { after_level: 4, flag_req: None, speaker: None, song: None, flag_set: None, text: "LATE!".into() },
    ];
    sp.endings = vec![
        story::EndingVariant { min_score_thousands: 2, flag_req: None, text: "HIGH SCORE END".into() },
        story::EndingVariant { min_score_thousands: 0, flag_req: None, text: "PLAIN END".into() },
        story::EndingVariant { min_score_thousands: 0, flag_req: Some(12), text: "NEVER".into() },
    ];
    let sissues = story::analyze_story_graph(&sp);
    let skinds: Vec<&str> = sissues.iter().map(|i| i.kind).collect();
    for k in [
        "unreachable_dialogue",
        "orphan_dialogue_room",
        "duplicate_cutscene",
        "cutscene_after_end",
        "shadowed_ending",
        "unreachable_ending",
        "unused_flag",
    ] {
        assert!(skinds.contains(&k), "missing {k} in {skinds:?}");
    }
    assert!(sissues.iter().all(|i| i.format_issue().starts_with('[')));
    let mut sp_oob = sp.clone();
    sp_oob.cutscenes.push(story::CutsceneBeat { after_level: 17, flag_req: None, speaker: None, song: None, flag_set: None, text: "OOB".into() });
    assert!(story::analyze_story_graph(&sp_oob).iter().any(|i| i.kind == "cutscene_after_end"));
    let mut dummy_rep = validate::ValidationReport {
        passed: true,
        checks: vec![],
        metrics: None,
        screenshot: None,
        commit: None,
    };
    validate::append_story_lint(&mut dummy_rep, &[]);
    assert!(dummy_rep.passed);
    validate::append_story_lint(&mut dummy_rep, &["[unused_flag] test".into()]);
    assert!(!dummy_rep.passed);

    for g in ["platformer", "top-down", "shmup", "racing", "pseudo3d", "fighting", "football", "basketball"] {
        let tmpl = story::template_story(g, 3);
        let mut tsp = spec::plan("cat platformer", Some(1));
        tsp.genre = g.into();
        tsp.levels = 3;
        tsp.screens = 2;
        tsp.mapper = if g == "pseudo3d" { "mmc3".into() } else { "nrom".into() };
        tsp.story_line = Some(tmpl.story_line);
        tsp.ending_text = Some(tmpl.ending_text);
        tsp.dialogues = tmpl.dialogues;
        tsp.cutscenes = tmpl.cutscenes;
        tsp.endings = tmpl.endings;
        assert!(tsp.validate().is_ok(), "{g}");
        assert!(story::analyze_story_graph(&tsp).is_empty(), "{g}: {:?}", story::analyze_story_graph(&tsp));
    }

    // Build platformer ROM with rules + intro cutscene (after_level: 0) + flag_set.
    let mut intro_sp = spec::plan("cat platformer", Some(7));
    intro_sp.cutscenes = vec![story::CutsceneBeat {
        after_level: 0,
        flag_req: None,
        speaker: Some("GUIDE".into()),
        song: Some(0),
        flag_set: Some(3),
        text: "START THE RUN!".into(),
    }];
    intro_sp.endings = vec![story::EndingVariant {
        min_score_thousands: 0,
        flag_req: Some(3),
        text: "INTRO FLAG WORKED!".into(),
    }];
    intro_sp.rules = Some(rules::GameRules {
        difficulty: Some("easy".into()),
        coyote_frames: Some(8),
        ..Default::default()
    });
    let intro_out = build::build_rom(&intro_sp, None, None).unwrap();
    assert!(intro_out.story_issues.is_empty());
    let intro_rom = dir.join("intro.nes");
    fs::write(&intro_rom, &intro_out.rom).unwrap();
    let intro_rep = validate::validate_rom(&intro_rom, Some(&intro_out.dbg), Some(&intro_sp), Some(intro_out.bg_tiles), None).unwrap();
    assert!(intro_rep.passed, "{:?}", intro_rep.checks);

    // 3. Levels engine: 4 racing layouts, campaign gen across genres, ASCII/JSON export, all-genre linter.
    let mut racing_layouts = Vec::new();
    for s in 0..4u64 {
        let lv = level::Level::generate_racing(s, 0);
        assert!(level::lint_levels_for_genre(std::slice::from_ref(&lv), "racing", None).is_empty());
        let txt = lv.to_ascii("racing");
        assert!(level::Level::parse_for_genre(&txt, "racing").is_ok());
        racing_layouts.push(txt);
    }
    assert_ne!(racing_layouts[0], racing_layouts[1]);
    assert_ne!(racing_layouts[1], racing_layouts[2]);
    assert_ne!(racing_layouts[2], racing_layouts[3]);

    for g in ["platformer", "top-down", "shmup", "racing", "pseudo3d", "fighting", "football", "basketball"] {
        let lv0 = level::Level::generate_campaign_level(g, 3, 0, 2, 2, true);
        let lv1 = level::Level::generate_campaign_level(g, 3, 1, 2, 2, true);
        let lv_no_e = level::Level::generate_campaign_level(g, 3, 0, 1, 2, false);
        assert!(level::lint_levels_for_genre(&[lv0.clone(), lv1.clone(), lv_no_e], g, None).is_empty(), "{g}");
        let ascii = lv1.to_ascii(g);
        let _ = level::Level::parse_for_genre(&ascii, g).unwrap();
        let _ = lv1.to_json_obj();
    }
    // Exercise remaining tile_to_char & ent_kind_char variants and to_json_obj entity kinds 0..=4.
    let mut plat_all = level::Level::generate_campaign_level("platformer", 1, 0, 1, 3, true);
    plat_all.grid[5][2] = art::MT_USED;
    plat_all.grid[6][2] = art::MT_QBLOCK;
    plat_all.grid[7][2] = art::MT_CHECKPOINT;
    plat_all.grid[8][2] = art::MT_CLOUD;
    plat_all.grid[9][12] = art::MT_BUSH;
    plat_all.grid[10][12] = art::MT_SPIKES;
    plat_all.ents = vec![(10, 10), (12, 6 | 0x80), (14, 10 | 0x40), (16, 10 | 0x20), (18, 8 | 0x60), (255, 0)];
    plat_all.start = (255, 0);
    let pa = plat_all.to_ascii("platformer");
    assert!(pa.contains('U') && pa.contains('?') && pa.contains('C') && pa.contains('M') && pa.contains('G') && pa.contains('J') && pa.contains('F'));
    let mut fg_brick = level::Level::generate_fighting(0, 0);
    fg_brick.grid[5][10] = art::MT_BRICK;
    assert!(fg_brick.to_ascii("fighting").contains('B'));
    let pj = plat_all.to_json_obj();
    assert_eq!(pj.entities.len(), 6);
    assert_eq!(pj.entities.iter().take(5).map(|e| e.kind).collect::<Vec<_>>(), vec![0, 1, 2, 3, 4]);

    let mut td_all = level::Level::generate_campaign_level("top-down", 1, 0, 1, 2, true);
    td_all.grid[5][5] = art::TD_CHEST;
    td_all.grid[6][5] = art::TD_WATER;
    td_all.grid[7][5] = art::TD_DOOR;
    td_all.grid[8][5] = art::TD_TREE;
    td_all.grid[9][5] = art::TD_NPC;
    td_all.grid[10][5] = art::TD_ITEM;
    td_all.grid[11][5] = art::TD_KEY;
    td_all.grid[12][5] = art::TD_DECOR;
    assert!(td_all.to_ascii("top-down").contains('C'));

    // Fail cases for all-genre linter.
    let mut bad_rc = level::Level::generate_racing(0, 0);
    bad_rc.grid[bad_rc.start.0 as usize][bad_rc.start.1 as usize] = art::RC_WALL;
    for col in &mut bad_rc.grid {
        for c in col.iter_mut() {
            if *c == art::RC_FINISH {
                *c = 0;
            }
        }
    }
    assert_eq!(level::lint_levels_for_genre(&[bad_rc], "racing", None).len(), 2);

    let mut bad_fg = level::Level::generate_fighting(0, 0);
    for col in &mut bad_fg.grid {
        col[13] = 0;
        col[14] = 0;
    }
    assert!(!level::lint_levels_for_genre(&[bad_fg], "fighting", None).is_empty());

    let mut bad_sh = level::Level::generate_shmup(0, 0, 2, false);
    bad_sh.grid.truncate(16);
    assert!(!level::lint_levels_for_genre(&[bad_sh], "shmup", None).is_empty());

    let mut bad_fb = level::Level::generate_football(0, 0);
    for col in &mut bad_fb.grid {
        for c in col.iter_mut() {
            if *c == art::FB_ENDZONE {
                *c = art::FB_TURF;
            }
        }
    }
    assert!(!level::lint_levels_for_genre(&[bad_fb], "football", None).is_empty());

    let mut bad_bb = level::Level::generate_basketball(0, 0);
    for col in &mut bad_bb.grid {
        for c in col.iter_mut() {
            if *c == art::BB_HOOP {
                *c = art::BB_WOOD;
            }
        }
    }
    assert!(!level::lint_levels_for_genre(&[bad_bb.clone()], "basketball", None).is_empty());
    assert!(level::lint_levels_for_genre(&[bad_bb], "unknown", None).is_empty());

    // 4. Start/end screen art: built-in emblems, PNG import, dedup/errors, load_assets, build_chr.
    for g in ["platformer", "top-down", "shmup", "racing", "pseudo3d", "fighting", "football", "basketball"] {
        let te = art::title_emblem(g);
        let ee = art::ending_emblem(g);
        assert!(te.iter().flatten().any(|&p| p != 0));
        assert!(ee.iter().flatten().any(|&p| p != 0));
    }
    let sa_dir = dir.join("sa");
    fs::create_dir_all(&sa_dir).unwrap();
    // 32x16 PNG with blank tiles, duplicate non-blank tiles, and solid tiles (opaque backdrop = $0F).
    let mut px = vec![[0u8, 0, 0, 255]; 32 * 16];
    for y in 0..8 {
        for x in 0..8 {
            px[y * 32 + x] = [255, 255, 255, 255];
            px[y * 32 + (x + 8)] = [255, 255, 255, 255]; // duplicate of tile (0,0)
        }
    }
    makenes::art_gen::write_preview_png(&sa_dir.join("title.png"), 32, 16, &px, 1).unwrap();
    makenes::art_gen::write_preview_png(&sa_dir.join("ending.png"), 32, 16, &px, 1).unwrap();
    let ov = png_import::load_assets(&sa_dir, 0x0F).unwrap();
    assert!(ov.title_art.is_some() && ov.ending_art.is_some());
    assert_eq!(ov.title_art.as_ref().unwrap().tiles.len(), 1);
    let chr_ov = chr::build_chr(&intro_sp, Some(&ov)).unwrap();
    assert_eq!(chr_ov.title_art_w, 4);
    assert_eq!(chr_ov.ending_art_h, 2);
    // Bad dimensions.
    let bad_dim = dir.join("bad_dim.png");
    makenes::art_gen::write_preview_png(&bad_dim, 10, 8, &[[0, 0, 0, 255]; 80], 1).unwrap();
    assert!(png_import::import_screen_art(&bad_dim, 0x0F).is_err());
    // Too many unique tiles (> 48 in a 128x32 = 64-tile PNG).
    let mut many = vec![[0u8, 0, 0, 255]; 128 * 32];
    for ty in 0..4 {
        for tx in 0..16 {
            let idx = ty * 16 + tx;
            for bit in 0..6 {
                if (idx & (1 << bit)) != 0 {
                    many[(ty * 8) * 128 + (tx * 8 + bit)] = [255, 255, 255, 255];
                }
            }
            many[(ty * 8 + 1) * 128 + (tx * 8)] = [180, 180, 180, 255];
        }
    }
    let too_many = dir.join("too_many.png");
    makenes::art_gen::write_preview_png(&too_many, 128, 32, &many, 1).unwrap();
    assert!(png_import::import_screen_art(&too_many, 0x0F).unwrap_err().contains("more than 48"));

    // 5. CLI `story` and `level` subcommands.
    assert!(cli::run_args(&os(&[
        "makenes", "story", "--wrap",
        "WELCOME, HERO? TAKE THE IRON KEY IN THIS HALL AND OPEN THE EAST GATE TO FACE THE LORD!"
    ])).unwrap());
    let tmpl_out = dir.join("tmpl.json");
    assert!(cli::run_args(&os(&["makenes", "story", "--template", "top-down", "--levels", "2"])).unwrap());
    assert!(cli::run_args(&os(&["makenes", "story", "--template", "shmup", "--levels", "2", "-o", tmpl_out.to_str().unwrap()])).unwrap());
    assert!(tmpl_out.exists());
    assert!(cli::run_args(&os(&["makenes", "story"])).is_err());
    let good_spec_p = dir.join("good_spec.json");
    let bad_spec_p = dir.join("bad_spec.json");
    let junk_spec_p = dir.join("junk_spec.json");
    fs::write(&good_spec_p, serde_json::to_string(&intro_sp).unwrap()).unwrap();
    fs::write(&bad_spec_p, serde_json::to_string(&sp).unwrap()).unwrap();
    fs::write(&junk_spec_p, "{not json").unwrap();
    assert!(cli::run_args(&os(&["makenes", "story", "--spec", good_spec_p.to_str().unwrap()])).unwrap());
    assert!(!cli::run_args(&os(&["makenes", "story", "--spec", bad_spec_p.to_str().unwrap()])).unwrap());
    assert!(cli::run_args(&os(&["makenes", "story", "--spec", junk_spec_p.to_str().unwrap()])).is_err());

    let lvl_txt = dir.join("gen_lv.txt");
    let lvl_json = dir.join("gen_lv.json");
    assert!(cli::run_args(&os(&["makenes", "level", "--genre", "platformer", "--levels", "2", "--screens", "2", "-o", lvl_txt.to_str().unwrap()])).unwrap());
    assert!(cli::run_args(&os(&["makenes", "level", "--genre", "racing", "--levels", "2", "--format", "json", "-o", lvl_json.to_str().unwrap()])).unwrap());
    assert!(cli::run_args(&os(&["makenes", "level", "--genre", "fighting", "--levels", "1"])).unwrap());
    assert!(cli::run_args(&os(&["makenes", "level", "--genre", "platformer", "--format", "xml"])).is_err());
    assert!(cli::run_args(&os(&["makenes", "level", "--genre", "platformer", "--lint", lvl_txt.to_str().unwrap()])).unwrap());
    let bad_lvl = dir.join("bad_lv.txt");
    fs::write(&bad_lvl, level::Level::generate_fighting(0, 0).to_ascii("fighting").replace('#', ".")).unwrap();
    assert!(!cli::run_args(&os(&["makenes", "level", "--genre", "fighting", "--lint", bad_lvl.to_str().unwrap()])).unwrap());

    // 6. MCP makenes_build surfaces non-empty level_issues and story_issues.
    let mcp_root = dir.join("mcp_issues");
    fs::create_dir_all(&mcp_root).unwrap();
    let mut issue_sp = spec::plan("cat platformer", Some(2));
    issue_sp.genre = "platformer".into();
    issue_sp.cutscenes = vec![
        story::CutsceneBeat { after_level: 1, flag_req: None, speaker: None, song: None, flag_set: Some(2), text: "HI".into() },
    ];
    let bad_plat_lv = "P...............................\n................................\n";
    fs::write(mcp_root.join("lv.txt"), bad_plat_lv).unwrap();
    let mut mcp_bad = spec::plan("cat platformer", Some(2));
    mcp_bad.cutscenes = issue_sp.cutscenes;
    fs::write(mcp_root.join("sp.json"), serde_json::to_string(&mcp_bad).unwrap()).unwrap();
    let mcp_bad_val = serde_json::to_value(&mcp_bad).unwrap();
    let resp = mcp::handle_line_in_root(
        &json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"makenes_build",
            "arguments":{"spec":mcp_bad_val,"levels":"lv.txt","output":"out.nes"}}})
        .to_string(),
        &mcp_root,
    )
    .unwrap();
    // Missing exit fails parse; test valid parse with unreachable exit + unused flag.
    assert!(resp.contains("\"isError\":true"), "{resp}");
    let mut unreach = "P.....#.......X.\n".to_string();
    for _ in 0..13 {
        unreach.push_str("......#.........\n");
    }
    unreach.push_str("################\n");
    fs::write(mcp_root.join("lv2.txt"), unreach).unwrap();
    let resp2 = mcp::handle_line_in_root(
        &json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"makenes_build",
            "arguments":{"spec":mcp_bad_val,"levels":"lv2.txt","output":"out2.nes"}}})
        .to_string(),
        &mcp_root,
    )
    .unwrap();
    assert!(resp2.contains("level_issues") && resp2.contains("story_issues"), "{resp2}");
}

#[test]
fn audit_fixes_regression_and_coverage() {
    use makenes::{art, palette, rules};

    let dir = tmp_dir("audit_fixes");
    let mesen = validate::find_mesen().expect("Mesen 2 required");

    // 1. Rules emission accuracy.
    let mut td_sp = spec::plan("crypt explorer", Some(2));
    td_sp.genre = "top-down".into();
    td_sp.rules = Some(rules::GameRules {
        speed_preset: Some("slow".into()),
        ..Default::default()
    });
    let td_cfg = rules::emit_rules_config(&td_sp);
    assert!(td_cfg.contains("TD_SPD_INT = 1") && td_cfg.contains("TD_SPD_SUB = $00"), "{td_cfg}");
    assert!(td_cfg.contains("TD_DIAG_INT = 0") && td_cfg.contains("TD_DIAG_SUB = $B5"), "{td_cfg}");

    let mut sh_sp = spec::plan("star shooter", Some(2));
    sh_sp.genre = "shmup".into();
    sh_sp.rules = Some(rules::GameRules {
        fire_cooldown: Some(4),
        ..Default::default()
    });
    let sh_cfg = rules::emit_rules_config(&sh_sp);
    assert!(sh_cfg.contains("FIRE_CD_RAPID = 3") && sh_cfg.contains("FIRE_CD_SPREAD = 5"), "{sh_cfg}");

    let mut rc_sp = spec::plan("grand prix racing", Some(2));
    rc_sp.genre = "racing".into();
    rc_sp.rules = Some(rules::GameRules {
        top_speed: Some(56),
        ..Default::default()
    });
    let rc_cfg = rules::emit_rules_config(&rc_sp);
    assert!(rc_cfg.contains("TOP_SPEED = 56") && rc_cfg.contains("BOOST_SPEED = 72"), "{rc_cfg}");

    // 2. Palette dark trailing slot ($0F, not $20).
    let two_px = [[0x00, 0x00, 0x00, 255], [0xFF, 0xFF, 0xFF, 255], [0xBC, 0xBC, 0xBC, 255]];
    let (sub, _) = palette::extract_subpalette(&two_px, Some(0x0F));
    assert_eq!(sub[2], 0x0F, "unused trailing subpalette slot must stay dark $0F, got {sub:?}");

    // 3. Dedicated round basketball title emblem.
    assert_ne!(art::title_emblem("basketball"), art::title_emblem("football"));

    // 4. Story graph fixed-point reachability, unused_dialogue_genre, and custom level/room counts.
    let mut g_sp = spec::plan("cat platformer", Some(2));
    g_sp.dialogues = vec![story::DialogueEntry {
        room: 0,
        flag_req: None,
        flag_set: Some(0),
        text: "HI".into(),
    }];
    let g_issues = story::analyze_story_graph(&g_sp);
    assert!(g_issues.iter().any(|i| i.kind == "unused_dialogue_genre"), "{g_issues:?}");

    let mut cyc_sp = spec::plan("crypt explorer", Some(2));
    cyc_sp.genre = "top-down".into();
    cyc_sp.screens = 2;
    cyc_sp.dialogues = vec![
        story::DialogueEntry { room: 0, flag_req: Some(1), flag_set: Some(2), text: "A".into() },
        story::DialogueEntry { room: 0, flag_req: Some(2), flag_set: Some(1), text: "B".into() },
    ];
    let cyc_issues = story::analyze_story_graph(&cyc_sp);
    let unreach_n = cyc_issues.iter().filter(|i| i.kind == "unreachable_dialogue").count();
    assert_eq!(unreach_n, 2, "{cyc_issues:?}");

    let mut cut_sp = spec::plan("cat platformer", Some(4));
    cut_sp.cutscenes = vec![story::CutsceneBeat {
        after_level: 3,
        flag_req: None,
        speaker: Some("CAT".into()),
        song: None,
        flag_set: None,
        text: "LATE".into(),
    }];
    assert!(story::analyze_story_graph_for_levels(&cut_sp, 2, 1).iter().any(|i| i.kind == "cutscene_after_end"));

    // 5. Campaign platformer boss grounded (never over pit) across seeds 0..20, and M platform exit support.
    for seed in 0..20u64 {
        let lv = level::Level::generate_campaign_level("platformer", seed, 2, 3, 4, true);
        let mut bosses = 0usize;
        for &(ec, er_raw) in &lv.ents {
            if (er_raw & 0xE0) == 0x20 {
                bosses += 1;
                let r = (er_raw & 0x1F) as usize;
                assert_ne!(lv.grid[ec as usize][r + 1], 0, "seed {seed} placed boss over pit at ({ec},{r})");
            }
        }
        assert!(bosses > 0, "seed {seed} missing final boss");
    }
    let mut mp_txt = String::new();
    for r in 0..15 {
        let mut row = vec![b'.'; 32];
        if r == 11 {
            row[1] = b'P';
            row[29] = b'X';
        }
        if r == 12 {
            row[..9].fill(b'#');
            row[14] = b'M';
            row[20..32].fill(b'#');
        }
        mp_txt.push_str(std::str::from_utf8(&row).unwrap());
        mp_txt.push('\n');
    }
    let mp_lv = level::Level::parse_many(&mp_txt, "platformer").unwrap();
    let mp_issues = level::lint_levels_for_genre(&mp_lv, "platformer", None);
    assert!(!mp_issues.iter().any(|i| i.kind == "unreachable_exit"), "{mp_issues:?}");
    let no_m_txt = mp_txt.replace('M', ".");
    let no_m_lv = level::Level::parse_many(&no_m_txt, "platformer").unwrap();
    let no_m_issues = level::lint_levels_for_genre(&no_m_lv, "platformer", None);
    assert!(no_m_issues.iter().any(|i| i.kind == "unreachable_exit"), "{no_m_issues:?}");
    let mut oob_m = mp_lv[0].clone();
    oob_m.ents.push((5, 15 | 0x60));
    let _ = level::lint_levels_for_genre(&[oob_m], "platformer", None);

    // 6. CLI genre validation errors.
    assert!(cli::run_args(&os(&["makenes", "story", "--template", "badgenre"])).is_err());
    assert!(cli::run_args(&os(&["makenes", "level", "--genre", "badgenre"])).is_err());

    // 7. MCP makenes_story and makenes_level full branch coverage.
    let mcp_root = dir.join("mcp");
    fs::create_dir_all(&mcp_root).unwrap();
    let call_mcp = |name: &str, args: serde_json::Value| -> String {
        mcp::handle_line_in_root(
            &json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":name,"arguments":args}}).to_string(),
            &mcp_root,
        )
        .unwrap()
    };
    let sw = call_mcp("makenes_story", json!({"wrap":"HELLO WORLD! OPEN THE NORTH GATE AND FIND THE IRON KEY TO DEFEAT THE SHADOW LORD IN THE FINAL HALL TODAY."}));
    assert!(sw.contains("pages") && sw.contains("\\n"), "{sw}");
    let sw_outer: serde_json::Value = serde_json::from_str(&sw).unwrap();
    let sw_inner: serde_json::Value = serde_json::from_str(sw_outer["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(sw_inner["pages"].as_array().unwrap().len(), 2, "{sw_inner}");
    assert!(call_mcp("makenes_story", json!({"wrap":"bad lowercase"})).contains("\"isError\":true"));
    assert!(call_mcp("makenes_story", json!({"template":"top-down","levels":2})).contains("dialogues"));
    assert!(call_mcp("makenes_story", json!({"template":"nope"})).contains("\"isError\":true"));
    assert!(call_mcp("makenes_story", json!({})).contains("\"isError\":true"));
    assert!(call_mcp("makenes_story", json!({"spec":"not-an-object"})).contains("\"isError\":true"));
    let mut bad_val_sp = spec::plan("cat platformer", Some(2));
    bad_val_sp.title = "bad lowercase title".into();
    assert!(call_mcp("makenes_story", json!({"spec": bad_val_sp})).contains("\"isError\":true"));
    let clean_sp = spec::plan("cat platformer", Some(2));
    assert!(call_mcp("makenes_story", json!({"spec": clean_sp})).contains("\\\"passed\\\":true"));
    assert!(call_mcp("makenes_story", json!({"spec": g_sp})).contains("\\\"passed\\\":false"));

    assert!(call_mcp("makenes_level", json!({"genre":"nope"})).contains("\"isError\":true"));
    let lv_def = call_mcp("makenes_level", json!({"levels":1,"screens":2,"seed":3,"room_cols":2}));
    assert!(lv_def.contains("\\\"format\\\":\\\"txt\\\""), "{lv_def}");
    let lv_json = call_mcp("makenes_level", json!({"genre":"racing","levels":1,"format":"json","output":"race.json"}));
    assert!(lv_json.contains("race.json") && mcp_root.join("race.json").is_file(), "{lv_json}");
    assert!(call_mcp("makenes_level", json!({"genre":"platformer","format":"xml"})).contains("\"isError\":true"));
    assert!(call_mcp("makenes_level", json!({"genre":"platformer","output":"../escape.txt"})).contains("\"isError\":true"));
    let blocker = mcp_root.join("blocker");
    fs::write(&blocker, "x").unwrap();
    assert!(call_mcp("makenes_level", json!({"genre":"platformer","output":"blocker/sub.txt"})).contains("\"isError\":true"));
    fs::write(mcp_root.join("mp.txt"), &mp_txt).unwrap();
    assert!(call_mcp("makenes_level", json!({"genre":"platformer","lint":"mp.txt"})).contains("\\\"passed\\\":true"));
    fs::write(mcp_root.join("no_m.txt"), &no_m_txt).unwrap();
    let bad_lint = call_mcp("makenes_level", json!({"genre":"platformer","lint":"no_m.txt"}));
    assert!(bad_lint.contains("\\\"passed\\\":false") && bad_lint.contains("unreachable_exit"), "{bad_lint}");
    assert!(call_mcp("makenes_level", json!({"genre":"platformer","lint":"missing.txt"})).contains("\"isError\":true"));

    // Same level and geometry, different 8.8 velocities. The exit and its
    // platform require three tiles of rise, beyond the low jump's apex.
    let ledge = concat!(
        ".......X........\n",
        "......===.......\n",
        "................\n",
        "..P.............\n",
        "################\n",
    );
    let ledge_path = mcp_root.join("ledge.txt");
    fs::write(&ledge_path, ledge).unwrap();
    let spec_path = mcp_root.join("physics.json");
    let mut physics = spec::plan("cat platformer", Some(71));
    physics.levels = 1;
    let lint_args = os(&["makenes", "level", "--spec", spec_path.to_str().unwrap(),
        "--lint", ledge_path.to_str().unwrap()]);
    assert!(cli::run_args(&os(&["makenes", "level", "--lint", ledge_path.to_str().unwrap()])).unwrap());
    for (jump, gravity, reachable) in [("low", 80, false), ("normal", 80, true),
        ("normal", 120, false), ("moon", 120, true), ("high", 40, true)] {
        physics.rules = Some(rules::GameRules {
            jump_power: Some(jump.into()), gravity: Some(gravity), ..Default::default()
        });
        fs::write(&spec_path, serde_json::to_vec(&physics).unwrap()).unwrap();
        assert_eq!(cli::run_args(&lint_args).unwrap(), reachable, "{jump} {gravity}");
        let checked = call_mcp("makenes_level", json!({"spec":physics,"lint":"ledge.txt"}));
        assert!(checked.contains(&format!("\\\"passed\\\":{reachable}")), "{checked}");
        let parsed = level::Level::parse_many(ledge, "platformer").unwrap();
        let built = build::build_rom(&physics, Some(parsed), None).unwrap();
        assert_eq!(built.level_issues.is_empty(), reachable, "{:?}", built.level_issues);
        if !reachable {
            assert!(built.level_issues.iter().any(|s| s.contains("unreachable_exit")));
            assert!(built.level_issues.iter().any(|s| s.contains("unreachable_platform")));
        }
    }
    fs::write(&spec_path, "invalid").unwrap();
    assert!(cli::run_args(&lint_args).is_err());
    assert!(call_mcp("makenes_level", json!({"spec":42})).contains("\"isError\":true"));
    assert!(call_mcp("makenes_level", json!({"spec":physics,"genre":"platformer"})).contains("\"isError\":true"));
    physics.levels = 0;
    assert!(call_mcp("makenes_level", json!({"spec":physics})).contains("\"isError\":true"));

    // 8. End-to-end Mesen 2 smoke builds for modified engine paths.
    let write_and_validate = |tag: &str, sp: &spec::GameSpec| -> (PathBuf, validate::ValidationReport) {
        let out = build::build_rom(sp, None, None).unwrap_or_else(|e| panic!("{tag} build failed: {e}"));
        let rom_p = dir.join(format!("{tag}.nes"));
        let dbg_p = dir.join(format!("{tag}.dbg"));
        fs::write(&rom_p, &out.rom).unwrap();
        fs::write(&dbg_p, &out.dbg).unwrap();
        let rep = validate::validate_rom_with_mesen(
            &rom_p, Some(&out.dbg), Some(sp), Some(out.bg_tiles), &sp.genre, None, Some(&mesen),
        ).unwrap();
        assert!(rep.passed, "{tag} validation failed: {:?}", rep.checks);
        (rom_p, rep)
    };

    let mut hp5_sp = spec::plan("cat platformer", Some(2));
    hp5_sp.rules = Some(rules::GameRules {
        player_hp: Some(5),
        win_score_thousands: Some(1),
        ..Default::default()
    });
    hp5_sp.cutscenes = vec![story::CutsceneBeat {
        after_level: 0,
        flag_req: None,
        speaker: Some("CAT".into()),
        song: None,
        flag_set: None,
        text: "PAGE ONE OF THIS LONG INTRO! PAGE TWO CONTINUES THE QUEST! PAGE THREE WARNS THE HERO! PAGE FOUR BEGINS NOW.".into(),
    }];
    let (hp5_rom, hp5_val) = write_and_validate("hp5", &hp5_sp);
    assert!(hp5_val.metrics.as_ref().unwrap().max_scanline_sprites <= 8);
    let prev_png = dir.join("hp5_prev.png");
    let prev_ok = preview::capture_preview_with_replay(
        &hp5_rom, &prev_png, preview::PreviewFormat::Png, "platformer", 1, None, Some(&mesen),
    ).unwrap();
    assert!(prev_ok.bytes > 0);
    let short_replay = validate::ReplaySpec {
        frames: 20,
        inputs: vec![validate::ReplaySegment { from: 10, to: 15, buttons: vec!["start".into()] }],
        inputs_p2: vec![validate::ReplaySegment { from: 10, to: 15, buttons: vec!["right".into()] }],
        assertions: vec![],
        watch: vec![],
        expect: validate::ReplayExpect::default(),
    };
    let short_gif = dir.join("short.gif");
    let short_ok = preview::capture_preview_with_replay(
        &hp5_rom, &short_gif, preview::PreviewFormat::Gif, "platformer", 2, Some(&short_replay), Some(&mesen),
    ).unwrap();
    assert!(short_ok.bytes > 0);

    let mut f24_sp = spec::plan("dojo fighter", Some(2));
    f24_sp.genre = "fighting".into();
    f24_sp.rules = Some(rules::GameRules { fighter_hp: Some(24), ..Default::default() });
    let _ = write_and_validate("f24", &f24_sp);

    let _ = write_and_validate("td_slow", &td_sp);

    let mut p3_sp = spec::plan("neon highway", Some(2));
    p3_sp.genre = "pseudo3d".into();
    p3_sp.mapper = "mmc3".into();
    p3_sp.rules = Some(rules::GameRules { total_laps: Some(1), ..Default::default() });
    let _ = write_and_validate("p3", &p3_sp);
}


#[test]
fn replay_campaign_progression_and_controller_modes() {
    let dir = tmp_dir("progression");

    // An empty, flat, two-stage campaign isolates real exit/cutscene/ending transitions.
    let mut sp = spec::plan("simple cat platformer", Some(1));
    sp.levels = 2;
    sp.enemies.clear();
    sp.cutscenes = vec![story::CutsceneBeat {
        after_level: 1,
        flag_req: None,
        speaker: None,
        song: None,
        flag_set: Some(3),
        text: "NEXT STAGE!".into(),
    }];
    let row = "..P.....X.......................";
    let raw = format!("{row}\n################################\n");
    let stages = level::Level::parse_many(&format!("{raw}---\n{raw}"), "platformer").unwrap();
    let built = build::build_rom(&sp, Some(stages), None).unwrap();
    let rom = dir.join("campaign.nes");
    fs::write(&rom, &built.rom).unwrap();
    let replay = validate::parse_replay(r#"{
        "frames": 360,
        "inputs": [
            {"from":15,"to":20,"buttons":["start"]},
            {"from":35,"to":135,"buttons":["right"]},
            {"from":180,"to":185,"buttons":["a"]},
            {"from":210,"to":320,"buttons":["right"]}
        ],
        "assertions":[
            {"frame":150,"symbol":"level","equals":1},
            {"frame":150,"symbol":"state","equals":6},
            {"frame":350,"symbol":"level","equals":2},
            {"frame":350,"symbol":"state","equals":5}
        ],
        "expect":{"level_at_least":2,"state_in":[5],"max_lag":0,"max_sprites":8}
    }"#).unwrap();
    let result = validate::validate_replay(&rom, Some(&built.dbg), &replay).unwrap();
    assert_eq!(result.status, "pass", "{result:?}");
    let mut wrong = replay.clone();
    wrong.assertions[0].equals = 0;
    let failed = validate::validate_replay(&rom, Some(&built.dbg), &wrong).unwrap();
    assert_eq!(failed.status, "fail", "{failed:?}");
    assert!(failed.detail.contains("frame 150: level="));
    assert!(validate::validate_replay(&rom, None, &replay).is_err());
    // Reject ROM labels and unreasonable assertion schedules.
    wrong.assertions[0].symbol = "main_loop".into();
    assert!(validate::validate_replay(&rom, Some(&built.dbg), &wrong).is_err());
    assert!(validate::parse_replay(r#"{"frames":10,"assertions":[{"frame":0,"symbol":"state","equals":1}]}"#).is_err());
    assert!(validate::parse_replay(r#"{"frames":10,"assertions":[{"frame":11,"symbol":"state","equals":1}]}"#).is_err());
    assert!(validate::parse_replay(&json!({"frames":10,"assertions":vec![json!({"frame":1,"symbol":"state","equals":1});129]}).to_string()).is_err());
    // A zero-valued expectation still requires a real symbol observation.
    let no_symbols = validate::parse_replay(r#"{"frames":20,"expect":{"min_score":0,"level_at_least":0}}"#).unwrap();
    let absent = validate::validate_replay(&rom, None, &no_symbols).unwrap();
    assert_eq!(absent.status, "fail");
    assert!(absent.detail.contains("score=None") && absent.detail.contains("level=None"));

    // Port 2 B changes the selected defender only when 2P mode was selected.
    let sports = spec::plan("basketball", Some(7));
    let built = build::build_rom(&sports, None, None).unwrap();
    let rom = dir.join("basketball.nes");
    fs::write(&rom, &built.rom).unwrap();
    for two_player in [false, true] {
        let mut input = vec![json!({"from":20,"to":25,"buttons":["start"]})];
        if two_player {
            input.insert(0, json!({"from":12,"to":14,"buttons":["select"]}));
        }
        let replay = validate::parse_replay(&json!({
            "frames":100,"inputs":input,
            "inputs_p2":[{"from":60,"to":65,"buttons":["b"]}],
            "assertions":[
                {"frame":63,"symbol":"joy2_cur","equals":64},
                {"frame":80,"symbol":"two_player","equals":u8::from(two_player)},
                {"frame":80,"symbol":"def_idx","equals":if two_player {4} else {3}}
            ],
            "expect":{"state_in":[1]}
        }).to_string()).unwrap();
        let result = validate::validate_replay(&rom, Some(&built.dbg), &replay).unwrap();
        assert_eq!(result.status, "pass", "2P={two_player}: {result:?}");
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn mmc3_stage_checkpoint_resume_and_new_game() {
    let dir = tmp_dir("sram_resume");
    let mesen = validate::find_mesen().expect("Mesen is required for checkpoint tests");
    // Exercise each engine's actual SRAM/6502 path, not a Rust save-format mock.
    for genre in ["platformer", "top-down", "shmup", "racing", "fighting", "pseudo3d", "football", "basketball"] {
        let mut sp = spec::plan(genre, Some(17));
        sp.genre = genre.into();
        sp.mapper = "mmc3".into();
        sp.levels = 2;
        sp.cutscenes.clear();
        let built = build::build_rom(&sp, None, None).unwrap();
        let rom = dir.join(format!("{genre}.nes"));
        let script = dir.join(format!("{genre}.lua"));
        let result = dir.join(format!("{genre}.txt"));
        fs::write(&rom, &built.rom).unwrap();
        let syms = validate::parse_dbg_symbols(&built.dbg);
        let lua = format!(r#"
local f = 0
local function ram(a) return emu.read(a, emu.memType.nesInternalRam) end
local function save(a) return emu.read(a, emu.memType.nesSaveRam) end
local function put(a, v) emu.write(a, v, emu.memType.nesSaveRam) end
local function checksum()
  local v = 0x5a
  for i = 0, 14 do v = ((v ~ save(i)) + 0x13) & 0xff end
  return v
end
local function finish(msg, code)
  local out = assert(io.open("{path}", "w"))
  out:write(msg)
  out:close()
  emu.stop(code)
end
local function assert_stage(stage, flag)
  if ram({state}) ~= 1 or ram({level}) ~= stage or ram({flags}) ~= flag
    or save(6) ~= stage or save(7) ~= flag or save(15) ~= checksum() then
    finish("expected stage "..stage.." flag "..flag.." got state "..ram({state})..
      " level "..ram({level}).." flag "..ram({flags}).." SRAM stage "..save(6)..
      " SRAM flag "..save(7).." SRAM checksum "..save(15).." expected checksum "..checksum(), 1)
    return false
  end
  return true
end
emu.addEventCallback(function()
  local inp = {{}}
  if (f >= 25 and f <= 29) or (f >= 155 and f <= 159) or (f >= 285 and f <= 289) then
    inp.b = true
  end
  if f >= 335 and f <= 339 then inp.start = true end
  emu.setInput(inp, 0, 0)
end, emu.eventType.inputPolled)
emu.addEventCallback(function()
  f = f + 1
  if f == 6 then
    -- A valid older-format checkpoint with stage 2 and story flag 3.
    for i = 0, 15 do put(i, 0) end
    put(0, 0x4d); put(1, 0x4e); put(6, 1); put(7, 8); put(15, checksum())
  elseif f == 90 then
    if not assert_stage(1, 8) then return end
  elseif f == 110 then
    -- This time the ROM itself produced the saved record.
    emu.reset()
  elseif f == 220 then
    if not assert_stage(1, 8) then return end
  elseif f == 240 then
    -- A checksum error must never route the title to a stage.
    put(15, save(15) ~ 1)
    emu.reset()
  elseif f == 320 then
    if ram({state}) ~= 0 then finish("corrupt checkpoint accepted", 1); return end
  elseif f == 400 then
    if assert_stage(0, 0) then finish("pass", 0) end
  end
end, emu.eventType.endFrame)
"#, path = result.display(), state = syms["state"], level = syms["level"], flags = syms["story_flags"]);
        fs::write(&script, lua).unwrap();
        let out = validate::mesen_command(&mesen, &rom, &script, &dir.join(format!("xdg_{genre}")))
            .output().unwrap();
        let message = fs::read_to_string(&result).unwrap_or_else(|_| format!("no metrics: stdout={} stderr={}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)));
        assert_eq!(message, "pass", "{genre}: {message}");
        assert!(out.status.success(), "{genre}: {out:?}");
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn sports_opponents_and_possession() {
    let dir = tmp_dir("sports_opponents");
    for genre in ["basketball", "football"] {
        let mut sp = spec::plan(genre, Some(7));
        sp.cutscenes.clear();
        let built = build::build_rom(&sp, None, None).unwrap();
        let rom = dir.join(format!("{genre}.nes"));
        fs::write(&rom, &built.rom).unwrap();
        let run = |raw: serde_json::Value| {
            let replay = validate::parse_replay(&raw.to_string()).unwrap();
            let result = validate::validate_replay(&rom, Some(&built.dbg), &replay).unwrap();
            assert_eq!(result.status, "pass", "{genre}: {result:?}");
        };
        if genre == "basketball" {
            // Miss five early releases. The CPU has to earn ten points on court.
            let mut shots = vec![json!({"from":15,"to":20,"buttons":["start"]})];
            for i in 0..5 {
                shots.push(json!({"from":35+360*i,"to":37+360*i,"buttons":["a"]}));
            }
            run(json!({
                "frames":1800,"inputs":shots,
                "assertions":[
                    {"frame":160,"symbol":"sports_side","equals":1},
                    {"frame":315,"symbol":"bb_cpu_pts","equals":2},
                    {"frame":1760,"symbol":"state","equals":3},
                    {"frame":1760,"symbol":"next_state","equals":0},
                    {"frame":1760,"symbol":"bb_cpu_pts","equals":10},
                    {"frame":1760,"symbol":"bb_p1_pts","equals":0},
                    {"frame":1760,"symbol":"level","equals":0}
                ],"expect":{"state_in":[3],"max_lag":0,"max_sprites":8}
            }));
            // P1 can run alongside the CPU and contest its release.
            run(json!({
                "frames":330,"inputs":[
                    {"from":15,"to":20,"buttons":["start"]},
                    {"from":35,"to":37,"buttons":["a"]},
                    {"from":110,"to":270,"buttons":["right"]}
                ],"assertions":[
                    {"frame":260,"symbol":"shot_active","equals":1},
                    {"frame":260,"symbol":"shot_sweet","equals":0},
                    {"frame":310,"symbol":"bb_cpu_pts","equals":0}
                ]
            }));
            // A second human now attacks with the same meter as P1.
            run(json!({
                "frames":270,"inputs":[
                    {"from":12,"to":14,"buttons":["select"]},
                    {"from":20,"to":25,"buttons":["start"]},
                    {"from":35,"to":37,"buttons":["a"]}
                ],"inputs_p2":[{"from":160,"to":177,"buttons":["a"]}],
                "assertions":[
                    {"frame":170,"symbol":"sports_side","equals":1},
                    {"frame":240,"symbol":"bb_cpu_pts","equals":3},
                    {"frame":240,"symbol":"bb_p1_pts","equals":0}
                ]
            }));
            // A shot clock violation hands the ball over without awarding points.
            run(json!({
                "frames":1510,"inputs":[{"from":15,"to":20,"buttons":["start"]}],
                "assertions":[
                    {"frame":1430,"symbol":"sports_side","equals":0},
                    {"frame":1490,"symbol":"sports_side","equals":1},
                    {"frame":1490,"symbol":"bb_cpu_pts","equals":0}
                ]
            }));
        } else {
            // A human opponent calls the next play, runs it and scores.
            run(json!({
                "frames":610,"inputs":[
                    {"from":12,"to":14,"buttons":["select"]},
                    {"from":20,"to":25,"buttons":["start"]},
                    {"from":35,"to":225,"buttons":["a","right","up"]}
                ],"inputs_p2":[{"from":330,"to":520,"buttons":["a","right","up"]}],
                "assertions":[
                    {"frame":310,"symbol":"sports_side","equals":1},
                    {"frame":310,"symbol":"fb_cpu_pts","equals":0},
                    {"frame":540,"symbol":"fb_cpu_pts","equals":7},
                    {"frame":590,"symbol":"sports_side","equals":0},
                    {"frame":590,"symbol":"p1_pts","equals":7}
                ],"expect":{"state_in":[1],"min_score":7,"max_lag":0,"max_sprites":8}
            }));
            // A forward pass must travel while airborne and reach a receiver.
            run(json!({
                "frames":115,"inputs":[
                    {"from":15,"to":20,"buttons":["start"]},
                    {"from":35,"to":38,"buttons":["a"]},
                    {"from":50,"to":52,"buttons":["b"]}
                ],"assertions":[
                    {"frame":65,"symbol":"ball_owner","equals":255},
                    {"frame":105,"symbol":"ball_owner","equals":2},
                    {"frame":105,"symbol":"ball_x_hi","equals":1}
                ]
            }));
        }
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn sports_match_targets_fit_the_hud_and_control_victory() {
    use makenes::rules::GameRules;
    let dir = tmp_dir("sports_goals");
    let mut other = spec::plan("cat platformer", None);
    other.rules = Some(GameRules { match_points: Some(8), ..Default::default() });
    assert!(other.validate().unwrap_err().contains("match_points"));

    for (genre, target, max_target) in [("basketball", 3, 97), ("football", 6, 94)] {
        let mut sp = spec::plan(genre, Some(7));
        sp.levels = 1;
        sp.cutscenes.clear();
        for goal in [0, max_target, max_target + 1, target] {
            sp.rules = Some(GameRules {
                match_points: Some(goal),
                td_points: (genre == "football").then_some(6),
                ..Default::default()
            });
            assert_eq!(sp.validate().is_ok(), goal > 0 && goal <= max_target);
        }
        let built = build::build_rom(&sp, None, None).unwrap();
        let rom = dir.join(format!("{genre}.nes"));
        fs::write(&rom, &built.rom).unwrap();
        let play = if genre == "basketball" {
            json!({"from":40,"to":57,"buttons":["a"]})
        } else {
            json!({"from":35,"to":225,"buttons":["a","right","up"]})
        };
        let replay = validate::parse_replay(&json!({
            "frames":320,"inputs":[{"from":15,"to":20,"buttons":["start"]},play],
            "expect":{"state_in":[5],"level_at_least":1,"min_score":target,"max_lag":0,"max_sprites":8}
        }).to_string()).unwrap();
        let result = validate::validate_replay(&rom, Some(&built.dbg), &replay).unwrap();
        assert_eq!(result.status, "pass", "{genre}: {result:?}");

        if genre == "basketball" {
            // With the same target a single P2 three-pointer must end P1's run.
            let away = validate::parse_replay(r#"{
                "frames":290,
                "inputs":[
                    {"from":12,"to":14,"buttons":["select"]},
                    {"from":20,"to":25,"buttons":["start"]},
                    {"from":35,"to":37,"buttons":["a"]}
                ],
                "inputs_p2":[{"from":160,"to":177,"buttons":["a"]}],
                "assertions":[
                    {"frame":260,"symbol":"bb_cpu_pts","equals":3},
                    {"frame":260,"symbol":"level","equals":0},
                    {"frame":260,"symbol":"next_state","equals":0}
                ],
                "expect":{"state_in":[3],"max_lag":0,"max_sprites":8}
            }"#).unwrap();
            let result = validate::validate_replay(&rom, Some(&built.dbg), &away).unwrap();
            assert_eq!(result.status, "pass", "{result:?}");
        }
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn fighting_timeout_and_second_controller_match_win() {
    let dir = tmp_dir("fight_clock");
    let mut sp = spec::plan("fighting tournament", Some(12));
    sp.rules = Some(makenes::rules::GameRules {
        fighter_hp: Some(8),
        round_seconds: Some(30),
        ..Default::default()
    });
    let built = build::build_rom(&sp, None, None).unwrap();
    let rom = dir.join("versus.nes");
    fs::write(&rom, &built.rom).unwrap();

    // P2 lands one fireball and wins on time with P1 still standing.
    // A second spent playing at 00 would leave the ROM in ST_PLAY at frame 1850.
    // In round two, three fireballs win by knockout and end P1's run.
    let replay = validate::parse_replay(r#"{
        "frames":2280,
        "inputs":[
            {"from":12,"to":14,"buttons":["select"]},
            {"from":20,"to":23,"buttons":["start"]}
        ],
        "inputs_p2":[
            {"from":60,"to":63,"buttons":["a","b"]},
            {"from":1950,"to":1953,"buttons":["a","b"]},
            {"from":2015,"to":2018,"buttons":["a","b"]},
            {"from":2080,"to":2083,"buttons":["a","b"]}
        ],
        "assertions":[
            {"frame":45,"symbol":"two_player","equals":1},
            {"frame":45,"symbol":"timer_bcd","equals":48},
            {"frame":1800,"symbol":"timer_bcd","equals":1},
            {"frame":1800,"symbol":"state","equals":1},
            {"frame":1850,"symbol":"timer_bcd","equals":0},
            {"frame":1850,"symbol":"state","equals":2},
            {"frame":1850,"symbol":"fight_hp1","equals":5},
            {"frame":1850,"symbol":"fight_hp2","equals":8},
            {"frame":1850,"symbol":"f_wins","equals":0},
            {"frame":1920,"symbol":"fight_round","equals":2},
            {"frame":1920,"symbol":"fight_hp1","equals":8},
            {"frame":1920,"symbol":"timer_bcd","equals":48},
            {"frame":2150,"symbol":"fight_hp1","equals":0},
            {"frame":2150,"symbol":"state","equals":2},
            {"frame":2205,"symbol":"state","equals":7},
            {"frame":2270,"symbol":"level","equals":0}
        ],
        "expect":{"state_in":[0],"max_lag":0,"max_sprites":8}
    }"#).unwrap();
    let result = validate::validate_replay(&rom, Some(&built.dbg), &replay).unwrap();
    assert_eq!(result.status, "pass", "{result:?}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn shooter_retries_a_boss_when_the_enemy_table_is_full() {
    let dir = tmp_dir("boss_queue");
    let sp = spec::plan("space shooter", Some(9));
    // All four saucers are still on screen when the boss column streams in.
    // With no shots fired, the player must stay in the fight past the normal exit.
    let stage = level::Level {
        grid: vec![[0; level::ROWS]; 32],
        start: (2, 7),
        ents: vec![(12, 4), (13, 5), (14, 10), (15, 11), (30, 0x20 | 7)],
    };
    let built = build::build_rom(&sp, Some(vec![stage]), None).unwrap();
    let rom = dir.join("wave.nes");
    fs::write(&rom, &built.rom).unwrap();
    let replay = validate::parse_replay(r#"{
        "frames":320,
        "inputs":[{"from":15,"to":20,"buttons":["start"]}],
        "assertions":[
            {"frame":245,"symbol":"boss_pending","equals":1},
            {"frame":245,"symbol":"spawn_idx","equals":4},
            {"frame":245,"symbol":"cam_lo","equals":208},
            {"frame":300,"symbol":"boss_pending","equals":0},
            {"frame":300,"symbol":"spawn_idx","equals":5},
            {"frame":300,"symbol":"boss_idx","equals":0},
            {"frame":300,"symbol":"e_hp","equals":8},
            {"frame":300,"symbol":"cur_song","equals":2},
            {"frame":300,"symbol":"cam_lo","equals":208},
            {"frame":300,"symbol":"level","equals":0}
        ],
        "expect":{"state_in":[1],"max_lag":0,"max_sprites":8}
    }"#).unwrap();
    let result = validate::validate_replay(&rom, Some(&built.dbg), &replay).unwrap();
    assert_eq!(result.status, "pass", "{result:?}");
    let _ = fs::remove_dir_all(&dir);
}

#[path = "support/mechanics.rs"]
mod mechanics;
#[path = "support/iteration.rs"]
mod iteration;

#[path = "support/expansion.rs"]
mod expansion;


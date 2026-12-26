use nes_forge::{build, chr, cli, hardware, level, mcp, music, png_import, preview, spec, story, validate};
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
    let mut g2d = vec![[nes_forge::art::TD_WALL; level::ROWS]; 64];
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
    g2d[58][7] = nes_forge::art::TD_EXIT;
    let lv2d = level::Level { grid: g2d.clone(), ents: vec![], start: (3, 7) };
    assert!(level::lint_topdown_with_rooms(&lv2d, 0, Some(2)).is_empty());
    // Also traverse south-to-north (room 2 -> room 0) and cover room 1 -> room 3 transition.
    g2d[5][7] = nes_forge::art::TD_EXIT;
    let lv2d_north = level::Level { grid: g2d, ents: vec![], start: (39, 7) };
    assert!(level::lint_topdown_with_rooms(&lv2d_north, 0, Some(2)).is_empty());

    // 4. src/validate.rs: parse_replay errors + validate_replay_with_mesen branches.
    assert!(validate::parse_replay("{bad").is_err());
    assert!(validate::parse_replay(r#"{"frames":0}"#).is_err());
    assert!(validate::parse_replay(r#"{"frames":7201}"#).is_err());
    assert!(validate::parse_replay(r#"{"frames":10,"inputs":[{"from":6,"to":5,"buttons":["a"]}]}"#).is_err());
    assert!(validate::parse_replay(r#"{"frames":10,"inputs":[{"from":0,"to":12,"buttons":["a"]}]}"#).is_err());
    assert!(validate::parse_replay(r#"{"frames":10,"inputs":[{"from":0,"to":5,"buttons":["turbo"]}]}"#).is_err());
    let valid_rep = validate::parse_replay(
        r#"{"frames":20,"inputs":[{"from":1,"to":5,"buttons":["START"]}],"expect":{"max_lag":0,"max_sprites":8,"min_apu_writes":1,"visual_change":true}}"#,
    )
    .unwrap();
    assert_eq!(valid_rep.inputs[0].buttons, vec!["start"]);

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
        },
    };
    let fail_chk = validate::validate_replay_with_mesen(&rom_path, Some(&built.dbg), &strict_rep, Some(&fake_fail)).unwrap();
    assert_eq!(fail_chk.status, "fail");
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
        "nes-forge", "build", "--idea", "cat platformer", "--music", bad_music_path.to_str().unwrap(),
        "-o", cli_rom.to_str().unwrap(),
    ]))
    .is_err());
    assert!(cli::run_args(&os(&[
        "nes-forge", "build", "--idea", "cat platformer", "--music", music_path.to_str().unwrap(),
        "--replay", pass_rp.to_str().unwrap(), "-o", cli_rom.to_str().unwrap(),
    ]))
    .unwrap());
    assert!(!cli::run_args(&os(&[
        "nes-forge", "build", "--idea", "cat platformer", "--music", music_path.to_str().unwrap(),
        "--replay", fail_rp.to_str().unwrap(), "-o", cli_rom.to_str().unwrap(),
    ]))
    .unwrap());
    assert!(cli::run_args(&os(&[
        "nes-forge", "validate", cli_rom.to_str().unwrap(), "--genre", "platformer",
        "--replay", pass_rp.to_str().unwrap(),
    ]))
    .unwrap());
    assert!(!cli::run_args(&os(&[
        "nes-forge", "validate", cli_rom.to_str().unwrap(), "--genre", "platformer",
        "--replay", fail_rp.to_str().unwrap(),
    ]))
    .unwrap());

    // 6. src/mcp.rs: music (ok + invalid JSON + escape err) and replay (pass + fail + err).
    let r_bm_ok = mcp::handle_line_in_root(
        &json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"nes_forge_build","arguments":{"idea":"cat","music":"music.json","output":"mcp_m.nes"}}}).to_string(),
        &dir,
    )
    .unwrap();
    assert!(r_bm_ok.contains("\"isError\":false"), "{r_bm_ok}");
    let r_bm_bad = mcp::handle_line_in_root(
        &json!({"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"nes_forge_build","arguments":{"idea":"cat","music":"bad_music.json","output":"mcp_m3.nes"}}}).to_string(),
        &dir,
    )
    .unwrap();
    assert!(r_bm_bad.contains("\"isError\":true"), "{r_bm_bad}");
    let r_bm_err = mcp::handle_line_in_root(
        &json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"nes_forge_build","arguments":{"idea":"cat","music":"../nope.json","output":"mcp_m2.nes"}}}).to_string(),
        &dir,
    )
    .unwrap();
    assert!(r_bm_err.contains("\"isError\":true"), "{r_bm_err}");
    let r_vr_ok = mcp::handle_line_in_root(
        &json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"nes_forge_validate","arguments":{"rom":"mcp_m.nes","replay":"pass_replay.json"}}}).to_string(),
        &dir,
    )
    .unwrap();
    assert!(r_vr_ok.contains("\"isError\":false") && r_vr_ok.contains("emu_replay"), "{r_vr_ok}");
    let r_vr_fail = mcp::handle_line_in_root(
        &json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"nes_forge_validate","arguments":{"rom":"mcp_m.nes","replay":"fail_replay.json"}}}).to_string(),
        &dir,
    )
    .unwrap();
    assert!(r_vr_fail.contains("\\\"passed\\\": false") || r_vr_fail.contains("\"passed\":false"), "{r_vr_fail}");
    let r_vr_err = mcp::handle_line_in_root(
        &json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"nes_forge_validate","arguments":{"rom":"mcp_m.nes","replay":"../nope.json"}}}).to_string(),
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
        speaker: Some("ELDER".into()),
        song: Some(1),
        text: "YOU SURVIVED, KNIGHT? NOW DESCEND INTO THE INNER VAULT!".into(),
    };
    sp.cutscenes = vec![good_cut.clone(); story::MAX_CUTSCENES + 1];
    assert!(sp.validate().is_err());
    sp.cutscenes = vec![story::CutsceneBeat { after_level: 0, ..good_cut.clone() }];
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
            speaker: None,
            song: None,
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
    ];
    for (name, has_levels) in games {
        let base = Path::new("games").join(name);
        let spec_path = base.join("spec.json");
        let assets_path = base.join("assets");
        let music_path = base.join("music.json");
        let replay_path = base.join("replay.json");
        let rom_out = dir.join(format!("{name}.nes"));

        let mut args: Vec<String> = vec![
            "nes-forge".into(),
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
            "--validate".into(),
        ];
        if has_levels {
            args.push("--levels".into());
            args.push(base.join("levels.txt").to_str().unwrap().into());
        }
        let os_args: Vec<OsString> = args.iter().map(OsString::from).collect();
        let ok = cli::run_args(&os_args).unwrap_or_else(|e| panic!("showcase {name} build failed: {e}"));
        assert!(ok, "showcase {name} validation or replay failed");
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
        r#"{"frames":90,"inputs":[{"from":15,"to":20,"buttons":["start"]},{"from":35,"to":80,"buttons":["right"]}],"expect":{"min_unique_frames":2,"min_distinct_colors":2}}"#,
    )
    .unwrap();
    let chk_ok = validate::validate_replay(&rom, Some(&out.dbg), &rp_ok).unwrap();
    assert_eq!(chk_ok.status, "pass", "{}", chk_ok.detail);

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
        OsString::from("nes-forge"),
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

    // CLI validate --commit + MCP nes_forge_preview with strip & replay (ok + bad replay).
    let rep_path = dir.join("val.md");
    let val_ok = cli::run_args(&[
        OsString::from("nes-forge"),
        OsString::from("validate"),
        rom.clone().into_os_string(),
        OsString::from("--genre"),
        OsString::from("platformer"),
        OsString::from("--commit"),
        OsString::from("deadbeef"),
        OsString::from("--report"),
        rep_path.clone().into_os_string(),
    ])
    .unwrap();
    assert!(val_ok);
    assert!(fs::read_to_string(&rep_path).unwrap().contains("Commit: `deadbeef`"));

    let mcp_ok = mcp::handle_line_in_root(
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"nes_forge_preview","arguments":{"rom":"p.nes","output":"mcp_strip.png","format":"strip","replay":"rp.json","frames":4}}}"#,
        &dir,
    )
    .unwrap();
    assert!(mcp_ok.contains("\"isError\":false"), "{mcp_ok}");
    let mcp_bad = mcp::handle_line_in_root(
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"nes_forge_preview","arguments":{"rom":"p.nes","output":"bad.png","format":"strip","replay":"missing.json"}}}"#,
        &dir,
    )
    .unwrap();
    assert!(mcp_bad.contains("\"isError\":true"), "{mcp_bad}");

    // Bad replay file error in CLI preview.
    assert!(cli::run_args(&[
        OsString::from("nes-forge"),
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
fn milestone3_bench_coverage() {
    use nes_forge::bench;
    let dir = tmp_dir("m3_bench");

    // Suite validation errors.
    assert!(bench::parse_suite("{").is_err());
    assert!(bench::parse_suite(r#"{"name":"x","tasks":[]}"#).is_err());
    assert!(bench::parse_suite(r#"{"name":"x","tasks":[{"id":"a","title":"A","idea":"i","genre":"platformer"},{"id":"a","title":"B","idea":"i","genre":"platformer"}]}"#).is_err());
    assert!(bench::parse_suite(r#"{"name":"x","tasks":[{"id":"a","title":"A","idea":"i","genre":"chess"}]}"#).is_err());

    let suite = bench::parse_suite(
        r#"{"name":"mini","tasks":[
            {"id":"t_ok","title":"OK","idea":"platformer cat","genre":"platformer","mapper":"nrom","min_levels":1,"require_story":true,"require_dialogue_or_cutscene":true,"require_music":true},
            {"id":"t_bad","title":"Bad","idea":"shmup space","genre":"shmup","mapper":"mmc3","min_levels":4,"require_story":true,"require_dialogue_or_cutscene":true,"require_music":true}
        ]}"#,
    )
    .unwrap();

    // Missing/invalid submission spec.json.
    let subs = dir.join("subs");
    fs::create_dir_all(subs.join("t_bad")).unwrap();
    fs::write(subs.join("t_bad/spec.json"), "{").unwrap();
    let bad_sub = bench::score_task_with_mesen(&suite.tasks[1], Some(&subs.join("t_bad")), None);
    assert!(!bad_sub.passed && !bad_sub.notes.is_empty());

    // Rich valid submission (copying Starlight Paws!) with meta.json + music + levels + assets + replay.
    let t_ok_dir = subs.join("t_ok");
    fs::create_dir_all(t_ok_dir.join("assets")).unwrap();
    let sp_raw = fs::read_to_string("games/starlight_paws/spec.json").unwrap();
    fs::write(t_ok_dir.join("spec.json"), &sp_raw).unwrap();
    fs::write(t_ok_dir.join("music.json"), fs::read_to_string("games/starlight_paws/music.json").unwrap()).unwrap();
    fs::write(t_ok_dir.join("levels.txt"), fs::read_to_string("games/starlight_paws/levels.txt").unwrap()).unwrap();
    fs::write(t_ok_dir.join("replay.json"), fs::read_to_string("games/starlight_paws/replay.json").unwrap()).unwrap();
    for entry in fs::read_dir("games/starlight_paws/assets").unwrap() {
        let e = entry.unwrap();
        fs::copy(e.path(), t_ok_dir.join("assets").join(e.file_name())).unwrap();
    }
    fs::write(t_ok_dir.join("meta.json"), r#"{"agent":"tester","model":"local","iterations":1,"tokens":100,"wall_seconds":1.5}"#).unwrap();

    let s_ok = bench::score_task_with_mesen(&suite.tasks[0], Some(&t_ok_dir), validate::find_mesen().as_deref());
    assert!(s_ok.passed, "notes={:?}", s_ok.notes);
    assert!(s_ok.meta.is_some());

    // Submission with invalid optional files, wrong genre/mapper/levels, failing build & level lint.
    let t_err_dir = subs.join("t_err");
    fs::create_dir_all(t_err_dir.join("assets")).unwrap();
    let mut bad_sp = spec::plan("platformer cat", Some(1));
    bad_sp.genre = "top-down".into();
    bad_sp.mirroring = "horizontal".into();
    bad_sp.levels = 1;
    fs::write(t_err_dir.join("spec.json"), serde_json::to_string(&bad_sp).unwrap()).unwrap();
    fs::write(t_err_dir.join("music.json"), "{").unwrap();
    fs::write(t_err_dir.join("levels.txt"), "bad").unwrap();
    fs::write(t_err_dir.join("assets/player.png"), "notpng").unwrap();
    fs::write(t_err_dir.join("replay.json"), "{").unwrap();
    let s_err = bench::score_task_with_mesen(&suite.tasks[1], Some(&t_err_dir), None);
    assert!(!s_err.passed);

    // Invalid GameSpec validation failing build.
    let t_inv_dir = subs.join("t_inv");
    fs::create_dir_all(&t_inv_dir).unwrap();
    let mut inv_sp = spec::plan("platformer cat", Some(2));
    inv_sp.levels = 99;
    fs::write(t_inv_dir.join("spec.json"), serde_json::to_string(&inv_sp).unwrap()).unwrap();
    let s_inv = bench::score_task_with_mesen(&suite.tasks[0], Some(&t_inv_dir), None);
    assert!(!s_inv.passed && s_inv.rom_sha256.is_none());

    // Level lint failure + emulator failure via fake failing mesen script.
    let t_lint_dir = subs.join("t_lint");
    fs::create_dir_all(&t_lint_dir).unwrap();
    let lint_sp = spec::plan("platformer cat", Some(5));
    fs::write(t_lint_dir.join("spec.json"), serde_json::to_string(&lint_sp).unwrap()).unwrap();
    let bad_lvl = "...............X\n".to_string() + &"................\n".repeat(13) + "P...............\n";
    fs::write(t_lint_dir.join("levels.txt"), bad_lvl).unwrap();
    let fake_fail = dir.join("fake_mesen_fail.sh");
    fs::write(&fake_fail, "#!/bin/sh\nexit 1\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&fake_fail, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let s_lint = bench::score_task_with_mesen(&suite.tasks[0], Some(&t_lint_dir), Some(&fake_fail));
    assert!(!s_lint.passed);
    assert!(s_lint.notes.iter().any(|n| n.contains("level_lint:")));

    // CLI bench errors + planner baseline JSON & MD output + no-output + submissions mode.
    let suite_path = dir.join("suite.json");
    fs::write(
        &suite_path,
        r#"{"name":"cli-s","tasks":[{"id":"p1","title":"P1","idea":"side-scrolling platformer with a cat","genre":"platformer"}]}"#,
    )
    .unwrap();
    assert!(cli::run_args(&[OsString::from("nes-forge"), OsString::from("bench"), OsString::from("--tasks"), suite_path.clone().into_os_string()]).is_err());
    assert!(cli::run_args(&[OsString::from("nes-forge"), OsString::from("bench"), OsString::from("--tasks"), suite_path.clone().into_os_string(), OsString::from("--planner-baseline")]).unwrap());

    let out_md = dir.join("score.md");
    let ok_md = cli::run_args(&[
        OsString::from("nes-forge"),
        OsString::from("bench"),
        OsString::from("--tasks"),
        suite_path.clone().into_os_string(),
        OsString::from("--planner-baseline"),
        OsString::from("-o"),
        out_md.clone().into_os_string(),
    ])
    .unwrap();
    assert!(ok_md && fs::read_to_string(&out_md).unwrap().contains("makeNES Benchmark Scorecard"));

    let out_json = dir.join("score.json");
    let ok_json = cli::run_args(&[
        OsString::from("nes-forge"),
        OsString::from("bench"),
        OsString::from("--tasks"),
        suite_path.into_os_string(),
        OsString::from("--submissions"),
        subs.into_os_string(),
        OsString::from("-o"),
        out_json.clone().into_os_string(),
    ])
    .unwrap();
    assert!(!ok_json && fs::read_to_string(&out_json).unwrap().contains("submissions"));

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
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"nes_forge_preview","arguments":{"rom":"football.nes","output":"mcp_fb.png","format":"png","genre":"football","frames":1}}}"#,
        &dir,
    )
    .unwrap();
    assert!(mcp_fb.contains("\"isError\":false"), "{mcp_fb}");
    let mcp_bb = mcp::handle_line_in_root(
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"nes_forge_preview","arguments":{"rom":"basketball.nes","output":"mcp_bb.png","format":"png","genre":"basketball","frames":1}}}"#,
        &dir,
    )
    .unwrap();
    assert!(mcp_bb.contains("\"isError\":false"), "{mcp_bb}");

    let _ = fs::remove_dir_all(&dir);
}



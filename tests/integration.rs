use nes_forge::{art, build, level, spec, validate};
use std::fs;

#[test]
fn builtin_art_parses_cleanly() {
    for src in [art::GRASS, art::DIRT, art::BRICK, art::PLATFORM, art::SPIKES, art::EXIT, art::CLOUD, art::BUSH] {
        assert!(art::parse_art(src, 16).is_ok());
    }
    for item in art::ITEMS {
        assert!(art::parse_art(item.art, 16).is_ok(), "item {}", item.name);
    }
    for p in art::PLAYERS {
        for f in p.frames {
            assert!(art::parse_art(f, 16).is_ok(), "player {}", p.name);
        }
    }
    for e in art::ENEMIES {
        for f in e.frames {
            assert!(art::parse_art(f, 16).is_ok(), "enemy {}", e.name);
        }
    }
    assert!(art::parse_art(art::HEART, 8).is_ok());
}

#[test]
fn planner_is_deterministic_and_extracts_cast() {
    let idea = "side-scrolling platformer with a cat collecting fish";
    let a = spec::plan(idea, None);
    let b = spec::plan(idea, None);
    assert_eq!(a.seed, b.seed);
    assert_eq!(a.title, b.title);
    assert_eq!(a.player.sprite, "cat");
    assert_eq!(a.collectibles, vec!["fish"]);
    assert_eq!(a.mirroring, "vertical");
    assert!(a.validate().is_ok());
}

#[test]
fn ascii_level_parser_accepts_example_and_rejects_missing_markers() {
    let text = fs::read_to_string("examples/level1.txt").expect("read example level");
    let lv = level::Level::parse(&text).expect("parse example level");
    assert_eq!(lv.cols(), 48);
    assert!(!lv.ents.is_empty());

    assert!(level::Level::parse("..X..\n#####\n").is_err()); // missing P
    assert!(level::Level::parse("..P..\n#####\n").is_err()); // missing X
}

#[test]
fn build_is_byte_identical_and_static_valid() {
    let sp = spec::plan("simple platformer with a cat", Some(123));
    let b1 = build::build_rom(&sp, None, None).expect("build 1");
    let b2 = build::build_rom(&sp, None, None).expect("build 2");

    assert_eq!(b1.rom.len(), 40976);
    assert_eq!(b1.sha256, b2.sha256);
    assert_eq!(b1.rom, b2.rom);

    let checks = validate::validate_static(&b1.rom, Some(&b1.dbg), Some(&sp), Some(b1.bg_tiles));
    assert!(checks.iter().all(|c| c.status == "pass"), "checks: {checks:?}");
}

#[test]
fn build_with_custom_level_succeeds() {
    let sp: spec::GameSpec = serde_json::from_str(&fs::read_to_string("examples/cat.json").unwrap()).unwrap();
    let lv = level::Level::parse(&fs::read_to_string("examples/level1.txt").unwrap()).unwrap();
    let out = build::build_rom(&sp, Some(vec![lv]), None).expect("custom level build");
    let checks = validate::validate_static(&out.rom, Some(&out.dbg), Some(&sp), Some(out.bg_tiles));
    assert!(checks.iter().all(|c| c.status == "pass"), "checks: {checks:?}");
}

#[test]
fn mesen2_end_to_end_validation() {
    assert!(validate::find_mesen().is_some(), "Mesen 2 expected for end-to-end validation test");
    let sp = spec::plan("simple platformer with a cat collecting fish", Some(7));
    let out = build::build_rom(&sp, None, None).expect("build rom");

    let tmp = std::env::temp_dir().join(format!("nes_forge_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let rom_path = tmp.join("cat.nes");
    let shot_path = tmp.join("cat.png");
    fs::write(&rom_path, &out.rom).unwrap();

    let rep = validate::validate_rom(&rom_path, Some(&out.dbg), Some(&sp), Some(out.bg_tiles), Some(&shot_path))
        .expect("mesen validation");

    let png_len = fs::metadata(&shot_path).map(|m| m.len()).unwrap_or(0);
    let _ = fs::remove_dir_all(&tmp);

    assert!(rep.passed, "validation failed: {rep:#?}");
    let m = rep.metrics.expect("metrics present");
    assert!(m.hit_main_loop, "did not reach main_loop");
    assert_eq!(m.state_play, Some(1), "did not enter ST_PLAY");
    assert!(m.x_right.unwrap() > m.x0.unwrap(), "did not move right: {m:?}");
    assert!(m.min_y_jump.unwrap() < m.y0.unwrap(), "did not jump: {m:?}");
    assert!(m.x_left.unwrap() < m.x_right.unwrap(), "did not move left: {m:?}");
    assert!(m.max_scanline_sprites <= 8, "exceeded 8 sprites/scanline: {m:?}");
    assert_eq!(m.lag_cnt, Some(0), "unexpected lag frames: {m:?}");
    assert!(!m.bad_palette, "illegal palette RAM entry");
    assert!(png_len > 100, "screenshot PNG missing or empty ({png_len} bytes)");
}

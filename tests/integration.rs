use makenes::{art, build, chr, cli, hardware, level, mcp, palette, png_import, preview, spec, validate};
use serde_json::{json, Value};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static TEST_ID: AtomicU64 = AtomicU64::new(0);

fn tmp_dir(tag: &str) -> PathBuf {
    let id = TEST_ID.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("makenes_it_{tag}_{}_{id}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn write_test_png(path: &Path, w: u32, h: u32, color_type: png::ColorType, data: &[u8]) {
    let f = fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(f, w, h);
    enc.set_color(color_type);
    enc.set_depth(png::BitDepth::Eight);
    let mut wtr = enc.write_header().unwrap();
    wtr.write_image_data(data).unwrap();
}

#[test]
fn art_and_palette_coverage() {
    for src in [
        art::GRASS, art::DIRT, art::BRICK, art::PLATFORM, art::SPIKES, art::EXIT, art::CLOUD, art::BUSH,
        art::TD_WATER_ART, art::TD_DOOR_ART, art::TD_TREE_ART, art::TD_NPC_ART, art::TD_KEY_ART,
        art::SH_STAR1_ART, art::SH_STAR2_ART, art::SH_NEBULA_ART, art::SH_ASTEROID_ART,
    ] {
        assert!(art::parse_art(src, 16).is_ok());
    }
    for item in art::ITEMS {
        assert!(art::parse_art(item.art, 16).is_ok());
    }
    for p in art::PLAYERS {
        for f in p.frames {
            assert!(art::parse_art(f, 16).is_ok());
        }
    }
    for e in art::ENEMIES {
        for f in e.frames {
            assert!(art::parse_art(f, 16).is_ok());
        }
    }
    for s in [art::HEART, art::BULLET_P, art::BULLET_E, art::KEY_ICON] {
        assert!(art::parse_art(s, 8).is_ok());
    }
    for f in art::FLYER_BAT.frames {
        assert!(art::parse_art(f, 16).is_ok());
    }
    assert!(art::find(art::THEMES, "castle", |t| t.name).is_some());
    assert!(art::find(art::THEMES, "twilight", |t| t.name).is_some());
    assert!(art::find(art::THEMES, "citadel", |t| t.name).is_some());
    // Art parse errors.
    assert!(art::parse_art("....", 8).is_err());
    assert!(art::parse_art(".. .. .. .. .. .. .. ..", 8).is_err());
    assert!(art::parse_art(".......X ........ ........ ........ ........ ........ ........ ........", 8).is_err());

    // Palette helpers.
    assert!(palette::is_legal_color(0x0F));
    assert!(!palette::is_legal_color(0x0D));
    assert!(!palette::is_legal_color(0x40));
    assert_eq!(palette::quantize_rgb(0, 0, 0), 0x0F);
    assert_eq!(palette::quantize_rgb(255, 255, 255), 0x20);
    assert!(palette::luminance(0x20) > palette::luminance(0x0F));

    let px = vec![
        [0, 0, 0, 0],         // transparent -> 0
        [83, 174, 255, 255],  // matches backdrop $21 -> 0
        [250, 158, 0, 255],   // fg 1
        [250, 158, 0, 255],
        [255, 255, 255, 255], // fg 2
        [199, 46, 0, 255],    // fg 3
        [0, 163, 0, 255],     // 4th color quantized to nearest of top 3
    ];
    let (colors, mapped) = palette::extract_subpalette(&px, Some(0x21));
    assert_eq!(mapped[0], 0);
    assert_eq!(mapped[1], 0);
    assert_eq!(mapped.len(), px.len());
    assert!(colors.iter().all(|&c| palette::is_legal_color(c)));

    // Sprite mode (backdrop = None) preserves opaque black outlines ($0F) on dark themes.
    let spr_px = vec![
        [0, 0, 0, 0],       // transparent -> 0
        [0, 0, 0, 255],     // opaque black outline preserved!
        [255, 255, 255, 255],
    ];
    let (scol, smap) = palette::extract_subpalette(&spr_px, None);
    assert_eq!(smap[0], 0);
    assert_ne!(smap[1], 0);
    assert!(scol.contains(&0x0F));
    assert!(palette::luminance(scol[0]) >= palette::luminance(scol[1]));
}

#[test]
fn png_import_and_chr_coverage() {
    let dir = tmp_dir("png");
    let cat_png = Path::new("examples/cat_sprite.png");
    let ov_single = png_import::load_assets(cat_png, 0x21).unwrap();
    assert!(ov_single.player_frames.is_some());
    assert!(ov_single.player_jump_frame.is_none());

    // 48x16 3-frame player sheet (includes jump pose), 32x16 enemy & flyer, 16x16 item, 16x8 BG tile sheet.
    let asset_dir = dir.join("assets");
    fs::create_dir_all(&asset_dir).unwrap();
    let rgba48 = vec![255u8; 48 * 16 * 4];
    let rgba32 = vec![255u8; 32 * 16 * 4];
    write_test_png(&asset_dir.join("player.png"), 48, 16, png::ColorType::Rgba, &rgba48);
    write_test_png(&asset_dir.join("enemy.png"), 32, 16, png::ColorType::Rgba, &rgba32);
    write_test_png(&asset_dir.join("flyer.png"), 32, 16, png::ColorType::Rgba, &rgba32);
    let rgba16 = vec![200u8; 16 * 16 * 4];
    write_test_png(&asset_dir.join("item.png"), 16, 16, png::ColorType::Rgba, &rgba16);
    let ga_tiles = vec![220u8; 16 * 8 * 2];
    write_test_png(&asset_dir.join("tiles.png"), 16, 8, png::ColorType::GrayscaleAlpha, &ga_tiles);
    let ov_dir = png_import::load_assets(&asset_dir, 0x21).unwrap();
    assert!(ov_dir.player_frames.is_some() && ov_dir.player_jump_frame.is_some());
    assert!(ov_dir.enemy_frames.is_some() && ov_dir.flyer_frames.is_some() && ov_dir.item_tiles.is_some());
    assert_eq!(ov_dir.extra_bg_tiles.len(), 2);

    // Single 48x16 player sheet file.
    let ov_p48 = png_import::load_assets(&asset_dir.join("player.png"), 0x21).unwrap();
    assert!(ov_p48.player_jump_frame.is_some());

    // 16x16-aligned tilesheet (10 blocks = 160x16): slot 1 transparent (kept built-in), slot 9 overflows to extra_bg_tiles.
    let mut sheet_px = vec![0u8; 160 * 16 * 4];
    for block in 0..10usize {
        if block == 1 {
            continue;
        }
        for r in 0..16 {
            for c in 0..16 {
                let x = block * 16 + c;
                let off = (r * 160 + x) * 4;
                let v = if (r + c) % 2 == 0 { 255u8 } else { 80u8 };
                sheet_px[off..off + 4].copy_from_slice(&[v, (block * 20) as u8, 40, 255]);
            }
        }
    }
    let mt_sheet = dir.join("mt_sheet.png");
    write_test_png(&mt_sheet, 160, 16, png::ColorType::Rgba, &sheet_px);
    let ov_mt = png_import::load_assets(&mt_sheet, 0x01).unwrap();
    assert!(ov_mt.metatile_overrides[0].is_some());
    assert!(ov_mt.metatile_overrides[1].is_none());
    assert_eq!(ov_mt.extra_bg_tiles.len(), 4);

    // Single 16x8 tile sheet file.
    let ov_sheet = png_import::load_assets(&asset_dir.join("tiles.png"), 0x21).unwrap();
    assert_eq!(ov_sheet.extra_bg_tiles.len(), 2);

    // Oversized PNG rejected before buffer allocation.
    let big_png = dir.join("too_big.png");
    let big_w = png_import::MAX_PNG_DIM + 8;
    write_test_png(&big_png, big_w, 8, png::ColorType::Rgba, &vec![0u8; big_w as usize * 8 * 4]);
    assert!(png_import::load_png_rgba(&big_png).is_err());

    // Error paths.
    assert!(png_import::load_assets(&dir.join("missing.png"), 0x21).is_err());
    let empty_dir = dir.join("empty");
    fs::create_dir_all(&empty_dir).unwrap();
    assert!(png_import::load_assets(&empty_dir, 0x21).is_err());
    let bad_png = dir.join("bad.png");
    write_test_png(&bad_png, 10, 10, png::ColorType::Rgba, &vec![0u8; 10 * 10 * 4]);
    assert!(png_import::load_assets(&bad_png, 0x21).is_err());
    let bad_dir = dir.join("bad_dir");
    fs::create_dir_all(&bad_dir).unwrap();
    write_test_png(&bad_dir.join("player.png"), 8, 8, png::ColorType::Rgba, &vec![0u8; 8 * 8 * 4]);
    assert!(png_import::load_assets(&bad_dir, 0x21).is_err());
    let bad_flyer_dir = dir.join("bad_flyer_dir");
    fs::create_dir_all(&bad_flyer_dir).unwrap();
    write_test_png(&bad_flyer_dir.join("flyer.png"), 8, 8, png::ColorType::Rgba, &vec![0u8; 8 * 8 * 4]);
    assert!(png_import::load_assets(&bad_flyer_dir, 0x21).is_err());
    let bad_item_dir = dir.join("bad_item_dir");
    fs::create_dir_all(&bad_item_dir).unwrap();
    write_test_png(&bad_item_dir.join("item.png"), 8, 8, png::ColorType::Rgba, &vec![0u8; 8 * 8 * 4]);
    assert!(png_import::load_assets(&bad_item_dir, 0x21).is_err());
    let bad_file = dir.join("not_png.png");
    fs::write(&bad_file, b"not a png").unwrap();
    assert!(png_import::load_png_rgba(&bad_file).is_err());
    assert!(png_import::load_png_rgba(&dir.join("nope.png")).is_err());

    // CHR build across overrides + level_themes + mt_palettes + error branches.
    let mut sp = spec::plan("simple platformer with a cat collecting fish", Some(1));
    sp.level_themes = vec!["castle".into(), "twilight".into()];
    sp.mt_palettes = Some(vec![0, 0, 0, 1, 1, 1, 2, 2, 3, 2]);
    let base_c = chr::build_chr(&sp, None).unwrap();
    assert_eq!(base_c.mt_pal[9], 2);
    let c = chr::build_chr(&sp, Some(&ov_dir)).unwrap();
    assert!(c.bg_tiles_used <= 256);
    let pals = chr::build_level_palettes(&sp, Some(&ov_dir), 2).unwrap();
    assert_eq!(pals.len(), 2);
    assert_ne!(pals[0][0], pals[1][0]);

    let c_mt = chr::build_chr(&sp, Some(&ov_mt)).unwrap();
    let off1 = (c_mt.mt_tl[1] as usize) * 16;
    let base_off1 = (base_c.mt_tl[1] as usize) * 16;
    assert_ne!(&c_mt.chr[off1..off1 + 16], &base_c.chr[base_off1..base_off1 + 16]);
    let off2 = (c_mt.mt_tl[2] as usize) * 16;
    let base_off2 = (base_c.mt_tl[2] as usize) * 16;
    assert_eq!(&c_mt.chr[off2..off2 + 16], &base_c.chr[base_off2..base_off2 + 16]);

    let mut sp_bad = sp.clone();
    sp_bad.tile_budget = 10;
    assert!(chr::build_chr(&sp_bad, None).is_err());

    let sp_ov_bad = sp.clone();
    let mut bad_ov = ov_dir.clone();
    bad_ov.flyer_colors = Some([0x0D, 0x20, 0x30]);
    assert!(chr::build_chr(&sp_ov_bad, Some(&bad_ov)).is_err());

    // Exhaust 256 BG tile slots.
    let mut huge_ov = png_import::AssetOverrides::default();
    for i in 0..220u16 {
        let mut t = [0u8; 16];
        t[0] = (i & 0xFF) as u8;
        t[1] = (i >> 8) as u8;
        t[2] = 0xAA;
        huge_ov.extra_bg_tiles.push(t);
    }
    assert!(chr::build_chr(&sp, Some(&huge_ov)).is_err());

    let mut sp_bad_t = sp.clone();
    sp_bad_t.level_themes = vec![];
    sp_bad_t.theme = "mars".into();
    assert!(chr::build_chr(&sp_bad_t, None).is_err());
    let mut sp_bad_p = sp.clone();
    sp_bad_p.player.sprite = "dragon".into();
    assert!(chr::build_chr(&sp_bad_p, None).is_err());
    let mut sp_bad_e = sp.clone();
    sp_bad_e.enemies = vec!["boss".into()];
    assert!(chr::build_chr(&sp_bad_e, None).is_err());
    let mut sp_bad_i = sp.clone();
    sp_bad_i.collectibles = vec!["apple".into()];
    assert!(chr::build_chr(&sp_bad_i, None).is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn planner_and_spec_validation_coverage() {
    let p = spec::plan("side-scrolling platformer with a cat collecting fish", None);
    assert_eq!(p.genre, "platformer");
    assert_eq!(p.player.sprite, "cat");
    assert_eq!(p.collectibles, vec!["fish"]);
    assert_eq!(p.mirroring_bit(), 1);
    assert!(p.validate().is_ok());

    let td = spec::plan("top-down dungeon adventure with a knight and ghost 6 levels", Some(9));
    assert_eq!(td.genre, "top-down");
    assert_eq!(td.player.sprite, "knight");
    assert_eq!(td.enemies, vec!["ghost"]);
    assert_eq!(td.levels, 6);
    assert_eq!(td.mapper, "unrom512");
    assert_eq!(td.mirroring_bit(), 0);
    assert!(td.validate().is_ok());

    let sh = spec::plan("long peaceful space shmup \"STAR BLAST\" with a ship", Some(5));
    assert_eq!(sh.genre, "shmup");
    assert_eq!(sh.title, "STAR BLAST");
    assert_eq!(sh.screens, 8);
    assert!(sh.enemies.is_empty());
    assert!(sh.validate().is_ok());

    // Number words + clamp + empty title fallback + quick keyword.
    let q = spec::plan("20 stages quick \"@@@\" top-down", Some(1));
    assert_eq!(q.levels, 16);
    assert_eq!(q.title, "MAKENES");
    assert_eq!(q.screens, 2);

    // Validation error branches (including title, level_themes, mt_palettes).
    let base = spec::GameSpec::default();
    let mut bad = base.clone();
    bad.title = "".into();
    assert!(bad.validate().is_err());
    bad = base.clone();
    bad.title = "A".repeat(29);
    assert!(bad.validate().is_err());
    bad = base.clone();
    bad.title = "A\n.incbin \"/etc/passwd\"".into();
    assert!(bad.validate().is_err());
    bad = base.clone();
    bad.level_themes = vec!["mars".into()];
    assert!(bad.validate().is_err());
    bad = base.clone();
    bad.mt_palettes = Some(vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 4]);
    assert!(bad.validate().is_err());
    bad = base.clone();
    bad.genre = "puzzle".into();
    assert!(bad.validate().is_err());
    bad = base.clone();
    bad.mapper = "mmc5".into();
    assert!(bad.validate().is_err());
    bad = base.clone();
    bad.mirroring = "horizontal".into();
    assert!(bad.validate().is_err());
    bad = base.clone();
    bad.genre = "top-down".into();
    bad.mirroring = "4screen".into();
    assert!(bad.validate().is_err());
    bad = base.clone();
    bad.levels = 0;
    assert!(bad.validate().is_err());
    bad = base.clone();
    bad.levels = 6;
    assert!(bad.validate().is_err());
    bad = base.clone();
    bad.screens = 1;
    assert!(bad.validate().is_err());
    bad = base.clone();
    bad.player.sprite = "nope".into();
    assert!(bad.validate().is_err());
    bad = base.clone();
    bad.enemies = vec!["slime".into(), "beetle".into(), "bat".into(), "ghost".into()];
    assert!(bad.validate().is_err());
    bad = base.clone();
    bad.enemies = vec!["nope".into()];
    assert!(bad.validate().is_err());
    bad = base.clone();
    bad.collectibles = vec!["nope".into()];
    assert!(bad.validate().is_err());
    bad = base.clone();
    bad.theme = "nope".into();
    assert!(bad.validate().is_err());
}

#[test]
fn level_parsers_and_generators_coverage() {
    let p_text = fs::read_to_string("examples/level1.txt").unwrap();
    let lv = level::Level::parse(&p_text).unwrap();
    assert_eq!(lv.cols(), 48);
    assert_eq!(lv.encode().len(), 1024);

    // Multi-level ASCII separated by ---
    let multi = format!("{p_text}\n---\n{p_text}\n");
    assert_eq!(level::Level::parse_many(&multi, "platformer").unwrap().len(), 2);

    // Top-down & shmup ASCII examples.
    let td = level::Level::parse_many(&fs::read_to_string("examples/dungeon.txt").unwrap(), "top-down").unwrap();
    assert_eq!(td[0].cols(), 32);
    let sh = level::Level::parse_many(&fs::read_to_string("examples/shmup.txt").unwrap(), "shmup").unwrap();
    assert_eq!(sh[0].cols(), 48);

    // Flyer ASCII 'F' and JSON kind=1 encoding.
    let fly_lv = level::Level::parse("......F.........\n..P........X....\n################\n").unwrap();
    assert_eq!(fly_lv.ents[0].1 & 0x80, 0x80);
    assert!(level::lint_platformer(&fly_lv, 0).is_empty());

    // JSON object and JSON array.
    let j_text = fs::read_to_string("examples/level1.json").unwrap();
    let j1 = level::Level::parse_many(&j_text, "platformer").unwrap();
    assert_eq!(j1.len(), 1);
    let j_arr = format!("[{j_text}]");
    assert_eq!(level::Level::parse_many(&j_arr, "platformer").unwrap().len(), 1);
    let j_fly = level::Level::from_json(&level::LevelJson {
        width: 16,
        height: 2,
        grid: vec![vec![0; 16], vec![1; 16]],
        entities: vec![level::EntityJson { col: 5, row: 10, kind: 1 }],
        start: level::EntityJson { col: 2, row: 13, kind: 0 },
    })
    .unwrap();
    assert_eq!(j_fly.ents[0].1, 10 | 0x80);

    // Platformer linter covering all 6 issue kinds + wall-blocked jump.
    let spawn_pit_lv = level::Level::parse("..P........X....\n##.#############\n").unwrap();
    assert!(level::lint_platformer(&spawn_pit_lv, 0).iter().any(|i| i.kind == "spawn_pit"));
    let left_pit_lv = level::Level::parse("..P........X....\n..##############\n").unwrap();
    assert!(level::lint_platformer(&left_pit_lv, 0).iter().any(|i| i.kind == "spawn_pit"));
    let bad_lv = level::Level::parse(concat!(
        "......===.......\n",
        ".......#........\n",
        ".......#........\n",
        ".......#........\n",
        ".......#........\n",
        ".......#...F...X\n",
        "..Pb...#E......#\n",
        "###..#.#.#######\n",
    ))
    .unwrap();
    let bad_issues = level::lint_platformer(&bad_lv, 0);
    for k in ["edge_exit", "enemy_over_pit", "floating_decor", "unreachable_exit", "unreachable_platform"] {
        assert!(bad_issues.iter().any(|i| i.kind == k), "missing {k} in {bad_issues:?}");
    }
    assert!(bad_issues[0].format_issue().contains("L1 ["));

    // Error paths.
    assert!(level::Level::parse_many("", "platformer").is_err());
    assert!(level::Level::parse_many("[]", "platformer").is_err());
    assert!(level::Level::parse_many("{bad", "platformer").is_err());
    assert!(level::Level::parse_many("[{bad", "platformer").is_err());
    assert!(level::Level::parse("..X..\n#####\n").is_err()); // missing P
    assert!(level::Level::parse("..P..\n#####\n").is_err()); // missing X
    assert!(level::Level::parse("..Z..\nP...X\n").is_err()); // unknown char
    assert!(level::Level::parse(&"P..X\n".repeat(16)).is_err()); // >15 rows
    assert!(level::Level::parse(&format!("P{}X\n", ".".repeat(130))).is_err()); // >128 cols
    let many_e = format!("P{}X\n", "E".repeat(65));
    assert!(level::Level::parse(&many_e).is_err());

    let bad_j = level::LevelJson { width: 16, height: 0, grid: vec![], entities: vec![], start: level::EntityJson { col: 0, row: 0, kind: 0 } };
    assert!(level::Level::from_json(&bad_j).is_err());
    let bad_jw = level::LevelJson { width: 10, height: 1, grid: vec![vec![0; 10]], entities: vec![], start: level::EntityJson { col: 0, row: 0, kind: 0 } };
    assert!(level::Level::from_json(&bad_jw).is_err());
    let bad_jr = level::LevelJson { width: 16, height: 1, grid: vec![vec![0; 15]], entities: vec![], start: level::EntityJson { col: 0, row: 0, kind: 0 } };
    assert!(level::Level::from_json(&bad_jr).is_err());
    let bad_jm = level::LevelJson { width: 16, height: 1, grid: vec![vec![99; 16]], entities: vec![], start: level::EntityJson { col: 0, row: 0, kind: 0 } };
    assert!(level::Level::from_json(&bad_jm).is_err());
    let bad_js = level::LevelJson { width: 16, height: 1, grid: vec![vec![0; 16]], entities: vec![], start: level::EntityJson { col: 20, row: 0, kind: 0 } };
    assert!(level::Level::from_json(&bad_js).is_err());
    let bad_jer = level::LevelJson {
        width: 16,
        height: 1,
        grid: vec![vec![0; 16]],
        entities: vec![level::EntityJson { col: 1, row: 20, kind: 0 }],
        start: level::EntityJson { col: 0, row: 0, kind: 0 },
    };
    assert!(level::Level::from_json(&bad_jer).is_err());
    let bad_je = level::LevelJson {
        width: 16,
        height: 1,
        grid: vec![vec![0; 16]],
        entities: vec![level::EntityJson { col: 1, row: 1, kind: 0 }; 65],
        start: level::EntityJson { col: 0, row: 0, kind: 0 },
    };
    assert!(level::Level::from_json(&bad_je).is_err());
    // Regression tests: entity col >= width, invalid entity kind, invalid start kind, unknown genre.
    let bad_jec = level::LevelJson {
        width: 16,
        height: 1,
        grid: vec![vec![0; 16]],
        entities: vec![level::EntityJson { col: 16, row: 0, kind: 0 }],
        start: level::EntityJson { col: 0, row: 0, kind: 0 },
    };
    assert!(level::Level::from_json(&bad_jec).is_err());
    let bad_jek = level::LevelJson {
        width: 16,
        height: 1,
        grid: vec![vec![0; 16]],
        entities: vec![level::EntityJson { col: 1, row: 0, kind: 5 }],
        start: level::EntityJson { col: 0, row: 0, kind: 0 },
    };
    assert!(level::Level::from_json(&bad_jek).is_err());
    let bad_jsk = level::LevelJson {
        width: 16,
        height: 1,
        grid: vec![vec![0; 16]],
        entities: vec![],
        start: level::EntityJson { col: 0, row: 0, kind: 1 },
    };
    assert!(level::Level::from_json(&bad_jsk).is_err());
    let bad_j_str = r#"{"width":16,"height":1,"grid":[[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]],"entities":[{"col":25,"row":14,"kind":0}],"start":{"col":0,"row":14}}"#;
    assert!(level::Level::parse_many(bad_j_str, "platformer").is_err());
    assert!(level::Level::parse_for_genre("..P..X..\n", "puzzle").is_err());

    // Top-down static reachability & key-door softlock linter.
    assert!(level::lint_topdown(&td[0], 0).is_empty());
    let td_gen = level::Level::generate_for_genre("top-down", 1, 0, 2, true);
    assert!(level::lint_topdown(&td_gen, 0).is_empty());
    let td_softlock = level::Level::parse_for_genre(
        "################\n#..P...D..K..X.#\n################\n",
        "top-down",
    )
    .unwrap();
    let td_issues = level::lint_topdown(&td_softlock, 0);
    assert!(td_issues.iter().any(|i| i.kind == "unreachable_exit"), "{td_issues:?}");
    let td_sp = spec::plan("top-down dungeon adventure with a knight", Some(1));
    let mut crowded = level::Level::generate_campaign_level("top-down", 1, 0, 1, 8, true);
    assert_eq!(crowded.ents.len(), 8);
    build::build_rom(&td_sp, Some(vec![crowded.clone()]), None).unwrap();
    crowded.ents.push((126, 0x80 | 7));
    let issues = level::lint_topdown(&crowded, 0);
    let excess = issues.iter().find(|issue| issue.kind == "entity_limit").unwrap();
    assert_eq!((excess.col, excess.row), (126, 7));
    let Err(err) = build::build_rom(&td_sp, Some(vec![crowded]), None) else {
        panic!("a ninth top-down spawn would be lost");
    };
    assert_eq!(err, excess.format_issue());
    let td_out = build::build_rom(&td_sp, Some(vec![td_softlock.clone()]), None).unwrap();
    assert!(!td_out.level_issues.is_empty());
    let td_open = level::Level::parse_for_genre("..P..X..\n", "top-down").unwrap();
    assert!(level::lint_topdown(&td_open, 0).is_empty());
    let mut td_blocked = td_softlock.clone();
    td_blocked.grid[td_blocked.start.0 as usize][td_blocked.start.1 as usize] = art::TD_WALL;
    assert!(level::lint_topdown(&td_blocked, 0).iter().any(|i| i.kind == "spawn_blocked"));

    // Generators for all 3 genres (including shmup padding to 32 cols and multi-room top-down).
    let sh_short = level::Level::parse_for_genre("..*..+..n..A..E..\n", "shmup").unwrap();
    assert_eq!(sh_short.start, (2, 7));
    assert_eq!(sh_short.cols(), 32);
    assert_eq!(level::Level::generate_for_genre("top-down", 1, 0, 2, true).cols(), 32);
    assert_eq!(level::Level::generate_for_genre("top-down", 1, 0, 4, true).cols(), 64);
    assert_eq!(level::Level::generate_for_genre("top-down", 1, 0, 8, true).ents.len(), 6);
    assert!(level::Level::generate_for_genre("top-down", 1, 0, 2, false).ents.is_empty());
    assert_eq!(level::Level::generate_for_genre("shmup", 1, 0, 4, true).cols(), 64);
    assert_eq!(level::Level::generate_for_genre("platformer", 1, 0, 3, true).cols(), 48);
}

#[test]
fn build_determinism_all_genres_and_mappers_in_mesen2() {
    assert!(validate::find_mesen().is_some(), "Mesen 2 required");
    let dir = tmp_dir("matrix");

    let cases = [
        ("plat_nrom", "simple platformer with a cat collecting fish", "platformer", "nrom"),
        ("plat_m30", "platformer with a cat collecting fish 6 levels", "platformer", "unrom512"),
        ("td_nrom", "top-down dungeon adventure with a knight", "top-down", "nrom"),
        ("td_m30", "top-down dungeon adventure with a knight 6 levels", "top-down", "unrom512"),
        ("sh_nrom", "space shmup shooter with a ship", "shmup", "nrom"),
        ("sh_m30", "space shmup shooter with a ship 6 levels", "shmup", "unrom512"),
    ];

    for (tag, idea, genre, mapper) in cases {
        let sp = spec::plan(idea, Some(7));
        assert_eq!(sp.genre, genre);
        assert_eq!(sp.mapper, mapper);
        let dir_a = dir.join(format!("{tag}_a"));
        let dir_b = dir.join(format!("{tag}_b"));
        let b1 = build::build_rom(&sp, None, Some(&dir_a)).unwrap_or_else(|e| panic!("{tag}: {e}"));
        let b2 = build::build_rom(&sp, None, Some(&dir_b)).unwrap();
        assert_eq!(b1.rom, b2.rom, "{tag} ROM bytes not deterministic across clean dirs");
        assert_eq!(b1.sha256, b2.sha256, "{tag} not deterministic");
        assert_eq!(validate::infer_genre_from_dbg(&b1.dbg), Some(genre));
        let rom_path = dir.join(format!("{tag}.nes"));
        let shot_path = dir.join(format!("{tag}.png"));
        fs::write(&rom_path, &b1.rom).unwrap();
        let mut rep = validate::validate_rom(&rom_path, Some(&b1.dbg), Some(&sp), Some(b1.bg_tiles), Some(&shot_path)).unwrap();
        assert!(rep.passed, "{tag} failed validation: {rep:#?}");
        assert!(rep.checks.iter().any(|c| c.name == "emu_screen_rendered" && c.status == "pass"), "{tag}: {rep:#?}");
        assert!(rep.checks.iter().any(|c| c.name == "emu_visual_response" && c.status == "pass"), "{tag}: {rep:#?}");
        let m = rep.metrics.as_ref().unwrap();
        assert!(m.hit_main_loop, "{tag} missed main_loop");
        assert_eq!(m.state_play, Some(1), "{tag} missed ST_PLAY");
        assert!(!m.bad_palette, "{tag} bad palette");
        assert!(m.max_scanline_sprites <= 8, "{tag} >8 sprites/scanline: {m:?}");
        assert!(fs::metadata(&shot_path).unwrap().len() > 100);
        if genre == "top-down" {
            assert!(rep.checks.iter().any(|c| c.name == "emu_move_left" && c.status == "pass"));
            assert!(rep.checks.iter().any(|c| c.name == "emu_move_up" && c.status == "pass"));
            assert!(rep.checks.iter().any(|c| c.name == "emu_interact" && c.status == "pass"));
            assert!(m.interact_cnt.unwrap_or(0) > 0, "{tag} interact_cnt should be > 0");
        }
        if tag == "plat_nrom" {
            validate::append_level_lint(&mut rep, &[]);
            assert!(rep.passed);
            let md = validate::format_markdown(&rep);
            assert!(md.contains("PASS") && md.contains("Screenshot:") && md.contains("level_lint"));
            validate::append_level_lint(&mut rep, &["L1 [edge_exit] (15,10): bad".into()]);
            assert!(!rep.passed);
        }
    }
    assert_eq!(validate::infer_genre_from_dbg(""), None);

    // Determinism regression with identical GameSpec + PNG assets + custom levels built in two clean directories.
    let det_sp = spec::plan("simple platformer with a cat collecting fish", Some(42));
    let det_ov = png_import::load_assets(Path::new("examples/cat_sprite.png"), 0x21).unwrap();
    let det_lv = level::Level::parse_many(&fs::read_to_string("examples/level1.txt").unwrap(), "platformer").unwrap();
    let det1 = build::build_rom_with_assets(&det_sp, Some(det_lv.clone()), Some(&det_ov), Some(&dir.join("det_a"))).unwrap();
    let det2 = build::build_rom_with_assets(&det_sp, Some(det_lv), Some(&det_ov), Some(&dir.join("det_b"))).unwrap();
    assert_eq!(det1.rom, det2.rom);
    assert_eq!(det1.sha256, det2.sha256);

    // Build custom level error cases (0 levels, >4 on NROM, <32-col shmup).
    let sp = spec::plan("simple platformer with a cat", Some(1));
    assert!(build::build_rom(&sp, Some(vec![]), None).is_err());
    let lv = level::Level::generate(1, 0, 2, false);
    assert!(build::build_rom(&sp, Some(vec![lv.clone(); 5]), None).is_err());
    let sp_sh = spec::plan("space shmup shooter with a ship", Some(1));
    let lv_16 = level::Level::from_json(&level::LevelJson {
        width: 16,
        height: 1,
        grid: vec![vec![0; 16]],
        entities: vec![],
        start: level::EntityJson { col: 2, row: 7, kind: 0 },
    })
    .unwrap();
    assert!(build::build_rom(&sp_sh, Some(vec![lv_16]), None).is_err());

    // Static validator error branches (incl. mapper 30 prg underflow guards & mirroring mismatch).
    assert!(validate::validate_static(&[0u8; 4], None, None, None)[0].status == "fail");
    let mut bad_nrom = vec![0u8; 16];
    bad_nrom[0..4].copy_from_slice(b"NES\x1a");
    bad_nrom[4] = 1;
    assert!(validate::validate_static(&bad_nrom, None, None, None)[0].status == "fail");
    for prg_val in [0u8, 1u8, 3u8] {
        let mut bad_m30 = vec![0u8; 16 + prg_val as usize * 16384];
        bad_m30[0..4].copy_from_slice(b"NES\x1a");
        bad_m30[4] = prg_val;
        bad_m30[6] = 0xE0;
        bad_m30[7] = 0x18;
        bad_m30[11] = 0x09;
        assert!(validate::validate_static(&bad_m30, None, None, None)[0].status == "fail");
        if prg_val < 2 {
            assert!(validate::extract_rom_palettes(&bad_m30, "sym\tname=\"PALETTES\",val=0xC000\n").is_none());
        }
    }
    let mut bad_map = vec![0u8; 16];
    bad_map[0..4].copy_from_slice(b"NES\x1a");
    bad_map[6] = 0x40;
    assert!(validate::validate_static(&bad_map, None, None, None)[0].status == "fail");

    let nrom_rom = dir.join("plat_nrom.nes");
    let warn_rep = validate::validate_rom_with_mesen(&nrom_rom, None, None, None, "platformer", None, None).unwrap();
    assert!(warn_rep.passed);
    assert!(warn_rep.checks.iter().any(|c| c.name == "emulator" && c.status == "warn"));

    // Arbitrary ROM validation without .dbg symbols.
    let nosym = validate::validate_rom(&nrom_rom, None, None, None, None).unwrap();
    assert!(nosym.passed);

    // Bad Mesen executable fails gracefully.
    let bad_mesen = validate::validate_rom_with_mesen(&nrom_rom, None, None, None, "platformer", None, Some(Path::new("/bin/true"))).unwrap();
    assert!(!bad_mesen.passed);

    // Bad palette + tight tile budget + mirroring mismatch static checks.
    let mut raw = fs::read(&nrom_rom).unwrap();
    let sp_dbg = build::build_rom(&sp, None, None).unwrap();
    assert!(validate::validate_static(&raw, Some(&sp_dbg.dbg), Some(&sp), Some(300)).iter().any(|c| c.status == "fail"));
    raw[6] ^= 1;
    assert!(validate::validate_static(&raw, None, Some(&sp), None).iter().any(|c| c.name == "mirroring" && c.status == "fail"));
    raw[6] ^= 1;
    raw[16 + 0x7FFC] = 0x00;
    raw[16 + 0x7FFD] = 0x00;
    assert!(validate::validate_static(&raw, None, None, None).iter().any(|c| c.name == "vectors" && c.status == "fail"));

    // Corrupt palette byte inside ROM.
    let mut raw2 = fs::read(&nrom_rom).unwrap();
    let syms = validate::parse_dbg_symbols(&sp_dbg.dbg);
    let pal_off = 16 + (syms["PALETTES"] as usize - 0x8000);
    raw2[pal_off + 1] = 0x0D;
    assert!(validate::validate_static(&raw2, Some(&sp_dbg.dbg), None, None).iter().any(|c| c.name == "palette_rom" && c.status == "fail"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn preview_hardware_mcp_and_cli_coverage() {
    let dir = tmp_dir("extras");
    let sp = spec::plan("simple platformer with a cat collecting fish", Some(7));
    let out = build::build_rom(&sp, None, None).unwrap();
    let rom_path = dir.join("cat.nes");
    let dbg_path = dir.join("cat.dbg");
    fs::write(&rom_path, &out.rom).unwrap();
    fs::write(&dbg_path, &out.dbg).unwrap();

    // Preview PNG + animated GIF.
    assert_eq!(preview::PreviewFormat::from_arg(None, Path::new("a.png")).unwrap(), preview::PreviewFormat::Png);
    assert_eq!(preview::PreviewFormat::from_arg(None, Path::new("a.gif")).unwrap(), preview::PreviewFormat::Gif);
    assert!(preview::PreviewFormat::from_arg(Some("bmp"), Path::new("a.bmp")).is_err());

    let png_out = dir.join("prev.png");
    let gif_out = dir.join("prev.gif");
    let p_png = preview::capture_preview(&rom_path, &png_out, preview::PreviewFormat::Png, "platformer", 1, None).unwrap();
    assert!(p_png.bytes > 100);
    let p_gif = preview::capture_preview(&rom_path, &gif_out, preview::PreviewFormat::Gif, "platformer", 4, None).unwrap();
    assert_eq!(p_gif.frames, 4);
    assert_eq!(&fs::read(&gif_out).unwrap()[0..6], b"GIF89a");
    assert!(preview::capture_preview(&rom_path, &dir.join("x.png"), preview::PreviewFormat::Png, "top-down", 1, Some(Path::new("/bin/true"))).is_err());

    // Hardware CRT + flash guides (including honest WARN when .dbg absent).
    assert!(hardware::FlashTarget::parse("everdrive").is_ok());
    assert!(hardware::FlashTarget::parse("inl").is_ok());
    assert!(hardware::FlashTarget::parse("powerpak").is_ok());
    assert!(hardware::FlashTarget::parse("nesmaker").is_ok());
    assert!(hardware::FlashTarget::parse("unknown").is_err());

    let bad_crt = hardware::check_crt_safety(&[0x0D; 32], 2, 0, 250);
    assert!(!bad_crt.passed);
    assert!(bad_crt.checks.iter().any(|c| c.name == "crt_contrast" && c.status == "warn"));
    assert!(bad_crt.checks.iter().any(|c| c.name == "crt_overscan" && c.status == "fail"));

    let sp_m30 = spec::plan("platformer with a cat 6 levels", Some(3));
    let out_m30 = build::build_rom(&sp_m30, None, None).unwrap();
    let m30_path = dir.join("m30.nes");
    fs::write(&m30_path, &out_m30.rom).unwrap();

    for t in [hardware::FlashTarget::EverDrive, hardware::FlashTarget::InlRetro, hardware::FlashTarget::PowerPak, hardware::FlashTarget::NesMaker] {
        let g = hardware::flash_plan(&rom_path, t, Some(&out.palettes)).unwrap();
        assert!(hardware::format_flash_guide(&g).contains("Flash guide"));
        let g2 = hardware::flash_plan(&m30_path, t, None).unwrap();
        assert!(g2.crt.checks.iter().any(|c| c.name == "crt_palette" && c.status == "warn"));
        assert!(g2.crt.checks.iter().any(|c| c.name == "crt_contrast" && c.status == "warn"));
        if t == hardware::FlashTarget::PowerPak {
            assert!(!g2.compatible);
        }
    }
    let bad_hdr = dir.join("bad.nes");
    fs::write(&bad_hdr, b"nope").unwrap();
    assert!(hardware::flash_plan(&bad_hdr, hardware::FlashTarget::EverDrive, None).is_err());

    let mut weird_mapper = out.rom.clone();
    weird_mapper[6] = 0x50;
    let wm_path = dir.join("wm.nes");
    fs::write(&wm_path, &weird_mapper).unwrap();
    assert!(!hardware::flash_plan(&wm_path, hardware::FlashTarget::EverDrive, None).unwrap().compatible);

    // MCP server coverage (sandboxed to `dir`).
    fs::copy("examples/cat_sprite.png", dir.join("cat_sprite.png")).unwrap();
    fs::copy("examples/level1.txt", dir.join("level1.txt")).unwrap();
    assert_eq!(mcp::base64_encode(b"f"), "Zg==");
    assert_eq!(mcp::base64_encode(b"fo"), "Zm8=");
    assert_eq!(mcp::base64_encode(b"foo"), "Zm9v");
    assert!(mcp::handle_line_in_root("", &dir).is_none());
    assert!(mcp::handle_line_in_root("{bad", &dir).unwrap().contains("-32700"));
    assert!(mcp::handle_line_in_root(&json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string(), &dir).is_none());
    let disc: Value = serde_json::from_str(&mcp::handle_line_in_root(&json!({"jsonrpc":"2.0","id":0,"method":"server/discover","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28"}}}).to_string(), &dir).unwrap()).unwrap();
    assert_eq!(disc["result"]["resultType"], "complete");
    assert_eq!(disc["result"]["supportedVersions"][0], "2026-07-28");
    assert_eq!(disc["result"]["cacheScope"], "public");
    let bad_ver: Value = serde_json::from_str(&mcp::handle_line_in_root(&json!({"jsonrpc":"2.0","id":9,"method":"ping","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2099-01-01"}}}).to_string(), &dir).unwrap()).unwrap();
    assert_eq!(bad_ver["error"]["code"], -32022);
    assert!(bad_ver["error"]["data"]["supportedVersions"].is_array());
    for req_ver in ["2024-11-05", "2025-03-26", "2025-06-18", "2025-11-25"] {
        let init: Value = serde_json::from_str(&mcp::handle_line_in_root(&json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":req_ver}}).to_string(), &dir).unwrap()).unwrap();
        assert_eq!(init["result"]["protocolVersion"], req_ver);
        assert_eq!(init["result"]["serverInfo"]["name"], "makenes");
        assert_eq!(init["result"]["instructions"], disc["result"]["instructions"]);
    }
    let init_def: Value = serde_json::from_str(&mcp::handle_line_in_root(&json!({"jsonrpc":"2.0","id":1,"method":"initialize"}).to_string(), &dir).unwrap()).unwrap();
    assert_eq!(init_def["result"]["protocolVersion"], "2025-11-25");
    assert!(mcp::handle_line_in_root(&json!({"jsonrpc":"2.0","id":2,"method":"ping"}).to_string(), &dir).unwrap().contains("{}"));
    let mod_ping: Value = serde_json::from_str(&mcp::handle_line_in_root(&json!({"jsonrpc":"2.0","id":2,"method":"ping","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28"}}}).to_string(), &dir).unwrap()).unwrap();
    assert_eq!(mod_ping["result"]["resultType"], "complete");
    let tools_mod: Value = serde_json::from_str(&mcp::handle_line_in_root(&json!({"jsonrpc":"2.0","id":3,"method":"tools/list","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28"}}}).to_string(), &dir).unwrap()).unwrap();
    assert_eq!(tools_mod["result"]["resultType"], "complete");
    assert_eq!(tools_mod["result"]["ttlMs"], 3_600_000);
    assert!(tools_mod["result"]["tools"][1]["inputSchema"]["oneOf"].is_array());
    assert!(tools_mod["result"]["tools"][2]["inputSchema"]["properties"]["genre"]["enum"].is_array());
    assert!(tools_mod["result"]["tools"][3]["inputSchema"]["properties"]["genre"]["enum"].is_array());
    let legacy_tools: Value = serde_json::from_str(&mcp::handle_line_in_root(&json!({"jsonrpc":"2.0","id":3,"method":"tools/list"}).to_string(), &dir).unwrap()).unwrap();
    assert_eq!(legacy_tools["result"]["tools"], tools_mod["result"]["tools"]);
    assert!(disc["result"]["instructions"].as_str().unwrap().contains("strict validation"));
    let catalog = tools_mod["result"]["tools"].as_array().unwrap();
    let expected = [
        ("makenes_plan", true), ("makenes_build", false), ("makenes_validate", false),
        ("makenes_preview", false), ("makenes_audit", true), ("makenes_inspect", true),
        ("makenes_playtest", false), ("makenes_story", true), ("makenes_level", false),
        ("makenes_capabilities", true), ("makenes_example", true), ("makenes_check", true), ("makenes_compare_budget", true),
    ];
    assert_eq!(catalog.len(), expected.len());
    for (tool, (name, read_only)) in catalog.iter().zip(expected) {
        assert_eq!(tool["name"], name);
        assert!(tool["title"].as_str().is_some_and(|s| !s.is_empty()));
        assert_eq!(tool["annotations"]["readOnlyHint"], read_only);
        assert_eq!(tool["annotations"]["openWorldHint"], false);
        if !read_only {
            assert_eq!(tool["annotations"]["destructiveHint"], true);
        }
        for (field, schema) in tool["inputSchema"]["properties"].as_object().unwrap() {
            assert!(schema["description"].as_str().is_some_and(|s| !s.is_empty()),
                "missing parameter description for {name}.{field}");
        }
    }
    assert_eq!(catalog[7]["inputSchema"]["anyOf"], json!([
        {"required":["spec"]}, {"required":["template"]}, {"required":["wrap"]}
    ]));
    assert_eq!(catalog[8]["inputSchema"]["not"], json!({"required":["spec","genre"]}));
    assert_eq!(catalog[8]["inputSchema"]["properties"]["format"]["default"], "txt");
    assert_eq!(catalog[8]["inputSchema"]["properties"]["levels"]["default"], 3);
    assert_eq!(catalog[5]["inputSchema"]["properties"]["limit"]["default"], 64);
    assert_eq!(catalog[3]["inputSchema"]["properties"]["frames"]["default"], 12);
    assert_eq!(catalog[6]["inputSchema"]["properties"]["snapshots"]["maxItems"], 8);
    assert_eq!(catalog[6]["inputSchema"]["properties"]["replay"]["oneOf"][1]["properties"]["frames"]["maximum"], 7200);
    assert!(mcp::handle_line_in_root(&json!({"jsonrpc":"2.0","id":4,"method":"unknown"}).to_string(), &dir).unwrap().contains("-32601"));

    // Standalone ROM with no sibling .dbg: validate/preview MUST reject omitted genre rather than defaulting to platformer.
    let nodbg_dir = dir.join("nodbg");
    fs::create_dir_all(&nodbg_dir).unwrap();
    fs::copy(&rom_path, nodbg_dir.join("bare.nes")).unwrap();

    let reqs = [
        json!({"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"makenes_plan","arguments":{"idea":"cat collecting fish","seed":42}}}),
        json!({"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"makenes_build","arguments":{"idea":"cat collecting fish","assets":"cat_sprite.png","levels":"level1.txt","output":"sub/mcp.nes"}}}),
        json!({"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"makenes_validate","arguments":{"rom":"sub/mcp.nes"}}}),
        json!({"jsonrpc":"2.0","id":13,"method":"tools/call","params":{"name":"makenes_preview","arguments":{"rom":"sub/mcp.nes","output":"mcp.png","format":"png"}}}),
        json!({"jsonrpc":"2.0","id":14,"method":"tools/call","params":{"name":"makenes_plan","arguments":{}}}),
        json!({"jsonrpc":"2.0","id":15,"method":"tools/call","params":{"name":"makenes_build","arguments":{}}}),
        json!({"jsonrpc":"2.0","id":16,"method":"tools/call","params":{"name":"makenes_build","arguments":{"spec":"bad","output":"mcp.nes"}}}),
        json!({"jsonrpc":"2.0","id":17,"method":"tools/call","params":{"name":"makenes_build","arguments":{"output":"mcp.nes"}}}),
        json!({"jsonrpc":"2.0","id":18,"method":"tools/call","params":{"name":"makenes_build","arguments":{"idea":"cat","assets":"no.png","output":"mcp.nes"}}}),
        json!({"jsonrpc":"2.0","id":19,"method":"tools/call","params":{"name":"makenes_build","arguments":{"idea":"cat","levels":"no.txt","output":"mcp.nes"}}}),
        json!({"jsonrpc":"2.0","id":20,"method":"tools/call","params":{"name":"makenes_validate","arguments":{}}}),
        json!({"jsonrpc":"2.0","id":21,"method":"tools/call","params":{"name":"makenes_preview","arguments":{}}}),
        json!({"jsonrpc":"2.0","id":22,"method":"tools/call","params":{"name":"makenes_preview","arguments":{"rom":"sub/mcp.nes","output":"x.bmp","format":"bmp"}}}),
        json!({"jsonrpc":"2.0","id":23,"method":"tools/call","params":{"name":"nope","arguments":{}}}),
        json!({"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"makenes_build","arguments":{"idea":"cat","spec":{},"output":"both.nes"}}}),
        json!({"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"makenes_build","arguments":{"idea":123,"output":"badidea.nes"}}}),
        json!({"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"makenes_validate","arguments":{"rom":"nodbg/bare.nes"}}}),
        json!({"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"makenes_validate","arguments":{"rom":"nodbg/bare.nes","genre":"puzzle"}}}),
        json!({"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"makenes_validate","arguments":{"rom":"nodbg/bare.nes","genre":42}}}),
        json!({"jsonrpc":"2.0","id":29,"method":"tools/call","params":{"name":"makenes_preview","arguments":{"rom":"nodbg/bare.nes","output":"bare.png"}}}),
    ];
    let mut input = String::new();
    for r in &reqs {
        input.push_str(&r.to_string());
        input.push('\n');
    }
    let mut reader = Cursor::new(input);
    let mut output_buf = Vec::new();
    mcp::serve_in_root(&mut reader, &mut output_buf, &dir).unwrap();
    let lines: Vec<Value> = String::from_utf8(output_buf).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(lines.len(), reqs.len());
    assert_eq!(lines[0]["result"]["isError"], false);
    assert_eq!(lines[1]["result"]["isError"], false);
    assert_eq!(lines[2]["result"]["isError"], false);
    assert_eq!(lines[3]["result"]["isError"], false);
    assert!(lines[4..].iter().all(|l| l["result"]["isError"] == true));
    assert!(dir.join("sub/mcp.dbg").is_file());

    // Shmup build + validate with omitted genre proves .dbg genre inference runs shmup checks (emu_fire), not platformer.
    let sh_b: Value = serde_json::from_str(&mcp::handle_line_in_root(&json!({"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"makenes_build","arguments":{"idea":"space shmup shooter with a ship","output":"sh/game.nes"}}}).to_string(), &dir).unwrap()).unwrap();
    assert_eq!(sh_b["result"]["isError"], false);
    let sh_v: Value = serde_json::from_str(&mcp::handle_line_in_root(&json!({"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"makenes_validate","arguments":{"rom":"sh/game.nes"}}}).to_string(), &dir).unwrap()).unwrap();
    assert_eq!(sh_v["result"]["isError"], false);
    assert!(sh_v["result"]["content"][0]["text"].as_str().unwrap().contains("emu_fire"));

    // CLI module coverage (verifies auto sibling .dbg and --dbg flag).
    let spec_out = dir.join("spec.json");
    let rom_out = dir.join("cli.nes");
    let custom_dbg = dir.join("custom.dbg");
    let rep_md = dir.join("rep.md");
    let rep_json = dir.join("rep.json");
    let shot = dir.join("cli.png");
    let os = |a: &[&str]| -> Vec<std::ffi::OsString> { a.iter().map(std::ffi::OsString::from).collect() };
    assert!(cli::run_args(&os(&["makenes", "plan", "--idea", "cat collecting fish", "-o", spec_out.to_str().unwrap()])).unwrap());
    assert!(cli::run_args(&os(&["makenes", "plan", "--idea", "cat collecting fish"])).unwrap());
    assert!(cli::run_args(&os(&[
        "makenes", "build", "--spec", spec_out.to_str().unwrap(),
        "--assets", "examples/cat_sprite.png", "--levels", "examples/level1.json",
        "--seed", "9", "--genre", "platformer", "--mapper", "nrom",
        "--source", dir.join("src_out").to_str().unwrap(),
        "-o", rom_out.to_str().unwrap(), "--dbg", custom_dbg.to_str().unwrap(), "--validate",
        "--screenshot", shot.to_str().unwrap(), "--report", rep_md.to_str().unwrap(),
    ])).unwrap());
    assert!(custom_dbg.is_file());
    assert!(cli::run_args(&os(&["makenes", "validate", rom_out.to_str().unwrap(), "--dbg", dbg_path.to_str().unwrap(), "--report", rep_json.to_str().unwrap()])).unwrap());
    assert!(cli::run_args(&os(&["makenes", "validate", rom_out.to_str().unwrap()])).unwrap());
    assert!(cli::run_args(&os(&["makenes", "preview", rom_out.to_str().unwrap(), "-o", dir.join("c.png").to_str().unwrap()])).unwrap());
    assert!(cli::run_args(&os(&["makenes", "flash", rom_out.to_str().unwrap(), "--target", "everdrive"])).unwrap());
    assert!(cli::run_args(&os(&["makenes", "flash", rom_out.to_str().unwrap(), "--target", "everdrive", "--json"])).unwrap());
    assert!(cli::run_args(&os(&["makenes", "build"])).is_err());

    // Real binary smoke check via CARGO_BIN_EXE_makenes.
    let bin = env!("CARGO_BIN_EXE_makenes");
    let st = Command::new(bin).args(["plan", "--idea", "cat"]).status().unwrap();
    assert!(st.success());
    let st_err = Command::new(bin).args(["build"]).status().unwrap();
    assert!(!st_err.success());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn oklab_art_gen_and_cli_art() {
    use makenes::{art_gen, palette};

    // OKLab math + saliency-aware 3-color extraction preserving rare high-contrast outline/accent.
    let black = palette::rgb_to_oklab(0, 0, 0);
    let white = palette::rgb_to_oklab(255, 255, 255);
    assert!(palette::oklab_dist_sq(black, white) > 0.5);
    assert_eq!(palette::quantize_rgb(0, 0, 0), 0x0F);
    let mut rich = vec![[250, 158, 0, 255]; 40]; // dominant gold
    rich.extend(vec![[255, 165, 20, 255]; 20]); // close warm shade
    rich.extend(vec![[200, 120, 0, 255]; 15]);  // close mid brown
    rich.extend(vec![[0, 0, 0, 255]; 4]);       // rare black outline
    rich.extend(vec![[255, 255, 255, 255]; 4]); // rare bright eyes
    let (cols, mapped) = palette::extract_subpalette(&rich, None);
    assert!(cols.contains(&0x0F) && cols.contains(&0x20), "saliency lost accent/outline in {cols:?}");
    assert_eq!(mapped.len(), rich.len());

    // Anchor & palette parsing + error paths.
    assert_eq!(art_gen::Anchor::parse("bottom").unwrap(), art_gen::Anchor::Bottom);
    assert_eq!(art_gen::Anchor::parse("center").unwrap(), art_gen::Anchor::Center);
    assert_eq!(art_gen::Anchor::parse("full").unwrap(), art_gen::Anchor::Full);
    assert!(art_gen::Anchor::parse("top").is_err());
    assert_eq!(art_gen::parse_palette_hex("20,$27,0x0F").unwrap(), [0x20, 0x27, 0x0F]);
    assert!(art_gen::parse_palette_hex("20,27").is_err());
    assert!(art_gen::parse_palette_hex("20,ZZ,0F").is_err());
    assert!(art_gen::parse_palette_hex("20,0D,0F").is_err());
    assert_eq!(art_gen::ArtOptions::default().width, 16);

    // Strip background with opaque chroma + transparent corners no-op.
    let trans_img = vec![[0, 0, 0, 0]; 16];
    assert_eq!(art_gen::strip_background(4, 4, &trans_img), trans_img);
    let mut chroma = vec![[255, 0, 255, 255]; 64 * 32];
    for y in 4..28 {
        for x in 6..26 {
            chroma[y * 64 + x] = [250, 158, 0, 255];
        }
        // Semi-transparent fringe pixel becomes transparent.
        chroma[y * 64 + 5] = [255, 0, 255, 100];
    }
    // Leave transparent corner notches and a two-color tie cell inside the bbox.
    for y in 4..8 {
        for x in 6..10 {
            chroma[y * 64 + x] = [255, 0, 255, 255];
        }
    }
    chroma[10 * 64 + 10] = [255, 255, 255, 255];
    chroma[10 * 64 + 11] = [0, 0, 0, 255];
    // Frame 0 has a sprite; frame 1 stays empty to cover empty-slot branch.
    let opts = art_gen::ArtOptions {
        width: 16,
        height: 16,
        frames: 2,
        strip_bg: true,
        anchor: art_gen::Anchor::Bottom,
        dither: true,
        forced_palette: None,
        backdrop: None,
    };
    let res = art_gen::normalize_frames(64, 32, &chroma, &opts).unwrap();
    assert_eq!((res.width, res.height), (32, 16));
    assert_eq!(res.rgba[0][3], 0);
    assert!(!res.audit.grounded); // empty frame 1 isn't grounded
    assert!(!res.audit.warnings.is_empty());

    // Center & Full anchors + forced_palette + illegal forced_palette + validation errors.
    let full_opts = art_gen::ArtOptions {
        width: 8,
        height: 8,
        frames: 1,
        strip_bg: false,
        anchor: art_gen::Anchor::Full,
        dither: false,
        forced_palette: Some([0x20, 0x16, 0x0F]),
        backdrop: None,
    };
    let tile_in: Vec<[u8; 4]> = (0..16 * 16)
        .map(|i| {
            let (x, y) = (i % 16, i / 16);
            if x < 2 || y < 2 { [255, 255, 255, 255] } else { [0, 0, 0, 255] }
        })
        .collect();
    let tile_res = art_gen::normalize_frames(16, 16, &tile_in, &full_opts).unwrap();
    assert!(!tile_res.audit.seamless_edges);
    assert!(tile_res.audit.warnings.iter().any(|w| w.contains("seamlessly")));

    let center_opts = art_gen::ArtOptions { anchor: art_gen::Anchor::Center, ..full_opts.clone() };
    assert!(art_gen::normalize_frames(16, 16, &tile_in, &center_opts).unwrap().audit.grounded);

    let bad_pal = art_gen::ArtOptions { forced_palette: Some([0x0D, 0x10, 0x20]), ..full_opts.clone() };
    assert!(art_gen::normalize_frames(16, 16, &tile_in, &bad_pal).is_err());
    assert!(art_gen::normalize_frames(16, 16, &tile_in, &art_gen::ArtOptions { width: 0, ..full_opts.clone() }).is_err());
    assert!(art_gen::normalize_frames(16, 0, &[], &full_opts).is_err());
    assert!(art_gen::normalize_frames(16, 16, &tile_in[..4], &full_opts).is_err());
    assert!(art_gen::normalize_frames(1, 16, &tile_in[..16], &art_gen::ArtOptions { frames: 2, ..full_opts.clone() }).is_err());

    // Audit warnings for >3 colors, low fill, orphan pixel.
    let mut noisy = vec![[0, 0, 0, 0]; 16 * 16];
    noisy[0] = [255, 255, 255, 255];
    noisy[5] = [250, 158, 0, 255];
    noisy[10] = [255, 87, 255, 255];
    noisy[15] = [0, 0, 0, 255];
    let audit = art_gen::audit_rgba(16, 16, 1, &noisy, art_gen::Anchor::Bottom);
    assert_eq!(audit.orphan_pixels, 4);
    assert!(audit.warnings.len() >= 4);

    // Tied 2x2 cell directly covers sample_cell tie-breaker.
    let tied = vec![[255, 255, 255, 255], [0, 0, 0, 255], [255, 255, 255, 255], [0, 0, 0, 255]];
    let _ = art_gen::normalize_frames(2, 2, &tied, &art_gen::ArtOptions { width: 1, height: 1, anchor: art_gen::Anchor::Full, ..Default::default() }).unwrap();

    // File I/O + CLI `makenes art`.
    let dir = tmp_dir("art_cli");
    let raw_p = dir.join("raw.png");
    let out_p = dir.join("out.png");
    let prev_p = dir.join("prev.png");
    let prev_a = dir.join("prev_audit.png");
    art_gen::write_rgba_png(&raw_p, 64, 32, &chroma).unwrap();
    let noisy_p = dir.join("noisy.png");
    art_gen::write_rgba_png(&noisy_p, 16, 16, &noisy).unwrap();
    let os = |a: &[&str]| -> Vec<std::ffi::OsString> { a.iter().map(std::ffi::OsString::from).collect() };
    assert!(cli::run_args(&os(&[
        "makenes", "art", raw_p.to_str().unwrap(),
        "-o", out_p.to_str().unwrap(),
        "--width", "16", "--height", "16", "--frames", "2",
        "--strip-bg", "--anchor", "bottom", "--dither",
        "--palette", "20,27,0F", "--backdrop", "$01",
        "--preview", prev_p.to_str().unwrap(), "--scale", "4",
    ])).unwrap());
    assert!(cli::run_args(&os(&[
        "makenes", "art", raw_p.to_str().unwrap(),
        "-o", out_p.to_str().unwrap(), "--strip-bg",
    ])).unwrap());
    assert!(out_p.is_file() && prev_p.is_file());
    assert!(!cli::run_args(&os(&[
        "makenes", "art", noisy_p.to_str().unwrap(),
        "--audit-only", "--preview", prev_a.to_str().unwrap(),
    ])).unwrap());
    assert!(!cli::run_args(&os(&[
        "makenes", "art", noisy_p.to_str().unwrap(),
        "--audit-only",
    ])).unwrap());
    assert!(prev_a.is_file());
    assert!(cli::run_args(&os(&["makenes", "art", raw_p.to_str().unwrap()])).is_err());
    assert!(cli::run_args(&os(&["makenes", "art", raw_p.to_str().unwrap(), "-o", out_p.to_str().unwrap(), "--backdrop", "ZZ"])).is_err());
    assert!(art_gen::write_rgba_png(&dir.join("zero.png"), 0, 0, &[]).is_err());
    let _ = fs::remove_dir_all(&dir);
}


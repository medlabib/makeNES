use super::*;

#[test]
fn uxrom_cartridge_profile_and_compatibility() {
    let dir = tmp_dir("uxrom");
    for idea in ["cat platformer uxrom", "cat platformer mapper2", "cat platformer mapper 2"] {
        assert_eq!(spec::plan(idea, Some(1)).mapper, "uxrom");
    }
    let sports = spec::plan("football uxrom", Some(1));
    assert_eq!(sports.mapper, "uxrom");
    assert!(!sports.player.abilities.iter().any(|ability| ability == "dmc"));
    assert!(!sports.notes.iter().any(|note| note.starts_with("selected MMC3")));
    assert!(sports.notes.iter().any(|note| note.contains("selected UxROM")));
    assert_eq!(spec::plan("pseudo3d highway uxrom", Some(1)).mapper, "mmc3");
    let mut invalid = spec::plan("pseudo3d highway", Some(1));
    invalid.mapper = "uxrom".into();
    assert!(invalid.validate().is_err());

    for genre in ["platformer", "top-down", "shmup", "racing", "fighting", "football", "basketball"] {
        let mut sp = spec::plan(genre, Some(17));
        sp.genre = genre.into();
        sp.mapper = "uxrom".into();
        sp.levels = 2;
        let out = build::build_rom(&sp, None, None).unwrap();
        let again = build::build_rom(&sp, None, None).unwrap();
        assert_eq!(out.rom, again.rom, "{genre}");
        assert_eq!(&out.rom[..16], &[b'N', b'E', b'S', 0x1a, 8, 0, 0x20 | sp.mirroring_bit(), 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(out.rom.len(), 16 + 128 * 1024);
        assert_eq!(validate::extract_rom_palettes(&out.rom, &out.dbg), Some(out.palettes));
        let syms = validate::parse_dbg_symbols(&out.dbg);
        let off = 16 + 7 * 16384 + (syms["BANK_TABLE"] as usize - 0xC000);
        assert_eq!(&out.rom[off..off + 8], &[0, 1, 2, 3, 4, 5, 6, 7]);
        let rom = dir.join(format!("{genre}.nes"));
        fs::write(&rom, &out.rom).unwrap();
        let mut report = validate::validate_rom(&rom, Some(&out.dbg), Some(&sp), Some(out.bg_tiles), None).unwrap();
        validate::enforce_strict_validation(&mut report);
        assert!(report.passed, "{genre}: {:?}", report.checks);

        if genre == "platformer" {
            for (offset, byte) in [(4, 4), (5, 1), (6, 0x22), (7, 8)] {
                let mut malformed = out.rom.clone();
                malformed[offset] = byte;
                let checks = validate::validate_static(&malformed, None, None, None);
                assert_eq!(checks[0].status, "fail");
            }
            let checks = validate::validate_static(&out.rom[..out.rom.len() - 1], None, None, None);
            assert_eq!(checks[0].status, "fail");
            let mut malformed = out.rom.clone();
            let off = malformed.len() - 2;
            malformed[off..].copy_from_slice(&0x8000u16.to_le_bytes());
            assert!(validate::validate_static(&malformed, None, None, None)
                .iter().any(|c| c.name == "vectors" && c.status == "fail"));
            for target in [hardware::FlashTarget::EverDrive, hardware::FlashTarget::PowerPak, hardware::FlashTarget::InlRetro, hardware::FlashTarget::NesMaker] {
                let guide = hardware::flash_plan(&rom, target, Some(&out.palettes)).unwrap();
                assert_eq!(guide.compatible, target != hardware::FlashTarget::NesMaker);
                assert_eq!(guide.sha256, out.sha256);
                assert_eq!(guide.hardware_status, "unverified");
                assert!(guide.hardware_checklist.iter().any(|s| s.contains("stage 6 to 7")));
                assert!(hardware::format_flash_guide(&guide).contains(&out.sha256));
            }
        }
    }
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn uxrom_campaign_crosses_prg_bank_and_finishes() {
    let dir = tmp_dir("uxrom_banks");
    let mut sp = spec::plan("simple cat platformer uxrom", Some(1));
    sp.levels = 7;
    sp.enemies.clear();
    sp.cutscenes.clear();
    let stage = "..P.....X.......................\n################################\n";
    // The final stage starts farther right and has a different exit location.
    let last = "....P.....X.....................\n################################\n";
    let raw = [stage; 6].join("---\n") + "---\n" + last;
    let stages = level::Level::parse_many(&raw, "platformer").unwrap();
    let built = build::build_rom(&sp, Some(stages), None).unwrap();
    let rom = dir.join("banked.nes");
    fs::write(&rom, &built.rom).unwrap();
    let mut inputs = Vec::new();
    for i in 0..7 {
        let start = 15 + i * 180;
        inputs.push(json!({"from":start,"to":start+5,"buttons":["start"]}));
        inputs.push(json!({"from":start+20,"to":start+120,"buttons":["right"]}));
    }
    let replay = validate::parse_replay(&json!({
        "frames":1260,"inputs":inputs,
        "assertions":[
            {"frame":1110,"symbol":"level","equals":6},
            {"frame":1110,"symbol":"state","equals":1},
            {"frame":1110,"symbol":"px_lo","equals":64},
            {"frame":1250,"symbol":"level","equals":7},
            {"frame":1250,"symbol":"state","equals":5}
        ],
        "expect":{"level_at_least":7,"state_in":[5],"max_lag":0,"max_sprites":8}
    }).to_string()).unwrap();
    let result = validate::validate_replay(&rom, Some(&built.dbg), &replay).unwrap();
    assert_eq!(result.status, "pass", "{result:?}");
    let _ = fs::remove_dir_all(dir);
}

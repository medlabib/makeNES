use super::*;
use makenes::mechanics::Mechanics;
use serde_json::Value;

const SKY: &str = include_str!("../../examples/sky-steps.json");
const MAP: &str = include_str!("../../examples/sky-steps.txt");

fn game(idea: &str, fields: Value) -> spec::GameSpec {
    let mut sp = spec::plan(idea, Some(42));
    sp.mechanics = Some(serde_json::from_value(fields).unwrap());
    sp
}

fn play(built: &build::BuildOutput, script: Value) -> validate::CheckResult {
    let dir = tmp_dir("mechanics");
    let rom = dir.join("game.nes");
    fs::write(&rom, &built.rom).unwrap();
    let replay = validate::parse_replay(&script.to_string()).unwrap();
    let result = validate::validate_replay(&rom, Some(&built.dbg), &replay).unwrap();
    let _ = fs::remove_dir_all(dir);
    assert_eq!(result.status, "pass", "{result:?}");
    result
}

#[test]
fn reject_unsupported_mechanics_and_impossible_campaigns() {
    for fields in [
        json!({"script":"loop"}), json!({"ability":"warp"}),
        json!({"objective":{"collect":256}}),
        json!({"animation":{"player_ticks":4,"enemy_ticks":8,"extra":2}}),
        json!({"boss_phases":[{"hp":1,"attack_ticks":20,"script":"loop"}]}),
    ] {
        assert!(serde_json::from_value::<Mechanics>(fields).is_err());
    }
    let phase = json!({"hp":3,"attack_ticks":32});
    for (genre, fields, message) in [
        ("shmup", json!({"ability":"air_jump"}), "ability"),
        ("platformer", json!({"enemy_behavior":"guard"}), "enemy_behavior"),
        ("topdown", json!({"interaction":"drop_on_kill"}), "drop_on_kill"),
        ("racing", json!({"interaction":{"boost_frames":91}}), "boost_frames"),
        ("football", json!({"interaction":{"tackle_radius":3}}), "tackle_radius"),
        ("basketball", json!({"interaction":{"contest_radius":33}}), "contest_radius"),
        ("fighting", json!({"objective":{"round_wins":4}}), "round_wins"),
        ("platformer", json!({"objective":{"collect":0}}), "collect"),
        ("shmup", json!({"objective":{"collect":1}}), "collect"),
        ("platformer", json!({"animation":{"player_ticks":2,"enemy_ticks":3}}), "ticks"),
        ("racing", json!({"animation":{"player_ticks":4,"enemy_ticks":8}}), "animation"),
        ("platformer", json!({"boss_phases":[phase,phase,phase,phase]}), "three"),
        ("platformer", json!({"boss_phases":[phase,phase]}), "descending"),
        ("topdown", json!({"boss_phases":[{"hp":7,"attack_ticks":48}]}), "maximum"),
        ("shmup", json!({"boss_phases":[{"hp":8,"attack_ticks":11}]}), "attack_ticks"),
        ("platformer", json!({"objective":{"collect":1},"boss_phases":[phase]}), "collect"),
    ] {
        let err = game(genre, fields).validate().unwrap_err();
        assert!(err.contains(message), "{err}");
    }
    let mut conflict = game("platformer", json!({"objective":"defeat_boss"}));
    conflict.rules = Some(makenes::rules::GameRules {
        win_score_thousands: Some(1),
        ..Default::default()
    });
    assert!(conflict.validate().unwrap_err().contains("win_score_thousands"));

    for (fields, row, message) in [
        (json!({"objective":{"collect":2}}), "P..o..X", "found 1"),
        (json!({"objective":{"collect":1}}), "P.o.G.X", "bypass"),
        (json!({"objective":"defeat_boss"}), "P.....X", "final stage"),
        (json!({"objective":"defeat_boss"}), "P.G.G.X", "one G"),
        (json!({"boss_phases":[phase]}), "P.....X", "needs a G"),
    ] {
        let sp = game("platformer", fields);
        let lv = level::Level::parse(&format!("{row}\n################")).unwrap();
        let Err(err) = build::build_rom(&sp, Some(vec![lv]), None) else {
            panic!("accepted {row}");
        };
        assert!(err.contains(message), "{err}");
    }
}

#[test]
fn defaults_are_byte_identical_and_genre_options_change_native_roms() {
    for (idea, fields) in [
        ("platformer", json!({"ability":"air_jump","enemy_behavior":"jumper",
            "objective":"defeat_boss","boss_phases":[{"hp":6,"attack_ticks":40},{"hp":2,"attack_ticks":12}]})),
        ("topdown", json!({"enemy_behavior":"wisp","ability":"wide_slash"})),
        ("shmup", json!({"enemy_behavior":"diver","interaction":"drop_on_kill"})),
        ("racing", json!({"interaction":{"boost_frames":80}})),
        ("pseudo3d", json!({"interaction":"traffic_stop"})),
        ("football", json!({"interaction":{"tackle_radius":20}})),
        ("basketball", json!({"interaction":{"contest_radius":4}})),
        ("fighting", json!({"objective":{"round_wins":3}})),
    ] {
        let mut sp = spec::plan(idea, Some(42));
        sp.levels = 1;
        sp.screens = 2;
        let ordinary = build::build_rom(&sp, None, None).unwrap();
        assert!(serde_json::to_value(&sp).unwrap().get("mechanics").is_none());
        sp.mechanics = Some(Mechanics::default());
        assert_eq!(ordinary.rom, build::build_rom(&sp, None, None).unwrap().rom);
        sp.mechanics = Some(serde_json::from_value(fields.clone()).unwrap());
        assert_eq!(serde_json::to_value(&sp).unwrap()["mechanics"], fields);
        let changed = build::build_rom(&sp, None, None).unwrap();
        assert_ne!(ordinary.sha256, changed.sha256, "{idea}");
    }
}

#[test]
fn sky_steps_matches_cli_and_mcp_and_counts_linked_bytes() {
    let sp: spec::GameSpec = serde_json::from_str(SKY).unwrap();
    let stages = level::Level::parse_many(MAP, &sp.genre).unwrap();
    assert!(level::lint_platformer(&stages[0], 0).iter().any(|i| i.kind == "enemy_over_pit"));
    let built = build::build_rom(&sp, Some(stages), None).unwrap();
    assert!(!built.level_issues.iter().any(|i| i.contains("enemy_over_pit")));
    let usage = sp.mechanics.as_ref().unwrap().usage(&built.dbg);
    assert_eq!(usage["extra_zp_bytes"], 2);
    assert_eq!(usage["phase_table_bytes"], 0);
    assert!(usage["linked_segment_bytes"]["CODE"].as_u64().unwrap() > 0, "{usage}");

    let dir = tmp_dir("sky");
    let spec_path = dir.join("spec.json");
    let map_path = dir.join("map.txt");
    let rom = dir.join("cli.nes");
    fs::write(&spec_path, SKY).unwrap();
    fs::write(&map_path, MAP).unwrap();
    assert!(cli::run_args(&os(&[
        "makenes", "build", "--spec", spec_path.to_str().unwrap(),
        "--levels", map_path.to_str().unwrap(), "-o", rom.to_str().unwrap(),
    ])).unwrap());
    assert_eq!(built.rom, fs::read(rom).unwrap());
    let call = json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{
        "name":"makenes_build","arguments":{"spec":sp,"levels":"map.txt","output":"mcp.nes"}
    }});
    let reply = mcp::handle_line_in_root(&call.to_string(), &dir).unwrap();
    let response: Value = serde_json::from_str(&reply).unwrap();
    assert_eq!(response["result"]["isError"], false, "{reply}");
    let data: Value = serde_json::from_str(response["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(data["mechanics_usage"], usage);
    assert_eq!(built.rom, fs::read(dir.join("mcp.nes")).unwrap());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn sky_steps_requires_two_pickups_and_a_fresh_air_press() {
    let sp: spec::GameSpec = serde_json::from_str(SKY).unwrap();
    let built = build::build_rom(&sp, Some(level::Level::parse_many(MAP, &sp.genre).unwrap()), None).unwrap();
    play(&built, json!({
        "frames":240,
        "inputs":[{"from":15,"to":20,"buttons":["start"]},{"from":35,"to":225,"buttons":["right"]}],
        "assertions":[
            {"frame":80,"symbol":"state","equals":1},
            {"frame":80,"symbol":"e_type","equals":128},
            {"frame":80,"symbol":"items_left","equals":2},
            {"frame":155,"symbol":"items_left","equals":0}
        ],
        "expect":{"level_at_least":1,"min_score":1020,"state_in":[5],"max_lag":0,"max_sprites":8}
    }));
    play(&built, json!({
        "frames":165,
        "inputs":[
            {"from":15,"to":20,"buttons":["start"]},
            {"from":40,"to":52,"buttons":["a"]},{"from":58,"to":72,"buttons":["a"]}
        ],
        "assertions":[
            {"frame":50,"symbol":"air_jump_used","equals":0},
            {"frame":64,"symbol":"air_jump_used","equals":1},
            {"frame":155,"symbol":"air_jump_used","equals":0}
        ],
        "expect":{"state_in":[1],"max_lag":0,"max_sprites":8}
    }));
}

#[test]
fn guardian_locks_the_exit_and_reloads_its_cooldown_from_remaining_hp() {
    let sp = game("topdown", json!({
        "ability":"wide_slash","enemy_behavior":"guard","objective":"defeat_boss",
        "animation":{"player_ticks":2,"enemy_ticks":16},
        "boss_phases":[{"hp":2,"attack_ticks":20},{"hp":1,"attack_ticks":120}]
    }));
    assert_eq!(sp.mechanics.as_ref().unwrap().phase_table(), [120, 20]);
    let mut stage = level::Level {
        grid: vec![[0; level::ROWS]; 16],
        start: (3, 7),
        ents: vec![(5, 0x20 | 7)],
    };
    // Stand directly on X. Waiting must never bypass the guardian.
    stage.grid[3][7] = makenes::art::TD_EXIT;
    let built = build::build_rom(&sp, Some(vec![stage]), None).unwrap();
    let result = play(&built, json!({
        "frames":150,
        "inputs":[
            {"from":15,"to":20,"buttons":["start"]},
            {"from":38,"to":41,"buttons":["a"]},{"from":100,"to":103,"buttons":["a"]}
        ],
        "assertions":[
            {"frame":35,"symbol":"state","equals":1},
            {"frame":35,"symbol":"e_hp","equals":2},
            {"frame":55,"symbol":"e_hp","equals":1},
            {"frame":130,"symbol":"kill_cnt","equals":1}
        ],
        "watch":[{"frame":90,"symbol":"e_cd"}],
        "expect":{"state_in":[6],"level_at_least":1,"max_lag":0,"max_sprites":8}
    }));
    assert!(result.samples[0].value > 80, "{result:?}");
}

#[test]
fn shooter_shield_and_cruiser_use_the_existing_entity_pool() {
    let sp = game("shmup", json!({
        "ability":"start_shield","enemy_behavior":"cruiser","interaction":"drop_on_kill",
        "objective":"defeat_boss","animation":{"player_ticks":32,"enemy_ticks":2},
        "boss_phases":[{"hp":8,"attack_ticks":120},{"hp":5,"attack_ticks":40},{"hp":1,"attack_ticks":12}]
    }));
    assert_eq!(sp.mechanics.as_ref().unwrap().phase_table(), [12,40,40,40,40,120,120,120]);
    let stage = level::Level {
        grid: vec![[0; level::ROWS]; 32],
        start: (2, 7),
        ents: vec![(14, 8), (26, 0x20 | 7)],
    };
    let built = build::build_rom(&sp, Some(vec![stage]), None).unwrap();
    play(&built, json!({
        "frames":60,"inputs":[{"from":15,"to":20,"buttons":["start"]}],
        "assertions":[
            {"frame":45,"symbol":"shield","equals":1},
            {"frame":45,"symbol":"e_type","equals":64},
            {"frame":45,"symbol":"e_hp","equals":3}
        ],
        "expect":{"state_in":[1],"max_lag":0,"max_sprites":8}
    }));
}

#[test]
fn one_round_match_ends_after_the_first_knockout() {
    let mut sp = game("fighting", json!({"objective":{"round_wins":1}}));
    sp.rules = Some(makenes::rules::GameRules { fighter_hp: Some(8), ..Default::default() });
    let built = build::build_rom(&sp, None, None).unwrap();
    play(&built, json!({
        "frames":390,
        "inputs":[{"from":12,"to":14,"buttons":["select"]},{"from":20,"to":23,"buttons":["start"]}],
        "inputs_p2":[
            {"from":60,"to":63,"buttons":["a","b"]},
            {"from":125,"to":128,"buttons":["a","b"]},
            {"from":190,"to":193,"buttons":["a","b"]}
        ],
        "assertions":[
            {"frame":45,"symbol":"two_player","equals":1},
            {"frame":260,"symbol":"fight_hp1","equals":0},
            {"frame":260,"symbol":"fight_round","equals":1}
        ],
        "expect":{"state_in":[0],"max_lag":0,"max_sprites":8}
    }));
}

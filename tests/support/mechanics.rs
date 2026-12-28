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
        ("shmup", json!({"interaction":"heal_on_pickup"}), "heal_on_pickup"),
        ("racing", json!({"interaction":"traffic_stop"}), "traffic_stop"),
        ("pseudo3d", json!({"interaction":{"boost_frames":1}}), "boost_frames"),
        ("basketball", json!({"interaction":{"tackle_radius":8}}), "tackle_radius"),
        ("football", json!({"interaction":{"contest_radius":16}}), "contest_radius"),
        ("shmup", json!({"objective":{"round_wins":1}}), "round_wins"),
        ("fighting", json!({"objective":"defeat_boss"}), "defeat_boss"),
        ("basketball", json!({"boss_phases":[phase]}), "boss_phases"),
        ("shmup", json!({"boss_phases":[{"hp":0,"attack_ticks":40}]}), "positive"),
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
    assert_eq!(Mechanics::default().usage("seg\tname=\"EMPTY\"\n")["linked_segment_bytes"], json!({}));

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

#[test]
fn boost_pads_and_traffic_change_speed_in_play() {
    let racer = game("racing", json!({"interaction":{"boost_frames":80}}));
    let mut track = level::Level {
        grid: vec![[makenes::art::RC_BOOST; level::ROWS]; 16],
        start: (4, 8),
        ents: vec![],
    };
    track.grid[0][0] = makenes::art::RC_FINISH;
    let built = build::build_rom(&racer, Some(vec![track]), None).unwrap();
    play(&built, json!({
        "frames":60,"inputs":[{"from":15,"to":20,"buttons":["start"]}],
        "assertions":[{"frame":40,"symbol":"car_boost","equals":80}],
        "expect":{"state_in":[1],"max_lag":0,"max_sprites":8}
    }));

    // Keep accelerating through the first rival. A collision must take the
    // player all the way back to zero before the throttle recovers.
    let highway = game("pseudo3d", json!({"interaction":"traffic_stop"}));
    let built = build::build_rom(&highway, None, None).unwrap();
    let watch: Vec<_> = (40..85).map(|frame| json!({"frame":frame,"symbol":"road_spd"})).collect();
    let result = play(&built, json!({
        "frames":90,"watch":watch,
        "inputs":[{"from":15,"to":20,"buttons":["start"]},{"from":35,"to":88,"buttons":["a"]}],
        "expect":{"state_in":[1],"max_lag":0,"max_sprites":8}
    }));
    assert!(result.samples.windows(3).any(|w| {
        w[0].value >= 16 && w[1].value == 0 && w[2].value == 2
    }), "{result:?}");
}

#[test]
fn stationary_second_controller_is_inside_only_the_wider_radii() {
    // The quarterback runs down y=112. The nearest defenders are 16 and
    // 20 pixels off that lane. Keep player two stationary in both trials.
    for (radius, phase) in [(4, 1), (20, 2)] {
        let sp = game("football", json!({"interaction":{"tackle_radius":radius}}));
        let built = build::build_rom(&sp, None, None).unwrap();
        play(&built, json!({
            "frames":100,
            "inputs":[
                {"from":12,"to":14,"buttons":["select"]},
                {"from":20,"to":25,"buttons":["start"]},
                {"from":35,"to":96,"buttons":["a","right"]}
            ],
            "assertions":[
                {"frame":45,"symbol":"two_player","equals":1},
                {"frame":90,"symbol":"fb_phase","equals":phase}
            ],
            "expect":{"state_in":[1],"max_lag":0,"max_sprites":8}
        }));
    }
    // Move 56 pixels from x=120 toward the defender at x=200. Release in
    // the timing window while still 24 pixels away.
    for (radius, sweet) in [(4, 1), (32, 0)] {
        let sp = game("basketball", json!({"interaction":{"contest_radius":radius}}));
        let built = build::build_rom(&sp, None, None).unwrap();
        play(&built, json!({
            "frames":85,
            "inputs":[
                {"from":12,"to":14,"buttons":["select"]},
                {"from":20,"to":25,"buttons":["start"]},
                {"from":35,"to":44,"buttons":["right"]},
                {"from":45,"to":62,"buttons":["right","a"]}
            ],
            "assertions":[
                {"frame":45,"symbol":"two_player","equals":1},
                {"frame":75,"symbol":"shot_active","equals":1},
                {"frame":75,"symbol":"shot_sweet","equals":sweet}
            ],
            "expect":{"state_in":[1],"max_lag":0,"max_sprites":8}
        }));
    }
}

#[test]
fn dungeon_pickups_restore_lives_until_the_cap_and_unlock_the_exit() {
    let sp = game("topdown", json!({"objective":{"collect":3},"interaction":"heal_on_pickup"}));
    let mut lv = level::Level { grid: vec![[0; level::ROWS]; 16], start: (2, 7), ents: vec![] };
    for c in [4, 6, 8] {
        lv.grid[c][7] = makenes::art::TD_ITEM;
    }
    lv.grid[3][7] = makenes::art::TD_EXIT;
    lv.grid[11][7] = makenes::art::TD_EXIT;
    let built = build::build_rom(&sp, Some(vec![lv]), None).unwrap();
    play(&built, json!({
        "frames":155,
        "inputs":[{"from":15,"to":20,"buttons":["start"]},{"from":35,"to":140,"buttons":["right"]}],
        "assertions":[
            {"frame":60,"symbol":"items_left","equals":2},
            {"frame":60,"symbol":"lives","equals":4},
            {"frame":110,"symbol":"items_left","equals":0},
            {"frame":110,"symbol":"lives","equals":5}
        ],
        "expect":{"state_in":[6],"level_at_least":1,"max_lag":0,"max_sprites":8}
    }));
}

#[test]
fn required_platformer_boss_takes_priority_over_a_full_pool() {
    let sp = game("platformer", json!({"objective":"defeat_boss","boss_phases":[{"hp":3,"attack_ticks":60}]}));
    let mut lv = level::Level::parse(MAP).unwrap();
    lv.ents = vec![(7, 0x83), (8, 0x85), (9, 0x87), (10, 0x89), (11, 0x8b), (12, 0x8c), (14, 0x26)];
    let built = build::build_rom(&sp, Some(vec![lv]), None).unwrap();
    play(&built, json!({
        "frames":55,
        "inputs":[{"from":15,"to":20,"buttons":["start"]}],
        "assertions":[
            {"frame":40,"symbol":"boss_idx","equals":5},
            {"frame":40,"symbol":"spawn_idx","equals":7}
        ],
        "expect":{"state_in":[1],"max_lag":0,"max_sprites":8}
    }));
}

#[test]
fn diver_drops_a_power_up_on_the_first_kill() {
    let sp = game("shmup", json!({"enemy_behavior":"diver","interaction":"drop_on_kill"}));
    let lv = level::Level { grid: vec![[0; level::ROWS]; 32], start: (2, 7), ents: vec![(14, 7)] };
    let built = build::build_rom(&sp, Some(vec![lv]), None).unwrap();
    play(&built, json!({
        "frames":100,
        "inputs":[{"from":15,"to":20,"buttons":["start"]},{"from":35,"to":58,"buttons":["a"]}],
        "assertions":[
            {"frame":45,"symbol":"e_type","equals":128},
            {"frame":90,"symbol":"kill_cnt","equals":1},
            {"frame":90,"symbol":"pwr_alive","equals":1}
        ],
        "expect":{"state_in":[1],"max_lag":0,"max_sprites":8}
    }));
}

#[test]
fn wide_slash_reaches_a_guard_outside_the_normal_hit_area() {
    for (fields, hp) in [
        (json!({"enemy_behavior":"guard"}), 3),
        (json!({"enemy_behavior":"guard","ability":"wide_slash"}), 2),
    ] {
        let sp = game("topdown", fields);
        let stage = level::Level {
            grid: vec![[0; level::ROWS]; 16], start: (3, 7), ents: vec![(5, 9)],
        };
        let built = build::build_rom(&sp, Some(vec![stage]), None).unwrap();
        // Four ticks down at normal speed put the slash 22 px above the guard.
        play(&built, json!({
            "frames":70,
            "inputs":[
                {"from":15,"to":20,"buttons":["start"]},
                {"from":35,"to":38,"buttons":["down"]},
                {"from":40,"to":41,"buttons":["right"]},
                {"from":45,"to":47,"buttons":["a"]}
            ],
            "assertions":[
                {"frame":60,"symbol":"e_type","equals":64},
                {"frame":60,"symbol":"e_hp","equals":hp}
            ],
            "expect":{"state_in":[1],"max_lag":0,"max_sprites":8}
        }));
    }
}

#[test]
fn animation_changes_only_render_masks_on_each_mapper() {
    for mapper in ["nrom", "unrom512", "mmc3"] {
        let mut sp = game("platformer", json!({
            "ability":"air_jump","animation":{"player_ticks":2,"enemy_ticks":32},
            "boss_phases":[{"hp":6,"attack_ticks":90},{"hp":3,"attack_ticks":30}]
        }));
        sp.mapper = mapper.into();
        sp.levels = 1;
        let first = build::build_rom(&sp, None, None).unwrap();
        sp.mechanics.as_mut().unwrap().animation = None;
        let second = build::build_rom(&sp, None, None).unwrap();
        let diffs: Vec<_> = first.rom.iter().zip(&second.rom)
            .filter(|(a, b)| a != b).map(|(&a, &b)| (a, b)).collect();
        assert_eq!(diffs, [(2, 8), (32, 16), (32, 8), (32, 8), (32, 8)], "{mapper}");
    }
}

#[test]
fn a_quota_cannot_unlock_a_missing_exit() {
    let sp = game("topdown", json!({"objective":{"collect":1}}));
    // JSON maps can omit X even though the ASCII parser requires it.
    let mut lv = level::Level { grid: vec![[0; level::ROWS]; 16], start: (2, 7), ents: vec![] };
    lv.grid[4][7] = makenes::art::TD_ITEM;
    let Err(err) = build::build_rom(&sp, Some(vec![lv]), None) else {
        panic!("accepted a quota without a stage exit");
    };
    assert!(err.contains("needs an X exit"), "{err}");
}

#[test]
fn wide_slash_cannot_wrap_to_the_other_side_of_the_room() {
    let sp = game("topdown", json!({"ability":"wide_slash","enemy_behavior":"guard"}));
    let mut stage = level::Level {
        grid: vec![[0; level::ROWS]; 16], start: (14, 7), ents: vec![(0, 7)],
    };
    stage.grid[1][7] = makenes::art::TD_WALL;
    let built = build::build_rom(&sp, Some(vec![stage]), None).unwrap();
    play(&built, json!({
        "frames":60,
        "inputs":[{"from":15,"to":20,"buttons":["start"]},{"from":40,"to":42,"buttons":["a"]}],
        "assertions":[
            {"frame":45,"symbol":"atk_x","equals":240},
            {"frame":45,"symbol":"e_hp","equals":3}
        ],
        "expect":{"state_in":[1],"max_lag":0,"max_sprites":8}
    }));
}

#[test]
fn mechanics_budget_uses_only_linked_sizes_and_the_first_hp_threshold() {
    let sp = game("shmup", json!({"boss_phases":[
        {"hp":8,"attack_ticks":120},{"hp":1,"attack_ticks":12}
    ]}));
    let dbg = "seg\tid=0,name=\"CODE\",size=0x1a2\n\
               seg\tid=1,name=\"MISSING\"\n\
               seg\tid=2,name=\"INVALID\",size=0xzz\n";
    let usage = sp.mechanics.unwrap().usage(dbg);
    assert_eq!(usage, json!({
        "extra_zp_bytes":0,"phase_table_bytes":8,"linked_segment_bytes":{"CODE":418}
    }));
}

#[test]
fn ordinary_enemies_keep_their_behavior_when_only_timing_changes() {
    let stage = level::Level::parse("..P.....E.............X.\n########################").unwrap();
    let sp = game("platformer", json!({"animation":{"player_ticks":4,"enemy_ticks":8}}));
    let built = build::build_rom(&sp, Some(vec![stage]), None).unwrap();
    play(&built, json!({
        "frames":60,
        "inputs":[{"from":15,"to":20,"buttons":["start"]}],
        "assertions":[{"frame":45,"symbol":"e_type","equals":0}],
        "expect":{"state_in":[1],"max_lag":0,"max_sprites":8}
    }));
}

#[test]
fn topdown_heal_on_pickup_respects_rules_lives_above_five() {
    let mut sp = game("topdown", json!({"interaction":"heal_on_pickup"}));
    sp.rules = Some(makenes::rules::GameRules { lives: Some(7), ..Default::default() });
    let mut stage = level::Level {
        grid: vec![[0; level::ROWS]; 16],
        start: (4, 7),
        ents: vec![(4, 7)],
    };
    stage.grid[3][7] = makenes::art::TD_ITEM;
    stage.grid[2][7] = makenes::art::TD_ITEM;
    let built = build::build_rom(&sp, Some(vec![stage]), None).unwrap();
    play(&built, json!({
        "frames":105,
        "inputs":[
            {"from":15,"to":20,"buttons":["start"]},
            {"from":42,"to":88,"buttons":["left"]}
        ],
        "assertions":[
            {"frame":35,"symbol":"state","equals":1},
            {"frame":35,"symbol":"lives","equals":6},
            {"frame":100,"symbol":"lives","equals":7}
        ],
        "expect":{"min_score":20,"state_in":[1],"max_lag":0,"max_sprites":8}
    }));
}

#[test]
fn platformer_boss_eviction_preserves_moving_platform_in_last_slot() {
    let sp = game("platformer", json!({"objective":"defeat_boss"}));
    let mut grid = vec![[0; level::ROWS]; 24];
    for col in &mut grid {
        col[12] = 1;
    }
    grid[22][11] = makenes::art::MT_EXIT;
    let stage = level::Level {
        grid,
        start: (2, 11),
        ents: vec![
            (8, 0x80 | 2),
            (9, 0x80 | 4),
            (10, 0x80 | 6),
            (11, 0x80 | 7),
            (12, 0x80 | 8),
            (13, 0x60 | 9),
            (14, 0x20 | 11),
        ],
    };
    let built = build::build_rom(&sp, Some(vec![stage]), None).unwrap();
    play(&built, json!({
        "frames":55,
        "inputs":[{"from":15,"to":20,"buttons":["start"]}],
        "assertions":[
            {"frame":40,"symbol":"state","equals":1},
            {"frame":40,"symbol":"boss_idx","equals":4}
        ],
        "expect":{"state_in":[1],"max_lag":0,"max_sprites":8}
    }));
}

#[test]
fn check_story_flag_preserves_zero_flag_for_index_zero_and_nonzero() {
    let mut sp = game("topdown", json!({}));
    sp.cutscenes = vec![makenes::story::CutsceneBeat {
        after_level: 0,
        flag_req: None,
        speaker: None,
        song: None,
        flag_set: Some(0),
        text: "GO".into(),
    }];
    sp.dialogues = vec![
        makenes::story::DialogueEntry {
            room: 0,
            flag_req: Some(0),
            flag_set: Some(2),
            text: "ZERO OK".into(),
        },
        makenes::story::DialogueEntry {
            room: 0,
            flag_req: Some(3),
            flag_set: Some(4),
            text: "NEVER".into(),
        },
    ];
    let mut stage = level::Level {
        grid: vec![[0; level::ROWS]; 16],
        start: (4, 7),
        ents: vec![],
    };
    stage.grid[5][7] = makenes::art::TD_NPC;
    let built = build::build_rom(&sp, Some(vec![stage]), None).unwrap();
    play(&built, json!({
        "frames": 60,
        "inputs": [
            {"from": 15, "to": 20, "buttons": ["start"]},
            {"from": 28, "to": 31, "buttons": ["a"]},
            {"from": 44, "to": 47, "buttons": ["a"]}
        ],
        "assertions": [
            {"frame": 24, "symbol": "state", "equals": 7},
            {"frame": 38, "symbol": "state", "equals": 1},
            {"frame": 55, "symbol": "state", "equals": 5},
            {"frame": 55, "symbol": "story_flags", "equals": 5}
        ],
        "expect": {"state_in": [5], "max_lag": 0, "max_sprites": 8}
    }));
}

#[test]
fn ending_screens_clear_pending_hud_and_cursor_and_avoid_score_overlap() {
    // 1. Basketball ending must clear pending hud_dirty and keep OAM sprite 0 hidden ($FE).
    let mut bb = game("basketball", json!({}));
    bb.levels = 1;
    bb.cutscenes.clear();
    bb.rules = Some(makenes::rules::GameRules { match_points: Some(2), ..Default::default() });
    let built_bb = build::build_rom(&bb, None, None).unwrap();
    play(&built_bb, json!({
        "frames": 320,
        "inputs": [
            {"from": 15, "to": 20, "buttons": ["start"]},
            {"from": 35, "to": 120, "buttons": ["right"]},
            {"from": 125, "to": 135, "buttons": ["b"]},
            {"from": 148, "to": 215, "buttons": ["right", "up"]},
            {"from": 225, "to": 238, "buttons": ["a"]}
        ],
        "assertions": [
            {"frame": 300, "symbol": "state", "equals": 5},
            {"frame": 300, "symbol": "hud_dirty", "equals": 0},
            {"frame": 300, "symbol": "oam", "equals": 255}
        ],
        "expect": {"state_in": [5], "max_lag": 0, "max_sprites": 8}
    }));

    // 2. Top-down ending must place celebration sprite at y=176 (below PRESS START), not y=112 (over SCORE).
    let mut td = game("topdown", json!({}));
    td.levels = 1;
    td.cutscenes.clear();
    let mut stage = level::Level { grid: vec![[0; level::ROWS]; 16], start: (3, 7), ents: vec![] };
    stage.grid[5][7] = makenes::art::TD_EXIT;
    let built_td = build::build_rom(&td, Some(vec![stage]), None).unwrap();
    play(&built_td, json!({
        "frames": 90,
        "inputs": [
            {"from": 15, "to": 20, "buttons": ["start"]},
            {"from": 35, "to": 70, "buttons": ["right"]}
        ],
        "assertions": [
            {"frame": 80, "symbol": "state", "equals": 6},
            {"frame": 80, "symbol": "oam", "equals": 175}
        ],
        "expect": {"state_in": [6], "max_lag": 0, "max_sprites": 8}
    }));
}

#[test]
fn topdown_vehicle_enter_drive_ram_and_exit() {
    assert!(game("platformer", json!({"ability": "vehicle"})).validate().is_err());
    let sp = game("topdown", json!({"ability": "vehicle"}));
    assert_eq!(sp.mechanics.as_ref().unwrap().extra_zp_bytes(), 4);
    let stage = level::Level {
        grid: vec![[0; level::ROWS]; 16],
        start: (3, 7),
        ents: vec![(9, 7)],
    };
    let built = build::build_rom(&sp, Some(vec![stage]), None).unwrap();
    play(&built, json!({
        "frames": 150,
        "inputs": [
            {"from": 15, "to": 20, "buttons": ["start"]},
            {"from": 35, "to": 38, "buttons": ["b"]},
            {"from": 42, "to": 100, "buttons": ["right"]},
            {"from": 110, "to": 113, "buttons": ["b"]},
            {"from": 118, "to": 132, "buttons": ["left"]}
        ],
        "assertions": [
            {"frame": 30, "symbol": "in_car", "equals": 0},
            {"frame": 40, "symbol": "in_car", "equals": 1},
            {"frame": 105, "symbol": "kill_cnt", "equals": 1},
            {"frame": 105, "symbol": "lives", "equals": 3},
            {"frame": 140, "symbol": "in_car", "equals": 0}
        ],
        "expect": {"min_score": 10, "state_in": [1], "max_lag": 0, "max_sprites": 8}
    }));
}



#[test]
fn platformer_pickup_quota_uses_native_stage_table() {
    let mut sp: spec::GameSpec = serde_json::from_str(SKY).unwrap();
    sp.mechanics.as_mut().unwrap().objective = None;
    sp.stage_overrides = vec![makenes::stage::StageOverride { collect_goal: Some(2), ..Default::default() }];
    let built = build::build_rom(&sp, Some(level::Level::parse_many(MAP, &sp.genre).unwrap()), None).unwrap();
    assert!(validate::parse_dbg_symbols(&built.dbg).contains_key("LVL_COLLECT_GOAL"));
    play(&built, json!({
        "frames":240,
        "inputs":[{"from":15,"to":20,"buttons":["start"]},{"from":35,"to":225,"buttons":["right"]}],
        "assertions":[
            {"frame":80,"symbol":"state","equals":1},
            {"frame":80,"symbol":"items_left","equals":2},
            {"frame":155,"symbol":"items_left","equals":0}
        ],
        "expect":{"level_at_least":1,"min_score":1020,"state_in":[5],"max_lag":0,"max_sprites":8}
    }));
}

#[test]
fn topdown_solid_chasers_respect_walls_and_rejoin_an_open_route() {
    assert!(game("platformer", json!({"solid_chasers":true})).validate().unwrap_err().contains("solid_chasers"));
    let mut sp = game("topdown", json!({"solid_chasers":true}));
    sp.levels = 1;
    let base = level::Level {
        grid: vec![[0; level::ROWS];16],
        start: (2,7),
        ents: vec![(6,0x80|7)]
    };
    let mut wall = base.clone();
    wall.grid[4][7] = makenes::art::TD_WALL;
    wall.grid[14][7] = makenes::art::TD_EXIT;
    let built = build::build_rom(&sp, Some(vec![wall.clone()]), None).unwrap();
    assert!(validate::parse_dbg_symbols(&built.dbg).contains_key("chase_solid"));
    let replay = play(&built, json!({
        "frames":210,
        "inputs":[
            {"from":15,"to":20,"buttons":["start"]},
            {"from":125,"to":170,"buttons":["up"]}
        ],
        "assertions":[
            {"frame":120,"symbol":"e_xlo","equals":77},
            {"frame":120,"symbol":"e_y","equals":112}
        ],
        "watch":[{"frame":210,"symbol":"e_xlo"}],
        "expect":{"state_in":[1],"max_lag":0,"max_sprites":8,"max_logic_cycles":29780,"max_nmi_cycles":2273}
    }));
    assert!(replay.samples[0].value < 64, "enemy did not slide through the open route: {replay:?}");

    // Guard the guardian against bypassing a locked door as well.
    let mut door = wall.clone();
    door.grid[4][7] = makenes::art::TD_DOOR;
    door.ents = vec![(6,0x20|7)];
    let guardian = build::build_rom(&sp, Some(vec![door]), None).unwrap();
    play(&guardian, json!({
        "frames":125,
        "inputs":[{"from":15,"to":20,"buttons":["start"]}],
        "assertions":[{"frame":120,"symbol":"e_xlo","equals":77}],
        "expect":{"state_in":[1],"max_lag":0,"max_sprites":8}
    }));

    sp.mechanics.as_mut().unwrap().solid_chasers = Some(false);
    let disabled = build::build_rom(&sp, Some(vec![wall.clone()]), None).unwrap();
    sp.mechanics = None;
    let default = build::build_rom(&sp, Some(vec![wall]), None).unwrap();
    assert_eq!(disabled.rom,default.rom);
}

#[test]
fn platformer_drop_through_only_descends_from_one_way_ground() {
    assert!(game("topdown", json!({"drop_through":true})).validate().unwrap_err().contains("drop_through"));
    let mut sp = game("platformer", json!({"drop_through":true}));
    sp.levels = 1;
    let mut stage = level::Level {grid:vec![[0;level::ROWS];32], start:(3,6), ents:vec![]};
    for col in &mut stage.grid {
        col[12] = makenes::art::MT_GRASS;
        col[13] = makenes::art::MT_DIRT;
        col[14] = makenes::art::MT_DIRT;
    }
    for column in &mut stage.grid[2..=5] {
        column[7] = makenes::art::MT_PLATFORM;
    }
    stage.grid[29][11] = makenes::art::MT_EXIT;
    let built = build::build_rom(&sp, Some(vec![stage.clone()]), None).unwrap();
    let replay = play(&built, json!({
        "frames":125,
        "inputs":[
            {"from":15,"to":20,"buttons":["start"]},
            {"from":55,"to":60,"buttons":["down","a"]},
            {"from":105,"to":110,"buttons":["down","a"]}
        ],
        "assertions":[
            {"frame":45,"symbol":"py","equals":96},
            {"frame":45,"symbol":"on_ground","equals":1},
            {"frame":95,"symbol":"py","equals":176},
            {"frame":95,"symbol":"on_ground","equals":1},
            {"frame":112,"symbol":"on_ground","equals":0}
        ],
        "watch":[{"frame":112,"symbol":"py"}],
        "expect":{"state_in":[1],"max_lag":0,"max_sprites":8,"max_logic_cycles":29780,"max_nmi_cycles":2273}
    }));
    assert!(replay.samples[0].value < 176,"solid floor failed to preserve jumping: {replay:?}");
    sp.mechanics.as_mut().unwrap().drop_through = Some(false);
    let disabled = build::build_rom(&sp,Some(vec![stage.clone()]),None).unwrap();
    sp.mechanics = None;
    assert_eq!(disabled.rom,build::build_rom(&sp,Some(vec![stage]),None).unwrap().rom);
}

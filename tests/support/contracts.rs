use super::*;
use makenes::art::*;
use serde_json::Value;

#[test]
fn authored_contracts_reject_typos_and_wrong_genres() {
    for bad in [
        json!({"titel":"CAT"}),
        json!({"player":{"abilites":[]}}),
        json!({"rules":{"jump_pwoer":"high"}}),
        json!({"dialogues":[{"text":"HI","flag_reqq":1}]}),
        json!({"cutscenes":[{"text":"HI","after_level":0,"songs":1}]}),
        json!({"endings":[{"text":"HI","min_score":1}]}),
        json!({"music":{"main":{"tempo":6,"lead":[],"harm":[],"bass":[],"drum":[],"extra":1}}}),
        json!({"music":{"main":{"tempo":6,"lead":[],"harm":[],"bass":[],"drum":[]},"extra":1}}),
    ] {
        assert!(serde_json::from_value::<spec::GameSpec>(bad).unwrap_err().to_string().contains("unknown field"));
    }
    for bad in [
        json!({"frames":10,"framez":10}),
        json!({"frames":10,"expect":{"max_lg":0}}),
        json!({"frames":10,"inputs":[{"from":0,"to":5,"buttons":[],"port":1}]}),
        json!({"frames":10,"assertions":[{"frame":1,"symbol":"state","equals":0,"value":1}]}),
        json!({"frames":10,"watch":[{"frame":1,"symbol":"state","address":0}]}),
    ] {
        assert!(validate::parse_replay(&bad.to_string()).unwrap_err().contains("unknown field"));
    }
    for (genre, rules) in [
        ("platformer", json!({"difficulty":"hard","lives":4,"player_hp":5,"gravity":80,"jump_power":"high","coyote_frames":4,"jump_buffer_frames":5})),
        ("top-down", json!({"difficulty":"easy","lives":4,"speed_preset":"fast"})),
        ("shmup", json!({"speed_preset":"slow","fire_cooldown":9})),
        ("fighting", json!({"difficulty":"normal","fighter_hp":20,"round_seconds":60,"ai_skill":"fierce"})),
        ("racing", json!({"total_laps":2,"top_speed":44})),
        ("pseudo3d", json!({"total_laps":2})),
        ("football", json!({"td_points":6,"match_points":24})),
        ("basketball", json!({"shot_clock":18,"match_points":24})),
    ] {
        let sp: spec::GameSpec = serde_json::from_value(json!({"genre":genre,"mapper":"mmc3","rules":rules})).unwrap();
        assert!(sp.validate().is_ok(), "{genre}: {:?}", sp.validate());
        for (field, value) in rules.as_object().unwrap() {
            let other = if genre == "platformer" { "football" } else { "platformer" };
            // Shared rules are still honored by the second genre.
            let r: spec::GameSpec = serde_json::from_value(json!({"genre":other,"mapper":"mmc3","rules":{(field):value}})).unwrap();
            if ["difficulty","lives"].contains(&field.as_str()) && ["top-down","shmup","fighting"].contains(&genre) {
                continue;
            }
            assert!(r.validate().unwrap_err().contains(field), "{genre} {field}");
        }
    }
    let mut ms = music::default_music_for_genre("platformer");
    ms.main.lead[3] = "invalid".into();
    assert!(music::compile_music(&ms, "platformer").unwrap_err().contains("main.lead' step 4"));
    let mut ms = music::default_music_for_genre("platformer");
    ms.win_jingle = Some(vec!["invalid".into()]);
    assert!(music::compile_music(&ms, "platformer").unwrap_err().contains("note 1"));
}

#[test]
fn formats_share_geometry_and_exit_contract() {
    assert!(level::Level::parse("PP...X").unwrap_err().contains("multiple player"));
    assert!(level::Level::parse_for_genre("P...............X", "top-down").unwrap_err().contains("multiple of 16"));
    let mut j = json!({"width":16,"height":1,"grid":[vec![0;16]],"start":{"col":1,"row":14}});
    assert!(level::Level::parse_many(&j.to_string(), "platformer").unwrap_err().contains("exit"));
    assert!(level::Level::parse_many(&j.to_string(), "shmup").unwrap_err().contains("32 columns"));
    assert!(level::Level::parse_many(&j.to_string(), "bad").unwrap_err().contains("unknown genre"));
    assert!(level::Level::parse_many(&json!([j.clone()]).to_string(), "racing").unwrap_err().contains("L1:"));
    j["width"] = json!(15);
    assert!(level::Level::parse_many(&json!([j.clone()]).to_string(), "platformer").unwrap_err().contains("L1:"));
    j["width"] = json!(16);
    j["grid"][0][14] = json!(7);
    assert!(level::Level::parse_many(&j.to_string(), "platformer").is_ok());
    j["start"]["kindd"] = json!(0);
    assert!(level::Level::parse_many(&j.to_string(), "platformer").unwrap_err().contains("unknown field"));
    j["start"].as_object_mut().unwrap().remove("kindd");
    j["heigth"] = json!(1);
    assert!(level::Level::parse_many(&j.to_string(), "platformer").unwrap_err().contains("unknown field"));
}

fn corridor(row: &str) -> level::Level {
    let mut grid = vec![[TD_WALL;level::ROWS];16];
    for (c, b) in row.bytes().enumerate() {
        grid[c][7] = match b {
            b'K' => TD_KEY, b'D' => TD_DOOR, b'X' => TD_EXIT, b'C' => TD_CHEST, _ => TD_FLOOR,
        };
    }
    level::Level { grid, ents: vec![], start:(0,7) }
}

#[test]
fn key_door_search_has_consumable_inventory_and_bounded_uncertainty() {
    for row in ["PKDDX", "PDKX"] {
        assert!(level::lint_topdown(&corridor(row), 0).iter().any(|i| i.kind == "unreachable_exit"));
    }
    for row in ["PKDKDX", "PKCDX"] {
        assert!(level::lint_topdown(&corridor(row), 0).is_empty());
    }
    let mut choice = corridor("PK.DX");
    choice.grid[2][6] = TD_DOOR;
    choice.grid[2][5] = TD_FLOOR;
    assert!(level::lint_topdown(&choice, 0).is_empty());
    let mut many = level::Level {
        grid:vec![[TD_FLOOR;level::ROWS];16], ents:vec![], start:(0,0),
    };
    for col in &mut many.grid[..5] {
        col.fill(TD_DOOR);
    }
    many.start = (5,0);
    many.grid[0][0] = TD_EXIT;
    assert!(level::lint_topdown(&many, 0).iter().any(|i| i.kind == "reachability_unknown"));
    // Reachable keys and numerous independent doors create more than 1024 states.
    many.grid = vec![[TD_FLOOR;level::ROWS];16];
    for col in many.grid.iter_mut().take(11) {
        col[3] = TD_DOOR;
        col[1] = TD_KEY;
    }
    many.start = (0,0);
    many.grid[15][14] = TD_EXIT;
    many.grid[14][14] = TD_WALL;
    many.grid[15][13] = TD_WALL;
    assert!(level::lint_topdown(&many, 0).iter().any(|i| i.kind == "reachability_unknown"));
}

fn mcp_build(root: &Path, args: Value) -> Value {
    serde_json::from_str(&mcp::handle_line_in_root(
        &json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"makenes_build","arguments":args}}).to_string(),
        root,
    ).unwrap()).unwrap()
}

#[test]
fn build_contract_reports_inspectable_diagnostics_and_debug_failures() {
    let dir = tmp_dir("contracts");
    for args in [
        json!({"idea":"cat","output":"a.dbg"}),
        json!({"idea":"cat","output":"a.nes","levelz":"lv.txt"}),
        json!({"idea":"cat","output":"a.nes","levels":123}),
    ] {
        assert_eq!(mcp_build(&dir,args)["result"]["isError"], true);
    }
    fs::create_dir(dir.join("bad.dbg")).unwrap();
    assert_eq!(mcp_build(&dir,json!({"idea":"cat","output":"bad.nes"}))["result"]["isError"],true);
    let mut sp = spec::plan("cat platformer",Some(1));
    sp.levels = 2;
    sp.level_themes = vec!["grass".into(),"cave".into()];
    sp.room_cols = Some(1);
    sp.npc_text = Some("HI".into());
    sp.collectibles.push("gem".into());
    fs::write(dir.join("lv.txt"),"P.....X.........\n################\n").unwrap();
    let result = mcp_build(&dir,json!({"spec":sp,"output":"good.nes","levels":"lv.txt"}));
    assert_eq!(result["result"]["isError"],false, "{result}");
    let payload: Value = serde_json::from_str(result["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(payload["level_source"], "authored");
    assert_eq!(payload["level_widths"],json!([16]));
    assert_eq!(payload["authoring_notes"].as_array().unwrap().len(),5);
    // Even without --validate the CLI must surface lint warnings.
    let mut blocked = "P.....#.......X.\n".to_string();
    for _ in 0..13 {
        blocked.push_str("......#.........\n");
    }
    blocked.push_str("################\n");
    let level_path = dir.join("blocked.txt");
    let rom_path = dir.join("cli.nes");
    fs::write(&level_path,blocked).unwrap();
    assert!(cli::run_args(&os(&[
        "makenes","build","--idea","cat","--levels",level_path.to_str().unwrap(),
        "-o",rom_path.to_str().unwrap(),
    ])).unwrap());
    let mut road = spec::plan("pseudo3d racing",Some(1));
    road.genre = "pseudo3d".into();
    road.mapper = "mmc3".into();
    let stage = level::Level::generate_racing(1,0);
    let out = build::build_rom(&road,Some(vec![stage]),None).unwrap();
    assert!(out.authoring_notes.iter().any(|n| n.contains("procedural road")));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn contract_schemas_match_compiler_and_mcp() {
    let spec_schema: Value = serde_json::from_str(include_str!("../../docs/game-spec.schema.json")).unwrap();
    let rules_schema: Value = serde_json::from_str(include_str!("../../docs/rules.schema.json")).unwrap();
    let music_schema: Value = serde_json::from_str(include_str!("../../docs/music.schema.json")).unwrap();
    let replay_schema: Value = serde_json::from_str(include_str!("../../docs/replay.schema.json")).unwrap();
    let _: Value = serde_json::from_str(include_str!("../../docs/level.schema.json")).unwrap();
    for (value,schema) in [
        (serde_json::to_value(spec::GameSpec::default()).unwrap(), &spec_schema),
        (serde_json::to_value(music::default_music_for_genre("platformer")).unwrap(), &music_schema),
        (serde_json::to_value(validate::parse_replay(r#"{"frames":10}"#).unwrap()).unwrap(), &replay_schema),
    ] {
        for key in value.as_object().unwrap().keys() {
            assert!(schema["properties"].get(key).is_some(), "missing {key}");
        }
        assert_eq!(schema["additionalProperties"],false);
    }
    assert_eq!(spec_schema["properties"]["rules"]["anyOf"][0]["properties"],rules_schema["properties"]);
    let response: Value = serde_json::from_str(&mcp::handle_line(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#).unwrap()).unwrap();
    let tools = response["result"]["tools"].as_array().unwrap();
    let build = tools.iter().find(|t| t["name"] == "makenes_build").unwrap();
    assert_eq!(build["inputSchema"]["properties"]["spec"], spec_schema);
    let play = tools.iter().find(|t| t["name"] == "makenes_playtest").unwrap();
    assert_eq!(play["inputSchema"]["properties"]["replay"]["oneOf"][1]["properties"]["frames"]["maximum"],7200);
}

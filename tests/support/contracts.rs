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


#[test]
fn p17_agent_authoring_contract_and_inline_maps() {
    let dir = tmp_dir("p17_authoring");
    let call = |name: &str, args: Value| -> Value {
        let r: Value = serde_json::from_str(&mcp::handle_line_in_root(
            &json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":name,"arguments":args}}).to_string(),
            &dir,
        ).unwrap()).unwrap();
        r["result"].clone()
    };
    let payload = |r: Value| -> Value {
        assert_eq!(r["isError"], false, "{r}");
        serde_json::from_str(r["content"][0]["text"].as_str().unwrap()).unwrap()
    };
    let caps = payload(call("makenes_capabilities", json!({})));
    assert_eq!(caps["native_genres"], json!(spec::NATIVE_GENRES));
    assert_eq!(caps["schemas"]["game-spec"]["properties"]["genre"]["enum"], caps["native_genres"]);
    assert_eq!(caps["mapper_limits"]["nrom"]["max_stages"], 4);
    assert_eq!(caps["genre_contracts"]["pseudo3d"]["mapper"], "mmc3");
    assert_eq!(caps["genre_contracts"].as_object().unwrap().len(), spec::NATIVE_GENRES.len());
    for entry in makenes::engine::ENGINES {
        let selected = makenes::engine::get(entry.genre).unwrap();
        assert_eq!(selected.assembly, entry.assembly);
        assert!(!selected.assembly.is_empty());
        assert_eq!(caps["genre_contracts"][entry.genre]["assembly"], entry.assembly_path);
        assert_eq!(caps["genre_contracts"][entry.genre]["example"], entry.example);
    }
    assert!(makenes::engine::get("unsupported-engine").is_err());
    for &genre in spec::NATIVE_GENRES {
        let planned = payload(call("makenes_plan",json!({"idea":"football dungeon", "seed":31,"genre":genre})));
        let sp: spec::GameSpec = serde_json::from_value(planned).unwrap();
        assert_eq!(sp.genre, genre);
        assert_eq!(sp.seed, 31);
        sp.validate().unwrap();
    }
    assert!(spec::plan_for_genre("night", None, "unsupported-engine").is_err());
    assert_eq!(call("makenes_plan",json!({"idea":"test","genre":"unsupported-engine"}))["isError"],true);
    assert!(cli::run_args(&os(&["makenes","plan","--idea","dungeon","--genre","pseudo3d","-o",dir.join("plan.json").to_str().unwrap()])).unwrap());
    let plan: spec::GameSpec = serde_json::from_str(&fs::read_to_string(dir.join("plan.json")).unwrap()).unwrap();
    assert_eq!((&*plan.genre,&*plan.mapper),("pseudo3d","mmc3"));
    assert!(cli::run_args(&os(&["makenes","plan","--idea","test","--genre","unsupported-engine"])).is_err());

    let sp = spec::plan("cat platformer 1 level",Some(13));
    let pre = payload(call("makenes_check", json!({"spec":sp})));
    assert_eq!(pre["verification"],"static-only");
    assert_eq!(pre["level_source"],"generated");
    assert_eq!(pre["level_data"].as_array().unwrap().len(),1);
    assert_eq!(pre["audit"]["passed"],true);
    assert_eq!(fs::read_dir(&dir).unwrap().count(),1); // only CLI plan; preflight writes nothing
    let gen = payload(call("makenes_build",json!({"spec":sp,"output":"generated.nes"})));
    let inline = payload(call("makenes_build",json!({"spec":pre["spec"],"level_data":pre["level_data"],"output":"inline.nes"})));
    assert_eq!(gen["sha256"],inline["sha256"]);
    assert_eq!(gen["level_widths"],inline["level_widths"]);
    let text = "P.....X.........\n################\n";
    fs::write(dir.join("map.txt"),text).unwrap();
    let a = payload(call("makenes_check",json!({"spec":sp,"level_data":text})));
    let b = payload(call("makenes_check",json!({"spec":sp,"levels":"map.txt"})));
    assert_eq!(a["level_data"],b["level_data"]);
    let blocked = format!("P.....#.......X.\n{}################\n", "......#.........\n".repeat(13));
    let diagnostics = payload(call("makenes_check",json!({"spec":sp,"level_data":blocked})));
    assert_eq!(diagnostics["passed"],false);
    let file = payload(call("makenes_build",json!({"spec":sp,"levels":"map.txt","output":"file.nes"})));
    let map = payload(call("makenes_build",json!({"spec":sp,"level_data":a["level_data"][0],"output":"map.nes"})));
    assert_eq!(file["sha256"],map["sha256"]);
    let direct = payload(call("makenes_build",json!({"idea":"football","genre":"platformer","output":"explicit.nes"})));
    assert_eq!(direct["genre"],"platformer");
    assert!(cli::run_args(&os(&["makenes","build","--idea","dungeon","--genre","platformer","-o",dir.join("cli-explicit.nes").to_str().unwrap()])).unwrap());
    assert!(cli::run_args(&os(&["makenes","build","--idea","test","--genre","unsupported-engine"])).is_err());

    for args in [
        json!({}),
        json!({"spec":null}),
        json!({"spec":sp,"typo":true}),
        json!({"spec":sp,"assets":5}),
        json!({"spec":sp,"levels":5}),
        json!({"spec":sp,"levels":"map.txt","level_data":text}),
        json!({"spec":sp,"level_data":false}),
        json!({"spec":sp,"level_data":[]}),
        json!({"spec":sp,"level_data":"invalid"}),
        json!({"spec":sp,"levels":"missing.txt"}),
    ] {
        assert_eq!(call("makenes_check",args)["isError"],true);
    }
    for args in [
        json!({"spec":sp,"genre":"platformer","output":"bad.nes"}),
        json!({"spec":sp,"assets":5,"output":"bad.nes"}),
        json!({"spec":sp,"music":false,"output":"bad.nes"}),
        json!({"idea":"cat","genre":"unsupported-engine","output":"bad.nes"}),
        json!({"spec":sp,"level_data":false,"output":"bad.nes"}),
        json!({"spec":sp,"levels":"../map.txt","output":"bad.nes"}),
        json!({"spec":sp,"levels":"map.txt","level_data":text,"output":"bad.nes"}),
    ] {
        assert_eq!(call("makenes_build",args)["isError"],true);
    }
    assert!(!dir.join("bad.nes").exists());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn jrpg_distinct_native_encounter_and_authoring_contract() {
    let dir = tmp_dir("jrpg");
    let sp: spec::GameSpec = serde_json::from_str(include_str!("../../examples/moonwell/spec.json")).unwrap();
    assert_eq!(spec::plan("turn-based rpg 1 level", Some(741)).genre, "jrpg");
    let planned = spec::plan_for_genre("short cavern", Some(741), "jrpg").unwrap();
    planned.validate().unwrap();
    assert_eq!(planned.mirroring, "horizontal");
    assert_eq!(story::template_story("jrpg", 1).story_line, "RESTORE THE MOONWELL");
    let mut unsupported = sp.clone();
    unsupported.mechanics = Some(serde_json::from_value(json!({"ability":"wide_slash"})).unwrap());
    assert!(unsupported.validate().unwrap_err().contains("JRPG encounters"));
    let generated = level::Level::generate_for_genre("jrpg", 1, 0, 2, true);
    generated.validate_for_genre("jrpg").unwrap();
    let map = include_str!("../../examples/moonwell/levels.txt");
    let levels = level::Level::parse_many(map, "jrpg").unwrap();
    assert_eq!(levels[0].to_ascii("jrpg").trim(), map.trim());
    assert!(level::lint_levels_for_genre(&levels, "jrpg", None).is_empty());
    let out = build::build_rom(&sp, Some(levels.clone()), None).unwrap();
    let again = build::build_rom(&sp, Some(levels), None).unwrap();
    assert_eq!(out.rom, again.rom);
    assert_eq!(validate::infer_genre_from_dbg(&out.dbg), Some("jrpg"));
    assert!(validate::parse_dbg_symbols(&out.dbg).contains_key("battle_turns"));
    let rom = dir.join("moonwell.nes");
    fs::write(&rom, &out.rom).unwrap();
    fs::write(rom.with_extension("dbg"), &out.dbg).unwrap();
    let replay = validate::parse_replay(include_str!("../../examples/moonwell/campaign.json")).unwrap();
    let result = validate::validate_replay(&rom, Some(&out.dbg), &replay).unwrap();
    assert_eq!(result.status, "pass", "{result:?}");
    let mut report = validate::validate_rom(&rom, Some(&out.dbg), Some(&sp), Some(out.bg_tiles), None).unwrap();
    validate::enforce_strict_validation(&mut report);
    assert!(report.passed, "{:?}", report.checks);
    let output = preview::capture_preview(&rom, &dir.join("preview.png"), preview::PreviewFormat::Png, "jrpg", 1, None).unwrap();
    assert!(output.bytes > 100);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn tactics_native_grid_turns_and_single_room_contract() {
    let dir = tmp_dir("tactics");
    let sp: spec::GameSpec = serde_json::from_str(include_str!("../../examples/iron_causeway/spec.json")).unwrap();
    assert_eq!(spec::plan("grid strategy", Some(804)).genre, "tactics");
    let mut invalid = sp.clone();
    invalid.room_cols = Some(2);
    assert!(invalid.validate().unwrap_err().contains("exactly one room"));
    invalid.room_cols = Some(1);
    invalid.rules = Some(serde_json::from_value(json!({"speed_preset":"fast"})).unwrap());
    assert!(invalid.validate().unwrap_err().contains("one tile per action"));
    invalid.rules = None;
    invalid.mechanics = Some(serde_json::from_value(json!({"enemy_behavior":"wisp"})).unwrap());
    assert!(invalid.validate().unwrap_err().contains("grid attacks"));
    assert_eq!(story::template_story("tactics", 1).story_line, "CROSS THE IRON CAUSEWAY");
    let generated = level::Level::generate_for_genre("tactics", 1, 0, 8, true);
    assert_eq!(generated.cols(), 16);
    generated.validate_for_genre("tactics").unwrap();
    let empty = level::Level::generate_campaign_level("tactics", 1, 0, 2, 8, false);
    assert!(empty.ents.is_empty());
    let other = level::Level::generate_for_genre("top-down", 1, 0, 2, false);
    assert!(other.validate_for_genre("tactics").is_err());
    let map = include_str!("../../examples/iron_causeway/levels.txt");
    let levels = level::Level::parse_many(map, "tactics").unwrap();
    assert_eq!(levels[0].to_ascii("tactics").trim(), map.trim());
    let out = build::build_rom(&sp, Some(levels.clone()), None).unwrap();
    assert_eq!(out.rom, build::build_rom(&sp, Some(levels), None).unwrap().rom);
    assert_eq!(validate::infer_genre_from_dbg(&out.dbg), Some("tactics"));
    assert!(out.authoring_notes.iter().any(|n| n.contains("fixed 16-column")));
    let rom = dir.join("causeway.nes");
    fs::write(&rom, &out.rom).unwrap();
    fs::write(rom.with_extension("dbg"), &out.dbg).unwrap();
    let replay = validate::parse_replay(include_str!("../../examples/iron_causeway/campaign.json")).unwrap();
    let result = validate::validate_replay(&rom, Some(&out.dbg), &replay).unwrap();
    assert_eq!(result.status, "pass", "{result:?}");
    let mut report = validate::validate_rom(&rom, Some(&out.dbg), Some(&sp), Some(out.bg_tiles), None).unwrap();
    validate::enforce_strict_validation(&mut report);
    assert!(report.passed, "{:?}", report.checks);
    let output = preview::capture_preview(&rom, &dir.join("preview.png"), preview::PreviewFormat::Png, "tactics", 1, None).unwrap();
    assert!(output.bytes > 100);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn native_run_and_gun_independent_second_controller() {
    let dir = tmp_dir("rungun");
    let sp: spec::GameSpec = serde_json::from_str(include_str!("../../examples/signal_patrol/spec.json")).unwrap();
    assert_eq!(spec::plan("overhead run-and-gun", Some(411)).genre, "run-and-gun");
    let mut invalid = sp.clone();
    invalid.mechanics = Some(serde_json::from_value(json!({"ability":"wide_slash"})).unwrap());
    assert!(invalid.validate().unwrap_err().contains("native projectile weapons"));
    assert_eq!(story::template_story("run-and-gun", 1).story_line, "RESTORE THE FRONTIER SIGNAL");
    let map = include_str!("../../examples/signal_patrol/levels.txt");
    let levels = level::Level::parse_many(map, "run-and-gun").unwrap();
    assert_eq!(levels[0].to_ascii("run-and-gun").trim(), map.trim());
    let out = build::build_rom(&sp, Some(levels.clone()), None).unwrap();
    assert_eq!(out.rom, build::build_rom(&sp, Some(levels), None).unwrap().rom);
    assert_eq!(validate::infer_genre_from_dbg(&out.dbg), Some("run-and-gun"));
    let rom = dir.join("signal.nes");
    fs::write(&rom, &out.rom).unwrap();
    fs::write(rom.with_extension("dbg"), &out.dbg).unwrap();
    let replay = validate::parse_replay(include_str!("../../examples/signal_patrol/campaign.json")).unwrap();
    let result = validate::validate_replay(&rom, Some(&out.dbg), &replay).unwrap();
    assert_eq!(result.status, "pass", "{result:?}");
    let mut report = validate::validate_rom(&rom, Some(&out.dbg), Some(&sp), Some(out.bg_tiles), None).unwrap();
    validate::enforce_strict_validation(&mut report);
    assert!(report.passed, "{:?}", report.checks);
    let output = preview::capture_preview(&rom, &dir.join("preview.png"), preview::PreviewFormat::Png, "run-and-gun", 1, None).unwrap();
    assert!(output.bytes > 100);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn brawler_native_melee_guard_scroll_and_clear_gate() {
    let dir = tmp_dir("brawler");
    let sp: spec::GameSpec = serde_json::from_str(include_str!("../../examples/brass_ward/spec.json")).unwrap();
    assert_eq!(spec::plan("scrolling brawler", Some(603)).genre, "brawler");
    let mut invalid = sp.clone();
    invalid.mechanics = Some(serde_json::from_value(json!({"drop_through":true})).unwrap());
    assert!(invalid.validate().unwrap_err().contains("Down to guard"));
    assert_eq!(story::template_story("brawler", 1).story_line, "RECLAIM THE BRASS WARD");
    let mut generated = level::Level::generate_for_genre("brawler", 1, 0, 4, true);
    generated.validate_for_genre("brawler").unwrap();
    generated.ents = vec![(6, 13); 7];
    assert!(generated.validate_for_genre("brawler").unwrap_err().contains("six total"));
    let empty = level::Level::generate_campaign_level("brawler", 1, 0, 2, 8, false);
    assert!(empty.ents.is_empty());
    generated.ents.clear();
    generated.grid[4][14] = 0;
    assert!(generated.validate_for_genre("brawler").unwrap_err().contains("continuous solid"));
    let map = include_str!("../../examples/brass_ward/levels.txt");
    let levels = level::Level::parse_many(map, "brawler").unwrap();
    let out = build::build_rom(&sp, Some(levels.clone()), None).unwrap();
    assert_eq!(out.rom, build::build_rom(&sp, Some(levels), None).unwrap().rom);
    assert_eq!(validate::infer_genre_from_dbg(&out.dbg), Some("brawler"));
    let rom = dir.join("brass.nes");
    fs::write(&rom, &out.rom).unwrap();
    fs::write(rom.with_extension("dbg"), &out.dbg).unwrap();
    let replay = validate::parse_replay(include_str!("../../examples/brass_ward/campaign.json")).unwrap();
    let result = validate::validate_replay(&rom, Some(&out.dbg), &replay).unwrap();
    assert_eq!(result.status, "pass", "{result:?}");
    let mut report = validate::validate_rom(&rom, Some(&out.dbg), Some(&sp), Some(out.bg_tiles), None).unwrap();
    validate::enforce_strict_validation(&mut report);
    assert!(report.passed, "{:?}", report.checks);
    let output = preview::capture_preview(&rom, &dir.join("preview.png"), preview::PreviewFormat::Png, "brawler", 1, None).unwrap();
    assert!(output.bytes > 100);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn new_native_mechanics_deny_conflicting_objectives() {
    for (genre, invalid) in [
        ("jrpg", json!({"objective":"defeat_boss"})),
        ("jrpg", json!({"boss_phases":[{"hp":3,"attack_ticks":30}]})),
        ("tactics", json!({"objective":"defeat_boss"})),
        ("tactics", json!({"solid_chasers":true})),
        ("run-and-gun", json!({"objective":"defeat_boss"})),
        ("brawler", json!({"objective":"defeat_boss"})),
    ] {
        let mut sp = spec::plan_for_genre("native", Some(1), genre).unwrap();
        sp.mechanics = Some(serde_json::from_value(invalid).unwrap());
        assert!(sp.validate().is_err());
        sp.mechanics = Some(Default::default());
        sp.validate().unwrap();
    }
}

#[test]
fn native_expansion_authoring_controls_and_bundled_recipes() {
    let dir = tmp_dir("native_recipes");
    let call = |name: &str, args: Value| -> Value {
        let r: Value = serde_json::from_str(&mcp::handle_line_in_root(
            &json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":name,"arguments":args}}).to_string(), &dir,
        ).unwrap()).unwrap();
        r["result"].clone()
    };
    let payload = |r: Value| -> Value {
        assert_eq!(r["isError"], false, "{r}");
        serde_json::from_str(r["content"][0]["text"].as_str().unwrap()).unwrap()
    };
    for engine in makenes::engine::ENGINES {
        let example = payload(call("makenes_example", json!({"genre":engine.genre})));
        assert_eq!(example["genre"], engine.genre);
        assert_eq!(example["spec"]["genre"],engine.genre);
        assert!(example["replay"]["frames"].is_number());
        assert_eq!(example["verification"], "source-example-only");
        assert_eq!(example["level_data"].is_null(), engine.genre == "pseudo3d");
    }
    for bad in [json!({}), json!({"genre":"bad"}), json!({"genre":3}), json!({"genre":"jrpg","extra":true})] {
        assert_eq!(call("makenes_example",bad)["isError"],true);
    }
    for genre in ["jrpg", "tactics", "run-and-gun", "brawler"] {
        let mut sp = spec::plan_for_genre("native", Some(1), genre).unwrap();
        let turn_based = matches!(genre, "jrpg"|"tactics");
        for (difficulty, hp) in [("easy", 1), ("normal", if turn_based {2} else {1}), ("hard",if turn_based {3} else {2})] {
            sp.rules = Some(serde_json::from_value(json!({"difficulty":difficulty})).unwrap());
            sp.validate().unwrap();
            assert!(makenes::rules::emit_rules_config(&sp).contains(&format!("NATIVE_FOE_HP = {hp}")));
        }
        sp.rules = Some(serde_json::from_value(json!({"enemy_hp":4})).unwrap());
        sp.validate().unwrap();
        assert!(makenes::rules::emit_rules_config(&sp).contains("NATIVE_FOE_HP = 4"));
    }
    for (genre, bad) in [
        ("platformer", json!({"enemy_hp":2})), ("tactics",json!({"starting_tonics":2})),
        ("jrpg", json!({"enemy_hp":0})), ("jrpg",json!({"starting_tonics":10})),
    ] {
        let mut sp = spec::plan_for_genre("native", Some(1), genre).unwrap();
        sp.rules = Some(serde_json::from_value(bad).unwrap());
        assert!(sp.validate().is_err());
    }
    let mut sp = spec::plan_for_genre("native", Some(1), "jrpg").unwrap();
    sp.rules = Some(serde_json::from_value(json!({"starting_tonics":0})).unwrap());
    sp.validate().unwrap();
    assert!(makenes::rules::emit_rules_config(&sp).contains("START_TONICS = 0"));
    for genre in ["jrpg", "run-and-gun"] {
        let early = level::Level::generate_for_genre(genre, 2, 0, 4, true);
        let mut late = level::Level::generate_campaign_level(genre, 2, 4, 5, 4, true);
        assert!(late.ents.len() > early.ents.len());
        assert_eq!(serde_json::to_value(late.to_json_obj()).unwrap(), serde_json::to_value(level::Level::generate_campaign_level(genre, 2, 4, 5, 4, true).to_json_obj()).unwrap());
        assert!(level::Level::generate_campaign_level(genre, 2, 4, 5, 4, false).ents.is_empty());
        late.ents.push((0, 7));
        assert!(level::lint_levels_for_genre(&[late], genre, None).iter().any(|issue| issue.kind == "foe_spawn_blocked"));
    }
    let _ = fs::remove_dir_all(dir);
}


// A campaign must pass on the actual linked cartridge, not merely the default mapper.
#[test]
fn native_expansion_mapper_matrix() {
    let dir = tmp_dir("native_mapper_matrix");
    for genre in ["jrpg", "tactics", "run-and-gun", "brawler"] {
        let engine = makenes::engine::get(genre).unwrap();
        for mapper in ["nrom", "uxrom", "unrom512", "mmc3"] {
            let mut sp: spec::GameSpec = serde_json::from_str(engine.example_spec).unwrap();
            sp.mapper = mapper.into();
            let maps = level::Level::parse_many(engine.example_level.unwrap(), genre).unwrap();
            let out = build::build_rom(&sp, Some(maps.clone()), None).unwrap_or_else(|error| panic!("{genre}/{mapper}: {error}"));
            let repeated = build::build_rom(&sp, Some(maps), None).unwrap();
            assert_eq!(out.rom, repeated.rom, "{genre}/{mapper} is not reproducible");
            assert_eq!(validate::infer_genre_from_dbg(&out.dbg), Some(genre));
            let rom = dir.join(format!("{genre}-{mapper}.nes"));
            fs::write(&rom, &out.rom).unwrap();
            fs::write(rom.with_extension("dbg"), &out.dbg).unwrap();
            let mut replay = validate::parse_replay(engine.example_replay).unwrap();
            replay.expect.require_hardware(sp.sprite_budget);
            let result = validate::validate_replay(&rom, Some(&out.dbg), &replay).unwrap();
            assert_eq!(result.status, "pass", "{genre}/{mapper}: {result:?}");
            let metrics = result.replay_metrics.unwrap();
            assert_eq!(metrics.frames, replay.frames, "{genre}/{mapper}");
            assert_eq!(metrics.runtime.played_levels_mask, (1u16 << sp.levels) - 1, "{genre}/{mapper}");
            assert!(metrics.runtime.min_vblank_slack_dots.is_some_and(|dots| dots >= 0), "{genre}/{mapper}");
        }
    }
    let _ = fs::remove_dir_all(dir);
}

// Verify difficulty constants actually become live NES RAM, including zero-stock JRPGs.
#[test]
fn native_expansion_balance_ram_evidence() {
    let dir = tmp_dir("native_balance");
    for genre in ["jrpg", "tactics", "run-and-gun", "brawler"] {
        let engine = makenes::engine::get(genre).unwrap();
        let mut sp: spec::GameSpec = serde_json::from_str(engine.example_spec).unwrap();
        let mut rules = sp.rules.take().unwrap_or_default();
        rules.enemy_hp = Some(4);
        if genre == "jrpg" {
            rules.starting_tonics = Some(0);
        }
        sp.rules = Some(rules);
        let maps = level::Level::parse_many(engine.example_level.unwrap(), genre).unwrap();
        let out = build::build_rom(&sp, Some(maps), None).unwrap();
        let rom = dir.join(format!("{genre}.nes"));
        fs::write(&rom, &out.rom).unwrap();
        fs::write(rom.with_extension("dbg"), &out.dbg).unwrap();
        let mut replay = validate::parse_replay(r#"{"frames":38,"inputs":[{"from":15,"to":20,"buttons":["start"]}],"assertions":[{"frame":35,"symbol":"e_hp","equals":4}]}"#).unwrap();
        if genre == "jrpg" {
            replay.assertions.push(validate::ReplayAssertion { frame:35, symbol:"battle_tonics".into(), equals:0 });
        }
        replay.expect.require_hardware(sp.sprite_budget);
        let result = validate::validate_replay(&rom, Some(&out.dbg), &replay).unwrap();
        assert_eq!(result.status, "pass", "{genre}: {result:?}");
    }
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn native_jrpg_two_stage_campaign_preserves_experience() {
    let dir = tmp_dir("jrpg_two_stages");
    let engine = makenes::engine::get("jrpg").unwrap();
    let mut sp: spec::GameSpec = serde_json::from_str(engine.example_spec).unwrap();
    sp.levels = 2;
    let first = engine.example_level.unwrap();
    // Stage two changes an off-path wall and the exit position, without changing the encounter.
    let second = first.replacen("#..............#", "#.............##", 1)
        .replace("#.P....F....X..#", "#.P....F.....X.#");
    let maps = level::Level::parse_many(&format!("{}\n---\n{}", first.trim_end(), second), "jrpg").unwrap();
    let out = build::build_rom(&sp, Some(maps), None).unwrap();
    let rom = dir.join("journey.nes");
    fs::write(&rom, &out.rom).unwrap();
    fs::write(rom.with_extension("dbg"), &out.dbg).unwrap();
    let mut replay = validate::parse_replay(engine.example_replay).unwrap();
    let mut second_inputs = replay.inputs.clone();
    for segment in &mut second_inputs {
        segment.from += 300;
        segment.to += 300;
    }
    replay.inputs.extend(second_inputs);
    replay.frames = 600;
    replay.expect.level_at_least = Some(2);
    replay.assertions.push(validate::ReplayAssertion { frame:595, symbol:"battle_wins".into(), equals:2 });
    replay.assertions.push(validate::ReplayAssertion { frame:595, symbol:"level".into(), equals:2 });
    replay.expect.require_hardware(sp.sprite_budget);
    let result = validate::validate_replay(&rom, Some(&out.dbg), &replay).unwrap();
    assert_eq!(result.status, "pass", "{result:?}");
    assert_eq!(result.replay_metrics.unwrap().runtime.played_levels_mask, 3);
    let _ = fs::remove_dir_all(dir);
}

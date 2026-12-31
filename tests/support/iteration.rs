use super::*;
use serde_json::Value;

fn call(root: &Path, name: &str, args: Value) -> (bool, String) {
    let response = mcp::handle_line_in_root(&json!({
        "jsonrpc":"2.0","id":1,"method":"tools/call",
        "params":{"name":name,"arguments":args}
    }).to_string(), root).unwrap();
    let result: Value = serde_json::from_str(&response).unwrap();
    (result["result"]["isError"].as_bool().unwrap(),
     result["result"]["content"][0]["text"].as_str().unwrap().to_string())
}

fn success(root: &Path, name: &str, args: Value) -> Value {
    let (error, text) = call(root, name, args);
    assert!(!error, "{name}: {text}");
    serde_json::from_str(&text).unwrap()
}

fn rejected(root: &Path, name: &str, args: Value, reason: &str) {
    let (error, text) = call(root, name, args);
    assert!(error && text.contains(reason), "{name}: {text}");
}

fn sky() -> Value {
    serde_json::from_str(include_str!("../../examples/sky-steps.json")).unwrap()
}

#[test]
fn agent_audit_compiles_assets_and_music_without_linking() {
    let dir = tmp_dir("agent_audit");
    let sp = sky();
    let default = success(&dir, "makenes_audit", json!({"spec":sp}));
    assert_eq!(default["passed"], true);
    assert_eq!(default["music"]["songs"], 3);
    assert_eq!(default["music"]["steps_per_track"], 64);
    assert!(default["music"]["table_bytes"].as_u64().unwrap() > 800);
    assert_eq!(default["palettes"].as_array().unwrap().len(), 1);

    let assets = dir.join("assets");
    fs::create_dir_all(&assets).unwrap();
    let player = assets.join("player.png");
    makenes::art_gen::write_rgba_png(&player, 16, 16, &[[255u8, 200, 80, 255]; 256]).unwrap();
    let music = music::default_music_for_genre("platformer");
    fs::write(dir.join("music.json"), serde_json::to_string(&music).unwrap()).unwrap();
    let audited = success(&dir, "makenes_audit", json!({"spec":sp,"assets":"assets","music":"music.json"}));
    assert_eq!(audited["passed"], true);
    assert!(!dir.join("game.nes").exists());
    fs::write(dir.join("map.txt"), include_str!("../../examples/sky-steps.txt")).unwrap();
    let linked = success(&dir, "makenes_build", json!({
        "spec":sp,"assets":"assets","music":"music.json","levels":"map.txt","output":"game.nes"
    }));
    assert_eq!(linked["bg_tiles"], audited["bg_tiles_used"]);
    assert_eq!(linked["spr_tiles"], audited["sprite_tiles_used"]);

    rejected(&dir, "makenes_audit", json!({"spec":sp,"assets":"../"}), "escapes sandbox");
    rejected(&dir, "makenes_audit", json!({"spec":sp,"music":"missing.json"}), "missing.json");
    rejected(&dir, "makenes_audit", json!({"idea":"cat"}), "invalid arguments");
    let mut invalid = sp.clone();
    invalid["tile_budget"] = json!(1);
    rejected(&dir, "makenes_audit", json!({"spec":invalid}), "exceeds budget");
    fs::write(&player, b"not a PNG").unwrap();
    rejected(&dir, "makenes_audit", json!({"spec":sp,"assets":"assets"}), "decode");
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn agent_inspection_playtest_and_rebuild_have_matching_evidence() {
    let dir = tmp_dir("agent_loop");
    fs::write(dir.join("map.txt"), include_str!("../../examples/sky-steps.txt")).unwrap();
    let sp = sky();
    let args = json!({"spec":sp,"levels":"map.txt","output":"sky.nes"});
    let built = success(&dir, "makenes_build", args.clone());
    let inspected = success(&dir, "makenes_inspect", json!({"rom":"sky.nes","limit":1}));
    assert_eq!(built["sha256"], inspected["sha256"]);
    assert_eq!(inspected["genre"], "platformer");
    assert_eq!(inspected["mapper"], 0);
    assert_eq!(inspected["prg_bytes"], 32768);
    assert_eq!(inspected["chr_rom_bytes"], 8192);
    assert!(inspected["linked_segment_bytes"]["CODE"].as_u64().unwrap() > 0);
    assert_eq!(inspected["next_offset"], 1);
    let symbol = success(&dir, "makenes_inspect", json!({"rom":"sky.nes","dbg":"sky.dbg","prefix":"items_left"}));
    assert_eq!(symbol["symbols"][0]["name"], "items_left");
    assert_eq!(symbol["matching_symbols"], 1);
    assert_eq!(symbol["next_offset"], Value::Null);
    let empty = success(&dir, "makenes_inspect", json!({"rom":"sky.nes","offset":999999}));
    assert_eq!(empty["symbols"], json!([]));
    rejected(&dir, "makenes_inspect", json!({"rom":"sky.nes","limit":129}), "inspect limit");
    rejected(&dir, "makenes_inspect", json!({}), "invalid arguments");
    rejected(&dir, "makenes_inspect", json!({"rom":"sky.nes","dbg":"missing.dbg"}), "missing.dbg");
    let replay = json!({
        "frames":240,
        "inputs":[{"from":15,"to":20,"buttons":["start"]},{"from":35,"to":225,"buttons":["right"]}],
        "assertions":[{"frame":80,"symbol":"items_left","equals":2}],
        "watch":[{"frame":155,"symbol":"items_left"}],
        "expect":{"state_in":[5],"level_at_least":1}
    });
    fs::write(dir.join("replay.json"), replay.to_string()).unwrap();
    let request = json!({
        "rom":"sky.nes","replay":"replay.json",
        "expected_sha256":inspected["sha256"],"expected_dbg_sha256":inspected["dbg_sha256"],
        "snapshots":[{"frame":80,"output":"shots/locked.png"},{"frame":240,"output":"shots/end.png"}]
    });
    let first = success(&dir, "makenes_playtest", request.clone());
    assert_eq!(first["passed"], true, "{first}");
    assert_eq!(first["check"]["samples"][0]["value"], 0);
    assert_eq!(first["check"]["replay_metrics"]["frames"], 240);
    assert_eq!(first["check"]["replay_metrics"]["level"], 1);
    assert_eq!(first["check"]["replay_metrics"]["lag"], 0);
    assert_eq!(first["budget"]["rom_sha256"], first["sha256"]);
    assert_eq!(first["budget"]["replay_complete"], true);
    assert_eq!(first["budget"]["resources"]["lag_nmis"]["used"], 0);
    assert_eq!(first["budget"]["resources"]["logic_cycles"]["evidence"], "measured");
    assert_eq!(first["budget"]["resources"]["background_tiles"], built["budget"]["resources"]["background_tiles"]);
    assert_eq!(first["budget"]["resources"]["logic_cycles"]["used"], first["check"]["replay_metrics"]["runtime"]["max_logic_cycles"]);
    assert_ne!(first["snapshots"][0]["sha256"], first["snapshots"][1]["sha256"]);
    let png = fs::read(dir.join("shots/locked.png")).unwrap();
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    assert_eq!(first["snapshots"][0]["sha256"], build::sha256_hex(&png));
    // Repeat with the same inputs. No hidden state may affect the ROM or evidence.
    let again = success(&dir, "makenes_build", args);
    assert_eq!(again["sha256"], built["sha256"]);
    // ld65 debug file metadata can change even when ROM bytes do not.
    let fresh = success(&dir, "makenes_inspect", json!({"rom":"sky.nes"}));
    let mut updated_request = request.clone();
    updated_request["expected_dbg_sha256"] = fresh["dbg_sha256"].clone();
    let second = success(&dir, "makenes_playtest", updated_request.clone());
    assert_eq!(first["sha256"], second["sha256"]);
    assert_eq!(first["check"], second["check"]);
    assert_eq!(first["snapshots"], second["snapshots"]);
    let compared = success(&dir, "makenes_compare_budget", json!({"before":first["budget"],"after":second["budget"]}));
    assert_eq!(compared["same_replay"], true);
    assert_eq!(compared["resources"]["logic_cycles"]["used_delta"], 0);

    // Changing the debug map alone must invalidate a prior inspection.
    let debug_path = dir.join("sky.dbg");
    let mut debug = fs::read_to_string(&debug_path).unwrap();
    debug.push('\n');
    fs::write(&debug_path, debug).unwrap();
    rejected(&dir, "makenes_playtest", updated_request, "SHA-256 changed");


    let mut wrong = replay.clone();
    wrong["assertions"][0]["equals"] = json!(0);
    let failure = success(&dir, "makenes_playtest", json!({"rom":"sky.nes","replay":wrong}));
    assert_eq!(failure["passed"], false);
    assert!(failure["check"]["detail"].as_str().unwrap().contains("frame 80"));
    assert_eq!(failure["check"]["replay_metrics"]["level"], 1);
    assert_eq!(failure["check"]["assertion_results"][0]["actual"], 2);
    assert_eq!(failure["check"]["assertion_results"][0]["expected"], 0);
    assert_eq!(failure["check"]["assertion_results"][0]["passed"], false);
    let compared = success(&dir, "makenes_compare_budget", json!({"before":first["budget"],"after":failure["budget"]}));
    assert_eq!(compared["same_replay"], false);
    assert_eq!(compared["resources"]["logic_cycles"]["used_delta"], Value::Null);

    let mut changed = sp;
    changed["mechanics"]["animation"]["player_ticks"] = json!(16);
    changed["sprite_budget"] = json!(8);
    let changed = success(&dir, "makenes_build", json!({"spec":changed,"levels":"map.txt","output":"sky.nes"}));
    assert_ne!(changed["sha256"], built["sha256"]);
    rejected(&dir, "makenes_playtest", request, "SHA-256 changed");
    let tighter = success(&dir, "makenes_playtest", json!({"rom":"sky.nes","replay":replay}));
    assert_eq!(tighter["passed"], false);
    assert_eq!(tighter["budget"]["resources"]["visible_oam_sprites"]["limit"], 8);
    assert_eq!(tighter["budget"]["resources"]["visible_oam_sprites"]["status"], "over");

    for (snapshots, reason) in [
        (json!([{"frame":0,"output":"bad.png"}]), "within the replay"),
        (json!([{"frame":1,"output":"sky.nes"}]), "cannot replace"),
        (json!([{"frame":1,"output":"same.png"},{"frame":2,"output":"same.png"}]), "distinct"),
        (json!([{"frame":1,"output":"../outside.png"}]), "escapes sandbox"),
        (json!(vec![json!({"frame":1,"output":"x.png"});9]), "at most 8"),
    ] {
        rejected(&dir, "makenes_playtest", json!({"rom":"sky.nes","replay":replay,"snapshots":snapshots}), reason);
    }
    rejected(&dir, "makenes_playtest", json!({"rom":"sky.nes"}), "invalid arguments");
    rejected(&dir, "makenes_playtest", json!({"rom":"sky.nes","replay":false}), "replay must be");
    fs::write(dir.join("bad.nes"), b"bad").unwrap();
    rejected(&dir, "makenes_inspect", json!({"rom":"bad.nes","dbg":"sky.dbg"}), "iNES");
    rejected(&dir, "makenes_playtest", json!({"rom":"bad.nes","dbg":"sky.dbg","replay":replay}), "static validation");
    let rom_path = dir.join("sky.nes");
    let rom = fs::read(&rom_path).unwrap();
    let debug = fs::read_to_string(dir.join("sky.dbg")).unwrap();
    // A runner which writes metrics but never captures a requested image cannot
    // claim success using a PNG left over from the previous playtest.
    let fake = dir.join("fake.sh");
    fs::write(&fake, "#!/bin/sh\nMF=$(grep '^local metrics_file' \"$7\" | cut -d'\"' -f2)\nprintf 'lag=0\\nmax_spr=0\\n' > \"$MF\"\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
    }
    // An emulator which exits before recording metrics must not return stale images.
    let stopped = dir.join("stopped.sh");
    fs::write(&stopped, "#!/bin/sh\nexit 1\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&stopped, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let request = json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{
        "name":"makenes_playtest","arguments":{
            "rom":"sky.nes","replay":{"frames":1},
            "snapshots":[{"frame":1,"output":"shots/locked.png"}]
        }
    }});
    let mut child = Command::new(env!("CARGO_BIN_EXE_makenes"))
        .args(["mcp","--root",dir.to_str().unwrap()])
        .env("MESEN_BIN", &stopped)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    writeln!(child.stdin.take().unwrap(), "{request}").unwrap();
    let response = child.wait_with_output().unwrap();
    assert!(response.status.success());
    let rpc: Value = serde_json::from_slice(&response.stdout).unwrap();
    let payload: Value = serde_json::from_str(rpc["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(payload["passed"], false);
    assert_eq!(payload["snapshots"], json!([]));
    assert!(payload["check"]["replay_metrics"].is_null());
    assert_eq!(payload["budget"]["replay_complete"], false);
    assert_eq!(payload["budget"]["resources"]["logic_cycles"]["used"], Value::Null);
    assert_eq!(fs::read(dir.join("shots/locked.png")).unwrap(), png);

    // A structurally valid external mapper layout is not a makeNES allocation
    // contract. Even a failed replay must not fabricate a native budget for it.
    let mut external = vec![0u8; 16 + 32768 + 8192];
    external[..4].copy_from_slice(b"NES\x1a");
    external[4] = 2;
    external[5] = 1;
    external[6] = 0x40;
    external[16 + 0x7ffa..16 + 0x8000].copy_from_slice(&[0, 0xc0, 0, 0xc0, 0, 0xc0]);
    assert!(validate::validate_static(&external, Some(""), None, None).iter().all(|c| c.status == "pass"));
    fs::write(dir.join("external.nes"), &external).unwrap();
    fs::write(dir.join("external.dbg"), "").unwrap();
    let request = json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{
        "name":"makenes_playtest","arguments":{"rom":"external.nes","replay":{"frames":1}}
    }});
    let mut child = Command::new(env!("CARGO_BIN_EXE_makenes"))
        .args(["mcp","--root",dir.to_str().unwrap()])
        .env("MESEN_BIN", &stopped)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    writeln!(child.stdin.take().unwrap(), "{request}").unwrap();
    let response = child.wait_with_output().unwrap();
    assert!(response.status.success());
    let rpc: Value = serde_json::from_slice(&response.stdout).unwrap();
    assert_eq!(rpc["result"]["isError"], false);
    let payload: Value = serde_json::from_str(rpc["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(payload["passed"], false);
    assert_eq!(payload["budget"], Value::Null);

    let raw = validate::parse_replay(r#"{"frames":1}"#).unwrap();
    let err = validate::run_replay_with_snapshots(&rom_path, Some(&debug), &raw, Some(&fake), &[(1, dir.join("shots/locked.png"))]).unwrap_err();
    assert!(err.contains("snapshot frame 1"), "{err}");
    let mut dbg = String::new();
    for i in 0..65 {
        dbg.push_str(&format!("seg\tid={i},name=\"S{i}\",size=0x1\n"));
    }
    assert!(makenes::iteration::inspect(&rom, &dbg, "", 0, 1).unwrap_err().contains("segment limits"));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn input_budget_and_snapshot_failures_are_bounded() {
    let segments = vec![json!({"from":1,"to":1,"buttons":["a"]}); 1025];
    let raw = json!({"frames":1,"inputs":segments});
    assert!(validate::parse_replay(&raw.to_string()).unwrap_err().contains("1024 input segments"));
    let raw = json!({"frames":1,"inputs":[{"from":1,"to":1,"buttons":["a","a","a","a","a","a","a","a","a"]}]});
    assert!(validate::parse_replay(&raw.to_string()).unwrap_err().contains("8 buttons"));
}

#[test]
fn agent_live_budget_probe_and_comparison() {
    let dir = tmp_dir("live_budget");
    let map = include_str!("../../examples/sky-steps.txt");
    let caps = success(&dir, "makenes_capabilities", json!({}));
    assert_eq!(caps["resource_budget"]["version"], 1);
    assert_eq!(caps["schemas"]["budget"]["properties"]["version"]["const"], 1);
    for mapper in ["nrom", "uxrom", "unrom512", "mmc3"] {
        let mut sp = sky();
        sp["mapper"] = json!(mapper);
        let audit = success(&dir, "makenes_audit", json!({"spec":sp}));
        let checked = success(&dir, "makenes_check", json!({"spec":sp,"level_data":map}));
        let budget = &checked["budget"];
        let r = &budget["resources"];
        assert_eq!(r["background_tiles"]["used"], audit["bg_tiles_used"]);
        assert_eq!(r["background_tiles"]["evidence"], "compiled");
        assert_eq!(r["zero_page_bytes"]["remaining"], Value::Null);
        assert_eq!(r["bss_bytes"]["evidence"], "unknown");
        assert_eq!(r["level_ram_bytes"]["used"], 1024);
        assert_eq!(r["oam_ram_bytes"]["remaining"], 0);
        assert_eq!(r["logic_cycles"]["used"], Value::Null);
        let linked = success(&dir, "makenes_check", json!({"spec":sp,"level_data":map,"link_probe":true}));
        assert_eq!(linked["verification"], "linked-only", "{linked}");
        assert_eq!(linked["link_error"], Value::Null);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0, "link probe persisted files");
        let linked_budget = &linked["budget"];
        let linked_r = &linked_budget["resources"];
        for key in ["zero_page_bytes", "bss_bytes", "fixed_prg_bytes", "level_ram_bytes", "oam_ram_bytes"] {
            assert_eq!(linked_r[key]["evidence"], "linked");
            let used = linked_r[key]["used"].as_i64().unwrap();
            let limit = linked_r[key]["limit"].as_i64().unwrap();
            assert_eq!(linked_r[key]["remaining"], limit - used);
        }
        if mapper != "nrom" {
            assert_eq!(audit["budget"]["resources"]["prg_bank_0_bytes"]["evidence"], "lower_bound");
            assert_eq!(r["prg_bank_0_bytes"]["evidence"], "estimated");
            assert_eq!(linked_r["prg_bank_0_bytes"]["used"], r["prg_bank_0_bytes"]["used"]);
            let extra = success(&dir, "makenes_check", json!({"spec":sp,"level_data":format!("{}\n---\n{}",map.trim_end(),map)}));
            let delta = success(&dir, "makenes_compare_budget", json!({"before":budget,"after":extra["budget"]}));
            assert_eq!(delta["resources"]["prg_bank_0_bytes"]["used_delta"], r["prg_bank_0_bytes"]["used"].as_i64().unwrap() - if mapper == "mmc3" {0} else {8192});
        } else {
            assert_eq!(r["fixed_prg_bytes"]["evidence"], "lower_bound");
            assert_eq!(r["fixed_prg_bytes"]["remaining"], Value::Null);
        }
        let built = success(&dir, "makenes_build", json!({"spec":sp,"level_data":map,"output":"probe.nes"}));
        assert_eq!(built["sha256"], linked_budget["rom_sha256"]);
        let inspected = success(&dir, "makenes_inspect", json!({"rom":"probe.nes"}));
        assert_eq!(built["budget"]["resources"]["bss_bytes"], inspected["budget"]["resources"]["bss_bytes"]);
        assert_eq!(inspected["budget"]["resources"]["background_tiles"], built["budget"]["resources"]["background_tiles"]);
        assert_eq!(inspected["budget"]["resources"]["sprite_pattern_tiles"], built["budget"]["resources"]["sprite_pattern_tiles"]);
        let rom = fs::read(dir.join("probe.nes")).unwrap();
        let no_dbg = makenes::budget::Budget::for_rom(&rom, None).unwrap();
        assert!(no_dbg.resources["bss_bytes"].used.is_none());
        let partial = makenes::budget::Budget::for_rom(&rom, Some("")).unwrap();
        assert!(partial.resources["fixed_prg_bytes"].used.is_none());
        if mapper != "nrom" {
            assert!(partial.resources["prg_bank_0_bytes"].used.is_none());
        }
        fs::remove_file(dir.join("probe.nes")).unwrap();
        fs::remove_file(dir.join("probe.dbg")).unwrap();

        let mut tighter = sp;
        tighter["tile_budget"] = json!(1);
        let deficit = success(&dir, "makenes_check", json!({"spec":tighter,"level_data":map,"link_probe":true}));
        assert_eq!(deficit["passed"], false);
        assert!(deficit["link_error"].as_str().unwrap().contains("exceeds budget"));
        assert_eq!(deficit["budget"]["resources"]["background_tiles"]["status"], "over");
        assert!(deficit["budget"]["resources"]["background_tiles"]["remaining"].as_i64().unwrap() < 0);
        assert!(deficit["budget"]["resources"]["background_tiles"]["recommendation"].is_string());
        let comparison = success(&dir, "makenes_compare_budget", json!({"before":budget,"after":deficit["budget"]}));
        assert_eq!(comparison["resources"]["background_tiles"]["used_delta"], 0);
        assert_eq!(comparison["resources"]["background_tiles"]["remaining_delta"], 1 - r["background_tiles"]["limit"].as_i64().unwrap());
        assert_eq!(comparison["resources"]["logic_cycles"]["comparable"], false);
        assert_eq!(comparison["resources"]["logic_cycles"]["used_delta"], Value::Null);
        let different = success(&dir, "makenes_compare_budget", json!({"before":budget,"after":linked_budget}));
        assert_eq!(different["resources"]["level_ram_bytes"]["comparable"], false);
        let mut bad = budget.clone();
        bad["version"] = json!(99);
        rejected(&dir, "makenes_compare_budget", json!({"before":bad,"after":budget}), "mapper layouts");
        let mut bad = budget.clone();
        bad["resources"]["x".repeat(65)] = r["background_tiles"].clone();
        rejected(&dir, "makenes_compare_budget", json!({"before":bad,"after":budget}), "resource limits");
        let mut more = budget.clone();
        for i in 0..65 {
            more["resources"][format!("extra_{i}")] = r["background_tiles"].clone();
        }
        rejected(&dir, "makenes_compare_budget", json!({"before":budget,"after":more}), "resource limits");
        let mut extra = budget.clone();
        extra["resources"]["other"] = r["background_tiles"].clone();
        let comparison = success(&dir, "makenes_compare_budget", json!({"before":budget,"after":extra}));
        assert!(comparison["resources"].get("other").is_none());
    }
    rejected(&dir, "makenes_check", json!({"spec":sky(),"link_probe":42}), "must be a boolean");
    rejected(&dir, "makenes_compare_budget", json!({"before":{}}), "invalid budget comparison");
    assert!(makenes::budget::Budget::for_rom(&[], None).is_none());
    let mut external = vec![0u8;16+32768+8192];
    external[0..4].copy_from_slice(b"NES\x1a");
    external[4] = 2;
    external[5] = 1;
    external[6] = 0x40;
    assert!(makenes::budget::Budget::for_rom(&external,None).is_none());
    let mut external = vec![0u8;16+32768];
    external[0..4].copy_from_slice(b"NES\x1a");
    external[4] = 2;
    external[6] = 0xe0;
    external[7] = 0x18;
    external[11] = 9;
    assert!(makenes::budget::Budget::for_rom(&external,None).is_none());
    let _ = fs::remove_dir_all(dir);
}

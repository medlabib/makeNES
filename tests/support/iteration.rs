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

    let mut changed = sp;
    changed["mechanics"]["animation"]["player_ticks"] = json!(16);
    let changed = success(&dir, "makenes_build", json!({"spec":changed,"levels":"map.txt","output":"sky.nes"}));
    assert_ne!(changed["sha256"], built["sha256"]);
    rejected(&dir, "makenes_playtest", request, "SHA-256 changed");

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
    assert_eq!(fs::read(dir.join("shots/locked.png")).unwrap(), png);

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

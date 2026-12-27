use super::*;
use makenes::stage::{self, StageOverride, StageSong};
use serde_json::Value;

fn design() -> spec::GameSpec {
    serde_json::from_value(json!({
        "title":"PALETTE LAB", "genre":"top-down", "levels":2, "screens":2,
        "mechanics":{"enemy_behavior":"guard"},
        "stage_overrides":[
            {"song":"alt","palette":{
                "backdrop":15,"bg":[[9,25,41],[6,22,38],[8,24,40],[1,17,33]],
                "sprites":[[16,32,48],[6,22,38],[48,22,15],[2,18,34]]
            }},
            {"song":"main","enemy_behavior":"wisp","palette":{
                "backdrop":15,"bg":[[2,18,34],[3,19,35],[7,23,39],[8,24,40]],
                "sprites":[[16,32,48],[6,22,38],[48,22,15],[2,18,34]]
            }}
        ]
    })).unwrap()
}

#[test]
fn creative_contracts_and_native_palette_tables() {
    let sp = design();
    sp.validate().unwrap();
    let data = serde_json::to_value(&sp).unwrap();
    assert_eq!(data["stage_overrides"][0]["song"], "alt");
    let palette = sp.stage_overrides[0].palette.as_ref().unwrap().bytes();
    for i in (0..32).step_by(4) {
        assert_eq!(palette[i],15);
    }
    assert_eq!(&palette[1..4], &[9,25,41]);
    assert_eq!(&palette[29..32], &[2,18,34]);
    let all = chr::build_level_palettes(&sp,None,3).unwrap();
    assert_eq!(all[0],palette);
    assert_eq!(all[1],sp.stage_overrides[1].palette.as_ref().unwrap().bytes());
    assert_eq!(all[2],chr::build_level_palettes(&spec::GameSpec::default(),None,1).unwrap()[0]);
    // JSON denies misspelling and malformed palette shapes.
    for bad in [
        json!({"stage_overrides":[{"songs":"alt"}]}),
        json!({"stage_overrides":[{"song":"unknown"}]}),
        json!({"stage_overrides":[{"palette":{"backdrop":15,"bg":[[1,2,3]],"sprites":[]}}]}),
        json!({"stage_overrides":[{"enemy_behavior":"unknown"}]}),
    ] {
        assert!(serde_json::from_value::<spec::GameSpec>(bad).is_err());
    }
    for color in [13,64] {
        let mut bad = sp.clone();
        bad.stage_overrides[1].palette.as_mut().unwrap().bg[2][1] = color;
        assert!(bad.validate().unwrap_err().contains("stage_overrides[1].palette"));
    }
    let mut wrong = sp.clone();
    wrong.stage_overrides[1].enemy_behavior = Some(makenes::mechanics::EnemyBehavior::Flyer);
    assert!(wrong.validate().unwrap_err().contains("stage_overrides[1]"));
    wrong.stage_overrides.resize(17, StageOverride::default());
    assert!(wrong.validate().unwrap_err().contains("only 16 stages"));

    let mut shorter = sp.clone();
    shorter.levels = 1;
    assert!(makenes::iteration::audit(&shorter,None).unwrap_err().contains("only 1 stages"));
    assert!(build::build_rom(&shorter,None,None).err().unwrap().contains("only 1 stages"));
    let audit = makenes::iteration::audit(&sp,None).unwrap();
    assert_eq!(audit["music"]["stage_songs"],json!([1,0]));
    assert_eq!(audit["music"]["stage_song_table_bytes"],2);
    let mut no_songs = sp.clone();
    no_songs.stage_overrides.clear();
    let ordinary = makenes::iteration::audit(&no_songs,None).unwrap();
    assert_eq!(ordinary["music"]["stage_songs"],Value::Null);
    assert_eq!(audit["music"]["table_bytes"].as_u64().unwrap(),
        ordinary["music"]["table_bytes"].as_u64().unwrap()+2);

    let entry = StageOverride { song: Some(StageSong::Boss), ..Default::default() };
    assert_eq!(stage::song_table(std::slice::from_ref(&entry),"platformer",4).unwrap(),[2,1,0,1]);
    assert_eq!(stage::song_table(std::slice::from_ref(&entry),"football",4).unwrap(),[2,0,2,2]);
    assert_eq!(stage::song_table(&[entry],"basketball",4).unwrap(),[2,0,2,2]);
    assert_eq!(stage::song_table(&[],"platformer",4),None);
}

#[test]
fn compact_tracker_patterns_compile_to_identical_native_tables() {
    let mut short = music::SongSpec {
        tempo: 8, lead: vec!["-".into();8], harm: vec!["-".into();16],
        bass: vec!["-".into();32], drum: vec!["-".into();8],
    };
    short.lead[1]="C4".into();
    short.harm[15]="E4".into();
    short.drum[7]="K".into();
    let expand = |track: &[String]| track.iter().cycle().take(64).cloned().collect();
    let expanded = music::SongSpec {
        tempo:8,lead:expand(&short.lead),harm:expand(&short.harm),
        bass:expand(&short.bass),drum:expand(&short.drum),
    };
    let compiled = music::compile_song(&short,"test").unwrap();
    assert_eq!(compiled,music::compile_song(&expanded,"test").unwrap());
    assert_eq!(compiled.lead[57],11);
    assert_eq!(compiled.harm[63],14);
    assert_eq!(compiled.drum[63],1);
    let mut sp = spec::plan("cat platformer",Some(3));
    sp.levels = 1;
    let mut score = music::MusicSpec {main:short,alt:None,boss:None,win_jingle:None,die_jingle:None};
    sp.music = Some(score.clone());
    let first = build::build_rom(&sp,None,None).unwrap();
    score.main=expanded;
    sp.music=Some(score);
    assert_eq!(first.rom,build::build_rom(&sp,None,None).unwrap().rom);
}

fn mcp_level(dir: &Path, args: Value) -> Value {
    let call = json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"makenes_level","arguments":args}});
    serde_json::from_str(&mcp::handle_line_in_root(&call.to_string(),dir).unwrap()).unwrap()
}

#[test]
fn stage_enemy_defaults_are_shared_by_compiler_cli_and_mcp_lint() {
    let mut sp = spec::plan("cat platformer",Some(1));
    sp.levels = 1;
    sp.stage_overrides=serde_json::from_value(json!([{"enemy_behavior":"flyer"}])).unwrap();
    let map = "P...E..F...J...X.\n###..............";
    let mut levels=vec![level::Level::parse(map).unwrap()];
    assert!(level::lint_campaign(&levels,&sp.genre,None,None,None).iter().any(|i|i.kind=="enemy_over_pit"));
    let issues=level::lint_campaign_with_stages(&levels,&sp.genre,None,None,None,&sp.stage_overrides).unwrap();
    assert!(!issues.iter().any(|i|i.kind=="enemy_over_pit"));
    stage::apply_enemy_overrides(&sp.stage_overrides,&mut levels).unwrap();
    assert_eq!(levels[0].ents.iter().map(|&(_,r)|r&0xe0).collect::<Vec<_>>(),[0x80,0x80,0x40]);
    let built=build::build_rom(&sp,Some(vec![level::Level::parse(map).unwrap()]),None).unwrap();
    assert!(!built.level_issues.iter().any(|i|i.contains("enemy_over_pit")));
    let dir = tmp_dir("creative_lint");
    fs::write(dir.join("map.txt"),map).unwrap();
    fs::write(dir.join("spec.json"),serde_json::to_string(&sp).unwrap()).unwrap();
    let reply=mcp_level(&dir,json!({"spec":sp,"lint":"map.txt"}));
    assert_eq!(reply["result"]["isError"],false,"{reply}");
    let parsed: Value=serde_json::from_str(reply["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(parsed["issues"],json!(built.level_issues));
    let spec_file=dir.join("spec.json");
    let map_file=dir.join("map.txt");
    let cli_args=[
        "makenes","level","--spec",spec_file.to_str().unwrap(),
        "--lint",map_file.to_str().unwrap()
    ];
    // Invoke the CLI even when unrelated geometry lint warns about the fixture.
    assert_eq!(cli::run_args(&os(&cli_args)).unwrap(),built.level_issues.is_empty());
    sp.stage_overrides.push(StageOverride::default());
    fs::write(dir.join("spec.json"),serde_json::to_string(&sp).unwrap()).unwrap();
    assert!(cli::run_args(&os(&cli_args)).unwrap_err().contains("only 1 stages"));
    for args in [json!({"spec":sp,"lint":"map.txt"}),json!({"spec":sp,"levels":1})] {
        let err=mcp_level(&dir,args);
        assert_eq!(err["result"]["isError"],true,"{err}");
        assert!(err.to_string().contains("only 1 stages"),"{err}");
    }
    let _=fs::remove_dir_all(dir);
}

#[test]
fn stage_directed_campaign_uses_authored_palettes_songs_and_enemy_types() {
    let sp=design();
    let mut first=level::Level {grid:vec![[0;level::ROWS];16],start:(2,7),ents:vec![(13,12)]};
    first.grid[6][7]=makenes::art::TD_EXIT;
    let mut second=first.clone();
    second.grid[6][7]=0;
    second.grid[14][7]=makenes::art::TD_EXIT;
    let stages=vec![first,second];
    let dir=tmp_dir("stage_direction");
    let built=build::build_rom(&sp,Some(stages.clone()),Some(&dir)).unwrap();
    assert_eq!(built.rom,build::build_rom(&sp,Some(stages),None).unwrap().rom);
    assert_eq!(built.palettes,sp.stage_overrides[0].palette.as_ref().unwrap().bytes());
    let syms=validate::parse_dbg_symbols(&built.dbg);
    for i in 0..2 {
        let offset=16+syms[&format!("PALETTES_{i}")] as usize-0x8000;
        assert_eq!(&built.rom[offset..offset+32],&sp.stage_overrides[i].palette.as_ref().unwrap().bytes());
    }
    let rom=dir.join("game.nes");
    fs::write(&rom,&built.rom).unwrap();
    let mut replay=validate::parse_replay(&json!({
        "frames":180,"inputs":[
            {"from":15,"to":20,"buttons":["start"]},
            {"from":45,"to":110,"buttons":["right"]},
            {"from":130,"to":133,"buttons":["start"]}
        ],
        "assertions":[
            {"frame":40,"symbol":"state","equals":1},
            {"frame":40,"symbol":"cur_song","equals":1},
            {"frame":40,"symbol":"e_type","equals":64},
            {"frame":40,"symbol":"pal_ptr","equals":syms["PALETTES_0"]&255},
            {"frame":110,"symbol":"state","equals":3},
            {"frame":160,"symbol":"state","equals":1},
            {"frame":160,"symbol":"level","equals":1},
            {"frame":160,"symbol":"cur_song","equals":0},
            {"frame":160,"symbol":"e_type","equals":128},
            {"frame":160,"symbol":"pal_ptr","equals":syms["PALETTES_1"]&255}
        ]
    }).to_string()).unwrap();
    replay.expect.require_hardware(sp.sprite_budget);
    let result=validate::validate_replay(&rom,Some(&built.dbg),&replay).unwrap();
    assert_eq!(result.status,"pass","{result:?}");
    assert_eq!(result.replay_metrics.unwrap().runtime.played_levels_mask&3,3);
    let _=fs::remove_dir_all(dir);
}

#[test]
fn optional_stage_song_tables_link_for_every_genre_and_empty_entries_preserve_defaults() {
    for idea in ["platformer","topdown","shmup","racing","fighting","pseudo3d","football","basketball"] {
        let mut sp=spec::plan(idea,Some(42));
        sp.levels=1;
        sp.screens=2;
        let ordinary=build::build_rom(&sp,None,None).unwrap();
        sp.stage_overrides=vec![StageOverride::default()];
        assert_eq!(ordinary.rom,build::build_rom(&sp,None,None).unwrap().rom,"{idea}");
        sp.stage_overrides[0].song=Some(StageSong::Boss);
        let built=build::build_rom(&sp,None,None).unwrap();
        assert_ne!(ordinary.rom,built.rom,"{idea}");
        assert!(validate::parse_dbg_symbols(&built.dbg).contains_key("LVL_SONG"),"{idea}");
    }
}

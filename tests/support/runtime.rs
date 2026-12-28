use super::*;
use makenes::validate::{NTSC_FRAME_CYCLES, NTSC_VBLANK_CYCLES};

#[test]
fn replay_hardware_budget_never_relaxes_ntsc_limits() {
    let mut replay = validate::parse_replay(r#"{"frames":60,"expect":{"max_lag":256,"max_sprites":12,"max_oam":64,"max_logic_cycles":40000,"max_nmi_cycles":5000}}"#).unwrap();
    replay.expect.require_hardware(32);
    assert_eq!(replay.expect.max_lag, Some(0));
    assert_eq!(replay.expect.max_sprites, Some(8));
    assert_eq!(replay.expect.max_oam, Some(32));
    assert_eq!(replay.expect.max_logic_cycles, Some(NTSC_FRAME_CYCLES));
    assert_eq!(replay.expect.max_nmi_cycles, Some(NTSC_VBLANK_CYCLES));
    let mut tighter = validate::parse_replay(r#"{"frames":60,"expect":{"max_sprites":6,"max_oam":24,"max_logic_cycles":10000,"max_nmi_cycles":1000}}"#).unwrap();
    tighter.expect.require_hardware(64);
    assert_eq!(tighter.expect.max_sprites, Some(6));
    assert_eq!(tighter.expect.max_oam, Some(24));
    assert_eq!(tighter.expect.max_logic_cycles, Some(10000));
    assert_eq!(tighter.expect.max_nmi_cycles, Some(1000));
}

#[test]
fn replay_hardware_evidence_is_measured_not_assumed() {
    let dir = tmp_dir("runtime");
    let game = build::build_rom(&spec::plan("cat platformer", Some(1)), None, None).unwrap();
    let rom = dir.join("game.nes");
    fs::write(&rom, &game.rom).unwrap();
    let mut replay = validate::parse_replay(r#"{"frames":320,"inputs":[{"from":15,"to":20,"buttons":["start"]}],"expect":{"stage_updates":[{"stage":0,"min":100,"max":320},{"stage":1,"min":0,"max":0}]}}"#).unwrap();
    replay.expect.require_hardware(64);
    let measured = validate::validate_replay(&rom, Some(&game.dbg), &replay).unwrap();
    assert_eq!(measured.status, "pass", "{measured:?}");
    let metrics = measured.replay_metrics.as_ref().unwrap();
    assert_eq!(metrics.frames, 320);
    assert_eq!(metrics.requested_frames, 320);
    assert_eq!(metrics.lag, Some(0));
    assert_eq!(metrics.lag_counter, Some(0));
    assert!(metrics.runtime.ppu_samples > 256);
    assert!(metrics.runtime.sprite_samples > 256);
    assert!(metrics.runtime.logic_samples > 0 && metrics.runtime.nmi_samples > 256);
    assert!(metrics.runtime.played_levels_mask & 1 != 0);
    let updates = metrics.runtime.stage_updates.unwrap();
    assert!((100..=320).contains(&updates[0]));
    assert!(updates[1..].iter().all(|&n| n == 0));
    assert!(metrics.runtime.rendered_nmi_samples > 256);
    assert!(metrics.runtime.min_vblank_slack_dots.unwrap() >= 0);
    assert!((1..=320).contains(&metrics.runtime.vblank_peak_frame.unwrap()));
    for peak in [metrics.runtime.logic_peak_frame, metrics.runtime.nmi_peak_frame, metrics.runtime.sprite_peak_frame, metrics.runtime.oam_peak_frame] {
        assert!((1..=320).contains(&peak.unwrap()));
    }
    let report = validate::ValidationReport {
        passed: true, checks: vec![measured], metrics: None, screenshot: None, commit: None,
    };
    assert!(validate::format_markdown(&report).contains("Replay runtime evidence"));
    assert!(validate::format_markdown(&report).contains("Completed gameplay updates by stage"));
    // A legacy or missing debug map cannot establish timing or lag.
    let no_debug = validate::validate_replay(&rom, None, &replay).unwrap();
    assert_eq!(no_debug.status, "fail");
    assert!(no_debug.detail.contains("missing timing samples"));
    assert!(no_debug.detail.contains("stage_updates: missing or inconsistent"));
    let missing = validate::ValidationReport {
        passed: false, checks: vec![no_debug], metrics: None, screenshot: None, commit: None,
    };
    assert!(validate::format_markdown(&missing).contains("Completed gameplay updates by stage: unavailable"));

    // Test-only NROM mutation: a short NMI increments the byte on every
    // interrupt and completes the normal handshake. The engine byte wraps;
    // the read-only replay observer must still count every missed update.
    let syms = validate::parse_dbg_symbols(&game.dbg);
    let lag = u8::try_from(syms["lag_count"]).unwrap();
    let frame_done = u8::try_from(syms["frame_done"]).unwrap();
    let frame = u8::try_from(syms["frame"]).unwrap();
    let ret = (syms["nmi_return"] as u16).to_le_bytes();
    let mut altered = game.rom;
    let start = 16 + (syms["nmi"] as usize - 0x8000);
    let code = [0x48,0xe6,lag,0xa9,0,0x85,frame_done,0xe6,frame,0x68,0x4c,ret[0],ret[1]];
    altered[start..start+code.len()].copy_from_slice(&code);
    let lag_rom = dir.join("lag.nes");
    fs::write(&lag_rom, altered).unwrap();
    let stress = validate::parse_replay(r#"{"frames":320,"expect":{"max_lag":0}}"#).unwrap();
    let failed = validate::validate_replay(&lag_rom, Some(&game.dbg), &stress).unwrap();
    assert_eq!(failed.status, "fail", "{failed:?}");
    let lagged = failed.replay_metrics.unwrap();
    let total = lagged.lag.unwrap();
    assert!(total > 255, "{lagged:?}");
    assert_eq!(total % 256, u32::from(lagged.lag_counter.unwrap()));
    assert!(lagged.runtime.first_lag_frame.is_some());

    // A test-only NMI performing five OAM DMAs must overrun vblank.
    // Keep the normal frame handshake so the observer completes the replay.
    let mut overrun = fs::read(&rom).unwrap();
    let mut code = vec![0x48, 0xa9, 0x02]; // PHA; LDA #$02
    for _ in 0..5 {
        code.extend([0x8d, 0x14, 0x40]); // STA $4014
    }
    code.extend([0xa9, 0, 0x85, frame_done, 0xe6, frame, 0x68, 0x4c, ret[0], ret[1]]);
    overrun[start..start+code.len()].copy_from_slice(&code);
    let overrun_rom = dir.join("overrun.nes");
    fs::write(&overrun_rom, overrun).unwrap();
    let stress = validate::parse_replay(r#"{"frames":80,"expect":{"max_nmi_cycles":2273}}"#).unwrap();
    let failed = validate::validate_replay(&overrun_rom, Some(&game.dbg), &stress).unwrap();
    assert_eq!(failed.status, "fail", "{failed:?}");
    assert!(failed.detail.contains("vblank_deadline"), "{failed:?}");
    let observed = failed.replay_metrics.unwrap().runtime;
    assert!(observed.max_nmi_cycles.unwrap() > NTSC_VBLANK_CYCLES);
    assert!(observed.min_vblank_slack_dots.unwrap() < 0);

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn truncated_or_over_budget_metrics_fail_even_if_final_lag_byte_is_zero() {
    let dir = tmp_dir("runtime_fake");
    let game = build::build_rom(&spec::plan("cat platformer",Some(2)), None, None).unwrap();
    let rom = dir.join("game.nes");
    fs::write(&rom,&game.rom).unwrap();
    let fake = dir.join("mesen.sh");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // Inject a partial, malformed record with nonzero process exit.
        fs::write(&fake, "#!/bin/sh\nMF=$(grep '^local metrics_file' \"$7\" | cut -d'\"' -f2)\nprintf 'frames=31\\nmax_spr=bad\\nbad_pal=invalid\\n' > \"$MF\"\nexit 1\n").unwrap();
        fs::set_permissions(&fake,fs::Permissions::from_mode(0o755)).unwrap();
    }
    let mut replay = validate::parse_replay(r#"{"frames":60}"#).unwrap();
    replay.expect.require_hardware(64);
    let partial = validate::validate_replay_with_mesen(&rom,Some(&game.dbg),&replay,Some(&fake)).unwrap();
    assert_eq!(partial.status,"fail");
    assert!(partial.detail.contains("incomplete replay"));
    assert!(partial.detail.contains("Mesen exited unsuccessfully"));
    assert!(partial.detail.contains("missing or malformed PPU"));
    assert_eq!(partial.replay_metrics.unwrap().frames,31);
    fs::write(&fake,"#!/bin/sh\nMF=$(grep '^local metrics_file' \"$7\" | cut -d'\"' -f2)\nprintf 'frames=60\\nmax_spr=9\\nbad_pal=false\\nppu_samples=55\\nsprite_samples=50\\nmax_oam=65\\nsprite_peak_frame=40\\noam_peak_frame=45\\nlogic_samples=30\\nlogic_cycles=30000\\nlogic_peak_frame=41\\nnmi_samples=50\\nnmi_cycles=2400\\nnmi_peak_frame=42\\nlag=256\\nlag_counter=0\\nfirst_lag_frame=5\\n' > \"$MF\"\nexit 0\n").unwrap();
    let over = validate::validate_replay_with_mesen(&rom,Some(&game.dbg),&replay,Some(&fake)).unwrap();
    assert_eq!(over.status,"fail");
    for needle in ["lag=Some(256)","max_spr=9","max_oam=Some(65)","logic_cycles=Some(30000)","nmi_cycles=Some(2400)","Some(42)"] {
        assert!(over.detail.contains(needle),"{needle}: {}",over.detail);
    }
    fs::write(&fake,"#!/bin/sh\nMF=$(grep '^local metrics_file' \"$7\" | cut -d'\"' -f2)\nprintf 'frames=60\\nmax_spr=1\\nbad_pal=false\\nppu_samples=55\\nsprite_samples=50\\nmax_oam=3\\nlogic_samples=30\\nlogic_cycles=10000\\nnmi_samples=50\\nnmi_cycles=2260\\nrendered_nmi_samples=49\\nmin_vblank_slack_dots=-3\\nvblank_peak_frame=42\\nlag=0\\nlag_counter=0\\n' > \"$MF\"\nexit 0\n").unwrap();
    let late = validate::validate_replay_with_mesen(&rom,Some(&game.dbg),&replay,Some(&fake)).unwrap();
    assert_eq!(late.status,"fail");
    assert!(late.detail.contains("vblank_deadline"),"{}",late.detail);
    let late_metrics = late.replay_metrics.unwrap().runtime;
    assert_eq!(late_metrics.min_vblank_slack_dots, Some(-3));
    assert_eq!(late_metrics.vblank_peak_frame, Some(42));
    let _ = fs::remove_dir_all(dir);
}


#[test]
fn stage_update_expectations_reject_invalid_bounds_and_duplicate_stages() {
    for fields in [
        json!([{"stage":16,"min":1,"max":60}]),
        json!([{"stage":0,"min":20,"max":10}]),
        json!([{"stage":0,"min":1,"max":61}]),
        json!([{"stage":0,"min":0,"max":60},{"stage":0,"min":0,"max":60}]),
    ] {
        let text = json!({"frames":60,"expect":{"stage_updates":fields}}).to_string();
        assert!(validate::parse_replay(&text).unwrap_err().contains("stage_updates"));
    }
}

#[test]
fn stage_update_expectations_reject_skips_overlong_runs_and_bad_records() {
    let dir = tmp_dir("stage_update_fake");
    let game = build::build_rom(&spec::plan("platformer",Some(1)),None,None).unwrap();
    let rom = dir.join("game.nes");
    fs::write(&rom,&game.rom).unwrap();
    let fake = dir.join("mesen.sh");
    let replay = validate::parse_replay(r#"{"frames":60,"expect":{"stage_updates":[{"stage":0,"min":20,"max":30},{"stage":1,"min":10,"max":20}]}}"#).unwrap();
    for (counts,mask,needle) in [
        ("10,25,0,0,0,0,0,0,0,0,0,0,0,0,0,0",3,"stage_updates[0]=10 outside 20..=30"),
        ("30,25,0,0,0,0,0,0,0,0,0,0,0,0,0,0",3,"stage_updates[1]=25 outside 10..=20"),
        ("20,10,0,0,0,0,0,0,0,0,0,0,0,0,0,0",1,"missing or inconsistent"),
        ("40,30,0,0,0,0,0,0,0,0,0,0,0,0,0,0",3,"missing or inconsistent"),
        ("20,10",3,"missing or inconsistent"),
        ("bad",3,"missing or inconsistent"),
    ] {
        let script = format!("#!/bin/sh\nMF=$(grep '^local metrics_file' \"$7\" | cut -d'\"' -f2)\nprintf 'frames=60\\nmax_spr=1\\nbad_pal=false\\nlogic_samples=60\\nplayed_levels_mask={mask}\\nstage_updates={counts}\\n' > \"$MF\"\nexit 0\n");
        fs::write(&fake,script).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&fake,fs::Permissions::from_mode(0o755)).unwrap();
        }
        let result = validate::validate_replay_with_mesen(&rom,Some(&game.dbg),&replay,Some(&fake)).unwrap();
        assert_eq!(result.status,"fail");
        assert!(result.detail.contains(needle),"{}",result.detail);
    }
    let _ = fs::remove_dir_all(dir);
}

//! Deterministic AI agent benchmark runner and 100-point scorecard generator.
use crate::build;
use crate::level::Level;
use crate::music::MusicSpec;
use crate::png_import;
use crate::spec::{self, GameSpec};
use crate::validate::{self, ReplayExpect, ReplaySegment, ReplaySpec};
use crate::{art, read_text_bounded, MAX_TEXT_FILE_BYTES};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

pub const VALID_BENCH_GENRES: &[&str] =
    &["platformer", "top-down", "shmup", "racing", "fighting", "pseudo3d", "football", "basketball"];

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct BenchTask {
    pub id: String,
    pub title: String,
    pub idea: String,
    pub genre: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mapper: Option<String>,
    #[serde(default = "default_min_levels")]
    pub min_levels: u8,
    #[serde(default)]
    pub require_story: bool,
    #[serde(default)]
    pub require_dialogue_or_cutscene: bool,
    #[serde(default)]
    pub require_music: bool,
}

fn default_min_levels() -> u8 {
    1
}

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct BenchSuite {
    pub name: String,
    pub tasks: Vec<BenchTask>,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct AgentMeta {
    pub agent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iterations: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wall_seconds: Option<f64>,
}

#[derive(Serialize, Clone, Debug)]
pub struct TaskScore {
    pub task_id: String,
    pub passed: bool,
    pub total_points: u32,
    pub spec_points: u32,
    pub build_points: u32,
    pub emu_points: u32,
    pub replay_points: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rom_sha256: Option<String>,
    pub notes: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<AgentMeta>,
}

#[derive(Serialize, Clone, Debug)]
pub struct BenchReport {
    pub suite_name: String,
    pub mode: String,
    pub tasks_total: usize,
    pub tasks_passed: usize,
    pub mean_score: f64,
    pub results: Vec<TaskScore>,
}

/// Parse and validate a benchmark suite JSON document.
pub fn parse_suite(raw: &str) -> Result<BenchSuite, String> {
    let suite: BenchSuite = serde_json::from_str(raw).map_err(|e| format!("invalid benchmark suite JSON: {e}"))?;
    if suite.tasks.is_empty() {
        return Err("benchmark suite must contain at least one task".into());
    }
    let mut ids = BTreeSet::new();
    for task in &suite.tasks {
        if task.id.trim().is_empty() || !ids.insert(task.id.clone()) {
            return Err(format!("duplicate or empty task id '{}'", task.id));
        }
        if !VALID_BENCH_GENRES.contains(&task.genre.as_str()) {
            return Err(format!("invalid genre '{}' in task '{}'", task.genre, task.id));
        }
    }
    Ok(suite)
}

fn default_bench_replay() -> ReplaySpec {
    ReplaySpec {
        frames: 180,
        inputs: vec![
            ReplaySegment { from: 15, to: 20, buttons: vec!["start".into()] },
            ReplaySegment { from: 35, to: 95, buttons: vec!["right".into()] },
            ReplaySegment { from: 96, to: 135, buttons: vec!["a".into()] },
            ReplaySegment { from: 140, to: 170, buttons: vec!["left".into()] },
        ],
        expect: ReplayExpect {
            max_lag: Some(0),
            max_sprites: Some(8),
            visual_change: Some(true),
            min_unique_frames: Some(2),
            min_distinct_colors: Some(2),
            ..Default::default()
        },
    }
}

fn load_submission_spec(task: &BenchTask, sub_dir: Option<&Path>) -> Result<(GameSpec, Option<AgentMeta>), String> {
    let Some(dir) = sub_dir else {
        return Ok((spec::plan(&task.idea, Some(1)), None));
    };
    let meta = fs::read_to_string(dir.join("meta.json"))
        .ok()
        .and_then(|s| serde_json::from_str::<AgentMeta>(&s).ok());
    let spec_raw = read_text_bounded(&dir.join("spec.json"), MAX_TEXT_FILE_BYTES)?;
    let sp: GameSpec = serde_json::from_str(&spec_raw).map_err(|e| format!("invalid spec.json: {e}"))?;
    Ok((sp, meta))
}

/// Evaluate one benchmark task either against the planner baseline (`None`) or a submission directory.
pub fn score_task_with_mesen(task: &BenchTask, sub_dir: Option<&Path>, mesen: Option<&Path>) -> TaskScore {
    let mut score = TaskScore {
        task_id: task.id.clone(),
        passed: false,
        total_points: 0,
        spec_points: 0,
        build_points: 0,
        emu_points: 0,
        replay_points: 0,
        rom_sha256: None,
        notes: vec![],
        meta: None,
    };

    let (mut sp, meta) = match load_submission_spec(task, sub_dir) {
        Ok(pair) => pair,
        Err(e) => {
            score.notes.push(e);
            return score;
        }
    };
    score.meta = meta;

    let mut has_music = sp.music.is_some();
    let mut custom_levels = None;
    let mut overrides = None;
    let mut has_assets = false;
    let mut replay_spec = default_bench_replay();

    if let Some(dir) = sub_dir {
        let music_p = dir.join("music.json");
        if music_p.is_file() {
            match read_text_bounded(&music_p, MAX_TEXT_FILE_BYTES)
                .and_then(|raw| serde_json::from_str::<MusicSpec>(&raw).map_err(|e| format!("music.json: {e}")))
            {
                Ok(m) => {
                    sp.music = Some(m);
                    has_music = true;
                }
                Err(e) => score.notes.push(e),
            }
        }
        let lvl_p = dir.join("levels.txt");
        if lvl_p.is_file() {
            match read_text_bounded(&lvl_p, MAX_TEXT_FILE_BYTES).and_then(|raw| Level::parse_many(&raw, &sp.genre)) {
                Ok(ls) => custom_levels = Some(ls),
                Err(e) => score.notes.push(format!("levels.txt: {e}")),
            }
        }
        let assets_p = dir.join("assets");
        if assets_p.is_dir() {
            let backdrop = art::find(art::THEMES, &sp.theme, |t| t.name).map(|t| t.backdrop).unwrap_or(0x0F);
            match png_import::load_assets(&assets_p, backdrop) {
                Ok(ov) => {
                    overrides = Some(ov);
                    has_assets = true;
                }
                Err(e) => score.notes.push(format!("assets: {e}")),
            }
        }
        let rep_p = dir.join("replay.json");
        if rep_p.is_file() {
            match read_text_bounded(&rep_p, MAX_TEXT_FILE_BYTES).and_then(|raw| validate::parse_replay(&raw)) {
                Ok(rs) => replay_spec = rs,
                Err(e) => score.notes.push(format!("replay.json: {e}")),
            }
        }
    }

    // 1. Spec & Constraints (20 pts)
    if let Err(e) = sp.validate() {
        score.notes.push(format!("spec invalid: {e}"));
    } else {
        score.spec_points += 8;
    }
    if sp.genre == task.genre {
        score.spec_points += 4;
    } else {
        score.notes.push(format!("genre mismatch: got '{}' want '{}'", sp.genre, task.genre));
    }
    if task.mapper.as_deref().is_none_or(|m| sp.mapper == m) {
        score.spec_points += 2;
    } else {
        score.notes.push(format!("mapper mismatch: got '{}' want {:?}", sp.mapper, task.mapper));
    }
    if sp.levels >= task.min_levels {
        score.spec_points += 2;
    } else {
        score.notes.push(format!("levels {} < min_levels {}", sp.levels, task.min_levels));
    }
    let has_story = sp.story_line.is_some() || sp.ending_text.is_some();
    let has_dlg = sp.npc_text.is_some() || !sp.dialogues.is_empty() || !sp.cutscenes.is_empty();
    let story_ok = (!task.require_story || has_story) && (!task.require_dialogue_or_cutscene || has_dlg);
    if story_ok {
        score.spec_points += 4;
    } else {
        score.notes.push("missing required story/dialogue fields".into());
    }

    // 2. Build & Level Lint (20 pts)
    let built = match build::build_rom_with_assets(&sp, custom_levels, overrides.as_ref(), None) {
        Ok(b) => b,
        Err(e) => {
            score.notes.push(format!("build failed: {e}"));
            score.total_points = score.spec_points;
            return score;
        }
    };
    score.rom_sha256 = Some(built.sha256.clone());
    score.build_points += 14;
    let lint_ok = built.level_issues.is_empty();
    if lint_ok {
        score.build_points += 6;
    } else {
        score.notes.push(format!("level_lint: {}", built.level_issues.join("; ")));
    }

    // 3. Emulator Validation (35 pts)
    let tmpdir = crate::make_private_temp_dir("nes_forge_bench").expect("temp dir");
    let rom_path = tmpdir.join("game.nes");
    let _ = fs::write(&rom_path, &built.rom);

    let mut emu_ok = false;
    let rep = validate::validate_rom_with_mesen(&rom_path, Some(&built.dbg), Some(&sp), Some(built.bg_tiles), &sp.genre, None, mesen)
        .expect("bench validate");
    let chk = |n: &str| rep.checks.iter().any(|c| c.name == n && c.status == "pass");
    if rep.passed {
        score.emu_points += 20;
        emu_ok = true;
    } else {
        score.notes.push("emulator validation failed".into());
    }
    if chk("emu_lag_frames") {
        score.emu_points += 5;
    }
    if chk("emu_sprite_limit") {
        score.emu_points += 5;
    }
    if chk("emu_audio") && chk("emu_visual_response") {
        score.emu_points += 5;
    }

    // 4. Replay & Richness (25 pts)
    let rc = validate::validate_replay_with_mesen(&rom_path, Some(&built.dbg), &replay_spec, mesen)
        .expect("bench replay");
    if rc.status == "pass" {
        score.replay_points += 15;
    } else {
        score.notes.push(format!("replay {}: {}", rc.status, rc.detail));
    }
    if has_music {
        score.replay_points += 4;
    } else if task.require_music {
        score.notes.push("missing custom music.json".into());
    }
    if has_story || has_dlg {
        score.replay_points += 3;
    }
    if has_assets {
        score.replay_points += 3;
    }

    let _ = fs::remove_dir_all(&tmpdir);
    score.total_points = score.spec_points + score.build_points + score.emu_points + score.replay_points;
    score.passed = lint_ok && emu_ok && score.total_points >= 70;
    score
}

/// Run an entire benchmark suite and aggregate pass rate and mean score.
pub fn run_suite_with_mesen(suite: &BenchSuite, submissions_dir: Option<&Path>, mesen: Option<&Path>) -> BenchReport {
    let mode = if submissions_dir.is_some() { "submissions" } else { "planner-baseline" }.to_string();
    let results: Vec<TaskScore> = suite
        .tasks
        .iter()
        .map(|task| {
            let sub = submissions_dir.map(|d| d.join(&task.id));
            score_task_with_mesen(task, sub.as_deref(), mesen)
        })
        .collect();
    let tasks_total = results.len();
    let tasks_passed = results.iter().filter(|r| r.passed).count();
    let sum: u32 = results.iter().map(|r| r.total_points).sum();
    let mean_score = sum as f64 / tasks_total as f64;
    BenchReport { suite_name: suite.name.clone(), mode, tasks_total, tasks_passed, mean_score, results }
}

/// Format a benchmark scorecard as portable Markdown.
pub fn format_bench_markdown(report: &BenchReport) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "# makeNES Benchmark Scorecard: {}\n", report.suite_name);
    let _ = writeln!(
        s,
        "Mode: `{}` | Passed: **{}/{}** | Mean Score: **{:.1}/100**\n",
        report.mode, report.tasks_passed, report.tasks_total, report.mean_score
    );
    s.push_str("| Task | Pass | Total | Spec | Build | Emu | Replay | Notes |\n");
    s.push_str("|------|------|------:|-----:|------:|----:|-------:|-------|\n");
    for r in &report.results {
        let notes = if r.notes.is_empty() { "ok".to_string() } else { r.notes.join("; ") };
        let _ = writeln!(
            s,
            "| `{}` | {} | {} | {} | {} | {} | {} | {} |",
            r.task_id,
            if r.passed { "PASS" } else { "FAIL" },
            r.total_points,
            r.spec_points,
            r.build_points,
            r.emu_points,
            r.replay_points,
            notes
        );
    }
    s
}

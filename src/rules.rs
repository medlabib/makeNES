//! Game logic & tuning rules: validated `GameSpec.rules` schema emitted as compile-time
//! 6502 constants in `config.inc` across all 8 engines.
use crate::spec::GameSpec;
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct GameRules {
    /// Cross-genre difficulty preset (`"easy"`, `"normal"`, `"hard"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub difficulty: Option<String>,
    /// Starting lives for `platformer`, `top-down`, and `shmup` (1..=9, default 3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lives: Option<u8>,
    /// Starting HP for `platformer` (1..=5, default 3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub player_hp: Option<u8>,
    /// Optional score-thousands victory threshold (1..=9) exposed as `WIN_SCORE_THOUS`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub win_score_thousands: Option<u8>,
    /// Platformer gravity fixed-point accel per frame ($28..=$78, default $50).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gravity: Option<u8>,
    /// Platformer jump preset (`"low"`, `"normal"`, `"high"`, `"moon"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jump_power: Option<String>,
    /// Platformer coyote time in frames (0..=12, default 6).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coyote_frames: Option<u8>,
    /// Platformer jump input buffer in frames (0..=12, default 6).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jump_buffer_frames: Option<u8>,
    /// Movement speed preset for `top-down` and `shmup` (`"slow"`, `"normal"`, `"fast"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed_preset: Option<String>,
    /// Shmup fire cooldown in frames (4..=20, default 10).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fire_cooldown: Option<u8>,
    /// Racing / pseudo-3D lap count (1..=5, default 3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_laps: Option<u8>,
    /// Racing top speed (28..=56, default 40).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_speed: Option<u8>,
    /// Fighting max HP per fighter (8..=24, default 16).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fighter_hp: Option<u8>,
    /// Fighting round clock in decimal seconds (30..=99, default 99).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub round_seconds: Option<u8>,
    /// Fighting AI skill preset (`"calm"`, `"normal"`, `"fierce"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai_skill: Option<String>,
    /// Basketball shot clock in seconds (12..=35, default 24).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shot_clock: Option<u8>,
    /// Football touchdown points (3..=9, default 7).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub td_points: Option<u8>,
    /// First team to reach this score wins a sports match.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub match_points: Option<u8>,
    /// Ordinary foe HP override for native encounter, tactics, run-and-gun or brawler modes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enemy_hp: Option<u8>,
    /// Starting tonic stock for the single-hero JRPG.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starting_tonics: Option<u8>,
}

fn check_range(val: Option<u8>, lo: u8, hi: u8, name: &str) -> Result<(), String> {
    if let Some(v) = val {
        if v < lo || v > hi {
            return Err(format!("rules.{name} must be {lo}..={hi}, got {v}"));
        }
    }
    Ok(())
}

fn check_enum(val: Option<&str>, allowed: &[&str], name: &str) -> Result<(), String> {
    if let Some(s) = val {
        if !allowed.contains(&s) {
            return Err(format!("rules.{name} '{s}' invalid (expected: {})", allowed.join(", ")));
        }
    }
    Ok(())
}

/// Validate `spec.rules` against safe NES physics and gameplay bounds.
pub fn validate_rules(spec: &GameSpec) -> Result<(), String> {
    let Some(ref r) = spec.rules else {
        return Ok(());
    };
    check_enum(r.difficulty.as_deref(), &["easy", "normal", "hard"], "difficulty")?;
    check_range(r.lives, 1, 9, "lives")?;
    check_range(r.enemy_hp, 1, 6, "enemy_hp")?;
    check_range(r.starting_tonics, 0, 9, "starting_tonics")?;
    if r.enemy_hp.is_some() && !matches!(spec.genre.as_str(), "jrpg" | "tactics" | "run-and-gun" | "brawler") {
        return Err("rules.enemy_hp is only supported by jrpg, tactics, run-and-gun and brawler".into());
    }
    if r.starting_tonics.is_some() && spec.genre != "jrpg" {
        return Err("rules.starting_tonics is only supported by jrpg".into());
    }
    check_range(r.player_hp, 1, 5, "player_hp")?;
    check_range(r.win_score_thousands, 1, 9, "win_score_thousands")?;
    check_range(r.gravity, 0x28, 0x78, "gravity")?;
    check_enum(r.jump_power.as_deref(), &["low", "normal", "high", "moon"], "jump_power")?;
    check_range(r.coyote_frames, 0, 12, "coyote_frames")?;
    check_range(r.jump_buffer_frames, 0, 12, "jump_buffer_frames")?;
    check_enum(r.speed_preset.as_deref(), &["slow", "normal", "fast"], "speed_preset")?;
    check_range(r.fire_cooldown, 4, 20, "fire_cooldown")?;
    check_range(r.total_laps, 1, 5, "total_laps")?;
    check_range(r.top_speed, 28, 56, "top_speed")?;
    check_range(r.fighter_hp, 8, 24, "fighter_hp")?;
    check_range(r.round_seconds, 30, 99, "round_seconds")?;
    check_enum(r.ai_skill.as_deref(), &["calm", "normal", "fierce"], "ai_skill")?;
    check_range(r.shot_clock, 12, 35, "shot_clock")?;
    check_range(r.td_points, 3, 9, "td_points")?;
    if r.match_points.is_some() {
        // Even the largest final play must fit the two-digit scoreboard.
        let play = match spec.genre.as_str() {
            "basketball" => 3,
            "football" => r.td_points.unwrap_or(7),
            _ => return Err("rules.match_points requires basketball or football".into()),
        };
        check_range(r.match_points, 1, 100 - play, "match_points")?;
    }
    if spec.genre == "tactics" && r.speed_preset.is_some() {
        return Err("tactics moves one tile per action; rules.speed_preset is not supported".into());
    }
    // An emitted constant is not a supported rule unless the selected engine reads it.
    let action_genres = &["platformer", "top-down", "shmup"][..];
    let platformer = &["platformer"][..];
    let fighting = &["fighting"][..];
    for (field, set, genres) in [
        ("difficulty", r.difficulty.is_some(), &["platformer", "top-down", "shmup", "fighting"][..]),
        ("lives", r.lives.is_some(), action_genres),
        ("player_hp", r.player_hp.is_some(), platformer),
        ("gravity", r.gravity.is_some(), platformer),
        ("jump_power", r.jump_power.is_some(), platformer),
        ("coyote_frames", r.coyote_frames.is_some(), platformer),
        ("jump_buffer_frames", r.jump_buffer_frames.is_some(), platformer),
        ("speed_preset", r.speed_preset.is_some(), &["top-down", "shmup"][..]),
        ("fire_cooldown", r.fire_cooldown.is_some(), &["shmup"][..]),
        ("total_laps", r.total_laps.is_some(), &["racing", "pseudo3d"][..]),
        ("top_speed", r.top_speed.is_some(), &["racing"][..]),
        ("fighter_hp", r.fighter_hp.is_some(), fighting),
        ("round_seconds", r.round_seconds.is_some(), fighting),
        ("ai_skill", r.ai_skill.is_some(), fighting),
        ("shot_clock", r.shot_clock.is_some(), &["basketball"][..]),
        ("td_points", r.td_points.is_some(), &["football"][..]),
    ] {
        if set && !genres.contains(&crate::engine::map_genre(&spec.genre)) {
            return Err(format!(
                "rules.{field} is not supported by genre '{}'; supported: {}",
                spec.genre, genres.join(", ")
            ));
        }
    }
    if r.jump_power.as_deref() == Some("low") && r.gravity.unwrap_or(0x50) > 0x68 {
        return Err("rules combination jump_power='low' with gravity > 104 cannot clear standard 3-tile jumps".into());
    }
    Ok(())
}

/// Convert decimal seconds (0..=99) into packed BCD (`0x99`).
pub fn to_bcd(v: u8) -> u8 {
    ((v / 10) << 4) | (v % 10)
}

/// Shared by the assembly emitter and the level reachability calculation.
/// Returns gravity, signed 8.8 jump velocity bytes, and held-jump gravity.
pub(crate) fn platformer_physics(r: &GameRules) -> (u8, u8, u8, u8) {
    let grav = r.gravity.unwrap_or(0x50);
    let (jump_hi, jump_lo, grav_hold) = match r.jump_power.as_deref().unwrap_or("normal") {
        "low" => (0xFCu8, 0xC0u8, (grav / 2).max(0x18)),
        "high" => (0xF9u8, 0x40u8, (grav / 2).max(0x18)),
        "moon" => (0xFBu8, 0x80u8, 0x18u8),
        _ => (0xFBu8, 0x80u8, (grav / 2).max(0x18)),
    };
    (grav, jump_hi, jump_lo, grav_hold)
}

/// Emit `config.inc` constants for the game engine's physics, pacing, and rules.
pub fn emit_rules_config(spec: &GameSpec) -> String {
    let r = spec.rules.clone().unwrap_or_default();
    let diff = r.difficulty.as_deref().unwrap_or("normal");
    let (def_lives, def_hp, def_ai_p, def_ai_k) = match diff {
        "easy" => (5u8, 4u8, 30u8, 34u8),
        "hard" => (2u8, 2u8, 16u8, 20u8),
        _ => (3u8, 3u8, 22u8, 26u8),
    };
    let lives = r.lives.unwrap_or(def_lives);
    let hp = r.player_hp.unwrap_or(def_hp);
    let win_score = r.win_score_thousands.unwrap_or(0);
    let (grav, jump_hi, jump_lo, grav_hold) = platformer_physics(&r);
    let coyote = r.coyote_frames.unwrap_or(6);
    let jbuf = r.jump_buffer_frames.unwrap_or(6);
    let (td_spd_int, td_spd_sub, td_diag_int, td_diag_sub, sh_card_int, sh_diag_int, sh_diag_sub) =
        match r.speed_preset.as_deref().unwrap_or("normal") {
            "slow" => (1u8, 0x00u8, 0u8, 0xB5u8, 1u8, 1u8, 0x10u8),
            "fast" => (2u8, 0x00u8, 1u8, 0x6Au8, 3u8, 2u8, 0x20u8),
            _ => (1u8, 0x80u8, 1u8, 0x00u8, 2u8, 1u8, 0x6Au8),
        };
    let fire_cd = r.fire_cooldown.unwrap_or(10);
    let fire_cd_rapid = ((fire_cd as u16 * 7) / 10).max(3) as u8;
    let fire_cd_spread = (fire_cd + 1).min(24);
    let laps = r.total_laps.unwrap_or(3);
    let top_spd = r.top_speed.unwrap_or(40);
    let boost_spd = (top_spd + 16).min(72);
    let f_hp = r.fighter_hp.unwrap_or(16);
    let round_bcd = to_bcd(r.round_seconds.unwrap_or(99));
    let (ai_punch_cd, ai_kick_cd) = match r.ai_skill.as_deref() {
        Some("calm") => (32u8, 36u8),
        Some("fierce") => (14u8, 18u8),
        _ => (def_ai_p, def_ai_k),
    };
    let shot_clock = r.shot_clock.unwrap_or(24);
    let td_pts = r.td_points.unwrap_or(7);

    let mut out = String::new();
    if matches!(spec.genre.as_str(), "jrpg" | "tactics" | "run-and-gun" | "brawler") {
        let baseline: u8 = if matches!(spec.genre.as_str(), "jrpg" | "tactics") { 2 } else { 1 };
        let default_foe = match diff {
            "easy" => baseline.saturating_sub(1).max(1),
            "hard" => baseline + 1,
            _ => baseline,
        };
        let enemy_hp = r.enemy_hp.unwrap_or(default_foe);
        let _ = writeln!(out, "NATIVE_FOE_HP = {enemy_hp}");
        let _ = writeln!(out, "START_TONICS = {}", r.starting_tonics.unwrap_or(2));
    }
    let _ = writeln!(out, "START_LIVES = {lives}");
    let _ = writeln!(out, "START_HP = {hp}");
    let _ = writeln!(out, "WIN_SCORE_THOUS = {win_score}");
    let _ = writeln!(out, "GRAV = ${grav:02X}");
    let _ = writeln!(out, "GRAV_HOLD = ${grav_hold:02X}");
    let _ = writeln!(out, "JUMP_VY_HI = ${jump_hi:02X}");
    let _ = writeln!(out, "JUMP_VY_LO = ${jump_lo:02X}");
    let _ = writeln!(out, "COYOTE_FRAMES = {coyote}");
    let _ = writeln!(out, "JUMP_BUF_FRAMES = {jbuf}");
    let _ = writeln!(out, "TD_SPD_INT = {td_spd_int}");
    let _ = writeln!(out, "TD_SPD_SUB = ${td_spd_sub:02X}");
    let _ = writeln!(out, "TD_DIAG_INT = {td_diag_int}");
    let _ = writeln!(out, "TD_DIAG_SUB = ${td_diag_sub:02X}");
    let _ = writeln!(out, "SH_SPD_INT = {sh_card_int}");
    let _ = writeln!(out, "SH_DIAG_INT = {sh_diag_int}");
    let _ = writeln!(out, "SH_DIAG_SUB = ${sh_diag_sub:02X}");
    let _ = writeln!(out, "FIRE_CD = {fire_cd}");
    let _ = writeln!(out, "FIRE_CD_RAPID = {fire_cd_rapid}");
    let _ = writeln!(out, "FIRE_CD_SPREAD = {fire_cd_spread}");
    let _ = writeln!(out, "TOTAL_LAPS = {laps}");
    let _ = writeln!(out, "TOP_SPEED = {top_spd}");
    let _ = writeln!(out, "BOOST_SPEED = {boost_spd}");
    let _ = writeln!(out, "MAX_HP = {f_hp}");
    let _ = writeln!(out, "ROUND_TIME_BCD = ${round_bcd:02X}");
    let _ = writeln!(out, "AI_PUNCH_CD = {ai_punch_cd}");
    let _ = writeln!(out, "AI_KICK_CD = {ai_kick_cd}");
    let _ = writeln!(out, "SHOT_CLOCK_INIT = {shot_clock}");
    let _ = writeln!(out, "TD_POINTS = {td_pts}");
    if matches!(spec.genre.as_str(), "football" | "basketball") {
        let goal = r.match_points.unwrap_or(if spec.genre == "football" { 14 } else { 10 });
        let _ = writeln!(out, "MATCH_POINTS = {goal}");
    }
    out
}

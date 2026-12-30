//! Closed, opt-in mechanics compiled into native engine constants and spawn data.
use crate::level::{Level, LevelIssue};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ability {
    AirJump,
    WideSlash,
    StartShield,
    Vehicle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnemyBehavior {
    Flyer,
    Jumper,
    Wisp,
    Guard,
    Diver,
    Cruiser,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Interaction {
    HealOnPickup,
    DropOnKill,
    BoostFrames(u8),
    TrafficStop,
    TackleRadius(u8),
    ContestRadius(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Objective {
    Collect(u8),
    DefeatBoss,
    RoundWins(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Animation {
    pub player_ticks: u8,
    pub enemy_ticks: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BossPhase {
    pub hp: u8,
    pub attack_ticks: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Mechanics {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ability: Option<Ability>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enemy_behavior: Option<EnemyBehavior>,
    /// Opt-in solid terrain collision for top-down wisps and guardians.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub solid_chasers: Option<bool>,
    /// Permit down+A to descend through a grounded one-way platform.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drop_through: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interaction: Option<Interaction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub objective: Option<Objective>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub animation: Option<Animation>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub boss_phases: Vec<BossPhase>,
}

fn require(allowed: bool, field: &str, genre: &str) -> Result<(), String> {
    if !allowed {
        return Err(format!("mechanics.{field} is incompatible with genre '{genre}'"));
    }
    Ok(())
}

fn range(field: &str, n: u8, lo: u8, hi: u8) -> Result<(), String> {
    if !(lo..=hi).contains(&n) {
        return Err(format!("mechanics.{field} must be {lo}..={hi}, got {n}"));
    }
    Ok(())
}

impl Mechanics {
    pub(crate) fn validate(&self, genre: &str, early_win: bool) -> Result<(), String> {
        use Ability::*;
        use EnemyBehavior::*;
        use Interaction::*;
        use Objective::*;
        if genre == "brawler" && (self.drop_through.is_some() || matches!(self.objective, Some(DefeatBoss))) {
            return Err("brawler uses Down to guard and requires all foes cleared before the exit".into());
        }
        if genre == "run-and-gun" && (self.ability.is_some()
            || matches!(self.objective, Some(DefeatBoss))) {
            return Err("run-and-gun uses native projectile weapons and cleared-room exits, not real-time slash abilities or defeat_boss".into());
        }
        if genre == "tactics" && (self.ability.is_some() || self.enemy_behavior.is_some()
            || matches!(self.objective, Some(DefeatBoss)) || !self.boss_phases.is_empty()
            || self.solid_chasers.is_some()) {
            return Err("tactics uses native grid attacks and enemy turns; real-time mechanics are unsupported".into());
        }
        if genre == "jrpg" && (self.ability.is_some()
            || matches!(self.objective, Some(DefeatBoss)) || !self.boss_phases.is_empty()) {
            return Err("JRPG encounters do not support real-time abilities, defeat_boss or boss_phases; clear foes and reach X".into());
        }
        let genre = crate::engine::map_genre(genre);
        let adventure = matches!(genre, "platformer" | "top-down");
        let action = adventure || genre == "shmup";
        if let Some(a) = self.ability {
            let expected = match a {
                AirJump => "platformer",
                WideSlash | Vehicle => "top-down",
                StartShield => "shmup",
            };
            require(genre == expected, "ability", genre)?;
        }
        if let Some(e) = self.enemy_behavior {
            let expected = match e {
                Flyer | Jumper => "platformer",
                Wisp | Guard => "top-down",
                Diver | Cruiser => "shmup",
            };
            require(genre == expected, "enemy_behavior", genre)?;
        }
        if self.solid_chasers.is_some() {
            require(genre == "top-down", "solid_chasers", genre)?;
        }
        if self.drop_through.is_some() {
            require(genre == "platformer", "drop_through", genre)?;
        }
        match self.interaction {
            Some(HealOnPickup) => require(adventure, "interaction.heal_on_pickup", genre)?,
            Some(DropOnKill) => require(genre == "shmup", "interaction.drop_on_kill", genre)?,
            Some(BoostFrames(n)) => {
                require(genre == "racing", "interaction.boost_frames", genre)?;
                range("interaction.boost_frames", n, 1, 90)?;
            }
            Some(TrafficStop) => require(genre == "pseudo3d", "interaction.traffic_stop", genre)?,
            Some(TackleRadius(n)) => {
                require(genre == "football", "interaction.tackle_radius", genre)?;
                range("interaction.tackle_radius", n, 4, 20)?;
            }
            Some(ContestRadius(n)) => {
                require(genre == "basketball", "interaction.contest_radius", genre)?;
                range("interaction.contest_radius", n, 4, 32)?;
            }
            None => {}
        }
        if self.objective.is_some() && early_win {
            return Err("mechanics.objective conflicts with rules.win_score_thousands".into());
        }
        match self.objective {
            Some(Collect(n)) => {
                require(adventure, "objective.collect", genre)?;
                range("objective.collect", n, 1, 99)?;
            }
            Some(DefeatBoss) => require(action, "objective.defeat_boss", genre)?,
            Some(RoundWins(n)) => {
                require(genre == "fighting", "objective.round_wins", genre)?;
                range("objective.round_wins", n, 1, 3)?;
            }
            None => {}
        }
        if let Some(a) = self.animation {
            require(action, "animation", genre)?;
            for ticks in [a.player_ticks, a.enemy_ticks] {
                if !matches!(ticks, 2 | 4 | 8 | 16 | 32) {
                    return Err(format!("mechanics.animation ticks must be 2, 4, 8, 16 or 32, got {ticks}"));
                }
            }
        }
        if !self.boss_phases.is_empty() {
            require(action, "boss_phases", genre)?;
            if self.boss_phases.len() > 3 {
                return Err("mechanics.boss_phases supports at most three phases".into());
            }
            if matches!(self.objective, Some(Collect(_))) {
                return Err("mechanics.objective.collect cannot be combined with boss phases".into());
            }
            let mut ceiling = if genre == "shmup" { 8 } else { 6 };
            for (i, phase) in self.boss_phases.iter().enumerate() {
                if phase.hp == 0 || phase.hp > ceiling {
                    return Err(format!("mechanics.boss_phases[{i}].hp must be positive and descending (maximum {ceiling})"));
                }
                range(&format!("boss_phases[{i}].attack_ticks"), phase.attack_ticks, 12, 120)?;
                ceiling = phase.hp - 1;
            }
        }
        Ok(())
    }

    /// Only ordinary E spawns inherit the selected behavior. Keep explicit F/J/G/M tags.
    pub(crate) fn spawn(&self, row: u8) -> u8 {
        if row & 0xe0 != 0 {
            return row;
        }
        use EnemyBehavior::*;
        row | match self.enemy_behavior {
            Some(Flyer | Wisp | Diver) => 0x80,
            Some(Jumper | Guard | Cruiser) => 0x40,
            None => 0,
        }
    }

    pub(crate) fn level_issues(&self, levels: &[Level]) -> Vec<LevelIssue> {
        let mut issues = Vec::new();
        let boss_goal = self.objective == Some(Objective::DefeatBoss);
        let mut any_boss = false;
        for (i, lv) in levels.iter().enumerate() {
            let mut report = |message: String| issues.push(LevelIssue {
                level: i, kind: "mechanics", col: lv.start.0 as usize, row: lv.start.1 as usize, message,
            });
            let bosses = lv.ents.iter().filter(|(_, r)| r & 0xe0 == 0x20).count();
            any_boss |= bosses != 0;
            if let Some(Objective::Collect(need)) = self.objective {
                // Both adventure engines encode ordinary pickups as metatile 6.
                let found = lv.grid.iter().flatten().filter(|&&mt| mt == crate::art::MT_ITEM).count();
                if found < need as usize {
                    report(format!("mechanics.objective.collect needs {need} pickups, found {found}"));
                }
                if !lv.grid.iter().any(|column| column.contains(&crate::art::MT_EXIT)) {
                    report("mechanics.objective.collect needs an X exit on every stage".into());
                }
                if bosses != 0 {
                    report("a boss would bypass mechanics.objective.collect, remove G or change the objective".into());
                }
            }
            if boss_goal && i + 1 == levels.len() && bosses == 0 {
                report("mechanics.objective.defeat_boss needs G on the final stage".into());
            }
            if (boss_goal || !self.boss_phases.is_empty()) && bosses > 1 {
                report("boss mechanics support one G per stage".into());
            }
        }
        if !any_boss && !self.boss_phases.is_empty() {
            issues.push(LevelIssue {
                level: 0, kind: "mechanics", col: 0, row: 0,
                message: "mechanics.boss_phases needs a G spawn in the campaign".into(),
            });
        }
        issues
    }

    /// One byte per possible nonzero HP, addressed as BOSS_TICKS-1,Y.
    pub fn phase_table(&self) -> Vec<u8> {
        let mut table = Vec::new();
        for phase in self.boss_phases.iter().rev() {
            table.resize(phase.hp as usize, phase.attack_ticks);
        }
        table
    }

    pub fn extra_zp_bytes(&self) -> u8 {
        let ability_zp = match self.ability {
            Some(Ability::AirJump) => 1,
            Some(Ability::Vehicle) => 4,
            _ => 0,
        };
        ability_zp + u8::from(matches!(self.objective, Some(Objective::Collect(_))))
    }

    /// Segment totals include all linked engine code and tables, including mechanics.
    pub fn usage(&self, dbg: &str) -> serde_json::Value {
        let segments = crate::iteration::segment_sizes(dbg);
        serde_json::json!({
            "extra_zp_bytes": self.extra_zp_bytes(),
            "phase_table_bytes": self.phase_table().len(),
            "linked_segment_bytes": segments,
        })
    }

    pub(crate) fn emit(&self, out: &mut String) {
        use Interaction::*;
        match self.ability {
            Some(Ability::AirJump) => out.push_str("AIR_JUMP = 1\n"),
            Some(Ability::WideSlash) => out.push_str("WIDE_SLASH = 1\n"),
            Some(Ability::StartShield) => out.push_str("START_SHIELD = 1\n"),
            Some(Ability::Vehicle) => out.push_str("VEHICLE = 1\n"),
            None => {}
        }
        if self.solid_chasers == Some(true) {
            out.push_str("SOLID_CHASERS = 1\n");
        }
        if self.drop_through == Some(true) {
            out.push_str("DROP_THROUGH = 1\n");
        }
        match self.interaction {
            Some(HealOnPickup) => out.push_str("HEAL_PICKUP = 1\n"),
            Some(DropOnKill) => out.push_str("DROP_ON_KILL = 1\n"),
            Some(BoostFrames(n)) => { let _ = writeln!(out, "BOOST_FRAMES = {n}"); }
            Some(TrafficStop) => out.push_str("TRAFFIC_STOP = 1\n"),
            Some(TackleRadius(n)) => { let _ = writeln!(out, "TACKLE_RADIUS = {n}"); }
            Some(ContestRadius(n)) => { let _ = writeln!(out, "CONTEST_RADIUS = {n}"); }
            None => {}
        }
        match self.objective {
            Some(Objective::Collect(n)) => { let _ = writeln!(out, "COLLECT_GOAL = {n}"); }
            Some(Objective::DefeatBoss) => out.push_str("DEFEAT_BOSS = 1\n"),
            Some(Objective::RoundWins(n)) => { let _ = writeln!(out, "ROUND_WINS = {n}"); }
            None => {}
        }
        if let Some(a) = self.animation {
            let _ = writeln!(out, "PLAYER_TICKS = {}\nENEMY_TICKS = {}", a.player_ticks, a.enemy_ticks);
        }
        if let Some(first) = self.boss_phases.first() {
            let _ = writeln!(out, "BOSS_HP = {}\nBOSS_INITIAL_TICKS = {}", first.hp, first.attack_ticks);
        }
    }
}

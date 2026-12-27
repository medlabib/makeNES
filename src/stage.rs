//! Optional stage-level creative direction, compiled to existing native data.
use crate::{level::Level, mechanics::{EnemyBehavior, Mechanics}, palette::is_legal_color};
use serde::{Deserialize, Serialize};

/// Four background and four sprite subpalettes share one universal backdrop.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StagePalette {
    pub backdrop: u8,
    pub bg: [[u8; 3]; 4],
    pub sprites: [[u8; 3]; 4],
}

impl StagePalette {
    pub fn bytes(&self) -> [u8; 32] {
        let mut result = [self.backdrop; 32];
        for (i, colors) in self.bg.iter().chain(&self.sprites).enumerate() {
            result[i * 4 + 1..i * 4 + 4].copy_from_slice(colors);
        }
        result
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum StageSong {
    Main = 0,
    Alt = 1,
    Boss = 2,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StageOverride {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub palette: Option<StagePalette>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub song: Option<StageSong>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enemy_behavior: Option<EnemyBehavior>,
}

pub fn validate_count(stages: &[StageOverride], count: usize) -> Result<(), String> {
    if stages.len() > count {
        return Err(format!("stage_overrides has {} entries but only {count} stages", stages.len()));
    }
    Ok(())
}

pub(crate) fn validate(stages: &[StageOverride], genre: &str) -> Result<(), String> {
    validate_count(stages, 16)?;
    for (i, stage) in stages.iter().enumerate() {
        if let Some(palette) = &stage.palette {
            for (index, color) in palette.bytes().into_iter().enumerate() {
                if !is_legal_color(color) {
                    return Err(format!("stage_overrides[{i}].palette: illegal NES color ${color:02X} at palette RAM index {index}"));
                }
            }
        }
        if let Some(behavior) = stage.enemy_behavior {
            Mechanics { enemy_behavior: Some(behavior), ..Default::default() }
                .validate(genre, false)
                .map_err(|e| format!("stage_overrides[{i}]: {e}"))?;
        }
    }
    Ok(())
}

/// Apply only the per-stage override to ordinary E spawns; explicit tags remain
/// intact. The existing global mechanics pass still handles unmodified E spawns.
pub fn apply_enemy_overrides(stages: &[StageOverride], levels: &mut [Level]) -> Result<(), String> {
    validate_count(stages, levels.len())?;
    for (stage, level) in stages.iter().zip(levels) {
        if let Some(behavior) = stage.enemy_behavior {
            let mechanics = Mechanics { enemy_behavior: Some(behavior), ..Default::default() };
            for (_, row) in &mut level.ents {
                *row = mechanics.spawn(*row);
            }
        }
    }
    Ok(())
}

/// A table is emitted only if the author selects a song. Missing entries
/// retain the genre's existing stage selection; boss encounters still win.
pub fn song_table(stages: &[StageOverride], genre: &str, count: usize) -> Option<Vec<u8>> {
    if !stages.iter().any(|stage| stage.song.is_some()) {
        return None;
    }
    Some((0..count).map(|i| {
        if let Some(song) = stages.get(i).and_then(|stage| stage.song) {
            song as u8
        } else if matches!(genre, "football" | "basketball") {
            if i < 2 { 0 } else { 2 }
        } else {
            (i & 1) as u8
        }
    }).collect())
}

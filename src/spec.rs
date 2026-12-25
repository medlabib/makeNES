//! GameSpec (planner output) and the rule-based, deterministic planner.
use crate::art;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Player {
    pub sprite: String,
    pub abilities: Vec<String>,
}

impl Default for Player {
    fn default() -> Self {
        Player { sprite: "cat".into(), abilities: vec!["run".into(), "jump".into(), "stomp".into(), "collect".into()] }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct GameSpec {
    pub title: String,
    pub genre: String,
    pub theme: String,
    pub player: Player,
    pub enemies: Vec<String>,
    pub collectibles: Vec<String>,
    pub levels: u8,
    pub screens: u8,
    pub mapper: String,
    pub mirroring: String,
    pub seed: u64,
    pub tile_budget: u16,
    pub sprite_budget: u8,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

impl Default for GameSpec {
    fn default() -> Self {
        GameSpec {
            title: "NES FORGE".into(),
            genre: "platformer".into(),
            theme: "grass".into(),
            player: Player::default(),
            enemies: vec!["slime".into()],
            collectibles: vec!["coin".into()],
            levels: 2,
            screens: 5,
            mapper: "nrom".into(),
            mirroring: "vertical".into(),
            seed: 1,
            tile_budget: 256,
            sprite_budget: 64,
            notes: vec![],
        }
    }
}

impl GameSpec {
    pub fn validate(&self) -> Result<(), String> {
        if self.genre != "platformer" {
            return Err(format!("genre '{}' is not implemented yet (phase 1 supports: platformer)", self.genre));
        }
        if self.mapper != "nrom" {
            return Err(format!("mapper '{}' is not implemented yet (phase 1 supports: nrom)", self.mapper));
        }
        if self.mirroring != "vertical" {
            return Err("horizontal scrolling requires vertical mirroring".into());
        }
        if !(1..=4).contains(&self.levels) {
            return Err("levels must be 1..=4 for NROM".into());
        }
        if !(2..=8).contains(&self.screens) {
            return Err("screens must be 2..=8".into());
        }
        let names = |l: &[art::Actor]| l.iter().map(|a| a.name).collect::<Vec<_>>().join(", ");
        art::find(art::PLAYERS, &self.player.sprite, |a| a.name)
            .ok_or(format!("unknown player sprite '{}' (have: {})", self.player.sprite, names(art::PLAYERS)))?;
        for e in &self.enemies {
            art::find(art::ENEMIES, e, |a| a.name).ok_or(format!("unknown enemy '{e}' (have: {})", names(art::ENEMIES)))?;
        }
        if self.enemies.len() > 1 {
            return Err("phase 1 supports one enemy type per game".into());
        }
        let item = self.collectibles.first().ok_or("need one collectible")?;
        art::find(art::ITEMS, item, |i| i.name).ok_or(format!("unknown collectible '{item}'"))?;
        art::find(art::THEMES, &self.theme, |t| t.name).ok_or(format!("unknown theme '{}'", self.theme))?;
        Ok(())
    }
}

pub fn fnv1a(s: &str) -> u64 {
    s.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

/// Keep only characters the font can draw.
pub fn sanitize_title(s: &str) -> String {
    let up: String = s
        .to_uppercase()
        .chars()
        .filter(|c| *c == ' ' || art::FONT.iter().any(|(f, _)| f == c))
        .collect();
    let t = up.split_whitespace().collect::<Vec<_>>().join(" ");
    t.chars().take(28).collect()
}

fn pick<'a, T>(words: &[String], list: &'a [T], kw: impl Fn(&T) -> &'static [&'static str]) -> Option<&'a T> {
    list.iter().find(|t| kw(t).iter().any(|k| words.iter().any(|w| w.trim_end_matches('s') == *k || w == k)))
}

fn number(w: &str) -> Option<u8> {
    match w {
        "one" | "single" | "a" => Some(1),
        "two" => Some(2),
        "three" => Some(3),
        "four" => Some(4),
        "five" | "six" | "seven" | "eight" | "nine" | "ten" => Some(9),
        _ => w.parse().ok(),
    }
}

/// Deterministic idea -> GameSpec.
pub fn plan(idea: &str, seed: Option<u64>) -> GameSpec {
    let lower = idea.to_lowercase();
    let words: Vec<String> =
        lower.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect();
    let mut s = GameSpec { seed: seed.unwrap_or_else(|| fnv1a(idea) & 0xFFFF_FFFF), ..Default::default() };

    for (kw, g) in [("shmup", "shmup"), ("shooter", "shmup"), ("shoot", "shmup"), ("top", "top-down"), ("rpg", "top-down"), ("zelda", "top-down")] {
        if words.iter().any(|w| w == kw) {
            s.notes.push(format!("idea suggests '{g}', which arrives in phase 3; generated a platformer instead"));
            break;
        }
    }
    if let Some(p) = pick(&words, art::PLAYERS, |a| a.keywords) {
        s.player.sprite = p.name.into();
    }
    if let Some(i) = pick(&words, art::ITEMS, |i| i.keywords) {
        s.collectibles = vec![i.name.into()];
    }
    if let Some(e) = pick(&words, art::ENEMIES, |a| a.keywords) {
        s.enemies = vec![e.name.into()];
    }
    if lower.contains("no enemies") || lower.contains("peaceful") {
        s.enemies.clear();
    }
    if let Some(t) = pick(&words, art::THEMES, |t| t.keywords) {
        s.theme = t.name.into();
    }
    for (i, w) in words.iter().enumerate() {
        if ["level", "levels", "stage", "stages", "world", "worlds"].contains(&w.as_str()) && i > 0 {
            if let Some(n) = number(&words[i - 1]) {
                if n > 4 {
                    s.notes.push("NROM holds at most 4 levels; clamped (more levels need mapper 30, phase 2)".into());
                }
                s.levels = n.clamp(1, 4);
            }
        }
    }
    if words.iter().any(|w| ["long", "epic", "huge", "big"].contains(&w.as_str())) {
        s.screens = 8;
    } else if words.iter().any(|w| ["short", "tiny", "quick", "small", "simple"].contains(&w.as_str())) {
        s.screens = 3;
    }
    // Title: quoted text wins, else derived from the cast.
    let quoted = idea.split('"').nth(1).filter(|q| !q.trim().is_empty());
    let title = match quoted {
        Some(q) => q.to_string(),
        None => format!("{} {} QUEST", s.player.sprite, s.collectibles[0]),
    };
    s.title = sanitize_title(&title);
    if s.title.is_empty() {
        s.title = "NES FORGE".into();
    }
    s
}

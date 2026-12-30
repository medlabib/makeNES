//! GameSpec (planner output) and the rule-based, deterministic planner.
use crate::art;
use serde::{Deserialize, Serialize};

pub use crate::engine::NATIVE_GENRES;

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Player {
    pub sprite: String,
    pub abilities: Vec<String>,
}

impl Default for Player {
    fn default() -> Self {
        Player {
            sprite: "cat".into(),
            abilities: vec!["run".into(), "jump".into(), "stomp".into(), "collect".into()],
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, deny_unknown_fields)]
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
    pub level_themes: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub stage_overrides: Vec<crate::stage::StageOverride>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mt_palettes: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub music: Option<crate::music::MusicSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub npc_text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story_line: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ending_text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room_cols: Option<u8>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dialogues: Vec<crate::story::DialogueEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cutscenes: Vec<crate::story::CutsceneBeat>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub endings: Vec<crate::story::EndingVariant>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<crate::rules::GameRules>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mechanics: Option<crate::mechanics::Mechanics>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

impl Default for GameSpec {
    fn default() -> Self {
        GameSpec {
            title: "MAKENES".into(),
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
            level_themes: vec![],
            stage_overrides: vec![],
            mt_palettes: None,
            music: None,
            npc_text: None,
            story_line: None,
            ending_text: None,
            room_cols: None,
            dialogues: vec![],
            cutscenes: vec![],
            endings: vec![],
            rules: None,
            mechanics: None,
            notes: vec![],
        }
    }
}

fn validate_font_text(text: &str, field: &str) -> Result<(), String> {
    if text.is_empty() || text.chars().count() > 28 {
        return Err(format!("{field} must be 1..=28 characters"));
    }
    if !text.chars().all(|c| c == ' ' || art::FONT.iter().any(|(f, _)| *f == c)) {
        return Err(format!("{field} contains unsupported characters"));
    }
    Ok(())
}

impl GameSpec {
    pub fn validate(&self) -> Result<(), String> {
        validate_font_text(&self.title, "title")?;
        let engine = crate::engine::get(&self.genre)
            .map_err(|_| format!("unknown genre '{}' (supported: {})", self.genre, NATIVE_GENRES.join(", ")))?;
        if !["nrom", "uxrom", "unrom512", "mmc3"].contains(&self.mapper.as_str()) {
            return Err(format!("unknown mapper '{}' (supported: nrom, uxrom, unrom512, mmc3)", self.mapper));
        }
        if let Some(required) = engine.required_mapper.filter(|required| self.mapper != *required) {
            return Err(format!("{} requires mapper '{required}' for its native engine", self.genre));
        }
        if ["top-down", "racing", "fighting"].contains(&crate::engine::map_genre(&self.genre)) {
            if !["horizontal", "vertical"].contains(&self.mirroring.as_str()) {
                return Err("mirroring must be 'horizontal' or 'vertical'".into());
            }
        } else if self.mirroring != "vertical" {
            return Err("horizontal scrolling requires vertical mirroring".into());
        }
        if !(1..=16).contains(&self.levels) {
            return Err("levels must be 1..=16".into());
        }
        if self.mapper == "nrom" && self.levels > 4 {
            return Err("NROM holds at most 4 levels; use mapper 'unrom512' or 'uxrom'".into());
        }
        if !(2..=8).contains(&self.screens) {
            return Err("screens must be 2..=8".into());
        }
        if !(1..=256).contains(&self.tile_budget) {
            return Err("tile_budget must be 1..=256".into());
        }
        if !(1..=64).contains(&self.sprite_budget) {
            return Err("sprite_budget must be 1..=64".into());
        }
        let names = |l: &[art::Actor]| l.iter().map(|a| a.name).collect::<Vec<_>>().join(", ");
        art::find(art::PLAYERS, &self.player.sprite, |a| a.name)
            .ok_or_else(|| format!("unknown player sprite '{}' (have: {})", self.player.sprite, names(art::PLAYERS)))?;
        if self.enemies.len() > 3 {
            return Err("at most 3 enemy types per game are supported".into());
        }
        for e in &self.enemies {
            art::find(art::ENEMIES, e, |a| a.name)
                .ok_or_else(|| format!("unknown enemy '{e}' (have: {})", names(art::ENEMIES)))?;
        }
        let item = self.collectibles.first().ok_or("need one collectible")?;
        art::find(art::ITEMS, item, |i| i.name)
            .ok_or_else(|| format!("unknown collectible '{item}'"))?;
        art::find(art::THEMES, &self.theme, |t| t.name)
            .ok_or_else(|| format!("unknown theme '{}'", self.theme))?;
        for lt in &self.level_themes {
            art::find(art::THEMES, lt, |t| t.name)
                .ok_or_else(|| format!("unknown level theme '{lt}'"))?;
        }
        if let Some(ref mp) = self.mt_palettes {
            if !(10..=art::MT_COUNT).contains(&mp.len()) {
                return Err(format!("mt_palettes length must be 10..={}", art::MT_COUNT));
            }
            if mp.iter().any(|&p| p > 3) {
                return Err("mt_palettes entries must be 0..=3".into());
            }
        }
        if let Some(ref m) = self.music {
            crate::music::compile_music(m, &self.genre)?;
        }
        if let Some(ref t) = self.npc_text {
            validate_font_text(t, "npc_text")?;
        }
        if let Some(ref t) = self.story_line {
            validate_font_text(t, "story_line")?;
        }
        if let Some(ref t) = self.ending_text {
            validate_font_text(t, "ending_text")?;
        }
        if let Some(rc) = self.room_cols {
            if !(1..=4).contains(&rc) {
                return Err("room_cols must be 1..=4".into());
            }
        }
        if self.genre == "tactics" && self.room_cols.is_some_and(|cols| cols != 1) {
            return Err("tactics uses exactly one room per stage; room_cols must be 1".into());
        }
        crate::stage::validate(self)?;
        crate::story::validate_story_spec(self)?;
        crate::rules::validate_rules(self)?;
        if let Some(m) = &self.mechanics {
            let early_win = self.rules.as_ref().and_then(|r| r.win_score_thousands).is_some();
            m.validate(&self.genre, early_win)?;
        }
        Ok(())
    }

    /// Return the effective mirroring flag byte (0 = horizontal, 1 = vertical).
    pub fn mirroring_bit(&self) -> u8 {
        if self.mirroring == "vertical" { 1 } else { 0 }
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
    list.iter()
        .find(|t| kw(t).iter().any(|k| words.iter().any(|w| w.trim_end_matches('s') == *k || w == k)))
}

fn parse_number(w: &str) -> Option<u8> {
    match w {
        "one" | "single" | "a" => Some(1),
        "two" => Some(2),
        "three" => Some(3),
        "four" => Some(4),
        "five" => Some(5),
        "six" => Some(6),
        "seven" => Some(7),
        "eight" => Some(8),
        "nine" => Some(9),
        "ten" => Some(10),
        _ => w.parse().ok(),
    }
}

/// Deterministic idea -> GameSpec across all 8 genres and 4 mappers.
pub fn plan(idea: &str, seed: Option<u64>) -> GameSpec {
    plan_inner(idea, seed, None)
}

/// Use the selected native engine's defaults instead of keyword genre inference.
pub fn plan_for_genre(idea: &str, seed: Option<u64>, genre: &str) -> Result<GameSpec, String> {
    if !NATIVE_GENRES.contains(&genre) {
        return Err(format!("unknown genre '{genre}' (supported: {})", NATIVE_GENRES.join(", ")));
    }
    Ok(plan_inner(idea, seed, Some(genre)))
}

fn plan_inner(idea: &str, seed: Option<u64>, genre: Option<&str>) -> GameSpec {
    let lower = idea.to_lowercase();
    let words: Vec<String> =
        lower.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect();
    let mut s = GameSpec {
        seed: seed.unwrap_or_else(|| fnv1a(idea) & 0xFFFF_FFFF),
        ..Default::default()
    };

    let select = |native: &str, inferred: bool| genre.map_or(inferred, |g| g == native);
    if select("jrpg", words.iter().any(|w| w == "jrpg") || lower.contains("turn-based rpg")) {
        s.genre = "jrpg".into();
        s.theme = "cave".into();
        s.player.sprite = "knight".into();
        s.player.abilities = vec!["move4".into(), "attack_turn".into(), "guard".into(), "tonic".into()];
        s.enemies = vec!["ghost".into()];
        s.collectibles = vec!["gem".into()];
        s.mirroring = "horizontal".into();
        s.screens = 2;
    } else if select("tactics", words.iter().any(|w| w == "tactics") || lower.contains("grid strategy")) {
        s.genre = "tactics".into();
        s.theme = "citadel".into();
        s.player.sprite = "knight".into();
        s.player.abilities = vec!["tile_move".into(), "adjacent_strike".into(), "guard".into()];
        s.enemies = vec!["ghost".into()];
        s.collectibles = vec!["gem".into()];
        s.mirroring = "horizontal".into();
        s.screens = 2;
    } else if select("run-and-gun", lower.contains("run-and-gun") || lower.contains("run and gun")) {
        s.genre = "run-and-gun".into();
        s.theme = "citadel".into();
        s.player.sprite = "robot".into();
        s.player.abilities = vec!["move4".into(), "shoot".into(), "weapon_switch".into(), "simultaneous_2p".into()];
        s.enemies = vec!["beetle".into()];
        s.collectibles = vec!["gem".into()];
        s.mirroring = "horizontal".into();
        s.screens = 2;
    } else if select("brawler", lower.contains("scrolling brawler") || lower.contains("beat-em-up") || lower.contains("beat em up")) {
        s.genre = "brawler".into();
        s.theme = "citadel".into();
        s.player.sprite = "fighter".into();
        s.player.abilities = vec!["walk".into(), "jump".into(), "melee_combo".into(), "guard".into()];
        s.enemies = vec!["beetle".into()];
        s.collectibles = vec!["coin".into()];
        s.screens = 3;
    } else if select("football", words.iter().any(|w| ["football", "gridiron", "tecmo", "touchdown", "quarterback", "nfl"].contains(&w.as_str()))) {
        s.genre = "football".into();
        s.mapper = "mmc3".into();
        s.theme = "grass".into();
        s.player.sprite = "footballer".into();
        s.player.abilities = vec!["run".into(), "pass".into(), "playcall".into(), "2p".into(), "dmc".into()];
        s.enemies = vec!["beetle".into()];
        s.collectibles = vec!["coin".into()];
        s.screens = 2;
        s.notes.push("selected MMC3 (mapper 4) for DMC whistle/crowd SFX and SRAM season saves".into());
    } else if select("basketball", words.iter().any(|w| ["basketball", "hoops", "hoop", "dunk", "court", "nba", "dribble"].contains(&w.as_str()))) {
        s.genre = "basketball".into();
        s.mapper = "mmc3".into();
        s.theme = "citadel".into();
        s.player.sprite = "hooper".into();
        s.player.abilities = vec!["dribble".into(), "pass".into(), "shoot".into(), "dunk".into(), "2p".into(), "dmc".into()];
        s.enemies = vec!["ghost".into()];
        s.collectibles = vec!["gem".into()];
        s.screens = 2;
        s.notes.push("selected MMC3 (mapper 4) for dunk CHR swaps, DMC SFX, and SRAM tournament saves".into());
    } else if select("pseudo3d", words.iter().any(|w| ["pseudo3d", "outrun", "highway", "horizon", "radracer"].contains(&w.as_str()))
        || lower.contains("pseudo-3d")
        || lower.contains("rad racer")
        || lower.contains("3d racing")) {
        s.genre = "pseudo3d".into();
        s.mapper = "mmc3".into();
        s.theme = "grass".into();
        s.player.sprite = "car".into();
        s.player.abilities = vec!["steer".into(), "accelerate".into(), "irq_road".into(), "dmc".into()];
        s.enemies = vec!["beetle".into()];
        s.collectibles = vec!["coin".into()];
        s.screens = 2;
        s.notes.push("selected MMC3 (mapper 4) for pseudo-3D scanline IRQs and 3 scaled car tiers".into());
    } else if select("fighting", words.iter().any(|w| ["fighting", "versus", "kombat", "karate", "brawler", "duel", "tournament", "1v1"].contains(&w.as_str()))) {
        s.genre = "fighting".into();
        s.theme = "castle".into();
        s.player.sprite = "fighter".into();
        s.player.abilities = vec!["punch".into(), "kick".into(), "block".into(), "special".into(), "2p".into()];
        s.enemies = vec!["ghost".into()];
        s.collectibles = vec!["gem".into()];
        s.screens = 2;
    } else if select("racing", words.iter().any(|w| ["racing", "race", "racer", "kart", "rally", "circuit", "drift", "grandprix"].contains(&w.as_str()))) {
        s.genre = "racing".into();
        s.theme = "grass".into();
        s.player.sprite = "car".into();
        s.player.abilities = vec!["steer16".into(), "accelerate".into(), "boost".into(), "2p".into()];
        s.enemies = vec!["beetle".into()];
        s.collectibles = vec!["coin".into()];
        s.screens = 2;
    } else if select("shmup", words.iter().any(|w| ["shmup", "shooter", "shoot", "bullet", "starfighter", "galaga", "spaceship"].contains(&w.as_str()))) {
        s.genre = "shmup".into();
        s.theme = "space".into();
        s.player.sprite = "ship".into();
        s.player.abilities = vec!["move8".into(), "shoot".into()];
        s.enemies = vec!["ufo".into()];
        s.collectibles = vec!["gem".into()];
        s.screens = 4;
    } else if select("top-down", words.iter().any(|w| ["topdown", "rpg", "zelda", "dungeon", "adventure"].contains(&w.as_str()))
        || lower.contains("top-down")
        || lower.contains("top down")) {
        s.genre = "top-down".into();
        s.theme = "cave".into();
        s.player.sprite = "knight".into();
        s.player.abilities = vec!["move4".into(), "talk".into(), "unlock".into(), "attack".into(), "collect".into()];
        s.enemies = vec!["ghost".into()];
        s.collectibles = vec!["gem".into()];
        s.mirroring = "horizontal".into();
        s.screens = 2;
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
            if let Some(n) = parse_number(&words[i - 1]) {
                s.levels = n.clamp(1, 16);
                if n > 16 {
                    s.notes.push("max 16 levels supported; clamped".into());
                }
            }
        }
    }
    if words.iter().any(|w| ["mmc3", "mapper4", "txrom"].contains(&w.as_str())) || lower.contains("mapper 4") {
        s.mapper = "mmc3".into();
        s.notes.push("selected MMC3 (mapper 4) with scanline IRQs, CHR banking, and battery PRG-RAM".into());
    } else if s.genre != "pseudo3d"
        && (words.iter().any(|w| ["uxrom", "mapper2"].contains(&w.as_str()))
            || words.windows(2).any(|pair| pair[0] == "mapper" && pair[1] == "2"))
    {
        s.mapper = "uxrom".into();
        s.player.abilities.retain(|ability| ability != "dmc");
        s.notes.retain(|note| !note.starts_with("selected MMC3"));
        s.notes.push("selected UxROM (mapper 2) with 128 KiB PRG and 8 KiB CHR-RAM".into());
    } else if s.genre != "pseudo3d"
        && ((s.levels > 4 && s.mapper == "nrom")
            || words.iter().any(|w| ["unrom", "unrom512", "mapper30"].contains(&w.as_str()))
            || lower.contains("mapper 30"))
    {
        s.mapper = "unrom512".into();
        s.notes.push("selected UNROM 512 (mapper 30) with CHR-RAM".into());
    }
    if words.iter().any(|w| ["long", "epic", "huge", "big"].contains(&w.as_str())) {
        s.screens = 8;
    } else if words.iter().any(|w| ["short", "tiny", "quick", "small", "simple"].contains(&w.as_str())) {
        s.screens = if crate::engine::map_genre(&s.genre) == "top-down" { 2 } else { 3 };
    }

    let quoted = idea.split('"').nth(1).filter(|q| !q.trim().is_empty());
    let title = match quoted {
        Some(q) => q.to_string(),
        None => format!("{} {} QUEST", s.player.sprite, s.collectibles[0]),
    };
    s.title = sanitize_title(&title);
    if s.title.is_empty() {
        s.title = "MAKENES".into();
    }
    s
}


//! Levels: ASCII & JSON parsers, multi-level splitter, genre generators, and ROM encoding.
use crate::art::*;
use crate::mechanics::{Ability, Mechanics};
use crate::rules::{GameRules, platformer_physics};
use serde::{Deserialize, Serialize};

use std::collections::{BTreeSet, VecDeque};

pub const ROWS: usize = 15;
pub const MAX_COLS: usize = 128;
// The top-down engine keeps nine bytes of state per enemy across room changes.
pub(crate) const TD_MAX_ENTITIES: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LevelIssue {
    pub level: usize,
    pub kind: &'static str,
    pub col: usize,
    pub row: usize,
    pub message: String,
}

impl LevelIssue {
    pub fn format_issue(&self) -> String {
        format!("L{} [{}] ({},{}): {}", self.level + 1, self.kind, self.col, self.row, self.message)
    }
}

#[derive(Clone, Debug)]
pub struct Level {
    pub grid: Vec<[u8; ROWS]>, // grid[col][row] = metatile id
    pub ents: Vec<(u8, u8)>,   // enemy spawn (col, row | 0x80 for flyer), sorted by col
    pub start: (u8, u8),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct EntityJson {
    pub col: u8,
    pub row: u8,
    #[serde(default)]
    pub kind: u8,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct LevelJson {
    pub width: usize,
    pub height: usize,
    pub grid: Vec<Vec<u8>>, // row-major: height rows of width metatile ids
    #[serde(default)]
    pub entities: Vec<EntityJson>,
    pub start: EntityJson,
}

pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1)
    }
    pub fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }
}

impl Level {
    pub fn cols(&self) -> usize {
        self.grid.len()
    }

    /// Column-major, 8 bytes per column, low nibble = even row. Padded to 1024 bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = vec![0u8; 1024];
        for (c, col) in self.grid.iter().enumerate() {
            for b in 0..8 {
                let lo = col[2 * b];
                let hi = if 2 * b + 1 < ROWS { col[2 * b + 1] } else { 0 };
                out[c * 8 + b] = lo | (hi << 4);
            }
        }
        out
    }

    /// Parse one or more levels from ASCII text (separated by `---`) or JSON (`LevelJson` or array).
    pub fn parse_many(text: &str, genre: &str) -> Result<Vec<Level>, String> {
        let trimmed = text.trim_start();
        if trimmed.starts_with('{') {
            let lj: LevelJson = serde_json::from_str(trimmed).map_err(|e| format!("invalid level JSON: {e}"))?;
            let lv = Self::from_json(&lj)?;
            lv.validate_for_genre(genre)?;
            return Ok(vec![lv]);
        }
        if trimmed.starts_with('[') {
            let list: Vec<LevelJson> = serde_json::from_str(trimmed).map_err(|e| format!("invalid level JSON array: {e}"))?;
            if list.is_empty() {
                return Err("level JSON array is empty".into());
            }
            return list.iter().enumerate().map(|(i, lj)| {
                let lv = Self::from_json(lj).map_err(|e| format!("L{}: {e}", i + 1))?;
                lv.validate_for_genre(genre).map_err(|e| format!("L{}: {e}", i + 1))?;
                Ok(lv)
            }).collect();
        }
        let mut levels = Vec::new();
        let mut chunk = String::new();
        for line in text.lines() {
            if line.trim() == "---" {
                if !chunk.trim().is_empty() {
                    levels.push(Self::parse_for_genre(&chunk, genre)?);
                    chunk.clear();
                }
            } else {
                chunk.push_str(line);
                chunk.push('\n');
            }
        }
        if !chunk.trim().is_empty() {
            levels.push(Self::parse_for_genre(&chunk, genre)?);
        }
        if levels.is_empty() {
            return Err("no levels found in input".into());
        }
        Ok(levels)
    }

    pub fn from_json(lj: &LevelJson) -> Result<Level, String> {
        if lj.height == 0 || lj.height > ROWS || lj.grid.len() != lj.height {
            return Err(format!("JSON level height must be 1..={ROWS} matching grid rows"));
        }
        if lj.width < 16 || lj.width > MAX_COLS {
            return Err(format!("JSON level width must be 16..={MAX_COLS}, got {}", lj.width));
        }
        let off = ROWS - lj.height;
        let mut grid = vec![[0u8; ROWS]; lj.width];
        for (r, row) in lj.grid.iter().enumerate() {
            if row.len() != lj.width {
                return Err(format!("JSON row {r} has length {}, expected {}", row.len(), lj.width));
            }
            for (c, &mt) in row.iter().enumerate() {
                if mt >= MT_COUNT as u8 {
                    return Err(format!("invalid metatile id {mt} at row {r}, col {c} (max {})", MT_COUNT - 1));
                }
                grid[c][r + off] = mt;
            }
        }
        if lj.start.col as usize >= lj.width || lj.start.row as usize >= ROWS {
            return Err("JSON start position out of bounds".into());
        }
        if lj.start.kind != 0 {
            return Err(format!("invalid JSON start kind {} (expected 0)", lj.start.kind));
        }
        let mut ents = Vec::with_capacity(lj.entities.len());
        for e in &lj.entities {
            if e.col as usize >= lj.width {
                return Err(format!("JSON entity column {} out of bounds (width {})", e.col, lj.width));
            }
            if e.row as usize >= ROWS {
                return Err("JSON entity row out of bounds".into());
            }
            let flag = match e.kind {
                0 => 0x00,
                1 => 0x80,
                2 => 0x40,
                3 => 0x20,
                4 => 0x60,
                _ => return Err(format!("invalid JSON entity kind {} (expected 0..=4)", e.kind)),
            };
            ents.push((e.col, e.row | flag));
        }
        if ents.len() > 64 {
            return Err(format!("level has {} enemies, max 64", ents.len()));
        }
        ents.sort();
        Ok(Level { grid, ents, start: (lj.start.col, lj.start.row) })
    }

    /// Geometry and required markers shared by both authoring formats.
    pub fn validate_for_genre(&self, genre: &str) -> Result<(), String> {
        if genre == "brawler" {
            if self.ents.len() > 6 {
                return Err("brawler supports at most six total entities per stage".into());
            }
            if self.grid.iter().any(|col| !matches!(col[ROWS - 1], MT_GRASS | MT_DIRT | MT_BRICK)) {
                return Err("brawler stages require a continuous solid bottom floor so foes cannot fall out".into());
            }
        }
        if genre == "tactics" && self.cols() != 16 {
            return Err("tactics stages must be exactly 16 columns (one tactical grid)".into());
        }
        let exit = match crate::engine::map_genre(genre) {
            "platformer" => Some(MT_EXIT),
            "top-down" => {
                if !self.cols().is_multiple_of(16) {
                    return Err("top-down level width must be a multiple of 16 columns (whole rooms)".into());
                }
                Some(TD_EXIT)
            }
            "racing" | "pseudo3d" => Some(RC_FINISH),
            "shmup" | "football" | "basketball" => {
                if self.cols() < 32 {
                    return Err(format!("{genre} levels must be at least 32 columns wide"));
                }
                None
            }
            "fighting" => None,
            _ => return Err(format!("unknown genre '{genre}'")),
        };
        if exit.is_some_and(|tile| !self.grid.iter().any(|col| col.contains(&tile))) {
            return Err("level needs an exit 'X' (or racing finish 'F')".into());
        }
        Ok(())
    }

    /// Platformer ASCII legend parser (backward compatible).
    pub fn parse(text: &str) -> Result<Level, String> {
        Self::parse_for_genre(text, "platformer")
    }

    /// Legend:
    /// - shared: `E` basic enemy, `J` heavy/jumper/armored, `G` stage boss, `P` start, `X` exit.
    /// - platformer: `#` ground, `B` brick, `=` platform, `^` spikes, `o` item, `F` flyer, `M` moving platform, `?` qblock, `U` used block, `C` checkpoint, `c` cloud, `b` bush.
    /// - top-down: `#` wall, `~` water, `D` locked door, `T` tree, `N` NPC, `o` item, `K` key, `C` chest, `F` chaser wisp, `b` decor.
    /// - shmup: `*` star1, `+` star2, `n` nebula, `A` asteroid, `F` dive-bomber.
    /// - racing / pseudo3d: `#` grass, `W` wall, `>` boost, `O` oil, `F`/`X` finish, `C` curb.
    /// - fighting: `#` floor, `B` pillar/brick, `=` beam/platform.
    /// - football: `.` turf, `|` yard line, `-` hash, `Z`/`X` endzone, `W`/`#` wall, `G` goalpost, `M` midfield.
    /// - basketball: `.` hardwood, `#` crowd, `W` wall, `K` key, `|` line, `H`/`X` hoop.
    pub fn parse_for_genre(text: &str, genre: &str) -> Result<Level, String> {
        let native_genre = genre;
        let genre = if genre == "pseudo3d" { "racing" } else { crate::engine::map_genre(genre) };
        if !["platformer", "top-down", "shmup", "racing", "fighting", "football", "basketball"].contains(&genre) {
            return Err(format!("unknown genre '{genre}' (expected platformer, top-down, shmup, racing, fighting, pseudo3d, football, or basketball)"));
        }
        let lines: Vec<&str> = text
            .lines()
            .map(|l| l.trim_end())
            .filter(|l| !l.is_empty() && !l.starts_with(';'))
            .collect();
        if lines.len() > ROWS {
            return Err(format!("level has {} rows, max {ROWS}", lines.len()));
        }
        let min_cols = if ["shmup", "football", "basketball"].contains(&genre) { 32 } else { 16 };
        let cols = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0).max(min_cols);
        if cols > MAX_COLS {
            return Err(format!("level is {cols} columns wide, max {MAX_COLS} (8 screens)"));
        }
        let empty = match crate::engine::map_genre(genre) {
            "football" => FB_TURF,
            "basketball" => BB_WOOD,
            _ => MT_EMPTY,
        };
        let off = ROWS - lines.len();
        let mut lv = Level { grid: vec![[empty; ROWS]; cols], ents: vec![], start: (255, 0) };
        let mut exit = false;
        let mut ground = vec![[false; ROWS]; cols];
        for (r, line) in lines.iter().enumerate() {
            let row = r + off;
            for (c, ch) in line.chars().enumerate() {
                let mt = match (genre, ch) {
                    (_, '.' | ' ') => empty,
                    (_, 'P') => {
                        if lv.start.0 != 255 {
                            return Err(format!("multiple player starts 'P' at row {row}, col {c}"));
                        }
                        lv.start = (c as u8, row as u8);
                        empty
                    }
                    (_, 'E') => {
                        lv.ents.push((c as u8, row as u8));
                        empty
                    }
                    ("racing", '#') => RC_GRASS,
                    ("racing", 'W') => RC_WALL,
                    ("racing", '>') => RC_BOOST,
                    ("racing", 'O') => RC_OIL,
                    ("racing", 'F' | 'X') => {
                        exit = true;
                        RC_FINISH
                    }
                    ("racing", 'C') => RC_CURB,
                    ("fighting", '#') => MT_GRASS,
                    ("fighting", 'B') => MT_BRICK,
                    ("fighting", '=') => MT_PLATFORM,
                    ("football", '|') => FB_YARD,
                    ("football", '-') => FB_HASH,
                    ("football", 'Z' | 'X') => {
                        exit = true;
                        FB_ENDZONE
                    }
                    ("football", 'W' | '#') => FB_WALL,
                    ("football", 'G') => FB_GOAL,
                    ("football", 'M') => FB_MID,
                    ("basketball", '#') => BB_CROWD,
                    ("basketball", 'W') => BB_WALL,
                    ("basketball", 'K') => BB_KEY,
                    ("basketball", '|') => BB_LINE,
                    ("basketball", 'H' | 'X') => {
                        exit = true;
                        BB_HOOP
                    }
                    (_, 'F') => {
                        lv.ents.push((c as u8, (row as u8) | 0x80));
                        empty
                    }
                    (_, 'J') => {
                        lv.ents.push((c as u8, (row as u8) | 0x40));
                        empty
                    }
                    (_, 'G') => {
                        lv.ents.push((c as u8, (row as u8) | 0x20));
                        empty
                    }
                    ("platformer", 'M') => {
                        lv.ents.push((c as u8, (row as u8) | 0x60));
                        empty
                    }
                    (_, 'X') => {
                        exit = true;
                        MT_EXIT
                    }
                    ("top-down", '#') => TD_WALL,
                    ("top-down", '~') => TD_WATER,
                    ("top-down", 'D') => TD_DOOR,
                    ("top-down", 'T') => TD_TREE,
                    ("top-down", 'N') => TD_NPC,
                    ("top-down", 'o') => TD_ITEM,
                    ("top-down", 'K') => TD_KEY,
                    ("top-down", 'b') => TD_DECOR,
                    ("top-down", 'C') => TD_CHEST,
                    ("shmup", '*') => SH_STAR1,
                    ("shmup", '+') => SH_STAR2,
                    ("shmup", 'n') => SH_NEBULA,
                    ("shmup", 'A') => SH_ASTEROID,
                    ("platformer", '#') => {
                        ground[c][row] = true;
                        MT_DIRT
                    }
                    ("platformer", 'B') => MT_BRICK,
                    ("platformer", '=') => MT_PLATFORM,
                    ("platformer", '^') => MT_SPIKES,
                    ("platformer", 'o') => MT_ITEM,
                    ("platformer", 'c') => MT_CLOUD,
                    ("platformer", 'b') => MT_BUSH,
                    ("platformer", '?') => MT_QBLOCK,
                    ("platformer", 'U') => MT_USED,
                    ("platformer", 'C') => MT_CHECKPOINT,
                    _ => return Err(format!("unknown level char '{ch}' at row {r}, col {c}")),
                };
                lv.grid[c][row] = mt;
            }
        }
        if genre == "platformer" {
            for (c, col_g) in ground.iter().enumerate() {
                for (r, &is_g) in col_g.iter().enumerate() {
                    if is_g && (r == 0 || !col_g[r - 1]) {
                        lv.grid[c][r] = MT_GRASS;
                    }
                }
            }
        }
        if ["shmup", "fighting", "football", "basketball"].contains(&genre) {
            if lv.start.0 == 255 {
                lv.start = match crate::engine::map_genre(genre) {
                    "fighting" => (4, 11),
                    "football" => (8, 7),
                    "basketball" => (6, 8),
                    _ => (2, 7),
                };
            }
        } else {
            if lv.start.0 == 255 {
                return Err("level needs a player start 'P'".into());
            }
            if !exit {
                return Err("level needs an exit 'X'".into());
            }
        }
        if lv.ents.len() > 64 {
            return Err(format!("level has {} enemies, max 64", lv.ents.len()));
        }
        lv.ents.sort();
        lv.validate_for_genre(native_genre)?;
        Ok(lv)
    }

    pub fn generate_for_genre(genre: &str, seed: u64, idx: usize, screens: usize, enemies: bool) -> Level {
        if genre == "tactics" {
            return Self::generate_tactics(seed, idx, enemies);
        }
        if genre == "brawler" {
            return Self::generate_brawler(seed, idx, screens, enemies);
        }
        if matches!(genre, "jrpg" | "run-and-gun") {
            return Self::generate_encounter_rooms(genre, seed, idx, screens, enemies);
        }
        match crate::engine::map_genre(genre) {
            "top-down" => Self::generate_topdown(seed, idx, screens, enemies),
            "shmup" => Self::generate_shmup(seed, idx, screens, enemies),
            "racing" | "pseudo3d" => Self::generate_racing(seed, idx),
            "fighting" => Self::generate_fighting(seed, idx),
            "football" => Self::generate_football(seed, idx),
            "basketball" => Self::generate_basketball(seed, idx),
            _ => Self::generate(seed, idx, screens, enemies),
        }
    }

    /// Progressive encounters in a room campaign; authored maps remain independent.
    pub fn generate_encounter_rooms(genre: &str, seed: u64, idx: usize, screens: usize, enemies: bool) -> Level {
        let mut lv = Self::generate_topdown(seed, idx, screens, false);
        let rooms = lv.cols() / 16;
        if enemies {
            let count = (2 + idx).min(TD_MAX_ENTITIES).min(rooms * 2);
            for n in 0..count {
                let room = n % rooms;
                let c = room * 16 + if n < rooms { 8 } else { 12 };
                let row = if n < rooms { 7 } else { 11 };
                lv.grid[c][row] = TD_FLOOR;
                let kind = if n + 1 == count && idx >= 2 { 0x40 } else if genre == "jrpg" { 0x80 } else { 0 };
                lv.ents.push((c as u8, row as u8 | kind));
            }
            lv.ents.sort();
        }
        lv
    }

    /// Scrolling fight corridor with deterministic hazards kept above a continuous floor.
    pub fn generate_brawler(seed: u64, idx: usize, screens: usize, enemies: bool) -> Level {
        let cols = screens.clamp(2, 8) * 16;
        let mut grid = vec![[MT_EMPTY; ROWS]; cols];
        for col in &mut grid {
            col[ROWS - 1] = MT_GRASS;
        }
        grid[cols - 3][ROWS - 2] = MT_EXIT;
        let count = (2 + idx).min(6);
        let mut ents = Vec::new();
        for i in 0..count {
            let col = 6 + i * (cols - 12) / count;
            grid[col][ROWS - 5] = MT_ITEM;
            if enemies {
                let kind = if (seed.wrapping_add(i as u64) & 1) == 0 { 0x40 } else { 0 };
                ents.push((col as u8, (ROWS - 2) as u8 | kind));
            }
        }
        Level { grid, ents, start: (2, (ROWS - 2) as u8) }
    }

    /// Fixed-size tactical arena; obstacles leave at least two open cardinal routes.
    pub fn generate_tactics(seed: u64, idx: usize, enemies: bool) -> Level {
        let mut grid = vec![[MT_EMPTY; ROWS]; 16];
        for (c, col) in grid.iter_mut().enumerate() {
            for (r, tile) in col.iter_mut().enumerate() {
                if c == 0 || c == 15 || !(4..14).contains(&r) {
                    *tile = TD_WALL;
                }
            }
        }
        let offset = ((seed.wrapping_add(idx as u64)) % 3) as usize;
        for c in [5, 8, 11] {
            grid[c][6 + offset] = TD_WALL;
            grid[c][10 + offset] = TD_WALL;
        }
        grid[3][11] = TD_ITEM;
        grid[13][8] = TD_EXIT;
        let ents = if enemies {
            vec![(7, 8), (10, 11 | 0x40)]
        } else { vec![] };
        Level { grid, ents, start: (2, 8) }
    }

    /// Generate a 32x15 2-screen horizontal football gridiron with endzones, yard lines, and goalposts.
    pub fn generate_football(_seed: u64, _idx: usize) -> Level {
        let mut g = vec![[FB_TURF; ROWS]; 32];
        for col in &mut g {
            col[0] = FB_WALL;
            col[1] = FB_WALL;
            col[2] = FB_WALL;
            col[ROWS - 1] = FB_WALL;
        }
        for (c, col) in g.iter_mut().enumerate() {
            for (r, cell) in col.iter_mut().enumerate().take(ROWS - 1).skip(3) {
                if c <= 2 || c >= 29 {
                    *cell = FB_ENDZONE;
                } else if c == 16 && (r == 7 || r == 8) {
                    *cell = FB_MID;
                } else if c % 4 == 0 {
                    *cell = FB_YARD;
                } else if r == 6 || r == 10 {
                    *cell = FB_HASH;
                }
            }
        }
        g[0][7] = FB_GOAL;
        g[31][7] = FB_GOAL;
        Level { grid: g, ents: vec![(14, 7)], start: (9, 7) }
    }

    /// Generate a 32x15 2-screen oblique basketball court with crowd stands, keys, and hoops.
    pub fn generate_basketball(_seed: u64, _idx: usize) -> Level {
        let mut g = vec![[BB_WOOD; ROWS]; 32];
        for col in &mut g {
            col[0] = BB_WALL;
            col[1] = BB_WALL;
            col[2] = BB_CROWD;
            col[3] = BB_CROWD;
            col[4] = BB_WALL;
            col[ROWS - 1] = BB_WALL;
        }
        for r in 5..ROWS - 1 {
            g[16][r] = BB_LINE;
            if (7..=11).contains(&r) {
                for col in &mut g[1..=5] {
                    col[r] = BB_KEY;
                }
                for col in &mut g[26..=30] {
                    col[r] = BB_KEY;
                }
            }
        }
        g[1][8] = BB_HOOP;
        g[30][8] = BB_HOOP;
        Level { grid: g, ents: vec![(20, 8)], start: (11, 8) }
    }

    /// Generate a 16x15 single-screen 1v1 fighting arena with decorative pillars and solid floor.
    pub fn generate_fighting(seed: u64, idx: usize) -> Level {
        let mut g = vec![[MT_EMPTY; ROWS]; 16];
        let mut rng = Rng::new(seed ^ ((idx as u64 + 1) << 20));
        // Solid stone/ground floor on rows 13..14
        for col in &mut g {
            col[13] = MT_GRASS;
            col[14] = MT_DIRT;
        }
        // Decorative arena side pillars (cols 1 and 14, rows 6..12)
        let pillar_mt = if rng.below(2) == 0 { MT_BRICK } else { MT_PLATFORM };
        for r in 6..13 {
            g[1][r] = pillar_mt;
            g[14][r] = pillar_mt;
        }
        // P1 starts at col 4, P2/CPU starts at col 11 on floor row 11 (16x32 fighter feet at row 13)
        Level { grid: g, ents: vec![(11, 11)], start: (4, 11) }
    }

    /// Generate a 16x15 top-down circuit track (HUD rows 0..1, border barriers, asphalt oval,
    /// grass infield, boost pads, oil slicks, finish line, and P1/P2 grid).
    pub fn generate_racing(seed: u64, idx: usize) -> Level {
        let mut g = vec![[RC_ROAD; ROWS]; 16];
        // Outer walls around the playfield (rows 0..1 reserved for Sprite 0 HUD, row 2 top barrier).
        for col in &mut g {
            col[0] = RC_WALL;
            col[1] = RC_WALL;
            col[2] = RC_WALL;
            col[ROWS - 1] = RC_WALL;
        }
        for r in 2..ROWS {
            g[0][r] = RC_WALL;
            g[15][r] = RC_WALL;
        }
        // Four deterministic infield shapes selected by (seed + idx) % 4, keeping waypoint lanes clear.
        let layout = (seed.wrapping_add(idx as u64)) % 4;
        for (c, col) in g.iter_mut().enumerate().take(12).skip(4) {
            for (r, cell) in col.iter_mut().enumerate().take(11).skip(6) {
                let is_cutout = (layout == 1 && (c == 7 || c == 8) && r <= 7)
                    || (layout == 2 && c >= 9 && r >= 9)
                    || (layout == 3 && ((c == 4 || c == 11) && (r == 6 || r == 10)));
                if !is_cutout {
                    *cell = RC_GRASS;
                }
            }
        }
        // Curbs at infield corners.
        for &(c, r) in &[(4, 6), (11, 6), (4, 10), (11, 10)] {
            if g[c][r] == RC_GRASS {
                g[c][r] = RC_CURB;
            }
        }
        // Finish line across bottom straight (col 7, rows 11..=13).
        g[7][11..=13].fill(RC_FINISH);
        // Boost pads & oil slicks varied deterministically by seed + stage index.
        let mut rng = Rng::new(seed ^ ((idx as u64 + 1) << 16));
        g[9 + (rng.below(2) as usize)][12] = RC_BOOST;
        g[6 + (rng.below(3) as usize)][4] = RC_BOOST;
        g[2][7 + (rng.below(2) as usize)] = RC_OIL;
        g[13][7 + (rng.below(2) as usize)] = RC_OIL;
        // Start P1 at (4, 12) facing East toward boost & finish; P2/CPU rival at (4, 11).
        Level { grid: g, ents: vec![(4, 11)], start: (4, 12) }
    }

    pub fn generate_topdown(seed: u64, idx: usize, screens: usize, enemies: bool) -> Level {
        // Generate `screens` discrete rooms (16 columns each, clamped to 2..=8).
        let rooms = screens.clamp(2, 8);
        let cols = rooms * 16;
        let mut g = vec![[TD_FLOOR; ROWS]; cols];
        let mut rng = Rng::new(seed ^ ((idx as u64 + 1) << 24));
        // Outer walls for all rooms.
        for col in g.iter_mut().take(cols) {
            col[0] = TD_WALL;
            col[1] = TD_WALL;
            col[ROWS - 1] = TD_WALL;
        }
        for r in 0..ROWS {
            g[0][r] = TD_WALL;
            g[cols - 1][r] = TD_WALL;
        }
        // Room boundary walls with doorway at row 7; room 0->1 has the locked door.
        for b in 0..rooms - 1 {
            let w0 = b * 16 + 15;
            let w1 = b * 16 + 16;
            for r in 0..ROWS {
                if r != 7 {
                    g[w0][r] = TD_WALL;
                    g[w1][r] = TD_WALL;
                }
            }
            if b == 0 {
                g[w0][7] = TD_DOOR;
            }
        }
        // Room 0: NPC directly above start (3, 7) leaving (3..=6, 7..=10) clear for movement tests.
        g[3][6] = TD_NPC;
        g[6][4] = TD_KEY;
        g[9][10] = TD_ITEM;
        g[11][4] = TD_TREE;
        // Scatter harmless decor in room 0.
        for _ in 0..4 {
            let dc = 2 + rng.below(12) as usize;
            let dr = 3 + rng.below(10) as usize;
            if g[dc][dr] == TD_FLOOR && (dc != 3 || dr != 7) {
                g[dc][dr] = TD_DECOR;
            }
        }
        // Populate subsequent rooms.
        for r in 1..rooms {
            let base = r * 16;
            // Rotate open rooms, pools and gardens. Every pattern leaves
            // the door corridor and the native enemy spawn positions clear.
            match (idx + r - 1) % 3 {
                0 => {
                    g[base + 6][5] = TD_ITEM;
                    g[base + 9][9] = TD_WATER;
                    g[base + 10][9] = TD_WATER;
                    g[base + 4][11] = TD_TREE;
                }
                1 => {
                    g[base + 12][4] = TD_ITEM;
                    for tile in &mut g[base + 10][3..=6] {
                        *tile = TD_WATER;
                    }
                    g[base + 4][9] = TD_TREE;
                }
                _ => {
                    g[base + 4][12] = TD_ITEM;
                    for column in &mut g[base + 5..=base + 6] {
                        for tile in &mut column[9..=11] {
                            *tile = TD_TREE;
                        }
                    }
                    g[base + 10][4] = TD_WATER;
                    g[base + 11][4] = TD_WATER;
                }
            }
        }
        g[cols - 3][7] = TD_EXIT;

        let mut ents = Vec::new();
        if enemies {
            ents.push((12, 10));
            for r in 1..rooms {
                if ents.len() < TD_MAX_ENTITIES - 2 {
                    ents.push(((r * 16 + 7) as u8, 7));
                }
            }
        }
        Level { grid: g, ents, start: (3, 7) }
    }

    pub fn generate_shmup(seed: u64, idx: usize, screens: usize, enemies: bool) -> Level {
        let cols = (screens * 16).clamp(32, MAX_COLS);
        let mut g = vec![[SH_EMPTY; ROWS]; cols];
        let mut rng = Rng::new(seed ^ ((idx as u64 + 1) << 40));
        for (ci, col) in g.iter_mut().enumerate() {
            for cell in col.iter_mut() {
                match rng.below(100) {
                    0..=7 => *cell = SH_STAR1,
                    8..=10 => *cell = SH_STAR2,
                    11 => *cell = SH_NEBULA,
                    12 if ci >= 8 => *cell = SH_ASTEROID,
                    _ => {}
                }
            }
        }
        let mut ents = Vec::new();
        if enemies {
            let mut c = 14usize;
            while c + 2 < cols {
                let row = 3 + rng.below(9) as u8;
                ents.push((c as u8, row));
                c += 5 + rng.below(4) as usize;
            }
        }
        Level { grid: g, ents, start: (2, 7) }
    }

    pub fn generate(seed: u64, idx: usize, screens: usize, enemies: bool) -> Level {
        let cols = (screens * 16).clamp(32, MAX_COLS);
        let mut rng = Rng::new(seed ^ ((idx as u64 + 1) << 32));
        let mut h = vec![12u8; cols]; // ground top row, 15 = pit
        let mut segs: Vec<(usize, usize, u8)> = vec![];
        let end_flat = cols - 10;
        // Beyond the fifth increase, retain safe terrain for combat,
        // exploration, and recovery. Never replace the initial/final flats.
        let pit_chance = 15 + 6 * idx.min(5) as u64;
        let mut pit_budget = if idx <= 5 { end_flat - 8 } else { (end_flat - 8) / 3 };
        let (mut c, mut cur, mut last_pit) = (8usize, 12u8, false);
        while c < end_flat {
            let r = rng.below(100);
            if !last_pit && r < pit_chance && pit_budget >= 2 {
                let w = (2 + rng.below(2) as usize).min(end_flat - c).min(pit_budget);
                h[c..c + w].iter_mut().for_each(|x| *x = 15);
                c += w;
                pit_budget -= w;
                last_pit = true;
                continue;
            }
            last_pit = false;
            if r < 50 {
                cur = if rng.below(2) == 0 {
                    cur.saturating_sub(1).max(9)
                } else {
                    (cur + 1).min(12)
                };
            }
            let len = (3 + rng.below(4) as usize).min(end_flat - c);
            h[c..c + len].iter_mut().for_each(|x| *x = cur);
            segs.push((c, len, cur));
            c += len;
        }
        h[end_flat..].iter_mut().for_each(|x| *x = cur);

        let mut g = vec![[MT_EMPTY; ROWS]; cols];
        for (col, &top) in h.iter().enumerate() {
            if top < 15 {
                g[col][top as usize] = MT_GRASS;
                for cell in g[col].iter_mut().skip(top as usize + 1) {
                    *cell = MT_DIRT;
                }
            }
        }
        let mut ents = vec![];
        let max_ents = cols / 10;
        for &(s, len, top) in &segs {
            let t = top as usize;
            let mid = s + len / 2;
            match rng.below(100) {
                0..=29 if len >= 3 && t >= 6 => {
                    let kind = if rng.below(2) == 0 { MT_PLATFORM } else { MT_BRICK };
                    for cell in g.iter_mut().take((s + 3).min(s + len)).skip(s) {
                        cell[t - 3] = kind;
                        cell[t - 4] = MT_ITEM;
                    }
                }
                30..=49 if len >= 4 => g[mid][t - 1] = MT_SPIKES,
                50..=74 => {
                    for cell in g.iter_mut().take((s + 3).min(s + len)).skip(s) {
                        cell[t - 2] = MT_ITEM;
                    }
                }
                _ => {}
            }
            if g[s][t - 1] == MT_EMPTY && rng.below(100) < 30 {
                g[s][t - 1] = MT_BUSH;
            }
            let ec = s + len - 1;
            if enemies && len >= 4 && ents.len() < max_ents && g[ec][t - 1] == MT_EMPTY && rng.below(100) < 55 {
                ents.push((ec as u8, (t - 1) as u8));
            }
        }
        for col in 1..cols {
            if h[col] == 15 && h[col - 1] < 15 && rng.below(100) < 50 {
                let row = h[col - 1] as usize - 3;
                for x in col..cols.min(col + 3) {
                    if h[x] == 15 && g[x][row] == MT_EMPTY {
                        g[x][row] = MT_ITEM;
                    }
                }
            }
        }
        let mut col = 3 + rng.below(4) as usize;
        while col < cols {
            let row = 1 + rng.below(4) as usize;
            g[col][row] = MT_CLOUD;
            col += 5 + rng.below(5) as usize;
        }
        let ex = cols - 4;
        g[ex][h[ex] as usize - 1] = MT_EXIT;
        Level { grid: g, ents, start: (2, 11) }
    }
}

fn is_support_tile(mt: u8) -> bool {
    let cls = MT_COLLISION[mt as usize];
    cls == 1 || cls == 2 || cls == 6
}

fn is_solid_tile(mt: u8) -> bool {
    let cls = MT_COLLISION[mt as usize];
    cls == 1 || cls == 6
}

/// Statically check a platformer level for pit spawns, edge-clipped exits, enemies/decor over pits,
/// unreachable exits, and unreachable one-way platforms (based on engine jump physics).
pub fn lint_platformer(lv: &Level, level_index: usize) -> Vec<LevelIssue> {
    lint_platformer_with_rules(lv, level_index, &GameRules::default(), None)
}

/// Maximum full-speed column displacement for each signed change of floor row.
/// Match player_move_y: apply gravity before motion, use GRAV_HOLD only on
/// ascent, and clamp falling speed at 4 px/frame. Positions use signed 8.8.
/// This optimistic bound assumes full sprint and an unobstructed, held jump.
fn jump_reach(rules: &GameRules, air_jump: bool) -> ([usize; 2 * ROWS - 1], usize) {
    const TILE: i32 = 16 * 256;
    const SPRINT: usize = 0x240;
    let (gravity, hi, lo, held) = platformer_physics(rules);
    let impulse = i32::from(i16::from_be_bytes([hi, lo]));
    let mut apex = 0i32;
    let mut columns = [0; 2 * ROWS - 1];
    // Try each possible airborne re-press as well as the ordinary arc.
    // Bound each arc by the fall time of the highest supported jump.
    let last_press = if air_jump { 192 } else { 0 };
    for press in 0..=last_press {
        let mut vy = impulse;
        let mut y = 0i32;
        for frame in 1..=192 + press {
            if frame == press {
                vy = impulse;
            }
            let previous = y;
            vy = (vy + i32::from(if vy < 0 { held } else { gravity })).min(4 * 256);
            y += vy;
            apex = apex.min(y);
            if vy > 0 {
                let row = y.div_euclid(TILE);
                if row >= ROWS as i32 {
                    break;
                }
                if previous <= row * TILE && row > -(ROWS as i32) {
                    let slot = (row + ROWS as i32 - 1) as usize;
                    columns[slot] = columns[slot].max(frame * SPRINT / TILE as usize);
                }
            }
        }
    }
    (columns, (-apex / TILE) as usize)
}

fn lint_platformer_with_rules(
    lv: &Level, level_index: usize, rules: &GameRules, mechanics: Option<&Mechanics>,
) -> Vec<LevelIssue> {
    let air_jump = mechanics.and_then(|m| m.ability) == Some(Ability::AirJump);
    let (reach, max_rise) = jump_reach(rules, air_jump);
    let max_distance = reach.iter().copied().max().unwrap();
    let mut issues = Vec::new();
    let cols = lv.cols();
    let issue = |kind: &'static str, col: usize, row: usize, msg: String| LevelIssue {
        level: level_index,
        kind,
        col,
        row,
        message: msg,
    };

    let (sc, sr) = (lv.start.0 as usize, lv.start.1 as usize);
    if sr + 1 >= ROWS || !is_support_tile(lv.grid[sc][sr + 1]) {
        issues.push(issue("spawn_pit", sc, sr, "player spawns without solid support below".into()));
    } else if sc <= 2 && (0..sc).any(|c| !(sr + 1..ROWS).any(|r| is_support_tile(lv.grid[c][r]))) {
        issues.push(issue("spawn_pit", 0, sr, "open pit immediately left of player start".into()));
    }

    for (r, &mt) in lv.grid[cols - 1].iter().enumerate() {
        if mt == MT_EXIT {
            issues.push(issue("edge_exit", cols - 1, r, "exit sits on final column; leave courtyard margin".into()));
        }
    }

    for &(ec_u8, er_raw) in &lv.ents {
        let er_raw = mechanics.map_or(er_raw, |m| m.spawn(er_raw));
        if (er_raw & 0xE0) != 0 {
            continue; // Flyers, bosses, jumpers, and moving platforms bypass walker pit lint.
        }
        let (ec, er) = (ec_u8 as usize, er_raw as usize);
        if er + 1 >= ROWS || !is_support_tile(lv.grid[ec][er + 1]) {
            issues.push(issue("enemy_over_pit", ec, er, "ground walker spawns without support below".into()));
        }
    }

    for (c, col_tiles) in lv.grid.iter().enumerate() {
        for (r, &mt) in col_tiles.iter().enumerate() {
            if mt == MT_BUSH && (r + 1 >= ROWS || !is_support_tile(col_tiles[r + 1])) {
                issues.push(issue("floating_decor", c, r, "decor tile floats with no support below".into()));
            }
        }
    }

    let mut mplat_support = vec![[false; ROWS]; cols];
    for &(mc_u8, mr_raw) in &lv.ents {
        if (mr_raw & 0xE0) == 0x60 {
            let mc = mc_u8 as usize;
            let mr = (mr_raw & 0x1F) as usize;
            if mr < ROWS {
                let lo = mc.saturating_sub(2);
                let hi = (mc + 2).min(cols - 1);
                for mcol in mplat_support.iter_mut().take(hi + 1).skip(lo) {
                    mcol[mr] = true;
                }
            }
        }
    }

    let is_standable = |c: usize, r: usize| -> bool {
        r + 1 < ROWS
            && !is_solid_tile(lv.grid[c][r])
            && MT_COLLISION[lv.grid[c][r] as usize] != 3
            && (is_support_tile(lv.grid[c][r + 1]) || mplat_support[c][r + 1])
    };

    let mut visited = vec![[false; ROWS]; cols];
    let mut queue = VecDeque::new();
    if is_standable(sc, sr) {
        visited[sc][sr] = true;
        queue.push_back((sc, sr));
    }

    while let Some((c, r)) = queue.pop_front() {
        let c_lo = c.saturating_sub(max_distance);
        let c_hi = (c + max_distance).min(cols - 1);
        for (c2, vis_col) in visited.iter_mut().enumerate().take(c_hi + 1).skip(c_lo) {
            for (r2, vis) in vis_col.iter_mut().enumerate() {
                if *vis || !is_standable(c2, r2) {
                    continue;
                }
                let dc = c.abs_diff(c2);
                if r.saturating_sub(r2) > max_rise || dc > reach[ROWS - 1 + r2 - r] {
                    continue;
                }
                let mut clear = true;
                if dc > 1 {
                    let (lo_c, hi_c) = (c.min(c2), c.max(c2));
                    let lo_r = r.saturating_sub(max_rise);
                    let hi_r = r.max(r2);
                    for col_slice in lv.grid.iter().take(hi_c).skip(lo_c + 1) {
                        if !(lo_r..=hi_r).any(|mr| !is_solid_tile(col_slice[mr])) {
                            clear = false;
                            break;
                        }
                    }
                }
                if clear {
                    *vis = true;
                    queue.push_back((c2, r2));
                }
            }
        }
    }

    let mut exit_found = false;
    let mut exit_pos = (0usize, 0usize);
    let mut exit_reachable = false;
    for (c, col_tiles) in lv.grid.iter().enumerate() {
        for (r, &mt) in col_tiles.iter().enumerate() {
            if mt == MT_EXIT {
                exit_found = true;
                exit_pos = (c, r);
                let near = visited.iter().enumerate().any(|(vc, vis_col)| {
                    vis_col.iter().enumerate().any(|(vr, &v)| {
                        v && vc.abs_diff(c) <= 2 && vr >= r && vr - r <= max_rise
                    })
                });
                if visited[c][r] || near {
                    exit_reachable = true;
                }
            }
        }
    }
    if exit_found && !exit_reachable {
        issues.push(issue("unreachable_exit", exit_pos.0, exit_pos.1, "exit cannot be reached from start".into()));
    }

    for r in 1..ROWS {
        let mut c = 0usize;
        while c < cols {
            if lv.grid[c][r] == MT_PLATFORM {
                let c0 = c;
                while c < cols && lv.grid[c][r] == MT_PLATFORM {
                    c += 1;
                }
                if !(c0..c).any(|pc| visited[pc][r - 1]) {
                    issues.push(issue(
                        "unreachable_platform",
                        c0,
                        r,
                        format!("platform cols {c0}..{} cannot be reached", c - 1),
                    ));
                }
            } else {
                c += 1;
            }
        }
    }

    issues
}

// Closed doors consume one key each. Search distinct opened-door sets rather than
// assuming a single reachable key unlocks every door. The fixed budget bounds
// pathological author input; an inconclusive search is not an impossibility proof.
const TD_DOOR_LIMIT: usize = 64;
const TD_SEARCH_LIMIT: usize = 1024;

fn topdown_bfs(
    lv: &Level, opened: u64, doors: &[[u8; ROWS]], room_cols: Option<u8>,
) -> (Vec<[bool; ROWS]>, usize, u64) {
    let cols = lv.cols();
    let num_rooms = cols / 16;
    let room_cols = room_cols.map(usize::from).filter(|&v| v > 0);
    let mut visited = vec![[false; ROWS]; cols];
    let mut queue = VecDeque::from([(lv.start.0 as usize, lv.start.1 as usize)]);
    let mut keys = 0;
    let mut adjacent_doors = 0u64;
    visited[lv.start.0 as usize][lv.start.1 as usize] = true;
    while let Some((c, r)) = queue.pop_front() {
        keys += usize::from(lv.grid[c][r] == TD_KEY);
        let mut visit = |nc: usize, nr: usize| {
            if visited[nc][nr] {
                return;
            }
            let cls = TD_COLLISION[lv.grid[nc][nr] as usize];
            if cls == 6 {
                let id = doors[nc][nr];
                if id == u8::MAX {
                    return;
                }
                let bit = 1u64 << id;
                if opened & bit == 0 {
                    adjacent_doors |= bit;
                    return;
                }
            } else if cls == 1 || cls == 8 {
                return;
            }
            // A chest can be opened without a key by interacting from an adjacent tile.
            visited[nc][nr] = true;
            queue.push_back((nc, nr));
        };
        for (dc, dr) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
            let (nc, nr) = (c as isize + dc, r as isize + dr);
            if nc >= 0 && nc < cols as isize && nr >= 0 && nr < ROWS as isize {
                let (nu, ru) = (nc as usize, nr as usize);
                if let Some(rc) = room_cols {
                    let rm = c / 16;
                    if nu / 16 != rm {
                        let rx = rm % rc;
                        if (dc > 0 && rx + 1 >= rc) || (dc < 0 && rx == 0) {
                            continue;
                        }
                    }
                }
                visit(nu, ru);
            }
        }
        if let Some(rc) = room_cols {
            let rm = c / 16;
            let lc = c % 16;
            if r == 0 && rm >= rc {
                visit((rm - rc) * 16 + lc, ROWS - 1);
            }
            if r == ROWS - 1 && rm + rc < num_rooms {
                visit((rm + rc) * 16 + lc, 0);
            }
        }
    }
    (visited, keys, adjacent_doors)
}

fn topdown_reachability(lv: &Level, room_cols: Option<u8>) -> (Vec<[bool; ROWS]>, bool) {
    let mut doors = vec![[u8::MAX; ROWS]; lv.cols()];
    let mut count = 0;
    for (c, col) in lv.grid.iter().enumerate() {
        for (r, &tile) in col.iter().enumerate() {
            if tile == TD_DOOR {
                if count < TD_DOOR_LIMIT {
                    doors[c][r] = count as u8;
                }
                count += 1;
            }
        }
    }
    let mut exhaustive = count <= TD_DOOR_LIMIT;
    let mut reachable = vec![[false; ROWS]; lv.cols()];
    let mut seen = BTreeSet::from([0u64]);
    let mut pending = VecDeque::from([0u64]);
    while let Some(opened) = pending.pop_front() {
        let (visited, keys, mut adjacent) = topdown_bfs(lv, opened, &doors, room_cols);
        for (union, col) in reachable.iter_mut().zip(visited) {
            for (cell, found) in union.iter_mut().zip(col) {
                *cell |= found;
            }
        }
        if lv.grid.iter().zip(&reachable).all(|(tiles, reached)| {
            tiles.iter().zip(reached).all(|(&tile, &found)| tile != TD_EXIT || found)
        }) {
            break;
        }
        if keys > opened.count_ones() as usize {
            while adjacent != 0 {
                let bit = 1u64 << adjacent.trailing_zeros();
                adjacent &= !bit;
                let next = opened | bit;
                if seen.len() >= TD_SEARCH_LIMIT {
                    exhaustive = false;
                    break;
                }
                if seen.insert(next) {
                    pending.push_back(next);
                }
            }
        }
    }
    (reachable, exhaustive)
}

/// Statically check a top-down level for blocked spawns and unreachable exits or key-door softlocks.
pub fn lint_topdown(lv: &Level, level_index: usize) -> Vec<LevelIssue> {
    lint_topdown_with_rooms(lv, level_index, None)
}

/// Top-down linter supporting optional 2D room grids (`room_cols` wide, north/south doorway links).
pub fn lint_topdown_with_rooms(lv: &Level, level_index: usize, room_cols: Option<u8>) -> Vec<LevelIssue> {
    let mut issues = Vec::new();
    let (sc, sr) = (lv.start.0 as usize, lv.start.1 as usize);
    if let Some(&(col, row)) = lv.ents.get(TD_MAX_ENTITIES) {
        issues.push(LevelIssue {
            level: level_index,
            kind: "entity_limit",
            col: col as usize,
            row: (row & 0x0f) as usize,
            message: format!("top-down stage has {} entities, max {TD_MAX_ENTITIES} across all rooms", lv.ents.len()),
        });
    }
    let cls = TD_COLLISION[lv.grid[sc][sr] as usize];
    let blocked = matches!(cls, 1 | 6 | 8 | 9);
    if blocked {
        issues.push(LevelIssue {
            level: level_index,
            kind: "spawn_blocked",
            col: sc,
            row: sr,
            message: "player spawns on a solid or locked tile".into(),
        });
    }
    let (vis, exhaustive) = if blocked {
        (vec![[false; ROWS]; lv.cols()], true)
    } else {
        topdown_reachability(lv, room_cols)
    };
    for (c, col_tiles) in lv.grid.iter().enumerate() {
        for (r, &mt) in col_tiles.iter().enumerate() {
            if mt == TD_EXIT && !vis[c][r] {
                issues.push(LevelIssue {
                    level: level_index,
                    kind: if exhaustive { "unreachable_exit" } else { "reachability_unknown" },
                    col: c,
                    row: r,
                    message: if exhaustive {
                        "exit cannot be reached from start (check walls/water and available keys)".into()
                    } else {
                        "key-door search budget exceeded; simplify the layout or verify with a replay".into()
                    },
                });
            }
        }
    }
    issues
}

fn tile_to_char(genre: &str, mt: u8) -> char {
    match crate::engine::map_genre(genre) {
        "top-down" => match mt {
            TD_WALL => '#',
            TD_WATER => '~',
            TD_DOOR => 'D',
            TD_TREE => 'T',
            TD_NPC => 'N',
            TD_ITEM => 'o',
            TD_EXIT => 'X',
            TD_KEY => 'K',
            TD_DECOR => 'b',
            TD_CHEST => 'C',
            _ => '.',
        },
        "shmup" => match mt {
            SH_STAR1 => '*',
            SH_STAR2 => '+',
            SH_NEBULA => 'n',
            SH_ASTEROID => 'A',
            _ => '.',
        },
        "racing" | "pseudo3d" => match mt {
            RC_GRASS => '#',
            RC_WALL => 'W',
            RC_BOOST => '>',
            RC_OIL => 'O',
            RC_FINISH => 'F',
            RC_CURB => 'C',
            _ => '.',
        },
        "fighting" => match mt {
            MT_GRASS | MT_DIRT => '#',
            MT_BRICK => 'B',
            MT_PLATFORM => '=',
            _ => '.',
        },
        "football" => match mt {
            FB_WALL => 'W',
            FB_YARD => '|',
            FB_HASH => '-',
            FB_ENDZONE => 'Z',
            FB_GOAL => 'G',
            FB_MID => 'M',
            _ => '.',
        },
        "basketball" => match mt {
            BB_WALL => 'W',
            BB_CROWD => '#',
            BB_KEY => 'K',
            BB_LINE => '|',
            BB_HOOP => 'H',
            _ => '.',
        },
        _ => match mt {
            MT_GRASS | MT_DIRT => '#',
            MT_BRICK => 'B',
            MT_PLATFORM => '=',
            MT_SPIKES => '^',
            MT_ITEM => 'o',
            MT_EXIT => 'X',
            MT_CLOUD => 'c',
            MT_BUSH => 'b',
            MT_QBLOCK => '?',
            MT_USED => 'U',
            MT_CHECKPOINT => 'C',
            _ => '.',
        },
    }
}

fn ent_kind_char(flag: u8) -> char {
    match flag & 0xE0 {
        0x80 => 'F',
        0x40 => 'J',
        0x20 => 'G',
        0x60 => 'M',
        _ => 'E',
    }
}

impl Level {
    /// Export a level back to its editable ASCII representation for `genre`.
    pub fn to_ascii(&self, genre: &str) -> String {
        let cols = self.cols();
        let mut grid = vec![vec!['.'; cols]; ROWS];
        for (c, col) in self.grid.iter().enumerate() {
            for (r, &mt) in col.iter().enumerate() {
                grid[r][c] = tile_to_char(genre, mt);
            }
        }
        if !matches!(genre, "football" | "basketball") {
            let (sc, sr) = (self.start.0 as usize, self.start.1 as usize);
            if sc < cols && sr < ROWS {
                grid[sr][sc] = 'P';
            }
            for &(ec, er) in &self.ents {
                let row = (er & 0x1F) as usize;
                if (ec as usize) < cols && row < ROWS {
                    grid[row][ec as usize] = ent_kind_char(er);
                }
            }
        }
        let mut out = String::with_capacity(ROWS * (cols + 1));
        for row in grid {
            for ch in row {
                out.push(ch);
            }
            out.push('\n');
        }
        out
    }

    /// Export a level to a serializable `LevelJson` object.
    pub fn to_json_obj(&self) -> LevelJson {
        let width = self.cols();
        let mut grid = vec![vec![0u8; width]; ROWS];
        for (c, col) in self.grid.iter().enumerate() {
            for (r, &mt) in col.iter().enumerate() {
                grid[r][c] = mt;
            }
        }
        let entities = self
            .ents
            .iter()
            .map(|&(col, raw)| {
                let kind = match raw & 0xE0 {
                    0x80 => 1,
                    0x40 => 2,
                    0x20 => 3,
                    0x60 => 4,
                    _ => 0,
                };
                EntityJson { col, row: raw & 0x1F, kind }
            })
            .collect();
        LevelJson {
            width,
            height: ROWS,
            grid,
            entities,
            start: EntityJson { col: self.start.0, row: self.start.1, kind: 0 },
        }
    }

    /// Generate a paced campaign stage with `?` blocks, checkpoints, flyers, heavy enemies, and final bosses.
    pub fn generate_campaign_level(
        genre: &str,
        seed: u64,
        idx: usize,
        total_levels: usize,
        screens: usize,
        enemies: bool,
    ) -> Level {
        if genre == "tactics" {
            return Self::generate_tactics(seed, idx, enemies);
        }
        if genre == "brawler" {
            return Self::generate_brawler(seed, idx, screens, enemies);
        }
        if matches!(genre, "jrpg" | "run-and-gun") {
            return Self::generate_encounter_rooms(genre, seed, idx, screens, enemies);
        }
        let is_final = idx + 1 >= total_levels.max(1);
        match crate::engine::map_genre(genre) {
            "football" => Self::generate_football(seed, idx),
            "basketball" => Self::generate_basketball(seed, idx),
            "racing" | "pseudo3d" => Self::generate_racing(seed, idx),
            "fighting" => Self::generate_fighting(seed, idx),
            "top-down" => {
                let mut lv = Self::generate_topdown(seed, idx, screens, enemies);
                let cols = lv.cols();
                if enemies {
                    // Add a treasure chest in room 0, a chaser wisp, a guard, and a final boss.
                    lv.grid[10][4] = TD_CHEST;
                    lv.ents.push((24, 6 | 0x80)); // wisp
                    if is_final {
                        lv.ents.push(((cols - 5) as u8, 7 | 0x20)); // boss
                    } else {
                        lv.ents.push(((cols - 6) as u8, 10 | 0x40)); // guard
                    }
                    lv.ents.sort();
                }
                lv
            }
            "shmup" => {
                let mut lv = Self::generate_shmup(seed, idx, screens, enemies);
                if enemies {
                    let cols = lv.cols();
                    lv.ents.push(((cols / 2) as u8, 5 | 0x80)); // dive-bomber
                    lv.ents.push(((cols - 12) as u8, 9 | 0x40)); // heavy cruiser
                    if is_final {
                        lv.ents.push(((cols - 4) as u8, 7 | 0x20)); // boss
                    }
                    lv.ents.sort();
                }
                lv
            }
            _ => {
                let mut lv = Self::generate(seed, idx, screens, enemies);
                let cols = lv.cols();
                // Place mid-level checkpoint on grounded grass when wide enough.
                if cols >= 48 {
                    let mid = cols / 2;
                    for col in lv.grid.iter_mut().take(cols.saturating_sub(6)).skip(mid) {
                        if let Some(top) = (4..ROWS).find(|&r| col[r] == MT_GRASS) {
                            if col[top - 1] == MT_EMPTY {
                                col[top - 1] = MT_CHECKPOINT;
                                break;
                            }
                        }
                    }
                }
                // Upgrade one overhead brick block to a '?' reward block.
                for col in lv.grid.iter_mut().take(cols.saturating_sub(8)).skip(6) {
                    if let Some(r) = (2..10).find(|&r| col[r] == MT_BRICK) {
                        col[r] = MT_QBLOCK;
                        break;
                    }
                }
                if enemies {
                    lv.ents.push(((cols / 3) as u8, 6 | 0x80)); // flyer
                    if is_final {
                        let start_c = cols.saturating_sub(7);
                        let end_c = cols.saturating_sub(4);
                        let (bc, top) = (start_c..end_c)
                            .chain((4..start_c).rev())
                            .find_map(|c| (4..ROWS).find(|&r| lv.grid[c][r] == MT_GRASS).map(|r| (c, r)))
                            .expect("generated platformer level has grass ground");
                        lv.ents.push((bc as u8, (top - 1) as u8 | 0x20)); // boss
                    }
                    lv.ents.sort();
                }
                lv
            }
        }
    }
}

/// Static linter dispatching across all 8 makeNES genres.
pub fn lint_levels_for_genre(levels: &[Level], genre: &str, room_cols: Option<u8>) -> Vec<LevelIssue> {
    lint_levels_with_rules(levels, genre, room_cols, None)
}

/// Evaluate the same movement settings used by the ROM compiler.
pub fn lint_levels_with_rules(levels: &[Level], genre: &str, room_cols: Option<u8>, rules: Option<&GameRules>) -> Vec<LevelIssue> {
    lint_campaign(levels, genre, room_cols, rules, None)
}

/// Lint the same stage-specific enemy spawns as the compiler without changing
/// the source maps returned by a level generator.
pub fn lint_campaign_with_stages(
    levels: &[Level], genre: &str, room_cols: Option<u8>, rules: Option<&GameRules>,
    mechanics: Option<&Mechanics>, stages: &[crate::stage::StageOverride],
) -> Result<Vec<LevelIssue>, String> {
    let mut compiled = levels.to_vec();
    crate::stage::apply_enemy_overrides(stages, &mut compiled)?;
    let mut issues = lint_campaign(&compiled, genre, room_cols, rules, mechanics);
    issues.extend(crate::stage::collect_issues(stages, &compiled));
    Ok(issues)
}

pub fn lint_campaign(
    levels: &[Level], genre: &str, room_cols: Option<u8>, rules: Option<&GameRules>, mechanics: Option<&Mechanics>,
) -> Vec<LevelIssue> {
    let mut issues = mechanics.map_or_else(Vec::new, |m| m.level_issues(levels));
    for (i, lv) in levels.iter().enumerate() {
        match crate::engine::map_genre(genre) {
            "platformer" => issues.extend(lint_platformer_with_rules(
                lv, i, rules.unwrap_or(&GameRules::default()), mechanics,
            )),
            "top-down" => {
                issues.extend(lint_topdown_with_rooms(lv, i, room_cols));
                if matches!(genre, "jrpg" | "tactics" | "run-and-gun") {
                    for &(col, packed_row) in &lv.ents {
                        let row = usize::from(packed_row & 0x0f);
                        let c = usize::from(col);
                        if matches!(TD_COLLISION[lv.grid[c][row] as usize], 1 | 6 | 8 | 9) {
                            issues.push(LevelIssue {
                                level: i, kind: "foe_spawn_blocked", col: c, row,
                                message: "clear-foes objective: enemy spawns inside solid terrain; move the entity onto a passable tile".into(),
                            });
                        }
                    }
                }
            },
            "racing" | "pseudo3d" => {
                let (sc, sr) = (lv.start.0 as usize, lv.start.1 as usize);
                if sc < lv.cols() && sr < ROWS && lv.grid[sc][sr] == RC_WALL {
                    issues.push(LevelIssue {
                        level: i,
                        kind: "spawn_on_wall",
                        col: sc,
                        row: sr,
                        message: "car starts inside a track wall".into(),
                    });
                }
                if !lv.grid.iter().any(|col| col.contains(&RC_FINISH)) {
                    issues.push(LevelIssue {
                        level: i,
                        kind: "missing_finish",
                        col: 0,
                        row: 0,
                        message: "track has no finish line ('F' or 'X')".into(),
                    });
                }
            }
            "fighting" => {
                if !lv.grid.iter().any(|col| is_solid_tile(col[13]) || is_solid_tile(col[14])) {
                    issues.push(LevelIssue {
                        level: i,
                        kind: "missing_floor",
                        col: 0,
                        row: 13,
                        message: "arena needs solid floor tiles on row 13 or 14".into(),
                    });
                }
            }
            "shmup" => {
                if lv.cols() < 32 {
                    issues.push(LevelIssue {
                        level: i,
                        kind: "narrow_stage",
                        col: lv.cols(),
                        row: 0,
                        message: "shmup stage should be at least 32 columns wide".into(),
                    });
                }
            }
            "football" => {
                if !lv.grid.iter().any(|col| col.contains(&FB_ENDZONE)) {
                    issues.push(LevelIssue {
                        level: i,
                        kind: "missing_endzone",
                        col: 0,
                        row: 0,
                        message: "football field has no endzone ('Z' or 'X')".into(),
                    });
                }
            }
            "basketball" if !lv.grid.iter().any(|col| col.contains(&BB_HOOP)) => {
                issues.push(LevelIssue {
                    level: i,
                    kind: "missing_hoop",
                    col: 0,
                    row: 0,
                    message: "basketball court has no hoop ('H' or 'X')".into(),
                });
            }
            _ => {}
        }
    }
    issues
}


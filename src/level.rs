//! Levels: ASCII & JSON parsers, multi-level splitter, genre generators, and ROM encoding.
use crate::art::*;
use serde::{Deserialize, Serialize};

use std::collections::VecDeque;

pub const ROWS: usize = 15;
pub const MAX_COLS: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq)]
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
pub struct EntityJson {
    pub col: u8,
    pub row: u8,
    #[serde(default)]
    pub kind: u8,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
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
            return Ok(vec![Self::from_json(&lj)?]);
        }
        if trimmed.starts_with('[') {
            let list: Vec<LevelJson> = serde_json::from_str(trimmed).map_err(|e| format!("invalid level JSON array: {e}"))?;
            if list.is_empty() {
                return Err("level JSON array is empty".into());
            }
            return list.iter().map(Self::from_json).collect();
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
                if mt > 9 {
                    return Err(format!("invalid metatile id {mt} at row {r}, col {c} (max 9)"));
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
            if e.kind > 1 {
                return Err(format!("invalid JSON entity kind {} (expected 0 or 1)", e.kind));
            }
            let r = if e.kind != 0 { e.row | 0x80 } else { e.row };
            ents.push((e.col, r));
        }
        if ents.len() > 64 {
            return Err(format!("level has {} enemies, max 64", ents.len()));
        }
        ents.sort();
        Ok(Level { grid, ents, start: (lj.start.col, lj.start.row) })
    }

    /// Platformer ASCII legend parser (backward compatible).
    pub fn parse(text: &str) -> Result<Level, String> {
        Self::parse_for_genre(text, "platformer")
    }

    /// Legend:
    /// - platformer: `#` ground, `B` brick, `=` platform, `^` spikes, `o` item, `E` walker, `F` flyer, `P` start, `X` exit, `c` cloud, `b` bush.
    /// - top-down: `#` wall, `~` water, `D` locked door, `T` tree, `N` NPC, `o` item, `K` key, `E` enemy, `P` start, `X` exit, `b` decor.
    /// - shmup: `*` star1, `+` star2, `n` nebula, `A` asteroid, `E` enemy spawn, `P` start (optional), `X` exit (optional).
    pub fn parse_for_genre(text: &str, genre: &str) -> Result<Level, String> {
        if !["platformer", "top-down", "shmup"].contains(&genre) {
            return Err(format!("unknown genre '{genre}' (expected platformer, top-down, or shmup)"));
        }
        let lines: Vec<&str> = text
            .lines()
            .map(|l| l.trim_end())
            .filter(|l| !l.is_empty() && !l.starts_with(';'))
            .collect();
        if lines.len() > ROWS {
            return Err(format!("level has {} rows, max {ROWS}", lines.len()));
        }
        let min_cols = if genre == "shmup" { 32 } else { 16 };
        let cols = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0).max(min_cols);
        if cols > MAX_COLS {
            return Err(format!("level is {cols} columns wide, max {MAX_COLS} (8 screens)"));
        }
        let off = ROWS - lines.len();
        let mut lv = Level { grid: vec![[0; ROWS]; cols], ents: vec![], start: (255, 0) };
        let mut exit = false;
        let mut ground = vec![[false; ROWS]; cols];
        for (r, line) in lines.iter().enumerate() {
            let row = r + off;
            for (c, ch) in line.chars().enumerate() {
                let mt = match (genre, ch) {
                    (_, '.' | ' ') => MT_EMPTY,
                    (_, 'P') => {
                        lv.start = (c as u8, row as u8);
                        MT_EMPTY
                    }
                    (_, 'E') => {
                        lv.ents.push((c as u8, row as u8));
                        MT_EMPTY
                    }
                    ("platformer", 'F') => {
                        lv.ents.push((c as u8, (row as u8) | 0x80));
                        MT_EMPTY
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
        if genre == "shmup" {
            if lv.start.0 == 255 {
                lv.start = (2, 7);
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
        Ok(lv)
    }

    pub fn generate_for_genre(genre: &str, seed: u64, idx: usize, screens: usize, enemies: bool) -> Level {
        match genre {
            "top-down" => Self::generate_topdown(seed, idx, screens, enemies),
            "shmup" => Self::generate_shmup(seed, idx, screens, enemies),
            _ => Self::generate(seed, idx, screens, enemies),
        }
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
            g[base + 6][5] = TD_ITEM;
            g[base + 9][9] = TD_WATER;
            g[base + 10][9] = TD_WATER;
            g[base + 4][11] = TD_TREE;
        }
        g[cols - 3][7] = TD_EXIT;

        let mut ents = Vec::new();
        if enemies {
            ents.push((12, 10));
            for r in 1..rooms {
                if ents.len() < 6 {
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
        for col in &mut g {
            for cell in col.iter_mut() {
                match rng.below(100) {
                    0..=7 => *cell = SH_STAR1,
                    8..=10 => *cell = SH_STAR2,
                    11 => *cell = SH_NEBULA,
                    12 => *cell = SH_ASTEROID,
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
        let (mut c, mut cur, mut last_pit) = (8usize, 12u8, false);
        while c < end_flat {
            let r = rng.below(100);
            if !last_pit && r < 15 + 6 * idx as u64 {
                let w = (2 + rng.below(2) as usize).min(end_flat - c);
                h[c..c + w].iter_mut().for_each(|x| *x = 15);
                c += w;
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
    cls == 1 || cls == 2
}

/// Statically check a platformer level for pit spawns, edge-clipped exits, enemies/decor over pits,
/// unreachable exits, and unreachable one-way platforms (based on engine jump physics).
pub fn lint_platformer(lv: &Level, level_index: usize) -> Vec<LevelIssue> {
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
        if (er_raw & 0x80) != 0 {
            continue; // Flyers cross pits freely.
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

    let is_standable = |c: usize, r: usize| -> bool {
        r + 1 < ROWS
            && MT_COLLISION[lv.grid[c][r] as usize] != 1
            && MT_COLLISION[lv.grid[c][r] as usize] != 3
            && is_support_tile(lv.grid[c][r + 1])
    };

    let mut visited = vec![[false; ROWS]; cols];
    let mut queue = VecDeque::new();
    if is_standable(sc, sr) {
        visited[sc][sr] = true;
        queue.push_back((sc, sr));
    }

    while let Some((c, r)) = queue.pop_front() {
        let c_lo = c.saturating_sub(6);
        let c_hi = (c + 6).min(cols - 1);
        for (c2, vis_col) in visited.iter_mut().enumerate().take(c_hi + 1).skip(c_lo) {
            for (r2, vis) in vis_col.iter_mut().enumerate() {
                if *vis || !is_standable(c2, r2) {
                    continue;
                }
                let dc = c.abs_diff(c2);
                let ok_jump = if r2 < r {
                    let up = r - r2;
                    up <= 3 && dc <= if up >= 2 { 3 } else { 4 }
                } else {
                    let down = r2 - r;
                    dc <= (4 + down / 2).min(6)
                };
                if !ok_jump {
                    continue;
                }
                let mut clear = true;
                if dc > 1 {
                    let (lo_c, hi_c) = (c.min(c2), c.max(c2));
                    let lo_r = r.min(r2).saturating_sub(3);
                    let hi_r = r.max(r2);
                    for col_slice in lv.grid.iter().take(hi_c).skip(lo_c + 1) {
                        if !(lo_r..=hi_r).any(|mr| MT_COLLISION[col_slice[mr] as usize] != 1) {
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
                        v && vc.abs_diff(c) <= 2 && vr >= r && vr - r <= 3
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

fn topdown_bfs(lv: &Level, unlock_doors: bool) -> (Vec<[bool; ROWS]>, bool) {
    let cols = lv.cols();
    let mut visited = vec![[false; ROWS]; cols];
    let mut queue = VecDeque::new();
    let (sc, sr) = (lv.start.0 as usize, lv.start.1 as usize);
    let can_enter = |mt: u8| {
        let cls = TD_COLLISION[mt as usize];
        cls != 1 && cls != 8 && (unlock_doors || cls != 6)
    };
    let mut saw_key = false;
    if can_enter(lv.grid[sc][sr]) {
        visited[sc][sr] = true;
        queue.push_back((sc, sr));
    }
    while let Some((c, r)) = queue.pop_front() {
        if lv.grid[c][r] == TD_KEY {
            saw_key = true;
        }
        for (dc, dr) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
            let (nc, nr) = (c as isize + dc, r as isize + dr);
            if nc >= 0 && nc < cols as isize && nr >= 0 && nr < ROWS as isize {
                let (nu, ru) = (nc as usize, nr as usize);
                if !visited[nu][ru] && can_enter(lv.grid[nu][ru]) {
                    visited[nu][ru] = true;
                    queue.push_back((nu, ru));
                }
            }
        }
    }
    (visited, saw_key)
}

/// Statically check a top-down level for blocked spawns and unreachable exits or key-door softlocks.
pub fn lint_topdown(lv: &Level, level_index: usize) -> Vec<LevelIssue> {
    let mut issues = Vec::new();
    let (sc, sr) = (lv.start.0 as usize, lv.start.1 as usize);
    let (vis_locked, saw_key) = topdown_bfs(lv, false);
    if !vis_locked[sc][sr] {
        issues.push(LevelIssue {
            level: level_index,
            kind: "spawn_blocked",
            col: sc,
            row: sr,
            message: "player spawns on a solid or locked tile".into(),
        });
    }
    let vis = if saw_key { topdown_bfs(lv, true).0 } else { vis_locked };
    for (c, col_tiles) in lv.grid.iter().enumerate() {
        for (r, &mt) in col_tiles.iter().enumerate() {
            if mt == TD_EXIT && !vis[c][r] {
                issues.push(LevelIssue {
                    level: level_index,
                    kind: "unreachable_exit",
                    col: c,
                    row: r,
                    message: "exit cannot be reached from start (check walls/water/key-door)".into(),
                });
            }
        }
    }
    issues
}

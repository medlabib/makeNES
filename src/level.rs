//! Levels: ASCII parser, seeded procedural generator, and ROM encoding.
use crate::art::*;

pub const ROWS: usize = 15;
pub const MAX_COLS: usize = 128;

#[derive(Clone, Debug)]
pub struct Level {
    pub grid: Vec<[u8; ROWS]>, // grid[col][row] = metatile id
    pub ents: Vec<(u8, u8)>,   // enemy spawn (col,row), sorted by col
    pub start: (u8, u8),
}

pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1)
    }
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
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

    /// Legend: # ground (auto grass/dirt), B brick, = platform, ^ spikes, o collectible,
    /// E enemy, P player start, X exit, c cloud, b bush, . or space empty.
    pub fn parse(text: &str) -> Result<Level, String> {
        let lines: Vec<&str> = text.lines().map(|l| l.trim_end()).filter(|l| !l.is_empty() && !l.starts_with(';')).collect();
        if lines.len() > ROWS {
            return Err(format!("level has {} rows, max {ROWS}", lines.len()));
        }
        let cols = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0).max(16);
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
                let mt = match ch {
                    '#' => {
                        ground[c][row] = true;
                        MT_DIRT
                    }
                    'B' => MT_BRICK,
                    '=' => MT_PLATFORM,
                    '^' => MT_SPIKES,
                    'o' => MT_ITEM,
                    'X' => {
                        exit = true;
                        MT_EXIT
                    }
                    'c' => MT_CLOUD,
                    'b' => MT_BUSH,
                    'E' => {
                        lv.ents.push((c as u8, row as u8));
                        MT_EMPTY
                    }
                    'P' => {
                        lv.start = (c as u8, row as u8);
                        MT_EMPTY
                    }
                    '.' | ' ' => MT_EMPTY,
                    _ => return Err(format!("unknown level char '{ch}' at row {r}, col {c}")),
                };
                lv.grid[c][row] = mt;
            }
        }
        for c in 0..cols {
            for r in 0..ROWS {
                if ground[c][r] && (r == 0 || !ground[c][r - 1]) {
                    lv.grid[c][r] = MT_GRASS;
                }
            }
        }
        if lv.start.0 == 255 {
            return Err("level needs a player start 'P'".into());
        }
        if !exit {
            return Err("level needs an exit 'X'".into());
        }
        if lv.ents.len() > 64 {
            return Err(format!("level has {} enemies, max 64", lv.ents.len()));
        }
        lv.ents.sort();
        Ok(lv)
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
                cur = if rng.below(2) == 0 { cur.saturating_sub(1).max(9) } else { (cur + 1).min(12) };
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
                for r in top as usize + 1..ROWS {
                    g[col][r] = MT_DIRT;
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
                    for x in s..(s + 3).min(s + len) {
                        g[x][t - 3] = kind;
                        g[x][t - 4] = MT_ITEM;
                    }
                }
                30..=49 if len >= 4 => g[mid][t - 1] = MT_SPIKES,
                50..=74 => {
                    for x in s..(s + 3).min(s + len) {
                        g[x][t - 2] = MT_ITEM;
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
        // collectibles arcing over pits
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
            if g[col][row] == MT_EMPTY {
                g[col][row] = MT_CLOUD;
            }
            col += 5 + rng.below(5) as usize;
        }
        let ex = cols - 4;
        g[ex][h[ex] as usize - 1] = MT_EXIT;
        Level { grid: g, ents, start: (2, 11) }
    }
}

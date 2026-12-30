//! Data-driven NES 2A03 APU music compiler: 8/16/32/64-step patterns, 64-step songs and jingles.
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;

/// Canonical 27-note NTSC table covering C3..G5 (index 0 = rest, indices 1..=27 = notes).
pub const NOTE_NAMES: [&str; 27] = [
    "C3", "D3", "Eb3", "E3", "F3", "G3", "Ab3", "A3", "Bb3", "B3",
    "C4", "D4", "Eb4", "E4", "F4", "F#4", "G4", "Ab4", "A4", "Bb4", "B4",
    "C5", "D5", "Eb5", "E5", "F5", "G5",
];

/// NTSC 11-bit Pulse/Triangle timer low bytes (matching `compose_nes.py`).
pub const NOTE_LO: [u8; 28] = [
    0x00, 0x56, 0xF9, 0xCE, 0xA6, 0x80, 0x3A, 0x1A, 0xFB, 0xDF, 0xC4, 0xAB, 0x7C, 0x67,
    0x52, 0x3F, 0x2D, 0x1C, 0x0C, 0xFD, 0xEF, 0xE1, 0xD5, 0xBD, 0xB3, 0xA9, 0x9F, 0x8E,
];

/// NTSC 11-bit Pulse/Triangle timer high bytes.
pub const NOTE_HI: [u8; 28] = [
    0x00, 0x03, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01,
    0x01, 0x01, 0x01, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SongSpec {
    pub tempo: u8,
    pub lead: Vec<String>,
    pub harm: Vec<String>,
    pub bass: Vec<String>,
    pub drum: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct MusicSpec {
    pub main: SongSpec,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt: Option<SongSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boss: Option<SongSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub win_jingle: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub die_jingle: Option<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompiledSong {
    pub tempo: u8,
    pub lead: [u8; 64],
    pub harm: [u8; 64],
    pub bass: [u8; 64],
    pub drum: [u8; 64],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompiledMusic {
    pub songs: [CompiledSong; 3],
    pub win_jingle: Vec<u8>,
    pub die_jingle: Vec<u8>,
    pub oneup_jingle: Vec<u8>,
}

pub fn parse_note(tok: &str) -> Result<u8, String> {
    let t = tok.trim();
    if matches!(t, "-" | "." | "R" | "r" | "0") {
        return Ok(0);
    }
    let up = t.to_ascii_uppercase();
    let norm = match up.as_str() {
        "D#3" => "EB3",
        "G#3" => "AB3",
        "A#3" => "BB3",
        "D#4" => "EB4",
        "GB4" => "F#4",
        "G#4" => "AB4",
        "A#4" => "BB4",
        "D#5" => "EB5",
        other => other,
    };
    NOTE_NAMES
        .iter()
        .position(|n| n.eq_ignore_ascii_case(norm))
        .map(|i| (i + 1) as u8)
        .ok_or_else(|| format!("unknown note '{tok}' (expected rest '-' or C3..G5)"))
}

pub fn parse_drum(tok: &str) -> Result<u8, String> {
    match tok.trim() {
        "-" | "." | "0" => Ok(0),
        "K" | "k" | "1" => Ok(1),
        "S" | "s" | "2" => Ok(2),
        "H" | "h" | "3" => Ok(3),
        other => Err(format!("unknown drum hit '{other}' (expected -, K, S, or H)")),
    }
}

fn compile_track(tokens: &[String], label: &str, parse_fn: fn(&str) -> Result<u8, String>) -> Result<[u8; 64], String> {
    if !matches!(tokens.len(), 8 | 16 | 32 | 64) {
        return Err(format!("music track '{label}' must have 8, 16, 32 or 64 steps, got {}", tokens.len()));
    }
    let mut out = [0u8; 64];
    for (i, tok) in tokens.iter().enumerate() {
        let v = parse_fn(tok).map_err(|e| format!("music track '{label}' step {}: {e}", i + 1))?;
        for step in (i..64).step_by(tokens.len()) {
            out[step] = v;
        }
    }
    Ok(out)
}

pub fn compile_song(song: &SongSpec, name: &str) -> Result<CompiledSong, String> {
    if !(3..=24).contains(&song.tempo) {
        return Err(format!("song '{name}' tempo must be 3..=24, got {}", song.tempo));
    }
    Ok(CompiledSong {
        tempo: song.tempo,
        lead: compile_track(&song.lead, &format!("{name}.lead"), parse_note)?,
        harm: compile_track(&song.harm, &format!("{name}.harm"), parse_note)?,
        bass: compile_track(&song.bass, &format!("{name}.bass"), parse_note)?,
        drum: compile_track(&song.drum, &format!("{name}.drum"), parse_drum)?,
    })
}

fn compile_jingle(tokens: &[String], label: &str) -> Result<Vec<u8>, String> {
    if tokens.is_empty() || tokens.len() > 16 {
        return Err(format!("jingle '{label}' must have 1..=16 notes, got {}", tokens.len()));
    }
    let mut out = Vec::with_capacity(tokens.len() + 1);
    for (i, tok) in tokens.iter().enumerate() {
        out.push(parse_note(tok).map_err(|e| format!("jingle '{label}' note {}: {e}", i + 1))?);
    }
    out.push(0xFF);
    Ok(out)
}

fn vec_s(s: &str) -> Vec<String> {
    s.split_whitespace().map(String::from).collect()
}

fn make_song(tempo: u8, lead: &str, harm: &str, bass: &str, drum: &str) -> SongSpec {
    SongSpec {
        tempo,
        lead: vec_s(lead),
        harm: vec_s(harm),
        bass: vec_s(bass),
        drum: vec_s(drum),
    }
}

/// Built-in 64-step A/B 3-song packs (`main`, `alt`, `boss`) per genre.
pub fn default_music_for_genre(genre: &str) -> MusicSpec {
    match crate::engine::map_genre(genre) {
        "football" => MusicSpec {
            main: make_song(
                6,
                "C5 - C5 G4 A4 - G4 F4 E4 - F4 G4 A4 - - - D5 - D5 A4 B4 - A4 G4 F4 - G4 A4 G4 - - - \
                 E5 - D5 C5 G5 - E5 C5 F5 - E5 D5 C5 - - - G4 - A4 B4 C5 - D5 E5 D5 - B4 G4 C5 - - -",
                "C4 G4 E4 G4 C4 G4 E4 G4 F4 C5 A4 C5 F4 C5 A4 C5 D4 A4 F4 A4 D4 A4 F4 A4 G4 D5 B4 D5 G4 D5 B4 D5 \
                 C4 G4 E4 G4 C4 G4 E4 G4 F4 C5 A4 C5 C4 G4 E4 G4 G4 D5 B4 D5 C4 G4 E4 G4 G4 D5 B4 D5 C4 G4 E4 G4",
                "C3 - G3 - C3 - G3 - F3 - C4 - F3 - C4 - D3 - A3 - D3 - A3 - G3 - D4 - G3 - D4 - \
                 C3 - G3 - E3 - C4 - F3 - C4 - C3 - G3 - G3 - D4 - C3 - G3 - G3 - D4 - C3 - - -",
                "K H S H K K S H K H S H K S S H K H S H K K S H K H S H K S S S \
                 K H S H K K S H K H S H K S S H K H S H K K S H K S K S K S S H",
            ),
            alt: Some(make_song(
                6,
                "F5 - E5 D5 C5 - D5 E5 F5 - C5 A4 F4 - - - Bb4 - C5 D5 F5 - D5 C5 Bb4 - D5 C5 G4 - - - \
                 C5 - D5 E5 F5 - E5 D5 C5 - A4 F4 G4 - - - C5 - Bb4 A4 Bb4 - C5 D5 C5 - A4 G4 F4 - - -",
                "F4 C5 A4 C5 F4 C5 A4 C5 F4 C5 A4 C5 F4 C5 A4 C5 Bb3 F4 D4 F4 Bb3 F4 D4 F4 C4 G4 E4 G4 C4 G4 E4 G4 \
                 F4 C5 A4 C5 F4 C5 A4 C5 F4 C5 A4 C5 C4 G4 E4 G4 F4 C5 A4 C5 Bb3 F4 D4 F4 C4 G4 E4 G4 F4 C5 A4 C5",
                "F3 - C4 - F3 - C4 - F3 - C4 - F3 - C4 - Bb3 - F3 - Bb3 - F3 - C3 - G3 - C3 - G3 - \
                 F3 - C4 - F3 - C4 - F3 - C4 - C3 - G3 - F3 - C4 - Bb3 - F3 - C3 - G3 - F3 - - -",
                "K H S H K K S H K H S H K S S H K H S H K K S H K H S H K S S S \
                 K H S H K K S H K H S H K S S H K H S H K K S H K S K S K S S H",
            )),
            boss: Some(make_song(
                5,
                "G4 - B4 D5 G5 - F5 D5 C5 - D5 E5 D5 - - - G4 - B4 D5 G5 - G5 G5 F5 - E5 D5 C5 - - - \
                 E5 - F5 G5 G5 - G5 F5 E5 - D5 C5 D5 - - - G5 - F5 E5 D5 - C5 B4 C5 - D5 B4 G4 - - -",
                "G3 D4 B3 D4 G3 D4 B3 D4 C4 G4 E4 G4 G3 D4 B3 D4 G3 D4 B3 D4 G3 D4 B3 D4 F3 C4 A3 C4 C4 G4 E4 G4 \
                 C4 G4 E4 G4 F3 C4 A3 C4 C4 G4 E4 G4 G3 D4 B3 D4 G3 D4 B3 D4 F3 C4 A3 C4 C4 G4 E4 G4 G3 D4 B3 D4",
                "G3 G3 D4 G3 G3 G3 D4 G3 C3 C3 G3 C3 G3 - - - G3 G3 D4 G3 G3 G3 D4 G3 F3 F3 C4 F3 C3 - - - \
                 C3 C3 G3 C3 F3 F3 C4 F3 C3 C3 G3 C3 G3 - - - G3 G3 D4 G3 F3 F3 C4 F3 G3 G3 D4 G3 G3 - - -",
                "K S K S K H S S K S K S K S S S K S K S K H S S K S K S K S K S \
                 K K S H K K S H K S K S K S S S K K S H K K S H K S K S K S S S",
            )),
            win_jingle: Some(vec_s("C4 E4 G4 C5 G4 C5")),
            die_jingle: Some(vec_s("G4 F4 E4 C4")),
        },
        "basketball" => MusicSpec {
            main: make_song(
                6,
                "E5 - G5 - E5 D5 C5 - A4 - C5 E5 D5 - - - G5 - G5 - G5 E5 D5 - C5 - D5 E5 C5 - - - \
                 A4 - C5 E5 G5 - E5 C5 D5 - F5 E5 D5 - - - E5 - G5 G5 G5 - E5 D5 C5 - D5 E5 C5 - - -",
                "C4 E4 G4 E4 C4 E4 G4 E4 A3 C4 E4 C4 G3 B3 D4 B3 C4 E4 G4 E4 C4 E4 G4 E4 F3 A3 C4 A3 G3 B3 D4 B3 \
                 A3 C4 E4 C4 C4 E4 G4 E4 D4 F4 A4 F4 G3 B3 D4 B3 C4 E4 G4 E4 A3 C4 E4 C4 G3 B3 D4 B3 C4 E4 G4 E4",
                "C3 C3 - G3 C3 - E3 G3 A3 A3 - E4 G3 - D4 - C3 C3 - G3 C3 - E3 G3 F3 F3 - C4 G3 - D4 - \
                 A3 A3 - E4 C3 - G3 - D3 D3 - A3 G3 - D4 - C3 C3 - G3 A3 - E4 - G3 - D4 - C3 - - -",
                "K H S H K H S H K K S H K H S H K H S H K H S H K K S H K S S H \
                 K H S H K H S H K K S H K H S H K H S H K H S H K S K S K S S H",
            ),
            alt: Some(make_song(
                6,
                "D5 - F5 - D5 C5 Bb4 - G4 - Bb4 D5 C5 - - - F5 - G5 - F5 D5 C5 - Bb4 - C5 D5 Bb4 - - - \
                 G4 - Bb4 D5 F5 - D5 Bb4 C5 - Eb5 D5 C5 - - - D5 - F5 G5 F5 - D5 C5 Bb4 - C5 D5 Bb4 - - -",
                "Bb3 D4 F4 D4 Bb3 D4 F4 D4 G3 Bb3 D4 Bb3 F3 A3 C4 A3 Bb3 D4 F4 D4 Bb3 D4 F4 D4 Eb3 G3 Bb3 G3 F3 A3 C4 A3 \
                 G3 Bb3 D4 Bb3 Bb3 D4 F4 D4 C4 Eb4 G4 Eb4 F3 A3 C4 A3 Bb3 D4 F4 D4 G3 Bb3 D4 Bb3 F3 A3 C4 A3 Bb3 D4 F4 D4",
                "Bb3 Bb3 - F3 Bb3 - D3 F3 G3 G3 - D4 F3 - C4 - Bb3 Bb3 - F3 Bb3 - D3 F3 Eb3 Eb3 - Bb3 F3 - C4 - \
                 G3 G3 - D4 Bb3 - F3 - C3 C3 - G3 F3 - C4 - Bb3 Bb3 - F3 G3 - D4 - F3 - C4 - Bb3 - - -",
                "K H S H K H S H K K S H K H S H K H S H K H S H K K S H K S S H \
                 K H S H K H S H K K S H K H S H K H S H K H S H K S K S K S S H",
            )),
            boss: Some(make_song(
                5,
                "A4 - C5 E5 G5 - G5 E5 D5 - E5 G5 E5 - - - C5 - D5 E5 G5 - E5 D5 C5 - B4 A4 G4 - - - \
                 A4 - C5 D5 E5 - D5 C5 D5 - E5 G5 G5 - - - E5 - D5 C5 A4 - C5 D5 E5 - D5 B4 A4 - - -",
                "A3 E4 C4 E4 A3 E4 C4 E4 G3 D4 B3 D4 E4 B4 G4 B4 C4 G4 E4 G4 G3 D4 B3 D4 F3 C4 A3 C4 E4 B4 G4 B4 \
                 A3 E4 C4 E4 F3 C4 A3 C4 G3 D4 B3 D4 A3 E4 C4 E4 E4 B4 G4 B4 D4 A4 F4 A4 E4 B4 G4 B4 A3 E4 C4 E4",
                "A3 A3 E4 A3 A3 A3 E4 A3 G3 G3 D4 G3 E3 - - - C3 C3 G3 C3 G3 G3 D4 G3 F3 F3 C4 F3 E3 - - - \
                 A3 A3 E4 A3 F3 F3 C4 F3 G3 G3 D4 G3 A3 - - - E3 E3 B3 E3 D3 D3 A3 D3 E3 E3 B3 E3 A3 - - -",
                "K S K S K H S S K S K S K S S S K S K S K H S S K S K S K S K S \
                 K K S H K K S H K S K S K S S S K K S H K K S H K S K S K S S S",
            )),
            win_jingle: Some(vec_s("C4 F4 A4 C5 F5")),
            die_jingle: Some(vec_s("A4 G4 E4 D4")),
        },
        "fighting" => MusicSpec {
            main: make_song(
                6,
                "A4 - C5 D5 E5 - D5 C5 B4 - C5 D5 E5 - - - A4 - C5 E5 G5 - E5 D5 C5 - B4 A4 E4 - - - \
                 E5 - F5 E5 D5 - C5 B4 C5 - D5 C5 B4 - A4 - A4 - C5 D5 E5 - D5 C5 B4 - G4 A4 A4 - - -",
                "A3 E4 C4 E4 A3 E4 C4 E4 G3 D4 B3 D4 E4 B4 G4 B4 A3 E4 C4 E4 C4 G4 E4 G4 G3 D4 B3 D4 E4 B4 G4 B4 \
                 E4 B4 G4 B4 D4 A4 F4 A4 C4 G4 E4 G4 G3 D4 B3 D4 A3 E4 C4 E4 C4 G4 E4 G4 G3 D4 B3 D4 A3 E4 C4 E4",
                "A3 A3 E4 A3 A3 A3 E4 A3 G3 G3 D4 G3 E3 E3 B3 E3 A3 A3 E4 A3 C3 C3 G3 C3 G3 G3 D4 G3 E3 - - - \
                 E3 E3 B3 E3 D3 D3 A3 D3 C3 C3 G3 C3 G3 G3 D4 G3 A3 A3 E4 A3 C3 C3 G3 C3 G3 G3 D4 G3 A3 - - -",
                "K H S H K K S H K H S H K S S H K H S H K K S H K H S H K S S S \
                 K H S H K K S H K H S H K S S H K H S H K K S H K S K S K S S H",
            ),
            alt: Some(make_song(
                6,
                "E4 - G4 A4 B4 - A4 G4 F#4 - G4 A4 B4 - - - E4 - G4 B4 D5 - B4 A4 G4 - F#4 E4 B3 - - - \
                 B4 - C5 B4 A4 - G4 F#4 G4 - A4 G4 F#4 - E4 - E4 - G4 A4 B4 - A4 G4 F#4 - D4 E4 E4 - - -",
                "E4 B4 G4 B4 E4 B4 G4 B4 D4 A4 F#4 A4 B3 F#4 D4 F#4 E4 B4 G4 B4 G4 D5 B4 D5 D4 A4 F#4 A4 B3 F#4 D4 F#4 \
                 B3 F#4 D4 F#4 A3 E4 C4 E4 G3 D4 B3 D4 D4 A4 F#4 A4 E4 B4 G4 B4 G4 D5 B4 D5 D4 A4 F#4 A4 E4 B4 G4 B4",
                "E3 E3 B3 E3 E3 E3 B3 E3 D3 D3 A3 D3 B3 B3 F#4 B3 E3 E3 B3 E3 G3 G3 D4 G3 D3 D3 A3 D3 B3 - - - \
                 B3 B3 F#4 B3 A3 A3 E4 A3 G3 G3 D4 G3 D3 D3 A3 D3 E3 E3 B3 E3 G3 G3 D4 G3 D3 D3 A3 D3 E3 - - -",
                "K H S H K K S H K H S H K S S H K H S H K K S H K H S H K S S S \
                 K H S H K K S H K H S H K S S H K H S H K K S H K S K S K S S H",
            )),
            boss: Some(make_song(
                5,
                "D4 - F4 G4 Ab4 - G4 F4 E4 - G4 Ab4 A4 - - - D4 - F4 A4 D5 - C5 Bb4 A4 - G4 F4 D4 - - - \
                 A4 - Bb4 A4 G4 - F4 E4 F4 - G4 F4 E4 - D4 - D4 - F4 A4 C5 - Bb4 A4 G4 - F4 D4 D4 - - -",
                "D4 A4 F4 A4 Ab3 Eb4 C4 Eb4 E4 B4 G4 B4 A3 E4 C4 E4 D4 A4 F4 A4 Bb3 F4 D4 F4 A3 E4 C4 E4 D4 A4 F4 A4 \
                 A3 E4 C4 E4 G3 D4 Bb3 D4 F3 C4 A3 C4 E4 B4 G4 B4 D4 A4 F4 A4 Bb3 F4 D4 F4 A3 E4 C4 E4 D4 A4 F4 A4",
                "D3 D3 - D3 Ab3 Ab3 - Ab3 E3 E3 - E3 A3 A3 - A3 D3 D3 - D3 Bb3 Bb3 - Bb3 A3 A3 - A3 D3 - - - \
                 A3 A3 - A3 G3 G3 - G3 F3 F3 - F3 E3 E3 - E3 D3 D3 - D3 Bb3 Bb3 - Bb3 A3 - A3 - D3 - - -",
                "K S K S K H S S K S K S K S S S K S K S K H S S K S K S K S K S \
                 K K S H K K S H K S K S K S S S K K S H K K S H K S K S K S S S",
            )),
            win_jingle: Some(vec_s("A4 C5 E5 A4 C5 E5")),
            die_jingle: Some(vec_s("E4 D4 C4 B3 A3")),
        },
        "racing" | "pseudo3d" => MusicSpec {
            main: make_song(
                6,
                "C5 - G4 C5 D5 - E5 D5 C5 - A4 G4 E4 - G4 - C5 - G4 C5 E5 - D5 C5 D5 - C5 B4 G4 - - - \
                 E5 - D5 C5 G5 - E5 D5 C5 - D5 E5 D5 - G4 - C5 - D5 E5 G5 - E5 D5 C5 - B4 C5 C5 - - -",
                "C4 G4 E4 G4 C4 G4 E4 G4 F4 C5 A4 C5 G4 D5 B4 D5 C4 G4 E4 G4 A4 E5 C5 E5 G4 D5 B4 D5 G4 D5 B4 D5 \
                 C4 G4 E4 G4 G4 D5 B4 D5 A4 E5 C5 E5 G4 D5 B4 D5 F4 C5 A4 C5 G4 D5 B4 D5 C4 G4 E4 G4 C4 G4 E4 G4",
                "C3 C3 G3 C3 C3 C3 G3 C3 F3 F3 C4 F3 G3 G3 D4 G3 C3 C3 G3 C3 A3 A3 E4 A3 G3 G3 D4 G3 G3 - - - \
                 C3 C3 G3 C3 G3 G3 D4 G3 A3 A3 E4 A3 G3 G3 D4 G3 F3 F3 C4 F3 G3 G3 D4 G3 C3 C3 G3 C3 C3 - - -",
                "K H S H K K S H K H S H K S S H K H S H K K S H K H S H K S S S \
                 K H S H K K S H K H S H K S S H K H S H K K S H K S K S K S S H",
            ),
            alt: Some(make_song(
                6,
                "D5 - A4 D5 E5 - F5 E5 D5 - Bb4 A4 F4 - A4 - D5 - A4 D5 F5 - E5 D5 E5 - D5 C5 A4 - - - \
                 F5 - E5 D5 A4 - D5 E5 F5 - E5 D5 E5 - A4 - D5 - E5 F5 G5 - F5 E5 D5 - C5 D5 D5 - - -",
                "D4 A4 F4 A4 D4 A4 F4 A4 G4 D5 Bb4 D5 A4 E5 C5 E5 D4 A4 F4 A4 Bb3 F4 D4 F4 A3 E4 C4 E4 A3 E4 C4 E4 \
                 D4 A4 F4 A4 A3 E4 C4 E4 Bb3 F4 D4 F4 A3 E4 C4 E4 G3 D4 Bb3 D4 A3 E4 C4 E4 D4 A4 F4 A4 D4 A4 F4 A4",
                "D3 D3 A3 D3 D3 D3 A3 D3 G3 G3 D4 G3 A3 A3 E4 A3 D3 D3 A3 D3 Bb3 Bb3 F4 Bb3 A3 A3 E4 A3 A3 - - - \
                 D3 D3 A3 D3 A3 A3 E4 A3 Bb3 Bb3 F4 Bb3 A3 A3 E4 A3 G3 G3 D4 G3 A3 A3 E4 A3 D3 D3 A3 D3 D3 - - -",
                "K H S H K K S H K H S H K S S H K H S H K K S H K H S H K S S S \
                 K H S H K K S H K H S H K S S H K H S H K K S H K S K S K S S H",
            )),
            boss: Some(make_song(
                5,
                "E5 - B4 E5 F5 - E5 D5 C5 - D5 E5 B4 - - - E5 - B4 E5 G5 - F5 E5 D5 - C5 B4 E5 - - - \
                 G5 - F5 E5 D5 - E5 F5 E5 - D5 C5 B4 - - - E5 - D5 C5 B4 - C5 D5 E5 - B4 E5 E5 - - -",
                "E4 B4 G4 B4 E4 B4 G4 B4 C4 G4 E4 G4 B3 F#4 D4 F#4 E4 B4 G4 B4 G4 D5 B4 D5 D4 A4 F#4 A4 E4 B4 G4 B4 \
                 G4 D5 B4 D5 D4 A4 F#4 A4 C4 G4 E4 G4 B3 F#4 D4 F#4 E4 B4 G4 B4 B3 F#4 D4 F#4 E4 B4 G4 B4 E4 B4 G4 B4",
                "E3 E3 B3 E3 E3 E3 B3 E3 C3 C3 G3 C3 B3 B3 F#4 B3 E3 E3 B3 E3 G3 G3 D4 G3 D3 D3 A3 D3 E3 - - - \
                 G3 G3 D4 G3 D3 D3 A3 D3 C3 C3 G3 C3 B3 B3 F#4 B3 E3 E3 B3 E3 B3 B3 F#4 B3 E3 E3 B3 E3 E3 - - -",
                "K S K S K H S S K S K S K S S S K S K S K H S S K S K S K S K S \
                 K K S H K K S H K S K S K S S S K K S H K K S H K S K S K S S S",
            )),
            win_jingle: Some(vec_s("C4 E4 G4 C5 E5 G5")),
            die_jingle: Some(vec_s("G4 F4 E4 D4 C4")),
        },
        "shmup" => MusicSpec {
            main: make_song(
                7,
                "E4 - G4 B4 E5 - D5 B4 C5 - B4 A4 G4 - F#4 - E4 - G4 B4 D5 - C5 B4 A4 - G4 F#4 E4 - - - \
                 G4 - B4 E5 G5 - E5 D5 E5 - D5 C5 B4 - A4 - G4 - A4 B4 C5 - B4 A4 G4 - F#4 E4 E4 - - -",
                "E4 B4 G4 B4 E4 B4 G4 B4 C4 G4 E4 G4 D4 A4 F#4 A4 E4 B4 G4 B4 E4 B4 G4 B4 A3 E4 C4 E4 B3 F#4 D4 F#4 \
                 G4 D5 B4 D5 E4 B4 G4 B4 C4 G4 E4 G4 B3 F#4 D4 F#4 G4 D5 B4 D5 C4 G4 E4 G4 B3 F#4 D4 F#4 E4 B4 G4 B4",
                "E3 - E3 - E3 - E3 - C3 - C3 - D3 - D3 - E3 - E3 - E3 - E3 - A3 - A3 - B3 - B3 - \
                 G3 - G3 - E3 - E3 - C3 - C3 - B3 - B3 - G3 - G3 - C3 - C3 - B3 - B3 - E3 - E3 -",
                "K H S H K H S H K H S H K S H S K H S H K H S H K H S H K S S H \
                 K H S H K H S H K H S H K S H S K H S H K S K S K H S H K S S H",
            ),
            alt: Some(make_song(
                7,
                "G4 - Bb4 D5 F5 - Eb5 D5 C5 - D5 Eb5 D5 - Bb4 - G4 - Bb4 D5 Eb5 - D5 C5 Bb4 - A4 G4 G4 - - - \
                 D5 - Eb5 F5 G5 - F5 Eb5 D5 - C5 Bb4 A4 - F#4 - G4 - Bb4 D5 F5 - Eb5 C5 D5 - Bb4 A4 G4 - - -",
                "G4 D5 Bb4 D5 G4 D5 Bb4 D5 C4 G4 Eb4 G4 D4 A4 F#4 A4 G4 D5 Bb4 D5 Eb4 Bb4 G4 Bb4 F4 C5 A4 C5 G4 D5 Bb4 D5 \
                 D4 A4 F#4 A4 G4 D5 Bb4 D5 C4 G4 Eb4 G4 D4 A4 F#4 A4 G4 D5 Bb4 D5 Eb4 Bb4 G4 Bb4 D4 A4 F#4 A4 G4 D5 Bb4 D5",
                "G3 - G3 - G3 - G3 - C3 - C3 - D3 - D3 - G3 - G3 - Eb3 - Eb3 - F3 - F3 - G3 - G3 - \
                 D3 - D3 - G3 - G3 - C3 - C3 - D3 - D3 - G3 - G3 - Eb3 - Eb3 - D3 - D3 - G3 - G3 -",
                "K H S H K K S H K H S H K S H S K H S H K K S H K H S H K S S H \
                 K H S H K K S H K H S H K S H S K H S H K K S H K S H S K S S H",
            )),
            boss: Some(make_song(
                5,
                "E4 - F4 E4 B4 - Bb4 A4 G4 - Ab4 G4 E4 - - - E4 - F4 E4 C5 - B4 A4 G4 - F#4 E4 F#4 - - - \
                 B4 - C5 B4 E5 - Eb5 D5 C5 - B4 A4 G4 - F#4 - E4 - G4 B4 E5 - D5 C5 B4 - A4 G4 F#4 - E4 -",
                "E4 B4 E4 B4 F4 C5 F4 C5 E4 B4 E4 B4 Eb4 Bb4 Eb4 Bb4 E4 B4 E4 B4 C4 G4 C4 G4 D4 A4 D4 A4 B3 F#4 B3 F#4 \
                 B3 F#4 B3 F#4 C4 G4 C4 G4 A3 E4 A3 E4 B3 F#4 B3 F#4 E4 B4 E4 B4 C4 G4 C4 G4 B3 F#4 B3 F#4 E4 B4 E4 B4",
                "E3 E3 F3 E3 E3 E3 G3 F3 E3 E3 F3 E3 D3 D3 Eb3 D3 E3 E3 F3 E3 C3 C3 D3 C3 B3 B3 C3 B3 B3 - - - \
                 B3 B3 C3 B3 C3 C3 D3 C3 A3 A3 Bb3 A3 B3 B3 C3 B3 E3 E3 F3 E3 C3 C3 D3 C3 B3 - B3 - E3 - - -",
                "K S K S K H S S K S K S K S S H K S K S K H S S K S K S K S K S \
                 K K S H K K S H K S K S K S S S K K S H K K S H K S K S K S S S",
            )),
            win_jingle: Some(vec_s("E4 G4 B4 E5 G5")),
            die_jingle: Some(vec_s("B4 A4 G4 E4")),
        },
        "top-down" => MusicSpec {
            main: make_song(
                10,
                "D4 - F4 A4 C5 - B4 A4 G4 - F4 E4 F4 - - - D4 - F4 A4 D5 - C5 B4 A4 - G4 F4 E4 - - - \
                 A4 - B4 C5 D5 - C5 B4 C5 - B4 A4 G4 - F4 - E4 - G4 B4 C5 - B4 A4 G4 - F4 E4 D4 - - -",
                "D4 A4 F4 A4 D4 A4 F4 A4 C4 G4 E4 G4 D4 A4 F4 A4 D4 A4 F4 A4 Bb3 F4 D4 F4 C4 G4 E4 G4 A3 E4 C4 E4 \
                 A3 E4 C4 E4 D4 A4 F4 A4 C4 G4 E4 G4 G3 D4 B3 D4 E4 B4 G4 B4 C4 G4 E4 G4 A3 E4 C4 E4 D4 A4 F4 A4",
                "D3 - - - D3 - - - C3 - - - D3 - - - D3 - - - Bb3 - - - C3 - - - A3 - - - \
                 A3 - - - D3 - - - C3 - - - G3 - - - E3 - - - C3 - - - A3 - - - D3 - - -",
                "K - H - S - H - K - H - S - H - K - H - S - H - K - H S - H S - \
                 K - H - S - H - K - H - S - H - K - H - S - H - K - S - H S - -",
            ),
            alt: Some(make_song(
                10,
                "E4 - F4 G4 A4 - G4 F4 E4 - D4 E4 F4 - - - E4 - G4 B4 C5 - B4 A4 G4 - F4 E4 D4 - - - \
                 B4 - C5 B4 A4 - G4 F4 G4 - A4 G4 F4 - - - E4 - F4 G4 A4 - G4 F4 E4 - D4 C4 E4 - - -",
                "E4 B4 G4 B4 F4 C5 A4 C5 E4 B4 G4 B4 D4 A4 F4 A4 E4 B4 G4 B4 C4 G4 E4 G4 D4 A4 F4 A4 E4 B4 G4 B4 \
                 B3 F#4 D4 F#4 A3 E4 C4 E4 G3 D4 B3 D4 F3 C4 A3 C4 E4 B4 G4 B4 F4 C5 A4 C5 D4 A4 F4 A4 E4 B4 G4 B4",
                "E3 - - - F3 - - - E3 - - - D3 - - - E3 - - - C3 - - - D3 - - - E3 - - - \
                 B3 - - - A3 - - - G3 - - - F3 - - - E3 - - - F3 - - - D3 - - - E3 - - -",
                "K - - H S - - H K - - H S - H - K - - H S - - H K - H - S - S - \
                 K - - H S - - H K - - H S - H - K - - H S - - H K - S - S - H -",
            )),
            boss: Some(make_song(
                7,
                "D4 - F4 G4 Ab4 - G4 F4 E4 - G4 Ab4 A4 - - - D4 - F4 A4 C5 - B4 A4 G4 - F4 E4 D4 - - - \
                 A4 - Bb4 C5 D5 - C5 Bb4 A4 - G4 F4 E4 - - - F4 - G4 A4 Bb4 - A4 G4 F4 - E4 D4 D4 - - -",
                "D4 A4 F4 A4 Ab3 Eb4 C4 Eb4 E4 B4 G4 B4 A3 E4 C4 E4 D4 A4 F4 A4 C4 G4 E4 G4 Bb3 F4 D4 F4 A3 E4 C4 E4 \
                 A3 E4 C4 E4 D4 A4 F4 A4 G3 D4 Bb3 D4 A3 E4 C4 E4 F4 C5 A4 C5 Bb3 F4 D4 F4 A3 E4 C4 E4 D4 A4 F4 A4",
                "D3 - D3 - Ab3 - Ab3 - E3 - E3 - A3 - A3 - D3 - D3 - C3 - C3 - Bb3 - Bb3 - A3 - A3 - \
                 A3 - A3 - D3 - D3 - G3 - G3 - A3 - A3 - F3 - F3 - Bb3 - Bb3 - A3 - A3 - D3 - D3 -",
                "K H S H K H S S K H S H K S S H K H S H K H S S K H S H K S S H \
                 K K S H K H S S K K S H K S S H K K S H K H S S K S K S K S S H",
            )),
            win_jingle: Some(vec_s("D4 F4 A4 D5 F5")),
            die_jingle: Some(vec_s("A4 G4 F4 D4")),
        },
        _ => MusicSpec {
            main: make_song(
                8,
                "C4 - Eb4 G4 Bb4 - Ab4 G4 F4 - G4 Ab4 G4 - Eb4 - C4 - Eb4 G4 C5 - Bb4 Ab4 G4 - F4 Eb4 D4 - - - \
                 G4 - Ab4 Bb4 C5 - Bb4 Ab4 G4 - F4 Eb4 F4 - G4 - Eb4 - G4 Bb4 D5 - C5 Bb4 Ab4 - G4 F4 C4 - - -",
                "C4 G4 Eb4 G4 C4 G4 Eb4 G4 F3 C4 Ab3 C4 G3 D4 B3 D4 C4 G4 Eb4 G4 Ab3 Eb4 C4 Eb4 Bb3 F4 D4 F4 G3 D4 B3 D4 \
                 G3 D4 B3 D4 C4 G4 Eb4 G4 F3 C4 Ab3 C4 Bb3 F4 D4 F4 Eb4 Bb4 G4 Bb4 Ab3 Eb4 C4 Eb4 G3 D4 B3 D4 C4 G4 Eb4 G4",
                "C3 - C3 - C3 - C3 - F3 - F3 - G3 - G3 - C3 - C3 - Ab3 - Ab3 - Bb3 - Bb3 - G3 - G3 - \
                 G3 - G3 - C3 - C3 - F3 - F3 - Bb3 - Bb3 - Eb3 - Eb3 - Ab3 - Ab3 - G3 - G3 - C3 - C3 -",
                "K - H - S - H - K - H - S - H - K - H - S - H - K - S - H S - H \
                 K - H - S - H - K - H - S - H - K - H - S - H - K - S - K S - H",
            ),
            alt: Some(make_song(
                9,
                "A4 - B4 C5 E5 - D5 C5 B4 - C5 D5 C5 - A4 - A4 - C5 E5 G5 - F5 E5 D5 - C5 B4 E5 - - - \
                 F4 - G4 A4 C5 - B4 A4 G4 - A4 B4 C5 - - - E4 - G4 B4 D5 - C5 B4 A4 - G4 F4 E4 - - -",
                "A3 E4 C4 E4 A3 E4 C4 E4 G3 D4 B3 D4 A3 E4 C4 E4 A3 E4 C4 E4 C4 G4 E4 G4 D4 A4 F4 A4 E4 B4 G4 B4 \
                 F3 C4 A3 C4 F3 C4 A3 C4 G3 D4 B3 D4 C4 G4 E4 G4 E4 B4 G4 B4 D4 A4 F4 A4 G3 D4 B3 D4 E4 B4 G4 B4",
                "A3 - - - A3 - - - G3 - - - A3 - - - A3 - - - C3 - - - D3 - - - E3 - - - \
                 F3 - - - F3 - - - G3 - - - C3 - - - E3 - - - D3 - - - G3 - - - E3 - - -",
                "K - H - S - H - K - H - S - H - K - H - S - H - K - H - S - H S \
                 K - H - S - H - K - H - S - H - K - H - S - H - K - S - S - H -",
            )),
            boss: Some(make_song(
                6,
                "D4 - F4 A4 D5 - C5 Bb4 A4 - G4 F4 E4 - - - D4 - F4 G4 A4 - G4 F4 E4 - F4 G4 A4 - - - \
                 Bb4 - A4 G4 F4 - G4 A4 Bb4 - C5 Bb4 A4 - - - D5 - C5 Bb4 A4 - G4 F4 E4 - G4 F4 D4 - - -",
                "D4 A4 F4 A4 D4 A4 F4 A4 C4 G4 E4 G4 A3 E4 C4 E4 D4 A4 F4 A4 Bb3 F4 D4 F4 A3 E4 C4 E4 A3 E4 C4 E4 \
                 Bb3 F4 D4 F4 F3 C4 A3 C4 G3 D4 Bb3 D4 A3 E4 C4 E4 D4 A4 F4 A4 C4 G4 E4 G4 A3 E4 C4 E4 D4 A4 F4 A4",
                "D3 D3 - D3 D3 D3 - D3 C3 C3 - C3 A3 A3 - A3 D3 D3 - D3 Bb3 Bb3 - Bb3 A3 A3 - A3 A3 - - - \
                 Bb3 Bb3 - Bb3 F3 F3 - F3 G3 G3 - G3 A3 A3 - A3 D3 D3 - D3 C3 C3 - C3 A3 - A3 - D3 - - -",
                "K H S H K K S H K H S H K S S H K H S H K K S H K H S H K S S H \
                 K K S H K H S S K K S H K S S H K K S H K H S S K S K S K S S H",
            )),
            win_jingle: Some(vec_s("C4 Eb4 G4 C5 Eb5")),
            die_jingle: Some(vec_s("G4 F4 Eb4 C4")),
        },
    }
}

pub fn compile_music(spec: &MusicSpec, fallback_genre: &str) -> Result<CompiledMusic, String> {
    let def = default_music_for_genre(fallback_genre);
    let main = compile_song(&spec.main, "main")?;
    let alt = compile_song(spec.alt.as_ref().unwrap_or(&spec.main), "alt")?;
    let boss = compile_song(spec.boss.as_ref().unwrap_or(&spec.main), "boss")?;
    let win_toks = spec.win_jingle.as_ref().unwrap_or_else(|| def.win_jingle.as_ref().unwrap());
    let die_toks = spec.die_jingle.as_ref().unwrap_or_else(|| def.die_jingle.as_ref().unwrap());
    let win_jingle = compile_jingle(win_toks, "win_jingle")?;
    let die_jingle = compile_jingle(die_toks, "die_jingle")?;
    let oneup_jingle = vec![11, 14, 17, 22, 0xFF]; // C4 E4 G4 C5
    Ok(CompiledMusic {
        songs: [main, alt, boss],
        win_jingle,
        die_jingle,
        oneup_jingle,
    })
}

fn fmt_bytes(out: &mut String, label: &str, data: &[u8]) {
    let _ = writeln!(out, "{label}:");
    for chunk in data.chunks(16) {
        out.push_str("    .byte ");
        for (i, b) in chunk.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            let _ = write!(out, "${b:02X}");
        }
        out.push('\n');
    }
}

pub fn emit_music_inc(spec: &MusicSpec, genre: &str) -> Result<String, String> {
    let cm = compile_music(spec, genre)?;
    let mut s = String::with_capacity(4096);
    fmt_bytes(&mut s, "NOTE_LO", &NOTE_LO);
    fmt_bytes(&mut s, "NOTE_HI", &NOTE_HI);
    let tempos = [cm.songs[0].tempo, cm.songs[1].tempo, cm.songs[2].tempo];
    fmt_bytes(&mut s, "SONG_TEMPO", &tempos);
    for (label, prefix, hi) in [
        ("SONG_LEAD_LO", "LEAD", false),
        ("SONG_LEAD_HI", "LEAD", true),
        ("SONG_HARM_LO", "HARM", false),
        ("SONG_HARM_HI", "HARM", true),
        ("SONG_BASS_LO", "BASS", false),
        ("SONG_BASS_HI", "BASS", true),
        ("SONG_DRUM_LO", "DRUM", false),
        ("SONG_DRUM_HI", "DRUM", true),
    ] {
        let op = if hi { '>' } else { '<' };
        let _ = writeln!(s, "{label}: .byte {op}SONG_0_{prefix}, {op}SONG_1_{prefix}, {op}SONG_2_{prefix}");
    }
    for (i, song) in cm.songs.iter().enumerate() {
        fmt_bytes(&mut s, &format!("SONG_{i}_LEAD"), &song.lead);
        fmt_bytes(&mut s, &format!("SONG_{i}_HARM"), &song.harm);
        fmt_bytes(&mut s, &format!("SONG_{i}_BASS"), &song.bass);
        fmt_bytes(&mut s, &format!("SONG_{i}_DRUM"), &song.drum);
    }
    fmt_bytes(&mut s, "JINGLE_WIN", &cm.win_jingle);
    fmt_bytes(&mut s, "JINGLE_DIE", &cm.die_jingle);
    fmt_bytes(&mut s, "JINGLE_1UP", &cm.oneup_jingle);
    Ok(s)
}


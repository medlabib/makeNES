//! Storytelling compiler: multi-page word-wrapped dialogue, NPC pointer tables,
//! 64-bit story flags, between-stage cutscenes, and multi-ending variants.
use crate::art;
use crate::spec::GameSpec;
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;

pub const DIALOG_BOX_WIDTH: usize = 26;
pub const DIALOG_BOX_LINES: usize = 3;
pub const MAX_DIALOG_BYTES: usize = 240;
pub const MAX_DIALOGUES: usize = 16;
pub const MAX_CUTSCENES: usize = 16;
pub const MAX_ENDINGS: usize = 8;

/// Token bytes decoded by the 6502 multi-page dialogue & cutscene renderer.
pub const TOK_END: u8 = 0x00;
pub const TOK_NEWLINE: u8 = 0xFE;
pub const TOK_PAGE: u8 = 0xFD;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct DialogueEntry {
    /// Target room index (0..=7) or 255 (`$FF`) for any room.
    #[serde(default = "default_any_room")]
    pub room: u8,
    /// Optional 64-bit `story_flags` bit (0..=63) required for this line to match.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flag_req: Option<u8>,
    /// Optional 64-bit `story_flags` bit (0..=63) to set when this dialogue is read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flag_set: Option<u8>,
    pub text: String,
}

fn default_any_room() -> u8 {
    0xFF
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct CutsceneBeat {
    /// Stage cleared before showing this cutscene (`0` = opening intro before level 1, `1..=16` = after stage).
    pub after_level: u8,
    /// Optional already-set story flag required for this cutscene variant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flag_req: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker: Option<String>,
    /// Optional song index to trigger (0=main, 1=alt, 2=boss).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub song: Option<u8>,
    /// Optional 64-bit `story_flags` bit (0..=63) to set when this cutscene plays.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flag_set: Option<u8>,
    pub text: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct EndingVariant {
    /// Minimum score thousands digit (0..=9) required for this ending.
    #[serde(default)]
    pub min_score_thousands: u8,
    /// Optional 64-bit `story_flags` bit (0..=63) required for this ending.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flag_req: Option<u8>,
    pub text: String,
}

pub fn is_supported_glyph(c: char) -> bool {
    c == ' ' || art::FONT.iter().any(|(f, _)| *f == c)
}

pub fn validate_text_chars(text: &str, field: &str) -> Result<(), String> {
    if !text.chars().all(is_supported_glyph) {
        return Err(format!("{field} contains unsupported characters"));
    }
    Ok(())
}

/// Word-wrap `text` into pages of `lines_per_page` lines x `width` columns and encode with
/// `$FE` (newline), `$FD` (page break), and `$00` (end).
pub fn encode_wrapped_dialog(text: &str, width: usize, lines_per_page: usize) -> Result<Vec<u8>, String> {
    if width == 0 || lines_per_page == 0 {
        return Err("dialog width and lines_per_page must be >= 1".into());
    }
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err("dialog text must not be empty".into());
    }
    validate_text_chars(trimmed, "dialog text")?;

    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for word in trimmed.split_whitespace() {
        if word.len() > width {
            return Err(format!("word '{word}' exceeds dialog box width {width}"));
        }
        if cur.is_empty() {
            cur.push_str(word);
        } else if cur.len() + 1 + word.len() <= width {
            cur.push(' ');
            cur.push_str(word);
        } else {
            lines.push(cur);
            cur = word.to_string();
        }
    }
    lines.push(cur);

    let mut bytes = Vec::new();
    for (idx, line) in lines.iter().enumerate() {
        if idx > 0 {
            if idx % lines_per_page == 0 {
                bytes.push(TOK_PAGE);
            } else {
                bytes.push(TOK_NEWLINE);
            }
        }
        bytes.extend_from_slice(line.as_bytes());
    }
    bytes.push(TOK_END);
    if bytes.len() > MAX_DIALOG_BYTES {
        return Err(format!("encoded dialog is {} bytes, max {MAX_DIALOG_BYTES}", bytes.len()));
    }
    Ok(bytes)
}

fn validate_flag(flag: Option<u8>, label: &str) -> Result<u8, String> {
    match flag {
        None => Ok(0xFF),
        Some(f) if f < 64 => Ok(f),
        Some(f) => Err(format!("{label} flag index {f} out of range (0..=63)")),
    }
}

/// Validate all expanded storytelling fields on a `GameSpec`.
pub fn validate_story_spec(spec: &GameSpec) -> Result<(), String> {
    if spec.dialogues.len() > MAX_DIALOGUES {
        return Err(format!("at most {MAX_DIALOGUES} dialogues supported, got {}", spec.dialogues.len()));
    }
    for (i, d) in spec.dialogues.iter().enumerate() {
        if d.room != 0xFF && d.room >= 8 {
            return Err(format!("dialogue[{i}].room must be 0..=7 or 255, got {}", d.room));
        }
        validate_flag(d.flag_req, &format!("dialogue[{i}].flag_req"))?;
        validate_flag(d.flag_set, &format!("dialogue[{i}].flag_set"))?;
        encode_wrapped_dialog(&d.text, DIALOG_BOX_WIDTH, DIALOG_BOX_LINES)
            .map_err(|e| format!("dialogue[{i}]: {e}"))?;
    }

    if spec.cutscenes.len() > MAX_CUTSCENES {
        return Err(format!("at most {MAX_CUTSCENES} cutscenes supported, got {}", spec.cutscenes.len()));
    }
    for (i, c) in spec.cutscenes.iter().enumerate() {
        if c.after_level > 16 {
            return Err(format!("cutscene[{i}].after_level must be 0..=16, got {}", c.after_level));
        }
        if let Some(song) = c.song {
            if song > 2 {
                return Err(format!("cutscene[{i}].song must be 0..=2, got {song}"));
            }
        }
        validate_flag(c.flag_req, &format!("cutscene[{i}].flag_req"))?;
        if c.after_level == 0 && c.flag_req.is_some() {
            return Err(format!("cutscene[{i}].flag_req cannot be used for a new-game intro; flags start clear"));
        }
        validate_flag(c.flag_set, &format!("cutscene[{i}].flag_set"))?;
        if let Some(ref spk) = c.speaker {
            if spk.is_empty() || spk.chars().count() > DIALOG_BOX_WIDTH {
                return Err(format!("cutscene[{i}].speaker must be 1..={DIALOG_BOX_WIDTH} chars"));
            }
            validate_text_chars(spk, &format!("cutscene[{i}].speaker"))?;
        }
        encode_wrapped_dialog(&c.text, DIALOG_BOX_WIDTH, DIALOG_BOX_LINES)
            .map_err(|e| format!("cutscene[{i}]: {e}"))?;
    }

    if spec.endings.len() > MAX_ENDINGS {
        return Err(format!("at most {MAX_ENDINGS} endings supported, got {}", spec.endings.len()));
    }
    for (i, e) in spec.endings.iter().enumerate() {
        if e.min_score_thousands > 9 {
            return Err(format!("ending[{i}].min_score_thousands must be 0..=9, got {}", e.min_score_thousands));
        }
        validate_flag(e.flag_req, &format!("ending[{i}].flag_req"))?;
        if e.text.is_empty() || e.text.chars().count() > 28 {
            return Err(format!("ending[{i}].text must be 1..=28 characters"));
        }
        validate_text_chars(&e.text, &format!("ending[{i}].text"))?;
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StoryIssue {
    pub kind: &'static str,
    pub message: String,
}

impl StoryIssue {
    pub fn format_issue(&self) -> String {
        format!("[{}] {}", self.kind, self.message)
    }
}

/// Static graph lint over dialogues, cutscenes, endings, and 64-bit story flags.
pub fn analyze_story_graph(spec: &GameSpec) -> Vec<StoryIssue> {
    analyze_story_graph_for_levels(spec, spec.levels as usize, spec.screens)
}

/// Static graph lint using explicit compiled level count and max room count (for custom `--levels` files).
pub fn analyze_story_graph_for_levels(spec: &GameSpec, num_levels: usize, max_rooms: u8) -> Vec<StoryIssue> {
    let mut issues = Vec::new();
    let mut reachable_flags = [false; 64];
    let mut req_flags = [false; 64];
    let is_topdown = crate::engine::map_genre(&spec.genre) == "top-down";

    if !is_topdown && !spec.dialogues.is_empty() {
        issues.push(StoryIssue {
            kind: "unused_dialogue_genre",
            message: format!("{} dialogue(s) defined, but only 'top-down' displays NPC dialogue", spec.dialogues.len()),
        });
    }

    // Model possible flags at each stage boundary. Dialogues may occur
    // during any playable stage; two variants at one boundary cannot chain.
    // This is conservative (not a proof of map access or branch exclusivity).
    for boundary in 0..=num_levels.min(16) {
        if boundary != 0 && is_topdown {
            loop {
                let mut changed = false;
                for d in &spec.dialogues {
                    let valid_room = d.room == 0xFF || d.room < max_rooms;
                    let req_ok = match d.flag_req.filter(|&f| f < 64) {
                        Some(f) => reachable_flags[f as usize],
                        None => true,
                    };
                    if valid_room && req_ok {
                        if let Some(f) = d.flag_set.filter(|&f| f < 64) {
                            if !reachable_flags[f as usize] {
                                reachable_flags[f as usize] = true;
                                changed = true;
                            }
                        }
                    }
                }
                if !changed {
                    break;
                }
            }
        }
        let before = reachable_flags;
        for (i, c) in spec.cutscenes.iter().enumerate() {
            if c.after_level as usize != boundary {
                continue;
            }
            if let Some(f) = c.flag_req.filter(|&f| f < 64) {
                if !before[f as usize] {
                    issues.push(StoryIssue {
                        kind: "unreachable_cutscene",
                        message: format!("cutscene[{i}] requires flag {f}, which is not reachable before this stage boundary"),
                    });
                    continue;
                }
            }
            if let Some(f) = c.flag_set.filter(|&f| f < 64) {
                reachable_flags[f as usize] = true;
            }
            if c.flag_req.is_none() {
                break;
            }
        }
    }
    if is_topdown {
        for d in &spec.dialogues {
            if let Some(f) = d.flag_req.filter(|&f| f < 64) {
                req_flags[f as usize] = true;
            }
        }
    }
    for c in &spec.cutscenes {
        if let Some(f) = c.flag_req.filter(|&f| f < 64) {
            req_flags[f as usize] = true;
        }
    }
    for e in &spec.endings {
        if let Some(f) = e.flag_req.filter(|&f| f < 64) {
            req_flags[f as usize] = true;
        }
    }

    if is_topdown {
        for (i, d) in spec.dialogues.iter().enumerate() {
            if let Some(f) = d.flag_req.filter(|&f| f < 64) {
                if !reachable_flags[f as usize] {
                    issues.push(StoryIssue {
                        kind: "unreachable_dialogue",
                        message: format!("dialogue[{i}] requires flag {f}, which no reachable beat sets"),
                    });
                }
            }
            if d.room != 0xFF && d.room >= max_rooms {
                issues.push(StoryIssue {
                    kind: "orphan_dialogue_room",
                    message: format!("dialogue[{i}] targets room {}, but screens={max_rooms}", d.room),
                });
            }
        }
    }

    for (i, c) in spec.cutscenes.iter().enumerate() {
        if c.after_level <= 16 && spec.cutscenes[..i].iter().any(|earlier|
            earlier.after_level == c.after_level && (earlier.flag_req.is_none() || earlier.flag_req == c.flag_req)
        ) {
            issues.push(StoryIssue {
                kind: "duplicate_cutscene",
                message: format!("cutscene[{i}] is shadowed by an earlier variant for after_level={}", c.after_level),
            });
        }
        if c.after_level as usize > num_levels {
            issues.push(StoryIssue {
                kind: "cutscene_after_end",
                message: format!("cutscene[{i}] has after_level={}, exceeding levels={num_levels}", c.after_level),
            });
        }
    }

    let mut unconditional_seen = false;
    for (i, e) in spec.endings.iter().enumerate() {
        if unconditional_seen {
            issues.push(StoryIssue {
                kind: "shadowed_ending",
                message: format!("ending[{i}] is shadowed by an earlier unconditional ending"),
            });
        }
        if let Some(f) = e.flag_req.filter(|&f| f < 64) {
            if !reachable_flags[f as usize] {
                issues.push(StoryIssue {
                    kind: "unreachable_ending",
                    message: format!("ending[{i}] requires flag {f}, which no reachable beat sets"),
                });
            }
        } else if e.min_score_thousands == 0 {
            unconditional_seen = true;
        }
    }

    for f in 0..64u8 {
        if reachable_flags[f as usize] && !req_flags[f as usize] {
            issues.push(StoryIssue {
                kind: "unused_flag",
                message: format!("story flag {f} is set but never checked by any dialogue, cutscene or ending"),
            });
        }
    }
    issues
}

/// Starter multi-act story arc bundle (story_line, ending_text, dialogues, cutscenes, endings).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct StoryTemplate {
    pub story_line: String,
    pub ending_text: String,
    pub dialogues: Vec<DialogueEntry>,
    pub cutscenes: Vec<CutsceneBeat>,
    pub endings: Vec<EndingVariant>,
}

/// Build a font-safe, graph-valid starter story arc for a genre.
pub fn template_story(genre: &str, levels: u8) -> StoryTemplate {
    let last = levels.clamp(1, 16);
    let (hook, end_ok, speaker, intro, finale) = match genre {
        "brawler" => (
            "RECLAIM THE BRASS WARD",
            "THE WARD IS FREE",
            "WATCHMAN",
            "MOVE THROUGH EACH BLOCK. GUARD, STRIKE, AND DRIVE THE FOES OUT.",
            "THE LAST FOE IS DOWN. THE WARD IS YOURS AGAIN.",
        ),
        "run-and-gun" => (
            "RESTORE THE FRONTIER SIGNAL",
            "THE SIGNAL IS CLEAR",
            "CONTROL",
            "CLEAR THE RELAY STATIONS. WATCH YOUR PARTNER AND RESTORE THE SIGNAL.",
            "ALL RELAYS REPORT CLEAR. THE FRONTIER IS SAFE.",
        ),
        "tactics" => (
            "CROSS THE IRON CAUSEWAY",
            "THE CAUSEWAY IS OPEN",
            "SCOUT",
            "THE PASS IS SEALED. ADVANCE ONE TILE AT A TIME AND CLEAR THE GUARD.",
            "THE LAST GUARD FALLS. THE ROAD IS OPEN.",
        ),
        "jrpg" => (
            "RESTORE THE MOONWELL",
            "THE WELL SHINES AGAIN",
            "KEEPER",
            "THE WELL HAS GONE DARK. DEFEAT THE FOES AND RESTORE THE LIGHT.",
            "THE LAST GUARDIAN FALLS. MOONLIGHT RETURNS!",
        ),
        "top-down" => (
            "SEAL THE ANCIENT VAULT",
            "LIGHT RETURNS TO THE KEEP",
            "ELDER",
            "THE SEAL IS BROKEN. FIND THE IRON KEY AND DESCEND.",
            "THE GUARDIAN FALLS. THE VAULT IS SILENT AT LAST!",
        ),
        "shmup" => (
            "DEFEND THE STAR FRONTIER",
            "THE FLEET STANDS DOWN!",
            "CONTROL",
            "HOSTILES INBOUND. HOLD THE LANE TO THE DREADNOUGHT.",
            "CORE DESTROYED. ALL SECTORS REPORT CLEAR SKIES!",
        ),
        "racing" | "pseudo3d" => (
            "CHASE THE GRAND PRIX CUP",
            "CHAMPION OF THE CIRCUIT!",
            "PIT CREW",
            "WARM TIRES AND CLEAN APEXES WIN THIS TOUR.",
            "CHECKERED FLAG! THE CUP BELONGS TO YOU!",
        ),
        "fighting" => (
            "WIN THE DOJO TOURNAMENT",
            "GRAND MASTER CROWNED!",
            "SENSEI",
            "READ THEIR GUARD. STRIKE WHEN THEY OPEN UP.",
            "YOUR LAST STRIKE ECHOED ACROSS THE DOJO!",
        ),
        "football" | "basketball" => (
            "CLAIM THE SEASON TROPHY",
            "DYNASTY CHAMPIONS!",
            "COACH",
            "PLAY SMART, PROTECT THE BALL, AND FINISH STRONG.",
            "THE CROWD ROARS! THE TITLE IS YOURS!",
        ),
        _ => (
            "RECOVER THE STOLEN STARS",
            "THE NIGHT SKY SHINES!",
            "GUIDE",
            "DARK CLOUDS TOOK THE STARS. LEAP ACROSS THE SKY!",
            "EVERY STAR IS HOME. DAWN BREAKS IN PEACE!",
        ),
    };
    let dialogues = if crate::engine::map_genre(genre) == "top-down" {
        vec![
            DialogueEntry {
                room: 0,
                flag_req: None,
                flag_set: Some(0),
                text: "TAKE THE KEY IN THIS HALL. THE LOCKED GATE LIES EAST.".into(),
            },
            DialogueEntry {
                room: 0,
                flag_req: Some(0),
                flag_set: None,
                text: "BRAVE HEART! PRESS ON AND SEAL THE VAULT.".into(),
            },
        ]
    } else {
        vec![]
    };
    let cutscenes = vec![
        CutsceneBeat {
            after_level: 0,
            flag_req: None,
            speaker: Some(speaker.into()),
            song: Some(0),
            flag_set: Some(1),
            text: intro.into(),
        },
        CutsceneBeat {
            after_level: last,
            flag_req: None,
            speaker: Some(speaker.into()),
            song: Some(1),
            flag_set: Some(2),
            text: finale.into(),
        },
    ];
    let endings = vec![
        EndingVariant {
            min_score_thousands: 1,
            flag_req: Some(2),
            text: "TRUE HERO OF THE REALM!".into(),
        },
        EndingVariant {
            min_score_thousands: 0,
            flag_req: Some(1),
            text: end_ok.into(),
        },
    ];
    StoryTemplate {
        story_line: hook.into(),
        ending_text: end_ok.into(),
        dialogues,
        cutscenes,
        endings,
    }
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

fn fmt_sym_table(out: &mut String, label: &str, count: usize, prefix: &str, hi: bool) {
    let _ = write!(out, "{label}: .byte ");
    for i in 0..count {
        if i > 0 {
            out.push_str(", ");
        }
        let op = if hi { '>' } else { '<' };
        let _ = write!(out, "{op}{prefix}{i}");
    }
    out.push('\n');
}

/// Emit `NPC_TEXT_LO/HI`, `CUTSCENE_*`, and `ENDING_*` assembly tables for `data.inc`.
pub fn emit_story_inc(spec: &GameSpec) -> Result<String, String> {
    validate_story_spec(spec)?;
    let mut s = String::with_capacity(2048);

    // 1. Multi-page NPC dialogues (fallback to spec.npc_text when dialogues list is empty).
    let dialogues: Vec<DialogueEntry> = if spec.dialogues.is_empty() {
        vec![DialogueEntry {
            room: 0xFF,
            flag_req: None,
            flag_set: None,
            text: spec.npc_text.as_deref().unwrap_or("SEEK THE KEY AND THE EXIT!").to_string(),
        }]
    } else {
        spec.dialogues.clone()
    };

    let _ = writeln!(s, "NPC_TEXT_COUNT = {}", dialogues.len());
    let rooms: Vec<u8> = dialogues.iter().map(|d| d.room).collect();
    let freqs: Vec<u8> = dialogues.iter().map(|d| d.flag_req.unwrap_or(0xFF)).collect();
    let fsets: Vec<u8> = dialogues.iter().map(|d| d.flag_set.unwrap_or(0xFF)).collect();
    fmt_bytes(&mut s, "NPC_TEXT_ROOM", &rooms);
    fmt_bytes(&mut s, "NPC_TEXT_FREQ", &freqs);
    fmt_bytes(&mut s, "NPC_TEXT_FSET", &fsets);
    fmt_sym_table(&mut s, "NPC_TEXT_LO", dialogues.len(), "NPC_TXT_", false);
    fmt_sym_table(&mut s, "NPC_TEXT_HI", dialogues.len(), "NPC_TXT_", true);
    for (i, d) in dialogues.iter().enumerate() {
        let encoded = encode_wrapped_dialog(&d.text, DIALOG_BOX_WIDTH, DIALOG_BOX_LINES)?;
        fmt_bytes(&mut s, &format!("NPC_TXT_{i}"), &encoded);
    }
    s.push('\n');

    // 2. Opening intro (`after_level == 0`) & between-stage cutscenes (`ST_CUTSCENE`).
    let _ = writeln!(s, "CUTSCENE_COUNT = {}", spec.cutscenes.len());
    if spec.cutscenes.is_empty() {
        s.push_str("CUTSCENE_LVL: .byte $FF\n");
        s.push_str("CUTSCENE_SONG: .byte $FF\n");
        s.push_str("CUTSCENE_FSET: .byte $FF\n");
        s.push_str("CUTSCENE_SPK_LO: .byte <CUTSCENE_EMPTY\n");
        s.push_str("CUTSCENE_SPK_HI: .byte >CUTSCENE_EMPTY\n");
        s.push_str("CUTSCENE_TXT_LO: .byte <CUTSCENE_EMPTY\n");
        s.push_str("CUTSCENE_TXT_HI: .byte >CUTSCENE_EMPTY\n");
        s.push_str("CUTSCENE_EMPTY: .byte $00\n\n");
    } else {
        let lvls: Vec<u8> = spec.cutscenes.iter().map(|c| c.after_level).collect();
        let songs: Vec<u8> = spec.cutscenes.iter().map(|c| c.song.unwrap_or(0xFF)).collect();
        let fsets: Vec<u8> = spec.cutscenes.iter().map(|c| c.flag_set.unwrap_or(0xFF)).collect();
        fmt_bytes(&mut s, "CUTSCENE_LVL", &lvls);
        if spec.cutscenes.iter().any(|c| c.flag_req.is_some()) {
            let freqs: Vec<u8> = spec.cutscenes.iter().map(|c| c.flag_req.unwrap_or(0xFF)).collect();
            fmt_bytes(&mut s, "CUTSCENE_FREQ", &freqs);
        }
        fmt_bytes(&mut s, "CUTSCENE_SONG", &songs);
        fmt_bytes(&mut s, "CUTSCENE_FSET", &fsets);
        fmt_sym_table(&mut s, "CUTSCENE_SPK_LO", spec.cutscenes.len(), "CUT_SPK_", false);
        fmt_sym_table(&mut s, "CUTSCENE_SPK_HI", spec.cutscenes.len(), "CUT_SPK_", true);
        fmt_sym_table(&mut s, "CUTSCENE_TXT_LO", spec.cutscenes.len(), "CUT_TXT_", false);
        fmt_sym_table(&mut s, "CUTSCENE_TXT_HI", spec.cutscenes.len(), "CUT_TXT_", true);
        for (i, c) in spec.cutscenes.iter().enumerate() {
            let mut spk = c.speaker.as_deref().unwrap_or("").as_bytes().to_vec();
            spk.push(0);
            fmt_bytes(&mut s, &format!("CUT_SPK_{i}"), &spk);
            let txt = encode_wrapped_dialog(&c.text, DIALOG_BOX_WIDTH, DIALOG_BOX_LINES)?;
            fmt_bytes(&mut s, &format!("CUT_TXT_{i}"), &txt);
        }
        s.push('\n');
    }

    // 3. Conditional multi-endings (checked in order; falls back to END_STR).
    let _ = writeln!(s, "ENDING_COUNT = {}", spec.endings.len());
    if spec.endings.is_empty() {
        s.push_str("ENDING_MIN_THOUS: .byte $00\n");
        s.push_str("ENDING_FREQ: .byte $FF\n");
        s.push_str("ENDING_LO: .byte <END_STR\n");
        s.push_str("ENDING_HI: .byte >END_STR\n\n");
    } else {
        let mins: Vec<u8> = spec.endings.iter().map(|e| e.min_score_thousands).collect();
        let freqs: Vec<u8> = spec.endings.iter().map(|e| e.flag_req.unwrap_or(0xFF)).collect();
        fmt_bytes(&mut s, "ENDING_MIN_THOUS", &mins);
        fmt_bytes(&mut s, "ENDING_FREQ", &freqs);
        fmt_sym_table(&mut s, "ENDING_LO", spec.endings.len(), "ENDING_TXT_", false);
        fmt_sym_table(&mut s, "ENDING_HI", spec.endings.len(), "ENDING_TXT_", true);
        for (i, e) in spec.endings.iter().enumerate() {
            let mut tb = e.text.as_bytes().to_vec();
            tb.push(0);
            fmt_bytes(&mut s, &format!("ENDING_TXT_{i}"), &tb);
        }
        s.push('\n');
    }

    Ok(s)
}

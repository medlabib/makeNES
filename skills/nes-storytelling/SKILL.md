---
name: nes-storytelling
description: Author tight 8-bit NES narrative beats (title hooks, NPC dialogue, ending epilogues, environmental and musical arcs) and design multi-beat cutscenes, pointer tables, and event flags for makeNES ROMs.
---

# NES Storytelling

Classic NES games pack setup, character, and payoff into a few dozen bytes of ASCII and carefully ordered stages. This skill covers:

1. Narrative fields supported by makeNES today (`title`, `story_line`, `npc_text`, `ending_text`)
2. Validation and wrapping via `scripts/story_check.py`
3. Craft rules from classic NES titles
4. Environmental and musical storytelling
5. Architecture blueprints for multi-page dialogue, flags, cutscenes, and multi-endings

For Football, Basketball, Racing, and 1v1 Fighting blueprints, see `skills/nes-arcade-genres/SKILL.md`.

---

## 1. Narrative Fields in `GameSpec` JSON

makeNES validates all text against the 43-glyph 5x7 font in `src/art.rs` (`space`, `0-9`, `A-Z`, `!`, `-`, `.`, `:`, `'`, `?`, `,`) and enforces a `1..=28` character limit. That width leaves a 2-tile safe margin on each side of the 32-column NES nametable.

| Field | Engine(s) | Where Displayed | Purpose |
|---|---|---|---|
| `title` | All 8 | Title screen header | Game name |
| `story_line` | All 8 | Title screen under title | Premise or stake in 3 to 5 words |
| `npc_text` | `top-down` | Bottom dialog box (`ST_DIALOG`, rows 24 to 27) | Hint, lore line, or key/door clue |
| `ending_text` | All 8 | Victory screen (`ST_END`) | Payoff echoing `story_line` |

### Character Restrictions

Uppercase ASCII only. The built-in font omits lowercase letters, `?`, `,`, `;`, `"`, and em dashes.

| Instead of | Use |
|---|---|
| `?` | `!` or rephrase as a statement |
| `,` | `.` or `:` |
| `;` | `.` or `-` |
| `"` or curly quotes | `'` or remove |
| em dash | `-` |

### Checking Text with `scripts/story_check.py`

Validate a `GameSpec` JSON before building:

```bash
python3 skills/nes-storytelling/scripts/story_check.py --spec games/crypt_of_embers/spec.json
```

Preview word-wrapping for a 26-character x 3-line dialog box:

```bash
python3 skills/nes-storytelling/scripts/story_check.py --wrap "BRING THE IRON KEY TO THE NORTH GATE. THE LORD WAITS."
```

Validate a multi-beat cutscene script JSON (`{"beats": [{"id": "...", "speaker": "...", "text": "..."}]}`):

```bash
python3 skills/nes-storytelling/scripts/story_check.py --script story.json
```

---

## 2. Lessons from Classic NES Games

- **Ninja Gaiden (cutscene pacing):** Alternate action stages with short letterboxed cinema beats: a portrait, 2 to 3 timed subtitle lines, and a music cue. Keep each beat focused on one turn in the plot.
- **Dragon Quest / Final Fantasy (reactive towns):** Short NPC lines earn their bytes when they change after world events. Tie dialogue pointers to bitflags so returning to a town reflects progress.
- **The Legend of Zelda (cryptic utility):** Every memorable short line gives direction or atmosphere at once ("IT'S DANGEROUS TO GO ALONE"). Put actionable clues in `npc_text`: keys, hidden tiles, or boss weaknesses.
- **Metroid (wordless mood):** Show escalation through tile palettes, music changes, and enemy tougher tiers. Reward speed or thoroughness with ending variations.
- **Castlevania (spatial arc):** Arrange biomes from outer approach to inner sanctum so players feel closer to the final fight with every stage transition.
- **Mega Man (distinct bosses):** Give each stage a clear identity before the final fortress run.

### Writing Tight 28-Character Lines

- Cut filler words (`THE`, `THAT`, `VERY`, `JUST`) when they push past 28 chars.
- Lead with concrete verbs and nouns.
- Pair setup (`story_line`) with payoff (`ending_text`):
  - Platformer: `RECOVER THE STOLEN STARS` -> `THE NIGHT SKY SHINES AGAIN`
  - Shmup: `DEFEND THE SOLAR FRONTIER` -> `THE FLEET STANDS DOWN. PEACE`
  - Top-down: `SEAL THE EMBER CRYPT LORD` -> `FIND KEYS. FACE THE LORD` -> `THE EMBERS SLEEP ONCE MORE`
- Teach mechanics naturally in `npc_text` rather than pasting control manuals.

---

## 3. Environmental and Musical Storytelling

- **Palette arcs (`level_themes`):** Shift mood per stage (`grass` -> `snow` -> `night` -> `cave` -> `castle` -> `citadel`). Cool dark blues signal danger; warm amber highlights safe rooms or torches.
- **3-song soundtrack (`music.json`):**
  - `main`: exploratory or heroic (`tempo` 7 to 10)
  - `alt`: mid-game tension for deeper rooms or later stages
  - `boss`: fast minor/chromatic pulse (`tempo` 5 to 7) triggered when entering the boss room or wave
- **3-act stage micro-arc:**
  1. Introduce a new tile (`?`, `C`, `M`, `K`) safely.
  2. Combine terrain, hazards, and tougher enemies (`J`).
  3. Close with a boss arena (`G`) or guarded exit (`D` + `X`) and treasure (`C`).

---

## 4. Multi-Beat Narrative Architecture Blueprint

When extending makeNES beyond three single-line strings, use these hardware-compact patterns:

### A. Multi-Page Typewriter Dialog Box
- Use a `26x3` or `26x4` inner text area framed inside rows 22 to 27 (leaving 2-tile left/right margins and 1 tile border).
- Reveal 1 character every 2 frames (skip to end on `A`/`B`, advance page when full).
- Store explicit byte tokens: `$00` end, `$FE` newline, `$FD` page wait.

### B. Per-NPC Pointer Table (`NPC_TEXT_LO/HI`)
- Index strings by `(room_id, npc_id)` or `dialog_id` via split low/high byte tables in ROM.
- Allow conditional override rows `(flag_bit, dialog_id)` so a character gives a hint before a boss and congratulations afterward.

### C. 64-Bit Event Flags (`story_flags[8]`)
- Allocate 8 bytes in RAM (`$00`..`$07` or BSS) for 64 persistent story switches: talked to elder, opened vault, beat mini-boss, lit beacon.
- Check bits with a 5-instruction helper (`txa; lsr; lsr; lsr; tax; lda story_flags,x; and BIT_MASK,y`).

### D. Between-Stage Cinema (`ST_CUTSCENE`)
- Clear sprites except optional speaker portrait overlay.
- Fill top 4 and bottom 6 rows with black letterbox tiles; draw 1 portrait box on the left and 2 to 3 lines of wrapped text below.
- Trigger the matching song cue (`main`, `alt`, `boss`) when the beat loads.

### E. DTE Text Compression & Multi-Endings
- Once scripts exceed ~2 KB, replace the 30 to 64 most common 2-byte pairs (e.g. `TH`, `HE`, `IN`, `ER`, ` S`, `E `) with byte codes `$80..$BF` (Dual Tile Encoding). Expansion takes ~20 bytes of 6502 code and saves 30 to 40% of dialogue ROM.
- Branch `ST_END` text on simple thresholds (`clear_time_hi`, `items_collected == total_items`, `continues_used == 0`) to reward replays.

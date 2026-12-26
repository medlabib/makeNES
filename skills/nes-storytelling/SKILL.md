---
name: nes-storytelling
description: Author tight 8-bit NES narrative beats (title hooks, multi-page NPC dialogue, cutscenes, conditional endings, environmental and musical arcs) for makeNES ROMs.
---

# NES Storytelling

makeNES ships a storytelling runtime (`src/story.rs` and `asm/story_runtime.inc`) covering title hooks, multi-page word-wrapped NPC dialogue, 64-bit event flags, between-stage cutscenes, and conditional endings.

For racing, fighting, football, and basketball engine notes, see `skills/nes-arcade-genres/SKILL.md`.

## 1. Narrative Fields in `GameSpec` JSON

Text is checked against the 43-glyph 5x7 font in `src/art.rs` (`space`, `0-9`, `A-Z`, `!`, `-`, `.`, `:`, `'`, `?`, `,`). Single-line fields are capped at `1..=28` characters, leaving a 2-tile margin on each side of the 32-column nametable.

| Field | Engine(s) | Where Displayed | Purpose |
|---|---|---|---|
| `title` | All 8 | Title screen header | Game name |
| `story_line` | All 8 | Title screen under title | Premise or stake in 3 to 5 words |
| `npc_text` | `top-down` | Bottom dialog box (`ST_DIALOG`) | Fallback single-line hint or clue |
| `ending_text` | All 8 | Victory screen (`ST_END`) | Fallback payoff echoing `story_line` |
| `dialogues[]` | `top-down` | Multi-page `26x3` dialog box | Up to 16 scripts (`room`, `flag_req`, `flag_set`, `text`) |
| `cutscenes[]` | All 8 | Between-level `ST_CUTSCENE` | Up to 16 beats (`after_level`, `speaker`, `song`, `text`) |
| `endings[]` | All 8 | Victory screen (`ST_END`) | Up to 8 variants (`min_score_thousands`, `flag_req`, `text`) |

### Character Restrictions

Uppercase ASCII only. Lowercase letters, `;`, `"`, curly quotes, and em dashes are not in the built-in font.

| Instead of | Use |
|---|---|
| `;` | `.` or `-` |
| `"` or curly quotes | `'` or remove |
| em dash | `-` |

### Checking Text with `scripts/story_check.py`

Validate a `GameSpec` JSON (`title`, `story_line`, `npc_text`, `ending_text`, `dialogues`, `cutscenes`, and `endings`):

```bash
python3 skills/nes-storytelling/scripts/story_check.py --spec games/crypt_of_embers/spec.json
```

Preview word-wrapping for a 26-character x 3-line dialog box:

```bash
python3 skills/nes-storytelling/scripts/story_check.py --wrap "BRING THE IRON KEY TO THE NORTH GATE. THE LORD WAITS."
```

Validate a standalone multi-beat script JSON (`{"beats": [{"id": "...", "speaker": "...", "text": "..."}]}`):

```bash
python3 skills/nes-storytelling/scripts/story_check.py --script story.json
```

## 2. Lessons from Classic NES Games

- Ninja Gaiden (cutscene pacing): alternate action stages with short letterboxed beats — a portrait, 2 to 3 timed subtitle lines, and a music cue.
- Dragon Quest / Final Fantasy (reactive towns): tie dialogue pointers to bitflags so returning NPCs reflect world events.
- The Legend of Zelda (short clues): give direction and mood in one line (keys, hidden tiles, weak points).
- Metroid (wordless mood): escalate with palette arcs, music swaps, and harder enemy tiers; reward thorough runs with alternate endings.
- Castlevania (spatial arc): order stages from outer approach to inner sanctum.
- Mega Man (distinct bosses): give each stage a clear theme and boss before the finale.

### Writing Tight 28-Character Lines

- Cut filler words (`THE`, `THAT`, `VERY`, `JUST`) when they push past 28 chars.
- Lead with concrete verbs and nouns.
- Pair setup (`story_line`) with payoff (`ending_text`):
  - Platformer: `RECOVER THE STOLEN STARS` -> `THE NIGHT SKY SHINES AGAIN`
  - Shmup: `DEFEND THE SOLAR FRONTIER` -> `THE FLEET STANDS DOWN. PEACE`
  - Top-down: `SEAL THE EMBER CRYPT LORD` -> `FIND KEYS. FACE THE LORD` -> `THE EMBERS SLEEP ONCE MORE`
- Put gameplay hints in `npc_text` or `dialogues[]` instead of pasting a control manual.

## 3. Environmental and Musical Storytelling

- Palette arcs (`level_themes`): shift mood per stage (`grass` -> `snow` -> `night` -> `cave` -> `castle` -> `citadel`). Cool dark blues signal danger; warm amber highlights safe rooms or torches.
- 3-song soundtrack (`music.json`):
  - `main`: exploratory or heroic (`tempo` 7 to 10)
  - `alt`: mid-game tension for deeper rooms or later stages
  - `boss`: fast minor/chromatic pulse (`tempo` 5 to 7) triggered for boss rooms or waves
- 3-act stage micro-arc:
  1. Introduce a new tile (`?`, `C`, `M`, `K`) safely.
  2. Combine terrain, hazards, and tougher enemies (`J`).
  3. Close with a boss arena (`G`) or guarded exit (`D` + `X`) and treasure (`C`).

## 4. Runtime Architecture (`src/story.rs`, `asm/story_runtime.inc`)

The shipped runtime implements:
- Multi-page typewriter dialog box: `26x3` inner text area inside rows 22 to 27, revealing text with `$00` end, `$FE` newline, and `$FD` page wait bytes.
- Per-NPC pointer table (`NPC_TEXT_LO/HI`): indexes dialogue strings in ROM with optional `flag_req` and `flag_set` overrides.
- 64-bit event flags (`story_flags[8]`): 8 bytes in BSS RAM for 64 persistent switches (reset on new game).
- Between-stage cutscenes (`ST_CUTSCENE`): letterboxed intermission triggered after `after_level`, with speaker label and song cue.
- Conditional endings (`endings[]`): `select_ending_ptr` picks the first variant matching `min_score_thousands` and `flag_req`, falling back to `ending_text`.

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
| `cutscenes[]` | All 8 | Opening intro & between-level `ST_CUTSCENE` | Up to 16 beats (`after_level` `0..=16`, `speaker`, `song`, `flag_req`, `flag_set`, `text`) |
| `endings[]` | All 8 | Victory screen (`ST_END`) | Up to 8 variants (`min_score_thousands`, `flag_req`, `text`) |

### Character Restrictions

Uppercase ASCII only. Lowercase letters, `;`, `"`, curly quotes, and em dashes are not in the built-in font.

| Instead of | Use |
|---|---|
| `;` | `.` or `-` |
| `"` or curly quotes | `'` or remove |
| em dash | `-` |

### Checking Text and Story Graphs

Use `makenes story` to lint graph reachability, preview `26x3` wrapping, or scaffold a starter multi-act story:

```bash
makenes story --spec games/crypt_of_embers/spec.json
makenes story --template top-down --levels 3 -o story_template.json
makenes story --wrap "BRING THE IRON KEY TO THE NORTH GATE. THE LORD WAITS."
```

`makenes story --spec` (and `makenes build --validate`) runs `story_lint` (`analyze_story_graph` / `analyze_story_graph_for_levels`) using stage-ordered, fixed-point flag reachability and flags:
- `unreachable_dialogue`: `dialogue[].flag_req` is never reachably set (catches missing setters, self-loops, and flag cycles).
- `unused_dialogue_genre`: `dialogues[]` is populated on a non-`top-down` genre.
- `orphan_dialogue_room`: `top-down` dialogue targets a `room >= max_rooms`.
- `duplicate_cutscene`: a variant follows an unconditional scene at the same boundary, or repeats an earlier requirement.
- `unreachable_cutscene`: its required flag cannot be set before the stage boundary.
- `cutscene_after_end`: `after_level > levels`.
- `shadowed_ending`: an ending follows an unconditional ending (`flag_req: null`, `min_score_thousands: 0`).
- `unreachable_ending`: `ending[].flag_req` is never reachably set by any reachable dialogue or cutscene.
- `unused_flag`: a flag is set but never checked by any dialogue, cutscene or ending.

The helper script `scripts/story_check.py` also checks single-line fields, dialog wrapping, and standalone `{"beats": [...]}` scripts:

```bash
python3 skills/nes-storytelling/scripts/story_check.py --spec games/crypt_of_embers/spec.json
python3 skills/nes-storytelling/scripts/story_check.py --wrap "BRING THE IRON KEY TO THE NORTH GATE. THE LORD WAITS."
python3 skills/nes-storytelling/scripts/story_check.py --script story.json
```

**Branching scenes:** set a story flag when the player speaks to an NPC, then author a cutscene with the corresponding `flag_req` before an unconditional fallback at the same `after_level`. Only the first eligible scene plays; opening intros cannot require flags. Replay both the conversation and skip routes.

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
- Intro & between-stage cutscenes (`ST_CUTSCENE`): `after_level: 0` fires on new game via `try_start_intro_cutscene`; `1..=levels` fires on stage clear via `try_start_cutscene`. Optional `flag_set` (`CUTSCENE_FSET`) sets a story flag when the cutscene triggers.
- Conditional endings (`endings[]`): `select_ending_ptr` picks the first variant matching `min_score_thousands` and `flag_req`, falling back to `ending_text`.
- Start and end screen art: `draw_title_art` and `draw_ending_art` blit `TITLE_ART_*` / `END_ART_*` tiles onto NT0 and update BG2 attributes via read-modify-write.

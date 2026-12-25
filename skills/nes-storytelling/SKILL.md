---
name: nes-storytelling
description: Author tight 8-bit NES narrative beats (title hooks, NPC dialogue, ending epilogues, environmental storytelling) and consult NES 6502/PPU architecture blueprints for future genres (sports, racing, 1v1 fighting).
---

# NES Storytelling & Future Genre Blueprints

Classic NES games deliver memorable worlds inside extreme ROM and nametable budgets. This skill covers:

1. **Authoring narrative inside makeNES** (`story_line`, `npc_text`, `ending_text`)
2. **Environmental and musical storytelling**
3. **Architecture blueprints** for genres beyond `platformer`, `top-down`, and `shmup` (Football/Basketball, Racing, and 1v1 Fighting / Mortal Kombat style)

---

## 1. Narrative Fields in `GameSpec` JSON

All makeNES engines validate text against the built-in 5×7 font (`A-Z`, `0-9`, space, `!`, `-`, `.`, `:`, `'`) and enforce a **1..=28 character limit** so every string centers cleanly inside the 32-column NES title-safe area (2 tiles margin per side):

| Field | Engine(s) | Where Displayed | Goal |
|-------|-----------|-----------------|------|
| `story_line` | All 3 | Title screen below the title | Instant premise / stake in 3–5 words |
| `npc_text` | `top-down` | Bordered bottom dialog box (`ST_DIALOG`, rows 24–27) | Hint, lore, or key-door clue |
| `ending_text` | All 3 | Victory / credits screen (`ST_END`) | Payoff echoing the `story_line` |

### Writing Strong 28-Character NES Lines

Think of *Zelda* ("IT'S DANGEROUS TO GO ALONE"), *Metroid* ("MISSION ACCOMPLISHED"), and *Ninja Gaiden* intros:

- **Use strong verbs and concrete nouns.** Avoid filler articles (`THE`, `THAT`, `VERY`).
- **Pair setup and payoff.**
  - Platformer: `story_line: "RECOVER THE STOLEN STARS"` → `ending_text: "THE NIGHT SKY SHINES AGAIN"`
  - Shmup: `story_line: "DEFEND THE SOLAR FRONTIER"` → `ending_text: "THE FLEET STANDS DOWN. PEACE"`
  - Top-down: `story_line: "SEAL THE EMBER CRYPT LORD"` → `npc_text: "FIND KEYS. FACE THE LORD"` → `ending_text: "THE EMBERS SLEEP ONCE MORE"`
- **Teach mechanics diegetically in `npc_text`.** Tell the player about keys, chests, or boss weakness without jargon.
- **Keep uppercase ASCII only** (e.g., no curly quotes, `?`, `,`, or `;` — use `.`, `:`, `-`, `!`, or `'`).

---

## 2. Environmental & Musical Storytelling

Words are only a fraction of NES storytelling:

- **Palette progression (`level_themes`):** Shift mood per stage (`grass` → `sunset` → `twilight` → `cave` → `castle` → `citadel`). Cold palettes signal danger; warm torches signal sanctuary.
- **3-song soundtrack (`music.json`):**
  - `main`: hopeful, exploratory, or heroic (`tempo` 7–10)
  - `alt`: tense mid-game shift for deeper dungeons/stages
  - `boss`: fast chromatic/minor ostinato (`tempo` 5–7) triggered automatically when the player enters the boss room/wave
- **Level pacing (3-act micro-arc per stage):**
  1. *Safe introduction:* Show new tile (`?`, `C`, `M`, `K`) with zero threat.
  2. *Escalation:* Combine terrain, hazards, and tougher archetypes (`J` armored/jumper/cruiser).
  3. *Climax:* Boss arena (`G`) or guarded exit doorway (`D` + `X`) with treasure reward (`C`).

---

## 3. Architecture Blueprints for Future NES Genres

When extending makeNES beyond `platformer`, `top-down`, and `shmup`, follow these hardware-realistic 6502/PPU patterns:

### A. Sports — Football / Basketball

- **Camera & Mirroring:** Horizontal scrolling field (vertical mirroring) for Football; single-court or 2-screen court (horizontal mirroring) for Basketball.
- **Entities & AI:**
  - `MAX_ENT = 8..10` players + `1` ball (with Z-height arc `bz`, `bvz` for throws/shots).
  - Keep **horizontal sprite spacing** disciplined: flicker-rotate entity draw order every frame (`ent_rot`) so two scrimmage lines or paint rebounds never permanently drop sprites past the 8-sprite scanline cap.
- **Core Systems:**
  - State machine: `ST_KICKOFF` / `ST_TIPOFF` → `ST_LIVE` → `ST_OUT_OF_BOUNDS` → `ST_SCORE_FLASH` → `ST_HALFTIME` → `ST_FINAL`.
  - Fixed-point velocity + stamina bar + two-button offense/defense mapping (`A` pass/shoot or switch/steal, `B` turbo/juke or jump/block).
  - Play clock + quarter/down counters in BCD RAM.
  - Shared-screen 2-player (`JOY1` and `JOY2` read every frame simultaneously, unlike alternating `cur_player`).

### B. Racing — Top-Down & Pseudo-3D

- **Top-Down (*Micro Machines* / *RC Pro-Am*):**
  - Multi-screen scrolling track in `LEVEL` RAM with surface friction classes: `0` road (normal grip), `1` off-road dirt (drag + dust VFX), `2` wall (bounce + speed loss), `3` boost pad, `4` oil slick (spin timer), `5` checkpoint line.
  - Waypoint array `(wx, wy)` for lap validation (prevents reverse-lap exploits) and AI rubber-banding.
  - 16-angle heading lookup tables (`COS_16`, `SIN_16` in signed 8-bit fixed-point `[-127..127]`).
- **Pseudo-3D (*Rad Racer* / *OutRun* style):**
  - Requires **MMC3** (`mapper 4`) scanline IRQ or **Sprite 0 hit** to rewrite `PPUSCROLL` X per scanline (or per 2-scanline band) to curve a pre-rendered striped road nametable.
  - **Palette cycling** (2–4 colors per frame inside NMI) creates forward road-stripe velocity at near-zero CPU cost.
  - Horizon sprites scaled from 3 pre-drawn CHR tiers (far 8×8, mid 16×16, near 32×16).

### C. 1v1 Fighting (*Mortal Kombat* / *Street Fighter II* style)

- **Hardest NES constraint — Scanline Sprite Budget:**
  - Two tall fighters (`24×32` or `32×40` px) are `3–4` tiles wide each = `6–8` sprites per scanline before projectiles!
  - **Best NES trick:** Render **one fighter on BG tiles** or keep fighters compact (`16×32` = 2 tiles wide × 4 tall → `4` sprites/scanline total, leaving `4` sprites/scanline for fireballs, sparks, and blood/hit-sparks!). Render stage floor/pillars cleanly on BG with **MMC3** CHR bank switching per animation frame if more than 256 sprite tiles are needed.
- **Frame-Data Combat Engine:**
  - Every move entry in ROM stores `(startup, active, recovery, dmg, hitstun, blockstun, knockback, hx_off, hy_off, hw, hh)`.
  - Separate **hurtbox** (body) and **hitbox** (active limb/projectile) AABB checks; award trade/priority deterministically.
  - **Ring buffer input history** (`8–16` frames of `(dir, btn)`) to recognize quarter-circle / back-forward / double-tap special moves.
  - **Round state machine:** `ST_INTRO` (`ROUND 1` / `FIGHT!`) → `ST_FIGHT` (99s BCD timer + two life bars on BG row 2 so HUD uses **0 sprites!**) → `ST_KO` (`hitstop = 12` + slow-mo) → `ST_FINISH` (optional finisher window) → `ST_VICTORY`.
  - **Simultaneous 2P** (`JOY1` P1, `JOY2` P2) with a deterministic CPU AI state machine for 1P arcade ladder mode.

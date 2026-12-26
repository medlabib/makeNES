# Classic NES Genre and Storytelling Gap Analysis

This document compares four classic NES game genres (football, basketball, racing, and 1v1 fighting) and classic NES storytelling against what makeNES currently supports. It tracks exact 6502, PPU, APU, and mapper constraints and lays out a staged roadmap for extending the engines.

> **Status:** This is the original gap analysis. The baseline below describes the project before Stages A, B, and C. Those stages have since shipped: the storytelling runtime, the `racing`, `fighting`, and `pseudo3d` engines with MMC3 support, and the `football` and `basketball` engines. All eight genres now build. See `docs/wiki/Genre-and-Story-Roadmap.md` for current status.

## Original Baseline

At the time of writing, makeNES targeted three genres using two mappers:

| Area | Current State |
|---|---|
| Genres | `platformer` (`asm/platformer.s`), `top-down` (`asm/topdown.s`), `shmup` (`asm/shmup.s`) |
| Mappers | `nrom` (iNES 1.0, Mapper 0, 32 KB PRG, 8 KB CHR-ROM, max 4 levels) and `unrom512` (NES 2.0, Mapper 30, up to 512 KB PRG, 8 KB CHR-RAM, max 16 levels) |
| Interrupts | `irq:` is a bare `rti` stub; no scanline IRQ or Sprite 0 hit splits |
| Sprites and entities | Fixed 16x16 metasprites (`draw16`); `MAX_ENT` ranges from 4 to 6 actors; no variable-size metasprite table renderer |
| Input | Single active controller (`JOY1`); alternating 2-player mode uses a turn flag rather than simultaneous reads |
| HUD | Static background row 0 tiles (score, lives, items, stage) |
| Audio | 4-channel APU engine (Pulse 1, Pulse 2, Triangle, Noise) playing 3 songs (`main`, `alt`, `boss`); no DMC sample channel (`$4010-$4013`) |
| Narrative | 3 single-line fields (`story_line`, `npc_text`, `ending_text`), each capped at 28 characters using the 5x7 font (`0-9`, `A-Z`, space, `!`, `-`, `.`, `:`, `'`; `?` and `,` were added later) |
| Persistence | None; no battery-backed PRG-RAM (`$6000-$7FFF`) and no password system |

---

## 1. Football (*Tecmo Bowl*, *Tecmo Super Bowl*, *10-Yard Fight*)

Classic NES football fits 11-on-11 action onto 2 KB of internal RAM by limiting on-screen participants or aggressively multiplexing OAM slots, separating play selection from live action, and using a fixed bottom status bar.

### Gaps in makeNES

| Requirement | Classic NES Approach | What makeNES Lacks |
|---|---|---|
| Simultaneous 2-player | Read `JOY1` and `JOY2` every frame | Engines read `JOY1` or alternate turns |
| Entity count and OAM flicker | 10 to 14 active actors plus rotating draw order every frame (`ent_rot`) | `MAX_ENT` is 4 to 6; no OAM rotation scheduler to keep scrimmage lines visible under the 8-sprite scanline cap |
| 2.5D ball flight | Ground coordinates `(x, y)` plus height `z`, vertical velocity `vz`, and a ground shadow sprite | Only 2D `(x, y)` positions exist |
| Split status bar | Sprite 0 hit below the playfield to show down, yards to go, quarter, and play clock | No Sprite 0 split or scrollable playfield + fixed HUD |
| Play-calling loop | State machine: `ST_PLAYCALL` -> `ST_SNAP` -> `ST_LIVE` -> `ST_WHISTLE` -> `ST_SCORE` -> `ST_HALFTIME` -> `ST_FINAL` | Current engines only have title, play, dialog/pause, end, and game-over states |
| Role-based team AI | Per-position route tables, blocking assignments, pass rush, and zone coverage | Enemy AI only tracks single-target patrol, chase, jump, or sine waves |
| Season saves | Battery PRG-RAM (`$6000-$7FFF`) for standings and player stats | No SRAM config or save checksum routines |

### Hardware Notes

- Use vertical mirroring for a horizontal scrolling field (about 120 yards fits across 2 to 4 nametable widths with yard-line markers on background tiles).
- Keep player sprites compact (16x16 or 12x16 inside a 16x16 box) and draw lines of scrimmage offset vertically by a few pixels when possible. Rotate the starting entity index each frame so overlapping players flicker evenly instead of disappearing.
- Store game clock, play clock, down, distance, and scores in BCD RAM bytes so HUD rendering copies digits directly without binary-to-decimal division.

---

## 2. Basketball (*Double Dribble*, *Arch Rivals*, *Tecmo NBA Basketball*)

NES basketball combines an oblique 2.5D court, fast possession switches, shot-timing arcs, and dramatic full-screen cutscenes for dunks.

### Gaps in makeNES

| Requirement | Classic NES Approach | What makeNES Lacks |
|---|---|---|
| Oblique 2.5D projection | Screen Y encodes court depth; `z` lifts the player and ball above the floor while a shadow stays on `(x, y)` | No `z` axis, shadow sprite pairing, or rim height coordinate |
| Possession and passing | Ball tracks `owner_id` (or loose state) and directional pass targeting toward open teammates | No ownership graph or actor-to-actor handoff state |
| Shot meter and rim physics | Power/release window bar mapped to shot accuracy; rim/backboard bounce vectors and rebound arcs | No timing bar HUD or parabolic arc collision against hoop coordinates |
| Simultaneous 2P and switching | `JOY1`/`JOY2` polled every frame; `A` or `B` switches active defender to the nearest opponent | No simultaneous 2P or teammate control switching |
| Dunk cutscenes | Swapped CHR-ROM banks displaying full-screen animated frames | Static 8 KB CHR layout has no cutscene bank-swap path |
| Audio samples | APU DMC channel (`$4010-$4013`) for referee whistle, shot-clock buzzer, and crowd roar | Audio driver only drives Pulse 1, Pulse 2, Triangle, and Noise |

### Hardware Notes

- A 2-screen horizontal court with horizontal scrolling (vertical mirroring) matches *Double Dribble*. Keep the scoreboard on row 0 to 2 (zero sprites) or split it with Sprite 0.
- With 10 players plus 1 ball plus shadows, horizontal spacing matters more than vertical height. Rotate OAM slots per frame and hide shadows on even/odd frames if scanlines crowd near the paint.

---

## 3. Racing (*Rad Racer*, *R.C. Pro-Am*, *Micro Machines*, *Excitebike*)

NES racing splits into two distinct PPU architectures: top-down/isometric scrolling tracks and pseudo-3D horizon roads.

### Gaps in makeNES

| Requirement | Classic NES Approach | What makeNES Lacks |
|---|---|---|
| Pseudo-3D road bending | MMC3 (Mapper 4) scanline IRQ or Sprite 0 hit rewriting `PPUSCROLL` X per scanline or 2-scanline band | `irq:` is a bare `rti`; no MMC3 mapper support |
| Road-speed illusion | NMI palette cycling across 2 to 4 road-stripe palette entries | Palettes are loaded once per stage and never cycled inside NMI |
| Depth-scaled sprites | 3 pre-drawn CHR size tiers (8x8 far, 16x16 mid, 32x16 near) | `draw16` only emits fixed 16x16 (2x2 tile) sprites |
| 4-way scrolling tracks | Nametable streaming for top-down tracks taller and wider than one screen | `top-down` switches discrete rooms; `platformer` and `shmup` only scroll horizontally |
| Heading and drift math | 16-angle signed fixed-point lookup tables (`COS_16`, `SIN_16` in `[-127..127]`) | Current movement uses axis-aligned velocities only |
| Surface physics | Per-tile friction classes (asphalt, dirt drag, wall bounce, boost pad, oil slick spin) | Collision only distinguishes solid, hazard, pickup, and door/exit |
| Lap validation and AI | Ordered checkpoint array `(wx, wy)` preventing reverse laps, plus AI rubber-banding | No waypoint tables or lap/position counters |

### Hardware Notes

- **Top-down racing** fits on UNROM 512 (Mapper 30) once 4-way scrolling or single-screen zoomed tracks, `COS_16`/`SIN_16` tables, surface classes, and waypoints are added.
- **Pseudo-3D racing** strongly prefers MMC3 (Mapper 4) so scanline IRQs fire cleanly without burning CPU cycles in Sprite 0 polling loops.
- Palette cycling 2 to 4 bytes in NMI produces smooth forward motion on stripes and grass bands with minimal CPU cost.

---

## 4. 1v1 Fighting, Mortal Kombat Style (*Joy Mech Fight*, *TMNT: Tournament Fighters*, *Yie Ar Kung-Fu*)

1v1 fighting hits the NES hardware ceiling harder than any other arcade genre because two tall fighters occupy the same horizontal scanlines simultaneously.

### Gaps in makeNES

| Requirement | Classic NES Approach | What makeNES Lacks |
|---|---|---|
| Large pose libraries | MMC3 1 KB/2 KB CHR-ROM bank switching for 20+ frames per fighter | Single 8 KB CHR page leaves roughly 16 tiles per actor (4 animation frames at 16x16) |
| Scanline sprite budget | Compact 16x32 fighters (4 sprites/scanline total, leaving 4 for projectiles/sparks), one BG-rendered fighter, or disconnected limbs (*Joy Mech Fight*) | Two 24x32 or 32x40 sprite fighters use 6 to 8 sprites per scanline before fireballs or hit sparks |
| Variable metasprite renderer | Pointer table `(dx, dy, tile, attr)` per pose | Fixed 16x16 `draw16` only |
| Frame-data combat tables | ROM structs: `startup`, `active`, `recovery`, `damage`, `hitstun`, `blockstun`, `pushback`, `guard_level`, hitbox `(ox, oy, w, h)` | Melee/projectile combat uses uniform 1-hit contact damage with fixed knockback |
| Multi-box collision | Separate pushbox (no overlapping bodies), hurtbox (body), and active hitbox (limb/projectile) plus deterministic trade rules | Single AABB per entity |
| Motion input buffer | 8 to 16 frame ring buffer storing `(dir, btn)` for quarter-circle (`D, DF, F + A`), charge, and finisher sequences | Current engines only check single-frame press (`joy_new`) and hold (`joy_cur`) |
| Round loop and HUD | BG nametable life bars and 99-second BCD timer (0 sprites on HUD); `ST_INTRO` -> `ST_FIGHT` -> `ST_KO` -> `ST_FINISH` -> `ST_VICTORY` | No best-of-3 round loop, hitstop freeze frames, or finisher state |
| Simultaneous 2P | `JOY1` and `JOY2` read every frame, plus deterministic CPU ladder AI | No simultaneous 2P |

### Hardware Notes

- Drawing life bars, names, round pips, and the 99s timer entirely on nametable rows 1 to 3 costs 0 sprites on the active arena.
- A compact 16x32 fighter pair uses 4 sprites per scanline, which keeps fireballs, impact sparks, and shadows visible without flicker under the 8-sprite hardware limit.
- Hitstop (`6` to `12` frozen frames on heavy hits) and brief screen shake sell impact at almost zero ROM cost.

---

## 5. Classic NES Storytelling

Games from 1986 to 1993 told distinct stories inside strict kilobyte budgets by matching presentation to the ROM budget.

| Game | Technique | Concrete Takeaway for makeNES |
|---|---|---|
| *Ninja Gaiden* | Widescreen letterbox intermissions, portrait tiles, timed subtitle reveal, and music cues | Dedicated `ST_CUTSCENE` state between levels using 2 to 4 lines of text and a matching song cue |
| *Dragon Quest* / *Final Fantasy* | Flag-gated NPC dialogue (`NPC_TEXT_LO/HI` + event bits) and DTE/dictionary compression | Replace a single `npc_text` string with a pointer table and 64-bit `story_flags` RAM array |
| *The Legend of Zelda* | Short cryptic spatial hints and item-gated world progression | Diegetic clues pointing toward keys, doors, or weak points inside 26-char dialog boxes |
| *Metroid* | Wordless mood shift across zones and clear-time ending variants | Palette arcs (`level_themes`), music swaps, and ending checks tied to clear time or collected items |
| *Castlevania* | Architectural progression from courtyard to keep to clock tower | Order themes and enemy density to escalate toward the boss room |
| *Mega Man* | Short character intros and a multi-stage fortress climax | Pair each stage theme with a distinct boss archetype and closing epilogue |

### Gaps in makeNES

| Narrative Feature | Current makeNES State | Missing Pieces |
|---|---|---|
| Text fields | 3 single-line strings (`story_line`, `npc_text`, `ending_text`), max 28 chars each | Multi-page word-wrapped typewriter box (24 to 26 chars x 3 to 4 lines) |
| Dialogue lookup | One static `npc_text` per ROM | Per-room and per-NPC string pointer table (`NPC_TEXT_LO/HI`) |
| Progression state | Keys and collected item counters only | 64-bit event-flag bitfield (`story_flags[8]`) gating NPC lines, doors, and bosses |
| Cutscenes | Title screen, dialog bar, victory screen | Between-stage `ST_CUTSCENE` state with letterbox borders, speaker portrait tiles, and song triggers |
| Font coverage | 41 uppercase glyphs (`0-9`, `A-Z`, space, `!`, `-`, `.`, `:`, `'`) | Missing `?` and `,` (added later; the font now has 43 glyphs) |
| Endings and saves | Single `ending_text` | Multiple endings keyed to clear time, items, or continues; battery SRAM or password save |

For writing tight scripts with the current fields and planning multi-beat cutscenes, see [skills/nes-storytelling/SKILL.md](../skills/nes-storytelling/SKILL.md).

---

## 6. Prioritized Roadmap for makeNES

Do not add all four genres at once. Keep existing engines passing deterministic build, CRT, and Mesen 2 checks first, then expand in two stages.

### Stage A: UNROM 512 (Mapper 30, No Mapper Change)

1. **Simultaneous 2-player input:** Poll `JOY1` and `JOY2` every frame and store `joy1_new`/`joy2_new`.
2. **Sprite 0 split HUD:** Reserve one top or bottom band for sports/racing counters without stealing scanline sprites from action.
3. **Variable-size metasprite renderer:** Replace fixed 16x16 draw calls with ROM pointer tables `(dx, dy, tile, attr)` plus rotating OAM draw order (`ent_rot`).
4. **Expanded narrative system:** Add multi-page word-wrapped 26-char dialog boxes, `NPC_TEXT_LO/HI` pointer tables, `story_flags[8]`, and between-stage `ST_CUTSCENE` (plus optional `?` and `,` glyphs in `art::FONT`).
5. **First new arcade engines on Mapper 30:**
   - Top-down racing (`COS_16`/`SIN_16`, surface friction classes, ordered waypoints).
   - Compact 16x32 1v1 fighting prototype (frame-data tables, pushbox/hurtbox/hitbox, 8-frame ring buffer, best-of-3 round state machine).

### Stage B: Add MMC3 (Mapper 4)

1. **Mapper 4 config and IRQ handler:** Add `ld65` layout, bank-switching macros, and real scanline IRQ handlers (`$C000-$E001`) replacing the bare `rti`.
2. **Pseudo-3D racing:** Raster-bent roads via IRQ `PPUSCROLL` writes, NMI palette cycling, and 3 depth-scaled car sprite tiers.
3. **Expanded 1v1 fighter and sports cutscenes:** 1 KB/2 KB CHR-ROM bank swapping for 20+ animation poses per fighter and full-screen dunk/cinema frames.
4. **Battery-backed PRG-RAM (`$6000-$7FFF`):** Checksummed save slots for RPG flags, sports seasons, and high scores.
5. **APU DMC channel (`$4010-$4013`):** Short 1-bit delta-modulated samples for whistles, buzzers, hits, and announcer cues.

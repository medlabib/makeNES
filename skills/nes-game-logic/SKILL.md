---
name: nes-game-logic
description: Design, tune, and verify makeNES rules, native mechanics, stage overrides, difficulty curves, and win/loss conditions.
---

# NES Game Logic and Rules

Tune the existing engines through `GameSpec.rules`, `mechanics` and `stage_overrides`. They compile to native constants and data, not executable scripts. For supported fields and limits, see the GameSpec reference in `docs/wiki/GameSpec-Reference.md`.

For low-level 6502 fixed-point math and NMI constraints, see `skills/nes-6502-physics/SKILL.md`. For genre-specific controls and mechanics, see `skills/nes-arcade-genres/SKILL.md`.

## 1. Shared Engine State Machine

All 8 engines follow the same deterministic frame loop driven by NMI VBlank:

- `ST_TITLE`: Displays `TITLE_STR`, `STORY_STR`, and `TITLE_ART_*` (BG2 emblem or `title.png`). Pressing `Start` resets score, lives, HP, and `story_flags[8]`, then calls `try_start_intro_cutscene` (`after_level: 0`) before entering level 0.
- `ST_PLAY`: Active gameplay reading latched `joy1_cur`/`pad_new` (and `joy2_cur` for 2P fighting/sports). Advances physics, collision, AI, HUD, and audio at 60 Hz (NTSC).
- `ST_DIALOG`: Paused overlay (`top-down` NPC dialogue box, `26x3` wrapped text with `$FE` newline and `$FD` page wait). Advances on `A`, `B`, or `Start`.
- `ST_CUTSCENE`: Letterboxed intermission (`6` on most engines, `7` on `top-down`) triggered for `after_level == 0` (intro), between levels (`after_level == 1..levels-1`), or after the final stage (`after_level == levels`). Sets optional `flag_set` and switches music when `song` is set.
- `ST_END`: Victory screen (`5` on most engines, `6` on `top-down`) rendering `END_ART_*` (BG2 emblem or `ending.png`) plus the first matching `endings[]` variant (falling back to `ending_text`).
- `ST_OVER` / game over: Reached when lives or timer expire with no win condition met. Resets cleanly on `Start`.

## 2. `GameSpec.rules` Reference

Omit `rules` (or any field inside it) to keep each engine’s defaults. The compiler rejects unknown fields and rules unused by the selected genre.

| Field | Engine(s) | Range / Values | Default | Emitted Constant(s) |
|---|---|---|---|---|
| `difficulty` | `platformer`, `top-down`, `shmup`, `fighting` | `"easy"`, `"normal"`, `"hard"` | `"normal"` | Sets default `lives`, `player_hp`, `ai_skill` |
| `lives` | `platformer`, `top-down`, `shmup` | `1..=9` | `3` (`easy`: `5`, `hard`: `2`) | `START_LIVES` |
| `player_hp` | `platformer` | `1..=5` | `3` (`easy`: `4`, `hard`: `2`) | `START_HP` |
| `win_score_thousands` | All | `1..=9` | `0` (disabled) | `WIN_SCORE_THOUS` (polled by `check_win_score` after `play_frame`) |
| `gravity` | `platformer` | `40..=120` (`$28..=$78`) | `80` (`$50`) | `GRAV`, `GRAV_HOLD` |
| `jump_power` | `platformer` | `"low"`, `"normal"`, `"high"`, `"moon"` | `"normal"` | `JUMP_VY_HI`, `JUMP_VY_LO`, `GRAV_HOLD` |
| `coyote_frames` | `platformer` | `0..=12` | `6` | `COYOTE_FRAMES` |
| `jump_buffer_frames` | `platformer` | `0..=12` | `6` | `JUMP_BUF_FRAMES` |
| `speed_preset` | `top-down`, `shmup` | `"slow"`, `"normal"`, `"fast"` | `"normal"` | `TD_SPD_INT`, `TD_SPD_SUB`, `TD_DIAG_INT`, `TD_DIAG_SUB`, `SH_SPD_INT`, `SH_DIAG_INT`, `SH_DIAG_SUB` |
| `fire_cooldown` | `shmup` | `4..=20` | `10` | `FIRE_CD`, `FIRE_CD_RAPID`, `FIRE_CD_SPREAD` |
| `total_laps` | `racing`, `pseudo3d` | `1..=5` | `3` | `TOTAL_LAPS` |
| `top_speed` | `racing` | `28..=56` | `40` | `TOP_SPEED`, `BOOST_SPEED` |
| `fighter_hp` | `fighting` | `8..=24` | `16` | `MAX_HP` |
| `round_seconds` | `fighting` | `30..=99` | `99` | `ROUND_TIME_BCD` |
| `ai_skill` | `fighting` | `"calm"`, `"normal"`, `"fierce"` | From `difficulty` | `AI_PUNCH_CD`, `AI_KICK_CD` |
| `shot_clock` | `basketball` | `12..=35` | `24` | `SHOT_CLOCK_INIT` |
| `td_points` | `football` | `3..=9` | `7` | `TD_POINTS` |
| `match_points` | `basketball`, `football` | Basketball: 1–97; football: 1 to 100 minus touchdown points | 10 / 14 | `MATCH_POINTS` |

### Built-in Safety Check

`validate_rules` rejects `jump_power: "low"` combined with `gravity > 104` (`$68`), because that jump arc cannot clear standard 3-tile platformer gaps.

## 3. Native mechanics and stage overrides

- Use `mechanics` for supported abilities, ordinary enemy behavior, pickup interactions, objectives, animation timing and boss phases. The compiler checks genre compatibility and objective requirements. `player.abilities` alone does not grant a move.
- Use `stage_overrides[i]` for a stage’s palette, soundtrack cue, ordinary `E` enemy behavior, pickup quota or shmup enemy fire interval. Omitted entries inherit the existing defaults; explicit enemy tags and automatic boss music take precedence.
- Study `examples/sky-steps.json` for a pickup objective and `games/moonbound/spec.json` for an air jump and phased boss. Lint the actual map with the same spec, then verify with controller replays.

## 4. Tuning Guidelines

- **Platformer feel**: Start with `difficulty: "normal"`, `coyote_frames: 6`, and `jump_buffer_frames: 6`. Use `jump_power: "moon"` for low-gravity space stages (`GRAV_HOLD = $18`); raise `gravity` slightly (`92..=104`) only with `"normal"` or `"high"` jump power.
- **Difficulty curve**: In a shmup, use `stage_overrides[].enemy_fire_interval` (24–180 ticks) to tighten ordinary enemy repeat-fire cadence while retaining native first-shot delays and boss patterns. Keep early stages forgiving (`easy` or `normal`), escalate level geometry and enemy tiers (`E` -> `F` -> `J` -> `G`) via `makenes level`, and tie late cutscenes or `endings[]` thresholds (`min_score_thousands`) to skillful play.
- **Arcade pacing**: In `shmup`, lowering `fire_cooldown` from `10` to `6` makes bullet-heavy stages brisker; pair with `speed_preset: "fast"` only if enemies stay readable. In `fighting`, `ai_skill: "calm"` (`32/36` frame cooldowns) works well for 1P onboarding, while `"fierce"` (`14/18`) demands blocking and spacing.
- **Sports**: Lower `shot_clock` (`14..=18`) for faster basketball possessions; adjust `td_points` for football and `match_points` for the score either team needs to win.

## 5. Verification Workflow

1. Validate `GameSpec.rules`, level reachability, and story graph before releasing a ROM:
   ```bash
   makenes build --spec game.json --levels levels.txt -o out.nes \
     --strict --replay replay.json --screenshot out.png --report report.md
   ```
2. Confirm `level_lint` and `story_lint` pass, `emu_lag_frames == 0`, `emu_sprite_limit <= 8`, and `emu_replay` reaches the expected state, score and position. For a campaign, require a strict replay through the victory ending with measured gameplay in every stage and within OAM and logic/NMI budgets.
3. For builds with custom `jump_power` or `gravity`, test a multi-jump sequence in `replay.json` to confirm jumps clear gaps comfortably and land cleanly.

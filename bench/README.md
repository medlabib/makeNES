# makeNES Agent Benchmark Suite

Standardized benchmark tasks for comparing AI game-creation agents (and the built-in starter planner baseline) on deterministic NES ROM creation, validation, and runtime quality.

## Running

Score the built-in keyword planner baseline:

```bash
cargo run -- bench --tasks bench/tasks.json --planner-baseline -o bench/baseline_scorecard.md
```

Score a directory of agent submissions:

```bash
cargo run -- bench --tasks bench/tasks.json --submissions path/to/agent_run -o scorecard.md
```

## Submission Layout

Each task ID gets its own subdirectory under `--submissions`:

```text
agent_run/
  t1_platformer_meadow/
    spec.json       # required GameSpec JSON
    levels.txt      # optional ASCII/JSON levels
    music.json      # optional MusicSpec JSON
    assets/         # optional PNG asset overrides
    replay.json     # optional deterministic Mesen 2 replay
    meta.json       # optional {"agent":"...","model":"...","iterations":2,"tokens":12000,"wall_seconds":42.5}
```

## Scoring Rubric (100 points per task)

| Category | Max | Criteria |
|---|---:|---|
| Spec & Constraints | 20 | Valid `GameSpec` (+8), matching genre (+4), matching mapper (+2), `levels >= min_levels` (+2), story/dialogue requirements (+4) |
| Build & Level Lint | 20 | Clean `ca65`/`ld65` ROM build (+14), zero `level_lint` errors (+6) |
| Emulator Validation | 35 | Headless Mesen 2 passes (+20), `0` lag frames (+5), `<= 8` scanline sprites (+5), audio & visual response pass (+5) |
| Replay & Richness | 25 | Replay passes with visual change & `0` lag (+15), custom music (+4), story/dialogue (+3), custom assets (+3) |

A task counts as **PASS** when the build succeeds, level lint is clean, Mesen 2 validation passes, and total score is at least `70/100`.

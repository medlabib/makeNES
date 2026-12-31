# makeNES roadmap

makeNES is a compiler for agents making authentic NES games. The agent authors the GameSpec, art, levels and music. The compiler emits a deterministic native ROM within NES hardware limits. The emulator tests the result.

P0–P18 below record the implemented roadmap and the constraints that future changes must preserve. Physical-hardware verification remains a separate manual task.

## P0 — Correctness

- Repair existing engine and game-rule defects. Keep engine templates small and preserve existing specs.
- Make configurable fields effective or document their limited role. No silent claims of implemented mechanics.
- Make saved progress resumable with an explicit new-game/continue distinction. MMC3 uses stage checkpoints, not exact mid-stage save states.
- Verify that sports modes honor the selected controls and include viable opponent gameplay.

## P1 — Verification

- Require strict runtime checks for showcase and release validation. Preserve optional static-only workflows for compilation without Mesen.
- Add controller replays for each level, transitions, victory and defeat, cutscenes, both controller ports, and save restoration.
- Separate boot/play smoke tests, stage progression, full-campaign completion, and physical hardware evidence.
- Measure actual PPU/OAM, CPU and vblank budgets and tie level linting to the engine physics.
- Keep the 100% Rust line/function coverage gate and the locked Clippy/test checks. Add representative 6502 behavior tests.

## P2 — Expressive GameSpec

See the [supported choices and limits](wiki/GameSpec-Reference.md#native-mechanics), [schema](mechanics.schema.json) and [controller tests](../tests/support/mechanics.rs).

- Introduce opt-in bounded definitions for abilities, enemy behaviors, interactions, objectives, animation, and boss phases.
- Provide schemas, resource accounting, clear diagnostics and deterministic compilation into genre-specific data and assembly.
- Keep existing genre defaults compatible. Avoid arbitrary user code, unbounded scripting, and AI-provider dependencies.

## P3 — Agent iteration

See the [agent iteration workflow](wiki/MCP-Server.md#iterate-on-an-authored-game) and [end-to-end tests](../tests/support/iteration.rs).

- Extend the sandboxed MCP tools for resource inspection, art/music validation, deterministic input, emulator snapshots, and debugging.
- Support agent-driven playtest, diagnose, rebuild, and verify workflows via bounded inputs and outputs.
- Preserve provider independence and byte-identical outputs for identical specs, assets, seed, and pinned tools.

## P4 — Selective expansion

- Add genres and mappers when they provide documented creative benefits, fit NES limits, and reuse stable systems.
- Broaden reproducible toolchain and physical hardware verification, and improve downloadable builds and the browser player.
- Keep the CLI and MCP first-class. A full graphical editor is optional and outside the core compiler roadmap.

P4 added [UxROM](wiki/Engine-Architecture.md#mappers-and-memory-layout) as an explicit target for classic 128 KiB UNROM-style boards. It shares the stable CHR-RAM banking path and allows authored multi-stage campaigns on a simpler cartridge. Existing defaults and MMC3 features are preserved. The eight genre set remains unchanged until a distinct genre has a specific creative benefit and a representative full campaign. [Reproducible collections](wiki/Getting-Started.md#reproducible-showcase-collections) include the UxROM Starlight Paws variant and toolchain metadata. [Physical hardware evidence](HARDWARE.md#recording-a-physical-run) remains an independent manual gate.

## P5 — Compiler contracts and diagnostics

- Publish versioned JSON Schema contracts for [GameSpec](game-spec.schema.json), [rules](rules.schema.json), [levels](level.schema.json), [music](music.schema.json), and [replays](replay.schema.json), and expose GameSpec and replay definitions in MCP discovery.
- Reject misspelled authoring fields and rules the selected engine does not consume. Preserve the planner, default templates, and existing valid ROM generation.
- Check required level markers and whole top-down rooms in both ASCII and JSON. Model consumable keys, opened doors and two-dimensional room links in bounded static reachability; report uncertainty rather than falsely proving a level impossible.
- Report effective stage count/widths, ignored authoring hints, structured lint diagnostics and debug-map write failures. Keep lint and emulator evidence separate.

See the [GameSpec contract](wiki/GameSpec-Reference.md#machine-readable-contracts) and [regressions](../tests/support/contracts.rs). Static reachability is not a proof of actual controller timing or campaign completion.

## P6 — Whole-campaign runtime evidence

- Measure rendered gameplay from `main_loop` through `frame_wait_ready` (debug-only label after HUD preparation), and NMI service including entry, DMA and RTI throughout the actual controller replay.
- Accumulate missed-update NMIs from the lag byte before/after each interrupt, including rollover. Sample initialized palette RAM and visible 8x8 OAM entries each replay frame; record maxima, their frame numbers, sample counts and rendered-stage coverage.
- Require completed frame counts and zero cumulative lag, at most 8 sprites per scanline, the OAM budget, at most 29,780 elapsed logic cycles and at most 2,273 NMI cycles in strict replay validation. Tighter author expectations remain valid; missing evidence fails strict validation.
- Include JSON replay reports, hashes and stage coverage in verified collection manifests and ZIPs. Keep physical hardware evidence separate. No instrumentation code executes on the cartridge.

See [replay verification](wiki/CLI-Reference.md#whole-replay-hardware-evidence), the [replay schema](replay.schema.json), and [runtime regressions](../tests/support/runtime.rs). The observations are from the pinned Mesen emulator, not exhaustive instruction analysis or proof on a console.

## P7 — Stage-level creative direction

- Introduce opt-in [stage overrides](wiki/GameSpec-Reference.md#stage-level-creative-direction) for native NES palette banks, soundtrack selection and ordinary enemy behavior. Missing entries retain the existing theme, genre soundtrack policy and global mechanics. Explicit enemy markers and boss music keep precedence.
- Compile 8-, 16-, 32- and 64-step authored music tracks to the same 64-byte native tables. Permit independently repeating patterns per channel without a larger music driver or new playback costs.
- Validate stage bounds against the actual built campaign, enforce legal palette bytes and genre compatibility, and use the same resolved spawns for CLI/MCP level lint. Audit reports stage palette and soundtrack data costs.
- Preserve the existing ROMs and resource limits. Verify optional configuration in all engine templates and a real two-stage controller replay, including selected palette tables, song cues, enemy types and P6 hardware budgets.

See the [GameSpec schema](game-spec.schema.json), [music schema](music.schema.json) and [creative regressions](../tests/support/creative.rs). No new genre, arbitrary scripting, third-party model, or runtime asset loading is required.

## P8 — PPU timing deadlines

- Share gameplay timing boundaries between smoke and campaign tests. Record the actual rendered NMI deadline margin from the PPU position at handler entry, elapsed CPU cycles and RTI.
- Require measured nonnegative NTSC pre-render margin in strict validation, retaining the complete NMI budget. Verify overrun rejection with injected OAM DMA stalls; preserve existing cartridge hashes.

## P9 — Game logic and objectives

- Permit opt-in stage-specific collection goals with native exit checks, stage-aware lint and conditional HUD. Allow ordinary exploration stages and final boss stages in the same campaign.

## P10 — Enemy behavior

- Give top-down chasers an optional solid hitbox with axis-separated, wall-aware movement. Preserve existing default behavior and avoid an unbounded pathfinding algorithm.

## P11 — Traversal and gameplay

- Add optional drop-through for one-way platforms, using the existing landing rule rather than a timer or extra state. Authored layouts can offer a lower route without forcing players to walk off the edge.

## P12 — Level pacing

- Cap the procedural platformer pit probability and late-campaign pit budget, preserving safe starting and ending flats.
- Replace repetitions of a single generated top-down room layout with three native terrain patterns, retaining reachable doors and enemy spawns.

## P13 — Difficulty progression

- Allow authored shmup stages to vary ordinary enemy repeat-fire intervals independently from player resources and boss phases. Retain the initial reaction window and native projectile patterns.

## P14 — Narrative branches

- Compile optional flag-dependent cutscene variants, selected in authored order at stage boundaries. Support an unconditional fallback and lint impossible requirements and shadowed variants. Reuse the existing story flag RAM.

## P15 — Gameplay pacing evidence

- Count completed rendered gameplay updates per stage. Support optional author-selected minimum and maximum bounds with explicit failure on missing or inconsistent measurements. Include counts in replay reports and verified manifests.

## P16 — Showcase upgrades

- Apply stage-specific ember quotas to Crypt of Embers, reactive intermission dialogue to Metro Heat, and authored enemy firing progression to Solar Drift. Enable optional drop-through routes in Starlight Paws. Preserve original assets, layouts and mapper targets.
- Use measured P15 campaign update counts to set per-stage pacing regression windows (roughly ±20%) for every showcase and its UxROM variant. Keep controller-only verification, deterministic rebuilds and strict NES budgets.

## P17 — Agent-authored maps and native discovery

Release verification compares all eleven showcase ROMs against the [P16 golden SHA-256 manifest](P16-ROM-SHA256.txt), taken from the successful [P16 release workflow](https://github.com/medlabib/makeNES/actions/runs/52781354441). Intentional future cartridge changes require a reviewed manifest update and fresh replay evidence.

- Expose the native genre list, mapper budgets, map constraints and seven schemas through `makenes_capabilities`.
- Make explicit native genre planning available to CLI and MCP, while preserving legacy keyword inference.
- Share campaign preparation between the ROM compiler and `makenes_check`; author maps directly via `level_data` and inspect exact source maps, diagnostics and asset/music budgets without invoking the assembler.
- Keep file-based maps, existing gameplay, ROM identity and strict timing gates. Test generated-to-inline and file-to-inline byte identity and sandboxed input failures.

## P18 — Explicit native engine catalog

- One catalog maps each supported genre to its actual linked 6502 assembly, mapper requirement, authoring contract and original example. CLI/MCP selection cannot silently fall back to the platformer for a missing runtime.
- The [native engine contributor guide](NATIVE-ENGINES.md) records the work needed to add a new genre. Keep the existing eight engines working and require a real controller campaign for every new one.

## Browser port from makeSNES

- Add two independent touch/keyboard/controller ports to the existing native browser core, with responsive player controls and a collapsible cartridge shelf on compact screens.
- Release stuck input on pause, focus loss and gamepad disconnect; do not transfer an already connected controller to a different port.
- Bound ROM downloads and reject stale responses; check official hosted deep-link hashes before launching.
- Gate Pages on the served WASM core smoke test and Chromium tests using the actual compiled ROMs. The browser smoke is not a full campaign test.

## P19–P30 — Native expansion and acceptance

P19: browser regression acceptance, including real native Gridiron Blitz two-controller selection and Start, passed in [the browser workflow](https://github.com/medlabib/makeNES/actions/runs/52842404237).

- P20: native single-hero turn-based JRPG. Scope: room exploration, encounter state, attack/guard/tonic, escalating experience, and cleared-stage exit. Acceptance: deterministic ROM and controller-only campaign.
- P21: native single-unit grid tactics, discrete moves and alternating action turns.
- P22: native run-and-gun co-op, two independent controllers and ranged combat.
- P23: native scrolling brawler, traversal and close-range combat gates.
- P24: genre-aware authoring controls and precise diagnostics (implementation: distinct map families, controller contracts, blocked-foe diagnostics).
- P25: richer authored campaigns and enemy/pickup progression (implementation: deterministic staged encounter starters).
- P26: independent difficulty and balance evidence across the new modes (implementation: bounded ordinary foe HP and JRPG tonic stock).
- P27: agent-friendly capability discovery, examples and replay recipes (implementation: bundled `makenes_example` for all native engines).
- P28: include the four new original examples in the source-linked showcase collection; gate Pages on real controller campaigns and replay their input timelines in the browser core, including a differential P2 check.
- P29: full controller and strict timing/OAM matrix for the four expansion engines on NROM, UxROM, UNROM 512 and MMC3; live difficulty RAM assertions and a two-stage JRPG experience regression.
- P30: update discovery and documentation, generate the verified collection with strict campaign reports, retain the eleven P16 hashes, and verify CI and Pages before claiming completion.

Each new engine must have its own 6502 gameplay, an original authored example and a passing controller campaign before it is promoted as an accepted showcase. Existing football, basketball and fighting already have native engines and should be improved rather than duplicated.

## Evidence required for completion

Every change must retain the project's existing test and coverage gates. A new engine capability needs a focused behavior test. A showcase is campaign-complete only with a repeatable controller replay reaching its actual victory ending, not merely a passed boot or movement check. Physical hardware claims require console evidence.

## P31–P35 — Resource-aware agent iteration

- **P31:** One versioned resource ledger in audit, check, build, inspect,
  playtest and validation responses. Debug-only absolute constants preserve compiled tile counts and authored OAM limits across linked tools, without cartridge bytes. Each resource carries limit, used, signed
  headroom, evidence and status; unknown values are explicit.
- **P32:** Static tile and mapper bank accounting using the actual packed stage
  maps, plus an optional isolated temporary link probe for zero-page, BSS,
  fixed PRG and switch-bank allocations. Default static preflight stays
  assembler-free; a failed probe retains the static report.
- **P33:** Read-only budget comparison tool, with signed deltas only for
  comparable evidence and identical mapper layouts. Replay deltas require
  matching complete replay hashes.
- **P34:** Deterministic recommendations for specific tight or over-budget
  resources. Missing evidence stays unknown; no automatic changes to cartridge
  code, constraints or creative decisions.
- **P35:** Publish the machine-readable budget schema and MCP discovery,
  document the authoring loop, and gate on tests for all four mapper layouts,
  negative headroom, probe/build hash identity, malformed inputs, runtime
  comparison and incomplete replay behavior.

See [live hardware budget](wiki/MCP-Server.md#live-hardware-budget-p31p35).
Keep strict Mesen acceptance and the P16 cartridge hashes unchanged.

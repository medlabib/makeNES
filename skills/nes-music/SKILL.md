---
name: nes-music
description: Compose 4-channel NES 2A03 APU chiptune music (Pulse 1 lead, Pulse 2 harmony/arp, Triangle bass, Noise drums), victory/defeat jingles, and SFX with ducking for makeNES.
---

# NES 2A03 Music and SFX Workflow

Use this skill when composing, converting, tuning, or debugging background music (BGM), jingles, and SFX across all 8 engines in `asm/*.s`.

## 1. Hardware Channels (NTSC 2A03)

| Channel | Registers | Role in makeNES | SFX Duck Timer |
|---|---|---|---|
| Pulse 1 | `$4000-$4003` | Lead melody (`25%` duty, `$94-$96`) | `sfx_p1_t` (jump, shot, die) |
| Pulse 2 | `$4004-$4007` | Harmony / fast arpeggios (`12.5%` duty, `$52`) and jingles | `sfx_p2_t` (collect, talk, win) |
| Triangle | `$4008-$400B` | Bassline (`$81` linear counter) | None (silenced during jingles) |
| Noise | `$400C-$400F` | Drum groove (`1`=kick, `2`=snare, `3`=hi-hat) | `sfx_noise_t` (stomp, hit, attack) |
| DMC (MMC3) | `$4010-$4013` | 1-bit DPCM samples at `$FC00` (`fighting`, `pseudo3d`, `football`, `basketball`) | None |

Keep `$4015 = $0F` (enable P1, P2, Tri, Noise; bit 4 `$10` added on DMC writes) and `$4017 = $40` (disable APU frame IRQ).

## 2. NTSC Period Math and Helper Script

For Pulse channels: `timer = round(1789773 / (16 * freq_hz)) - 1` (valid 11-bit range: `8..=2047`).
Triangle plays one octave lower for the same timer value (`32 * freq_hz`).

Generate `ca65` `.byte` tables with [`scripts/compose_nes.py`](scripts/compose_nes.py):

```bash
# Print 27-note NTSC table (0 = rest, 1..27 = C3..G5)
python3 skills/nes-music/scripts/compose_nes.py --table

# Convert a 32/64-step melody or bassline to ca65 .byte rows
python3 skills/nes-music/scripts/compose_nes.py \
  --label BGM_LEAD \
  --track "G4 - A4 Bb4 C5 - Bb4 A4 G4 - - G4 A4 - Bb4 - C5 - D5 C5 Bb4 - A4 G4 F4 - G4 - A4 - - -"

# Export a MusicSpec JSON for `makenes build --music music.json`
python3 skills/nes-music/scripts/compose_nes.py --json --preset top-down --tempo 9 --out music.json
```

## 3. Data-Driven `MusicSpec` JSON (`--music`)

All 8 engines support 3 songs x 64 steps (`main`, optional `alt`, optional `boss` with A/B sections; 8-, 16- and 32-step tracks auto-tile independently to 64 steps), `tempo` (`3..=24` frames/step), `win_jingle`/`die_jingle` (`1..=16` notes), software decay envelopes (`ENV_LEAD`/`ENV_HARM`), and a built-in `JINGLE_1UP`. Pass `--music music.json` on the CLI, `"music": "music.json"` over MCP, or embed `"music": { ... }` inside `spec.json`.

In GameSpec, use `stage_overrides[i].song` to choose main, alt or boss for individual stages; omitted cues preserve the existing genre selection and automatic boss encounters still override the cue. Compact patterns are expanded by the Rust compiler; when using the standalone helper, keep its documented 32/64-step workflow. Check both the cue and the APU activity in a replay.

## 4. Genre Composition Recipes

- `platformer` (C minor, ~140 BPM, `tempo = 8` frames/step): pentatonic lead on Pulse 1, triad arpeggio on Pulse 2, octave-drop bass on Triangle, `kick-hat-snare-hat` groove on Noise.
- `top-down` (D Dorian, ~112 BPM, `tempo = 10` frames/step): sparse lead on Pulse 1, half-time arpeggio on Pulse 2, pedal ostinato on Triangle, quiet shaker and soft kick on Noise.
- `shmup` (E minor, ~160 BPM, `tempo = 7` frames/step): driving lead on Pulse 1, fast chord arpeggios on Pulse 2, root-note bass on Triangle, tight kick/snare/hat on Noise.

## 5. 6502 Safety Rules for Audio Code

1. Save `X` and `Y` across `jsr play_sfx`. `play_sfx` clobbers `A`, `X`, and `Y`. Inside enemy or bullet loops (`ldx #0 ... inx`), save `X` in `ent_i` or on the stack.
2. Silence on Pause and Title: call `silence_apu` (`$4000/$4004/$400C = $30`, `$4008 = $00`) when entering `ST_TITLE` or `ST_PAUSE`.
3. Duck instead of clobbering: skip BGM writes to Pulse 1/2 or Noise while its `sfx_*_t > 0`; decrement all duck timers once per frame inside `update_audio`.
4. Loop length: keep compiled `SONG_*_LEAD`, `HARM`, `BASS`, and `DRUM` tables 64 bytes each (masked with `and #$3F`). Terminate jingles with `$FF`.
5. Check in Mesen 2: after editing `asm/*.s` or `music.json`, confirm `emu_audio` passes (`apu_writes > 0`) and `emu_lag_frames == 0`.


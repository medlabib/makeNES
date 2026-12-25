---
name: nes-music
description: Author authentic 4-channel NES 2A03 APU chiptune music (Pulse 1 lead, Pulse 2 harmony/arp, Triangle bass, Noise drums), victory/defeat jingles, and SFX with ducking for makeNES.
---

# NES 2A03 Music & SFX Workflow

Use this skill when composing, converting, tuning, or debugging background music (BGM), jingles, and sound effects across `asm/platformer.s`, `asm/topdown.s`, and `asm/shmup.s`.

## 1. Hardware Channels (NTSC 2A03)

| Channel | Registers | Role in makeNES | SFX Duck Timer |
|---|---|---|---|
| **Pulse 1** | `$4000–$4003` | Lead melody (`25%` duty, `$94–$96`) | `sfx_p1_t` (jump, shot, die) |
| **Pulse 2** | `$4004–$4007` | Harmony / fast arpeggios (`12.5%` duty, `$52`) + jingles | `sfx_p2_t` (collect, talk, win) |
| **Triangle** | `$4008–$400B` | Punchy bassline (`$81` linear counter) | — (silenced during jingles) |
| **Noise** | `$400C–$400F` | Drum groove (`1`=kick, `2`=snare, `3`=hi-hat) | `sfx_noise_t` (stomp, hit, attack) |

Always leave `$4015 = $0F` (enable P1, P2, Tri, Noise) and `$4017 = $40` (disable APU frame IRQ).

## 2. NTSC Period Math & Helper Script

For Pulse channels: `timer = round(1789773 / (16 * freq_hz)) - 1` (valid 11-bit range: `8..=2047`).
Triangle plays one octave lower for the same timer value (`32 * freq_hz`).

Generate verified `ca65` `.byte` tables with [`scripts/compose_nes.py`](scripts/compose_nes.py):

```bash
# Print canonical 27-note NTSC table (0 = rest, 1..27 = C3..G5)
python3 skills/nes-music/scripts/compose_nes.py --table

# Convert a 32/64-step melody or bassline to ca65 .byte rows
python3 skills/nes-music/scripts/compose_nes.py \
  --label BGM_LEAD \
  --track "G4 - A4 Bb4 C5 - Bb4 A4 G4 - - G4 A4 - Bb4 - C5 - D5 C5 Bb4 - A4 G4 F4 - G4 - A4 - - -"

# Export a ready-to-use MusicSpec JSON for `nes-forge build --music music.json`
python3 skills/nes-music/scripts/compose_nes.py --json --preset top-down --tempo 9 --out music.json
```

## 3. Data-Driven `MusicSpec` JSON (`--music`)

All three engines support **3 songs × 64 steps** (`main`, optional `alt`, optional `boss` with A/B sections; 32-step tracks are auto-tiled to 64 steps), `tempo` (`3..=24` frames/step), `win_jingle`/`die_jingle` (`1..=16` notes), plus automatic software decay envelopes (`ENV_LEAD`/`ENV_HARM`) and a built-in `JINGLE_1UP`. Pass `--music music.json` on the CLI, `"music": "music.json"` over MCP, or embed `"music": { ... }` directly inside `spec.json`.

## 4. Genre Composition Recipes

- **`platformer` (`C minor`, ~140 BPM, `tempo = 8` frames/step):** energetic pentatonic melody on Pulse 1, rolling triad arpeggio on Pulse 2, pulsing octave-drop bass on Triangle, driving `kick-hat-snare-hat` rock groove on Noise.
- **`top-down` (`D Dorian`, ~112 BPM, `tempo = 10` frames/step):** sparse atmospheric melody on Pulse 1, gentle half-time arpeggio on Pulse 2, pedal ostinato on Triangle, restrained shaker/soft kick on Noise.
- **`shmup` (`E minor`, ~160 BPM, `tempo = 7` frames/step):** relentless arcade hook on Pulse 1, 16th-feel chord arpeggios on Pulse 2, pumping root-note bass on Triangle, snappy kick/snare/hat pulse on Noise.

## 5. 6502 Safety Rules for Audio Code

1. **Preserve `X` and `Y` across `jsr play_sfx`!** `play_sfx` clobbers `A`, `X`, and `Y`. Inside any enemy or bullet loop (`ldx #0 ... inx`), save `X` in `ent_i` or on the stack.
2. **Silence cleanly on Pause & Title:** Call `silence_apu` (`$4000/$4004/$400C = $30`, `$4008 = $00`) whenever entering `ST_TITLE` or `ST_PAUSE`.
3. **Ducking, never clobbering:** Never write a BGM note to Pulse 1/2 or Noise while its matching `sfx_*_t > 0`; decrement all duck timers once per frame inside `update_audio`.
4. **Loop length:** Keep compiled `SONG_*_LEAD`, `HARM`, `BASS`, and `DRUM` tables **64 bytes** each (masked with `and #$3F`). Terminate jingles with `$FF`.
5. **Verify in Mesen 2:** After editing `asm/*.s` or `music.json`, confirm `emu_audio` passes (`apu_writes > 0`) and `emu_lag_frames == 0`.

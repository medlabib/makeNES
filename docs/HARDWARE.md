# Hardware Flashing & CRT Safety Guide

NES Forge emits bootable iNES 1.0 (**NROM-256**, Mapper 0) and NES 2.0 (**UNROM 512**, Mapper 30, 32 KB CHR-RAM) ROMs ready for flash cartridges and real NTSC/PAL NES/Famicom hardware.

## Supported Flash Cartridges

Use `nes-forge flash <rom.nes> --target <target>` for ROM-specific commands and CRT checks:

| Target | Mapper 0 (NROM) | Mapper 30 (UNROM 512) | Notes |
|--------|-----------------|-----------------------|-------|
| `everdrive` | Yes | Yes (N8 Pro) | Copy to `/EDFC/games/` on microSD |
| `inlretro` | Repro board | Yes (recommended) | `inlretro -s scripts/inlretro2.lua -c NES -m unrom512` |
| `nesmaker` | Use Mapper 30 | Yes | Flash via USB Mapper 30 (32 KB CHR-RAM) profile |
| `powerpak` | Yes | Needs community mapper | Stock firmware lacks built-in Mapper 30 |

## CRT-Safe Design Rules

1. **No `$0D` ("blacker than black")**: can cause sync loss on consumer CRTs. Enforced statically, at runtime in Mesen 2, and by `nes-forge flash`.
2. **Sprite outline contrast**: player and enemy palettes are checked against the backdrop luminance (`Δluma >= 40`).
3. **Overscan title-safe HUD**: HUD sprites render at `Y = 11`, `X = 16..=218`, safely inside the NTSC title-safe rectangle (`Y: 8..=224`, `X: 8..=240`).
4. **Bus-conflict safety (UNROM 512)**: PRG bank switches use `tax; sta BANK_TABLE,x` against an identity lookup table in the fixed bank (`$C000-$FFFF`).

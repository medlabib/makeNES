# Hardware and Flash Carts

See also [`docs/HARDWARE.md`](../HARDWARE.md) for the short summary table.

## Supported Targets (`nes-forge flash`)

| Target | Mapper 0 (NROM-256) | Mapper 4 (MMC3) | Mapper 30 (UNROM 512) | Notes |
|---|---|---|---|---|
| `everdrive` | Yes | Yes (incl. battery SRAM) | Yes (N8 Pro) | Copy `.nes` into `/EDFC/games/` (or `/EDN8/`) on microSD |
| `inlretro` | Repro board | Yes (TxROM board) | Yes (recommended) | `inlretro -s scripts/inlretro2.lua -c NES -m <unrom512\|mmc3> -w game.nes` |
| `nesmaker` | Use Mapper 30 | Use EverDrive/INLRetro | Yes | USB Mapper 30 (32 KB CHR-RAM) flashing profile |
| `powerpak` | Yes | Yes | Community mapper | Stock PowerPak firmware lacks built-in Mapper 30 |

## CRT Safety Rules

1. No `$0D` ("blacker than black"): can destabilize sync on consumer CRTs. Blocked at palette extraction, static validation, runtime Mesen 2 palette RAM checks, and `flash`.
2. Sprite/backdrop contrast: `crt_contrast` checks player and enemy outline contrast against the active backdrop luminance.
3. Overscan title-safe HUD: score, stage indicator, and lives sit at `Y = 11..21`, `X = 16..=218` inside the NTSC title-safe rectangle.
4. Bus-conflict safety (Mapper 30): bank switches index an identity `BANK_TABLE` in the fixed `$C000-$FFFF` bank.
5. Hardware sprite limit: Mesen 2 checks confirm max sprites on any scanline stays `<= 8` and `lag_count` stays `0`.
6. Scanline IRQ & battery PRG-RAM (Mapper 4 / MMC3): `PPUCTRL` keeps BG at `$0000` and sprites at `$1000` for clean PA12 IRQ clocking; battery PRG-RAM (`$6000-$7FFF`) validates a magic signature and checksum on boot.

## Verification Boundaries

CI automates **ROM-format/static checks** and **headless Mesen 2.1.1 runtime checks** (including controller replays and scanline IRQ telemetry). Physical console and flash-cart compatibility is tracked separately in [`docs/HARDWARE.md`](../HARDWARE.md) and should be verified on target hardware before cartridge releases.

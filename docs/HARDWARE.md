# Hardware Flashing and CRT Safety Guide

makeNES emits bootable iNES 1.0 (NROM-256, Mapper 0), NES 2.0 (UNROM 512, Mapper 30, 32 KB CHR-RAM), and iNES MMC3 (Mapper 4 / TxROM, 16 KB CHR-ROM + 8 KB battery PRG-RAM) ROMs for flash cartridges and real NTSC/PAL NES/Famicom consoles.

## Supported Flash Cartridges

Run `nes-forge flash <rom.nes> --target <target>` for ROM-specific flashing commands and CRT checks:

| Target | Mapper 0 (NROM) | Mapper 4 (MMC3) | Mapper 30 (UNROM 512) | Notes |
|---|---|---|---|---|
| `everdrive` | Yes | Yes (incl. battery SRAM) | Yes (N8 Pro) | Copy to `/EDFC/games/` on microSD |
| `inlretro` | Repro board | Yes (TxROM board) | Yes (recommended) | `inlretro -s scripts/inlretro2.lua -c NES -m <unrom512\|mmc3>` |
| `nesmaker` | Use Mapper 30 | Use EverDrive/INLRetro | Yes | USB Mapper 30 (32 KB CHR-RAM) board only |
| `powerpak` | Yes | Yes | Needs community mapper | Stock firmware lacks built-in Mapper 30 |

## CRT Safety Rules

1. No `$0D` ("blacker than black"): can trigger sync loss on consumer CRTs. Checked statically, at runtime in Mesen 2, and by `nes-forge flash`.
2. Sprite outline contrast: player and enemy palettes are checked against backdrop luminance (`delta luma >= 40`).
3. Overscan title-safe HUD: sprite HUDs render at `Y = 11`, `X = 16..=218`, and BG / Sprite 0 HUDs sit on nametable row 1 (`Y = 8..=16`), inside the NTSC title-safe rectangle (`Y: 8..=224`, `X: 8..=240`).
4. Bus-conflict safety (UNROM 512): PRG bank switches use `tax; sta BANK_TABLE,x` against an identity lookup table in the fixed bank (`$C000-$FFFF`).
5. Scanline IRQ and CHR stability (MMC3): `PPUCTRL` keeps BG at `$0000` and sprites at `$1000` for clean PA12 clocking, and battery PRG-RAM (`$6000-$7FFF`) writes a magic header + checksum.

## Verification Levels

Emulator verification in Mesen 2 is a strong pre-hardware filter, not a substitute for testing on a physical NES or Famicom. makeNES tracks three distinct verification layers:

| Layer | Status | What It Proves |
|---|---|---|
| ROM format & static CRT checks | Automated in CI | Valid iNES 1.0 / NES 2.0 headers, reset/NMI/IRQ vectors, byte-identical SHA-256 builds, no `$0D` palette bytes, overscan-safe HUD |
| Headless Mesen 2.1.1 runtime | Automated in CI | Boots to `ST_PLAY`, responds to Port 1 & Port 2 inputs, `0` lag frames, `<= 8` sprites/scanline, APU/DMC writes, MMC3 scanline IRQs, and deterministic controller replays |
| Physical NES / flash-cart run | Hardware checklist | Real-console PPU alignment, analog CRT sync, cartridge slot power-on RAM state, and battery SRAM retention across power cycles (not yet attested by CI) |

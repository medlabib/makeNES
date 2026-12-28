# Hardware Flashing and CRT Safety Guide

makeNES emits iNES 1.0 (NROM-256, Mapper 0; UxROM, Mapper 2, 128 KiB PRG and 8 KiB CHR-RAM), NES 2.0 (UNROM 512, Mapper 30, 32 KB CHR-RAM), and iNES MMC3 (Mapper 4 / TxROM, 16 KB CHR-ROM + 8 KB battery PRG-RAM) ROMs for flash cartridges and physical NES/Famicom testing. Runtime timing is NTSC-first; PAL timing and real-console compatibility require separate evidence.

## Supported Flash Cartridges

Run `makenes flash <rom.nes> --target <target>` for ROM-specific flashing commands and CRT checks:

| Target | Mapper 0 (NROM) | Mapper 2 (UxROM) | Mapper 4 (MMC3) | Mapper 30 (UNROM 512) | Notes |
|---|---|---|---|---|---|
| `everdrive` | Yes | Check firmware | Yes (incl. battery SRAM) | Yes (N8 Pro) | Copy to `/EDFC/games/` on microSD |
| `inlretro` | Repro board | Matching UNROM board | Yes (TxROM board) | Yes (recommended) | `inlretro -s scripts/inlretro2.lua -c NES -m <unrom512\|mmc3>` |
| `nesmaker` | Use Mapper 30 | Use Mapper 30 | Use EverDrive/INLRetro | Yes | USB Mapper 30 (32 KB CHR-RAM) board only |
| `powerpak` | Yes | Check firmware | Yes | Needs community mapper | Stock firmware lacks built-in Mapper 30 |

## CRT Safety Rules

1. No `$0D` ("blacker than black"): can trigger sync loss on consumer CRTs. Checked statically, at runtime in Mesen 2, and by `makenes flash`.
2. Sprite outline contrast: player and enemy palettes are checked against backdrop luminance (`delta luma >= 40`).
3. Overscan title-safe HUD: sprite HUDs render at `Y = 11`, `X = 16..=218`, and BG / Sprite 0 HUDs sit on nametable row 1 (`Y = 8..=16`), inside the NTSC title-safe rectangle (`Y: 8..=224`, `X: 8..=240`).
4. Bus-conflict safety (UxROM and UNROM 512): PRG bank switches use `tax; sta BANK_TABLE,x` against an identity lookup table in the fixed bank (`$C000-$FFFF`).
5. Scanline IRQ and CHR stability (MMC3): `PPUCTRL` keeps BG at `$0000` and sprites at `$1000` for clean PA12 clocking, and battery PRG-RAM (`$6000-$7FFF`) writes a magic header + checksum.

## Verification Levels

Mesen catches many cartridge and runtime problems before hardware testing. The project tracks three kinds of evidence, and none of the automated checks establishes physical-console compatibility:

| Layer | Status | What It Proves |
|---|---|---|
| ROM format & static CRT checks | Automated in CI | Valid iNES 1.0 / NES 2.0 headers, reset/NMI/IRQ vectors, byte-identical SHA-256 builds, no `$0D` palette bytes, overscan-safe HUD |
| Headless Mesen 2.1.1 runtime | Automated in CI | Boots to `ST_PLAY`, responds to Port 1 & Port 2 inputs, `0` lag frames, `<= 8` sprites/scanline, APU/DMC writes, MMC3 scanline IRQs, and deterministic controller replays; strict campaign reports also record visible OAM, peak logic/NMI cycles, minimum rendered-NMI PPU-dot margin before pre-render, and rendered-stage coverage |
| Physical NES / flash-cart run | Hardware checklist | Real-console PPU alignment, analog CRT sync, cartridge slot power-on RAM state, and battery SRAM retention across power cycles (not yet attested by CI) |


## NTSC timing validation

Smoke tests and deterministic replays time gameplay through the frame-ready handshake, after HUD preparation. Rendered NMIs must finish before pre-render begins. The observer derives a signed dot margin from the real PPU entry position and the elapsed CPU cycles including DMA stalls and RTI. Strict validation fails on a negative or missing margin even if the whole-NMI cycle limit is met. The observer leaves ROM bytes unchanged. This conservative check covers the NMI as a whole; intentional forced-blank initialization and MMC3 raster IRQs are separate from it.

## Recording a physical run

`makenes flash game.nes --target everdrive --dbg game.dbg --json` returns the ROM SHA-256, a mapper-specific checklist, and `hardware_status: "unverified"`. The compatibility flag is a header-based planning hint, not console evidence. Confirm board revision, firmware, PRG/CHR-RAM size and hardwired mirroring before programming a cartridge.

Copy [hardware-run-template.json](hardware-run-template.json) for each actual run. Record the exact ROM hash and commit (see the collection manifest), console and region, cartridge/flashcart hardware and firmware, display, observed outcomes, and any photo/video or test log reference. Use `not_tested` or `not_applicable` rather than guessing. UxROM/UNROM 512 campaigns of at least seven stages must cross stage 6 → 7 to exercise another PRG bank; MMC3 requires a checkpoint power-cycle test. Record PAL results separately from NTSC. Do not mark a ROM hardware-verified until the evidence is reviewed and tied to that specific SHA-256.


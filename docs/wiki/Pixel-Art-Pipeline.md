# Pixel-Art Pipeline

**makeNES** ships a perceptual **OKLab** palette quantizer, the `nes-forge art` CLI normalizer/auditor, and a reusable workflow skill at [`skills/nes-pixel-art/SKILL.md`](../../skills/nes-pixel-art/SKILL.md).

## Asset Directory Layout

Pass `--assets <dir>` (or a single PNG file) to `nes-forge build`:

| File | Dimensions | Slot / Palette |
|------|------------|----------------|
| `player.png` | `16x16`, `32x16`, or `48x16` | Walk 0, walk 1, optional jump/cast frame 3 (`SPR0`) |
| `enemy.png` | `16x16` or `32x16` | Ground walker 2 frames (`SPR1`) |
| `flyer.png` | `16x16` or `32x16` | Flying enemy 2 frames (`SPR3`, platformer) |
| `item.png` | `16x16` | Collectible tile; also defines `BG2` subpalette |
| `tiles.png` | `144x16` (or multiples of 8) | 9 horizontal 16×16 metatiles (slot 5 transparent preserves `item.png`) |

## AI-to-NES Normalization Workflow

1. Generate a **single horizontal sprite strip** containing all animation poses on a **flat single-color chroma background** (e.g., `#FF00FF`) with bold dark outlines and at most 3 interior colors.
2. Normalize and preview with `nes-forge art`:
   ```bash
   cargo run -- art raw_player.png -o assets/player.png \
     --width 16 --height 16 --frames 3 --strip-bg --anchor bottom \
     --palette 20,27,0F --preview player_6x.png --scale 6
   ```
3. Inspect the 6× dark-checkerboard preview for silhouette readability, eyes, outlines, contact alignment, and isolated pixels.
4. Refine pixels if needed and run `--audit-only` to verify 0 warnings:
   ```bash
   cargo run -- art assets/player.png --audit-only --frames 3 --anchor bottom
   ```

## Color Quantization Details (`src/palette.rs`)

- Matches sRGB pixels to the 52 legal canonical NTSC 2C02 colors using **OKLab** squared Euclidean distance.
- Excludes illegal `$0D` ("blacker than black") and duplicate grays/blacks.
- When an image has `> 3` NES colors, selects the dominant color first and then chooses the remaining two colors maximizing `sqrt(count) * min_oklab_dist_sq` so small high-contrast eyes and `$0F` outlines survive quantization.
- Optional `--dither` applies subtle 2×2 Bayer threshold offsets during palette mapping.

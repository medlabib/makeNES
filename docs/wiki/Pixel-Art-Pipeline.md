# Pixel-Art Pipeline

makeNES includes an OKLab palette quantizer, the `makenes art` CLI normalizer and checker, and a workflow skill at [`skills/nes-pixel-art/SKILL.md`](../../skills/nes-pixel-art/SKILL.md).

## Asset Directory Layout

Pass `--assets <dir>` (or a single PNG file) to `makenes build`:

| File | Dimensions | Slot / Palette |
|---|---|---|
| `player.png` | `16x16`, `32x16`, or `48x16` | Walk 0, walk 1, optional jump/cast frame 3 (`SPR0`) |
| `enemy.png` | `16x16` or `32x16` | Ground walker 2 frames (`SPR1`) |
| `flyer.png` | `16x16` or `32x16` | Flying/wisp/dive-bomber enemy 2 frames (`SPR3`, platformer, top-down, and shmup) |
| `boss.png` | `16x16` or `32x16` | Stage boss 2 frames (`$B0..=$B7`, shared by the platformer, top-down, and shmup engines) |
| `item.png` | `16x16` | Collectible tile (`BG2` subpalette; overrides metatile slot 6 on `platformer` and `top-down` only) |
| `tiles.png` | `144x16` (or multiples of 8) | 9 horizontal 16x16 metatiles (slot 5 transparent preserves `item.png`) |
| `title.png` | up to `128x32` (multiples of 8) | Optional title emblem/banner (`<= 48` deduplicated tiles, `BG2` `1=bright, 2=mid, 3=dark`, blank `$00` skips backdrop, packed avoiding `$C0..=$C7` last; built-in 32x32 fallback) |
| `ending.png` | up to `128x32` (multiples of 8) | Optional victory emblem/banner (`<= 48` deduplicated tiles, `BG2` `1=bright, 2=mid, 3=dark`, blank `$00` skips backdrop, packed avoiding `$C0..=$C7` last; built-in 32x32 fallback) |

## AI-to-NES Normalization Workflow

1. Generate one horizontal sprite strip containing all animation poses on a flat single-color chroma background (such as `#FF00FF`) with dark outlines and at most 3 interior colors.
2. Normalize and preview with `makenes art`:
   ```bash
   cargo run -- art raw_player.png -o assets/player.png \
     --width 16 --height 16 --frames 3 --strip-bg --anchor bottom \
     --palette 20,27,0F --preview player_6x.png --scale 6
   ```
3. Check the 6x dark-checkerboard preview for silhouette clarity, eyes, outlines, contact alignment, and isolated pixels.
4. Edit pixels if needed and run `--audit-only` to confirm 0 warnings:
   ```bash
   cargo run -- art assets/player.png --audit-only --frames 3 --anchor bottom
   ```

## Per-stage palette direction

For fully authored palettes rather than preset themes, use `stage_overrides[i].palette` as described in the [GameSpec reference](GameSpec-Reference.md#stage-level-creative-direction). The compiler writes the same native 32-byte palette table for each stage, with one shared backdrop and four three-color banks each for backgrounds and sprites. Palette overrides recolor existing indices; PNGs are still quantized once with the existing asset pipeline. Preview every stage to confirm the index assignments and sprite/background contrast, especially the HUD and the title/ending art.

## Color Quantization Details (`src/palette.rs`)

- Matches sRGB pixels to the 52 legal canonical NTSC 2C02 colors using OKLab squared Euclidean distance.
- Excludes illegal `$0D` ("blacker than black") and duplicate grays/blacks.
- When an image has `> 3` NES colors, selects the dominant color first, then chooses the remaining two colors maximizing `sqrt(count) * min_oklab_dist_sq` so small high-contrast eyes and `$0F` outlines survive quantization.
- Optional `--dither` applies 2x2 Bayer threshold offsets during palette mapping.


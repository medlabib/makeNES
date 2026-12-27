---
name: nes-pixel-art
description: Workflow for authoring and normalizing NES 2C02 pixel art (sprites, animation strips, items, and 16x16 tiles) with makenes art.
---

# NES Pixel Art Workflow

Use this skill when creating, normalizing, checking, or polishing PNG assets for `makenes` (`player.png`, `enemy.png`, `flyer.png`, `boss.png`, `item.png`, `tiles.png`).

## 1. Workflow

1. Concept or AI draft (optional): generate one horizontal strip holding all poses of a character on a flat single-color chroma background. Separate per-frame generations cause proportion drift.
2. Normalize with `makenes art`:
   ```bash
   makenes art raw_player.png -o assets/player.png \
     --width 16 --height 16 --frames 3 --strip-bg --anchor bottom \
     --preview scratch/player_6x.png --scale 6
   ```
   - `anchor`: `bottom` for grounded actors (`player.png`, `enemy.png`), `center` for flying actors and items (`flyer.png`, `item.png`), `full` for full-bleed tiles.
   - Use `--palette 20,27,0F` to lock a 3-color NES subpalette, or `--dither` for 2x2 Bayer transitions.
3. Inspect at 1x and zoomed 6x on the dark checkerboard preview (`--preview`): check silhouettes, eyes, outlines, contact alignment, and isolated pixels.
4. Refine and check: fix single-pixel jaggies, outline breaks, or floating feet in your source or generator script, then run:
   ```bash
   makenes art assets/player.png --audit-only --frames 3 --anchor bottom \
     --preview scratch/player_6x.png --scale 6
   ```

## 2. Prompting AI Image Tools

Ask for these constraints explicitly:
- One flat solid chroma background (`#FF00FF` or `#00FF00`), with no scenery, shadows, floor lines, or labels.
- One horizontal frame strip (e.g. 3 side-view frames facing right: walk 1, walk 2, jump/cast) with matching height and proportions.
- Blocky 8-bit silhouette, 1 px dark outer outline, at most 3 interior colors plus transparency.
- No gradients, glow, blur, anti-aliasing, or text.

## 3. 16x16 Craft Checklist

- Silhouette first: at 1x in solid color, headgear, ears, wings, or held items should identify the actor.
- 3-color + transparent limit: every NES sprite and 16x16 BG attribute block holds 3 opaque colors plus backdrop/transparent. Put eyes and bright rims on the highest-contrast slot.
- Top-left light direction: keep highlights on top/left faces and shadows on bottom/right across every tile and sprite.
- Hue-shifted ramps: pick cooler blues/purples for shadows and warmer golds/whites for highlights inside the NTSC 2C02 palette.
- Clean curves: avoid stray diagonal doubles and isolated orphan pixels; step curves cleanly (`3-2-1`).
- Grounding: anchor grounded actors (`player.png` walk frames, `enemy.png`) and standing decor (lantern posts, bushes) flush on row 15.
- Animation beats:
  - Walk cycle: opposing strides and subtle bob/tail motion sharing the same feet baseline.
  - Jump/cast pose (frame 3 of `player.png`): tucked or reaching limbs, trailing cape or tail.
  - Flyer (`flyer.png`): clear wing-up vs wing-down span.
- Tiles: check repeating terrain tiles for steady rhythm and avoid dense checkerboards that bleed on NTSC composite CRTs.

## 4. `makenes` Asset Directory Layout

| File | Dimensions | Notes |
|---|---|---|
| `player.png` | `16x16`, `32x16`, or `48x16` | Walk 0, walk 1, optional jump/cast frame 3; facing right; Sprite palette 0 |
| `enemy.png` | `16x16` or `32x16` | Ground walker (2 frames), flush on row 15; Sprite palette 1 |
| `flyer.png` | `16x16` or `32x16` | Flying or wisp enemy (2 frames); Sprite palette 3 |
| `boss.png` | `16x16` or `32x16` | Stage boss (2 frames, slots `$B0..=$B7`) |
| `item.png` | `16x16` | Collectible tile (sets BG palette 2; overrides metatile slot 6 on `platformer` and `top-down` only) |
| `tiles.png` | `144x16` | 9 horizontal 16x16 metatiles (slot 5 transparent preserves `item.png`) |
| `title.png` | up to `128x32` | Optional title-screen emblem/banner (multiples of 8, `<= 48` unique non-blank 8x8 tiles, BG2 palette); falls back to built-in 32x32 genre emblem |
| `ending.png` | up to `128x32` | Optional victory-screen emblem/banner (multiples of 8, `<= 48` unique non-blank 8x8 tiles, BG2 palette); falls back to built-in 32x32 genre emblem |

Set per-level palettes with `level_themes` (e.g. `["castle", "twilight", "cave", "snow", "citadel"]`) and per-metatile palette banks with `mt_palettes` (10 to 13 entries, `0..=3`) in `spec.json`. Keep `mt_palettes[0] = 3` so reserved backdrop tiles (`$E0..=$EF` in Pattern Table 0) render in the muted `BG3` sky palette.

For authored stage color ramps use `stage_overrides[i].palette` (one backdrop, four BG and four sprite subpalettes, each with three NES color indices). This overrides theme/PNG-derived colors for the selected stage, not pixel indices. Audit and preview each stage to check color-index roles and contrast. See the GameSpec reference.

Screen art (`title.png` and `ending.png`) is quantized into 3 brightness indices on the `BG2` subpalette (`1=bright`, `2=mid`, `3=dark`) plus transparent blank tile `$00` (which skips writing so backdrops stay intact), deduplicated up to `48` unique 8x8 tiles, and packed into Pattern Table 0 free slots (keeping `$C0..=$C7` last so MMC3 Bank 1 pseudo-3D road tiles stay clear). The `32` px height cap leaves breathing room above `TITLE_STR`, `STORY_STR`, and HUD rows.


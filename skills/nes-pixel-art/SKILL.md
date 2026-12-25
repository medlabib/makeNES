---
name: nes-pixel-art
description: Original workflow for authoring and normalizing crisp NES 2C02 pixel art (sprites, animation strips, items, and 16x16 tiles) with nes-forge art.
---

# NES Pixel Art Workflow

Use this skill when generating, normalizing, auditing, or hand-polishing PNG assets for `nes-forge` (`player.png`, `enemy.png`, `flyer.png`, `item.png`, `tiles.png`).

## 1. End-to-End Loop

1. **Concept / AI draft (optional):** Generate one horizontal strip containing all poses of a single character on a **flat single-color chroma background** (never separate generations per frame, which drifts proportions).
2. **Normalize with `nes-forge art`:**
   ```bash
   nes-forge art raw_player.png -o assets/player.png \
     --width 16 --height 16 --frames 3 --strip-bg --anchor bottom \
     --preview scratch/player_6x.png --scale 6
   ```
   - `anchor`: `bottom` for grounded actors (`player.png`, `enemy.png`), `center` for flying actors/items (`flyer.png`, `item.png`), `full` for full-bleed tiles.
   - Use `--palette 20,27,0F` to lock a specific 3-color NES subpalette, or `--dither` for subtle 2×2 Bayer transitions on organic fills.
3. **Inspect at native 1× and zoomed 6×** on the dark checkerboard preview (`--preview`) — verify silhouette readability, eyes, outlines, contact alignment, and zero orphan pixels.
4. **Hand-refine & audit:** Fix single-pixel jaggies, outline breaks, or floating feet in your pixel source or generator script, then run:
   ```bash
   nes-forge art assets/player.png --audit-only --frames 3 --anchor bottom \
     --preview scratch/player_6x.png --scale 6
   ```

## 2. Prompting AI Image Tools for NES Hardware

Request these invariants explicitly in the prompt:
- **Single flat solid chroma background** (pure magenta `#FF00FF` or pure green `#00FF00`), no scenery, shadows, floor lines, or labels.
- **Exact horizontal frame strip** (e.g., 3 side-view frames facing right: walk 1, walk 2, jump/cast) with matching height and outfit proportions.
- **Bold chunky retro 8-bit silhouette**, crisp 1px dark outer outline, **at most 3 interior colors** plus transparency.
- **No gradients, no soft glow/bloom, no anti-aliasing blur, no text.**

## 3. 16×16 NES Craft Checklist

- **Silhouette first:** At 1× in solid color, headgear, ears, wings, or held items must identify the actor immediately.
- **3-color + transparent discipline:** Every NES sprite and background 16×16 attribute block holds 3 opaque colors + backdrop/transparent. Place bright rim/eyes on the highest-contrast slot.
- **Top-left light direction:** Keep highlights on top/left faces and darker shades on bottom/right across every tile and sprite in the game.
- **Hue-shifted ramps:** When choosing theme or sprite hex values from the NTSC 2C02 palette, shift shadows cooler (blue/purple) and highlights warmer (gold/white).
- **Clean curves:** Avoid stray diagonal doubles or isolated orphan pixels; step curved edges cleanly (`3-2-1`).
- **Grounding:** Anchor grounded actors (`player.png` walk frames, `enemy.png`) and standing decor (lantern posts, bushes) **flush on row 15** so nothing hovers above terrain.
- **Animation beats:**
  - Walk cycle: distinct opposing strides and subtle bob/tail motion on identical feet baseline.
  - Jump/cast pose (frame 3 of `player.png`): tucked/reaching paws, streaming tail or cape.
  - Flyer (`flyer.png`): unmistakable wing-up vs wing-down span.
- **Tiles:** Check repeating terrain tiles for clean vertical/horizontal rhythm and avoid checkerboard noise that bleeds on NTSC composite CRT displays.

## 4. `nes-forge` Asset Directory Layout

| File | Dimensions | Notes |
|---|---|---|
| `player.png` | `16x16`, `32x16`, or `48x16` | Walk 0, walk 1, optional jump/cast pose (frame 3); facing right; Sprite palette 0 |
| `enemy.png` | `16x16` or `32x16` | Ground walker (2 frames), flush on row 15; Sprite palette 1 |
| `flyer.png` | `16x16` or `32x16` | Flying enemy (2 frames, e.g. wing up/down); Sprite palette 3 |
| `item.png` | `16x16` | Collectible tile; also sets BG palette 2 |
| `tiles.png` | `144x16` | 9 horizontal 16×16 metatiles (slot 5 transparent preserves `item.png`) |

Configure per-level palettes via `level_themes` (e.g. `["castle", "twilight", "cave", "snow", "citadel"]`) and per-metatile palette banks via `mt_palettes` (10 entries, `0..=3`) in `spec.json`. Keep `mt_palettes[0] = 3` so the 16 engine-reserved backdrop tiles (`$E0..=$EF` in Pattern Table 0) render in the atmospheric `BG3` sky palette.

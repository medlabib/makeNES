#!/usr/bin/env python3
"""Render the static showcase gallery from the exact deployed ROM manifest."""

import argparse
import html
import json
from pathlib import Path
import re
from urllib.parse import quote

ROOT = Path(__file__).resolve().parents[1]
MARKER = "<!-- makeNES:game-cards -->"
GENRES = {
    "platformer": "Platformer", "top-down": "Top-down adventure",
    "shmup": "Shoot 'em up", "racing": "Top-down racing",
    "fighting": "Fighting", "pseudo3d": "Pseudo-3D racing",
    "football": "Football", "basketball": "Basketball",
    "jrpg": "Turn-based RPG", "tactics": "Grid tactics",
    "run-and-gun": "Co-op run-and-gun", "brawler": "Scrolling brawler",
}
MAPPERS = {"nrom": "NROM", "uxrom": "UxROM", "mmc3": "MMC3", "unrom512": "UNROM 512"}


def render(site, template):
    """Use only the deployed games and screenshots, with escaped text and URLs."""
    manifest = json.loads((site / "roms" / "manifest.json").read_text(encoding="utf-8"))
    if manifest["verification"] != "build_only":
        raise ValueError("Pages must distinguish build-only ROMs from verified releases")
    commit = manifest["source_commit"]
    if not isinstance(commit, str) or not re.fullmatch(r"[a-f0-9]{40}", commit):
        raise ValueError("Invalid showcase source commit")
    cards = []
    seen = set()
    for game in manifest["games"]:
        name = game["file"]
        if not isinstance(name, str) or not re.fullmatch(r"[a-z0-9_]+\.nes", name):
            raise ValueError(f"Unexpected cartridge name: {name!r}")
        if name in seen or not (site / "roms" / name).is_file():
            raise ValueError(f"Missing or duplicate cartridge: {name}")
        seen.add(name)
        stem = name.removesuffix(".nes")
        source = "starlight_paws" if stem == "starlight_paws_uxrom" else stem
        source_path = game.get("source", f"games/{source}")
        if not isinstance(source_path, str) or not re.fullmatch(r"(?:games|examples)/[a-z0-9_]+", source_path):
            raise ValueError(f"Unexpected source path: {source_path!r}")
        source = source_path.split("/")[-1]
        title = html.escape(game["title"], quote=True)
        genre = html.escape(GENRES.get(game["genre"], game["genre"]), quote=True)
        mapper = html.escape(MAPPERS.get(game["mapper"], game["mapper"]), quote=True)
        image_path = f"showcase/{source}.png"
        if (site / image_path).is_file():
            suffix = " (shared screenshot for the UxROM variant)" if source != stem else ""
            image = (
                f'<img src="{image_path}" width="256" height="240" loading="lazy" '
                f'alt="{title} gameplay screenshot{suffix}">'
            )
        else:
            image = '<div class="no-image">Screenshot not available</div>'
        rom = f"roms/{quote(name)}"
        cards.append(f"""      <article class="game">
        {image}
        <div class="game-body">
          <h2>{title}</h2>
          <p class="mapper">{genre} · {mapper}</p>
          <div class="links"><a class="play" href="index.html?rom={rom}">Play</a><a href="{rom}" download>ROM</a><a href="https://github.com/medlabib/makeNES/tree/{commit}/{source_path}">Source</a></div>
        </div>
      </article>""")
    if not cards or template.count(MARKER) != 1:
        raise ValueError("Empty collection or incorrect gallery template")
    return template.replace(MARKER, "\n".join(cards))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--site", type=Path, required=True)
    parser.add_argument("--template", type=Path, default=ROOT / "web" / "showcase.html")
    args = parser.parse_args()
    template = args.template.read_text(encoding="utf-8")
    (args.site / "showcase.html").write_text(render(args.site, template), encoding="utf-8")


if __name__ == "__main__":
    main()

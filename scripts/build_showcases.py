#!/usr/bin/env python3
"""Package original makeNES showcases for Pages and release CI."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]


def command(*args):
    return subprocess.check_output(args, cwd=ROOT, stderr=subprocess.STDOUT, text=True).strip()


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def package(output, games, toolchain, commit, verified):
    """Write a manifest, standard checksums and a deterministic ZIP without timestamps."""
    manifest = {
        "format": 1,
        "source_commit": commit,
        "toolchain": toolchain,
        "verification": "strict_campaign" if verified else "build_only",
        "physical_hardware": "unverified",
        "bundle": "makeNES_showcase_roms.zip",
        "checksums": "SHA256SUMS.txt",
        "games": games,
    }
    (output / "manifest.json").write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    (output / "SHA256SUMS.txt").write_text(
        "".join(f'{game["sha256"]}  {game["file"]}\n' for game in games), encoding="utf-8"
    )
    reports = [game["verification_report"] for game in games if "verification_report" in game]
    names = sorted([game["file"] for game in games] + reports + ["manifest.json", "SHA256SUMS.txt"])
    with zipfile.ZipFile(output / manifest["bundle"], "w") as archive:
        for name in names:
            info = zipfile.ZipInfo(name, (1980, 1, 1, 0, 0, 0))
            info.create_system = 3
            info.external_attr = 0o100644 << 16
            archive.writestr(info, (output / name).read_bytes(), compress_type=zipfile.ZIP_STORED)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=ROOT / "target/release/makenes")
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--verify", action="store_true", help="Require strict Mesen campaign validation and identical second build")
    args = parser.parse_args()
    binary = args.binary.resolve()
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    if args.verify:
        (output / "reports").mkdir(exist_ok=True)
    toolchain = {tool: command(tool, "--version").splitlines()[0] for tool in ("rustc", "cargo", "ca65", "ld65")}
    commit = command("git", "rev-parse", "HEAD")
    if args.verify:
        # Follow the compiler's search order and record the actual executable hash.
        candidates = [Path(os.environ["MESEN_BIN"])] if os.environ.get("MESEN_BIN") else []
        candidates += [Path(directory) / name for directory in os.get_exec_path() for name in ("Mesen", "mesen")]
        candidates.append(Path.home() / "tools/mesen/Mesen")
        mesen = next((candidate.resolve() for candidate in candidates if candidate.is_file()), None)
        if mesen is None:
            raise RuntimeError("Mesen is required for verified collections")
        toolchain["mesen_sha256"] = sha256(mesen)
    showcases = [(spec.parent, spec.parent.name, None) for spec in sorted((ROOT / "games").glob("*/spec.json"))]
    showcases.append((ROOT / "games/starlight_paws", "starlight_paws_uxrom", "uxrom"))
    # Curated native expansion examples; do not accidentally publish development fixtures.
    for name in ("moonwell", "iron_causeway", "signal_patrol", "brass_ward"):
        showcases.append((ROOT / "examples" / name, name, None))
    games = []
    with tempfile.TemporaryDirectory(prefix="makenes-showcases-") as scratch:
        for directory, name, mapper in sorted(showcases, key=lambda x: x[1]):
            spec_path = directory / "spec.json"
            spec = json.loads(spec_path.read_text(encoding="utf-8"))
            rom = output / f"{name}.nes"
            cmd = [str(binary), "build", "--spec", str(spec_path)]
            if (directory / "assets").is_dir():
                cmd += ["--assets", str(directory / "assets")]
            if (directory / "music.json").is_file():
                cmd += ["--music", str(directory / "music.json")]
            if (directory / "levels.txt").is_file():
                cmd += ["--levels", str(directory / "levels.txt")]
            if mapper:
                cmd += ["--mapper", mapper]
            validation = []
            if args.verify:
                report_path = output / "reports" / f"{name}.json"
                validation = ["--strict", "--replay", str(directory / "campaign.json"), "--commit", commit, "--report", str(report_path)]
            print(f"Building {name} ({mapper or spec['mapper']})", flush=True)
            subprocess.run(cmd + validation + ["-o", str(rom)], cwd=ROOT, check=True)
            if args.verify:
                repeated = Path(scratch) / rom.name
                subprocess.run(cmd + ["-o", str(repeated)], cwd=ROOT, check=True)
                if rom.read_bytes() != repeated.read_bytes():
                    raise RuntimeError(f"Non-reproducible ROM: {name}")
            # Keep verified evidence tied to the exact published ROM and replay.
            evidence = {}
            if args.verify:
                report = json.loads(report_path.read_text(encoding="utf-8"))
                replay_check = next(check for check in report["checks"] if check["name"] == "emu_replay")
                metrics = replay_check["replay_metrics"]
                runtime = metrics["runtime"]
                expected_mask = (1 << spec["levels"]) - 1
                if runtime["played_levels_mask"] != expected_mask:
                    raise RuntimeError(f"{name}: replay did not observe rendered play in every stage: {runtime['played_levels_mask']:#x} != {expected_mask:#x}")
                if not report["passed"] or metrics["frames"] != metrics["requested_frames"]:
                    raise RuntimeError(f"{name}: incomplete runtime evidence")
                evidence = {
                    "verification_report": report_path.relative_to(output).as_posix(),
                    "report_sha256": sha256(report_path),
                    "replay_sha256": sha256(directory / "campaign.json"),
                    "runtime": {
                        "frames": metrics["frames"],
                        "lag": metrics["lag"],
                        "max_scanline_sprites": metrics["max_scanline_sprites"],
                        **runtime,
                    },
                }
            # Compiler emits debug symbols alongside the ROM. They are not part of the cartridge package.
            rom.with_suffix(".dbg").unlink(missing_ok=True)
            games.append({
                "file": rom.name,
                "source": directory.relative_to(ROOT).as_posix(),
                "title": spec["title"] + (" (UXROM)" if mapper else ""),
                "genre": spec["genre"],
                "mapper": mapper or spec["mapper"],
                "bytes": rom.stat().st_size,
                "sha256": sha256(rom),
                **evidence,
            })
    package(output, games, toolchain, commit, args.verify)
    print(json.dumps({"games": len(games), "output": str(output), "verified": args.verify}))


if __name__ == "__main__":
    main()

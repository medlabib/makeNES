# Getting Started

## Prerequisites

- Rust toolchain (`cargo`; see [the pinned version](../../rust-toolchain.toml))
- `cc65` (`ca65` and `ld65`) for 6502 assembly and linking
- Optional (needed for runtime validation and previews): Mesen 2.1.1, `xvfb`, and `libsdl2-2.0-0` (`MESEN_BIN`, `PATH`, or `~/tools/mesen/Mesen`)

On Ubuntu/Debian (`./scripts/setup.sh` checks each dependency separately and installs missing ones):

```bash
sudo apt-get update && sudo apt-get install -y cc65 xvfb libsdl2-2.0-0 curl unzip jq
./scripts/setup.sh
```

Reference toolchain for reproducible ROM hashes: `rustc 1.101.0` (pinned by `rust-toolchain.toml`), `cc65 V2.18 (Ubuntu 2.19-2build1)`, and Mesen 2.1.1 (SHA-256 `7a9947575cc198209f743fef83fb2b702b786ea705506bdf3f2aea01ab7c1ce9`).

## Build Your First ROM

Start from the keyword/rule planner:

```bash
cargo run -- build \
  --idea "side-scrolling platformer with a cat collecting fish" \
  --output cat.nes \
  --validate \
  --screenshot cat.png \
  --report report.md
```

Capture an animated GIF preview:

```bash
cargo run -- preview cat.nes --output preview.gif --frames 24 --genre platformer
```

## Rebuild the Example Games

```bash
# Starlight Paws (5-level UNROM 512 platformer)
cargo run -- build \
  --spec games/starlight_paws/spec.json \
  --assets games/starlight_paws/assets \
  --levels games/starlight_paws/levels.txt \
  --music games/starlight_paws/music.json \
  --output games/starlight_paws/starlight_paws.nes \
  --validate \
  --replay games/starlight_paws/replay.json

# Crypt of Embers (3-dungeon 2x2 UNROM 512 top-down adventure)
cargo run -- build \
  --spec games/crypt_of_embers/spec.json \
  --assets games/crypt_of_embers/assets \
  --levels games/crypt_of_embers/levels.txt \
  --music games/crypt_of_embers/music.json \
  --output games/crypt_of_embers/crypt_of_embers.nes \
  --validate \
  --replay games/crypt_of_embers/replay.json

# Solar Drift (3-stage NROM-256 horizontal shmup)
cargo run -- build \
  --spec games/solar_drift/spec.json \
  --assets games/solar_drift/assets \
  --levels games/solar_drift/levels.txt \
  --music games/solar_drift/music.json \
  --output games/solar_drift/solar_drift.nes \
  --validate \
  --replay games/solar_drift/replay.json

# Turbo Drift (4-circuit UNROM 512 top-down racer)
cargo run -- build \
  --spec games/turbo_drift/spec.json \
  --assets games/turbo_drift/assets \
  --levels games/turbo_drift/levels.txt \
  --music games/turbo_drift/music.json \
  --output games/turbo_drift/turbo_drift.nes \
  --validate \
  --replay games/turbo_drift/replay.json

# Iron Fist Dojo (3-arena MMC3 1v1 fighting game)
cargo run -- build \
  --spec games/iron_fist_dojo/spec.json \
  --assets games/iron_fist_dojo/assets \
  --levels games/iron_fist_dojo/levels.txt \
  --music games/iron_fist_dojo/music.json \
  --output games/iron_fist_dojo/iron_fist_dojo.nes \
  --validate \
  --replay games/iron_fist_dojo/replay.json

# Neon Horizon (3-highway MMC3 pseudo-3D racer)
cargo run -- build \
  --spec games/neon_horizon/spec.json \
  --assets games/neon_horizon/assets \
  --music games/neon_horizon/music.json \
  --output games/neon_horizon/neon_horizon.nes \
  --validate \
  --replay games/neon_horizon/replay.json

# Gridiron Blitz (3-field MMC3 5v5 football game)
cargo run -- build \
  --spec games/gridiron_blitz/spec.json \
  --assets games/gridiron_blitz/assets \
  --levels games/gridiron_blitz/levels.txt \
  --music games/gridiron_blitz/music.json \
  --output games/gridiron_blitz/gridiron_blitz.nes \
  --validate \
  --replay games/gridiron_blitz/replay.json

# Hoop Dynasty (3-court MMC3 3v3 basketball game)
cargo run -- build \
  --spec games/hoop_dynasty/spec.json \
  --assets games/hoop_dynasty/assets \
  --levels games/hoop_dynasty/levels.txt \
  --music games/hoop_dynasty/music.json \
  --output games/hoop_dynasty/hoop_dynasty.nes \
  --validate \
  --replay games/hoop_dynasty/replay.json

# Moonbound (3-stage MMC3 platformer; verify the complete campaign)
cargo run --locked -- build \
  --spec games/moonbound/spec.json \
  --assets games/moonbound/assets \
  --levels games/moonbound/levels.txt \
  --music games/moonbound/music.json \
  --output games/moonbound/moonbound.nes \
  --strict --replay games/moonbound/campaign.json
```

## Build a new native style

The four expansion examples are in `examples/moonwell`, `examples/iron_causeway`, `examples/signal_patrol` and `examples/brass_ward`. Each includes a spec, an authored map and an input-only campaign. For example:

```bash
cargo run --locked -- build --spec examples/signal_patrol/spec.json \
  --levels examples/signal_patrol/levels.txt --output signal_patrol.nes \
  --strict --replay examples/signal_patrol/campaign.json
```

The examples use built-in tiles and audio unless you provide custom assets and music. Run `cargo test --locked --test coverage_extra native_expansion_` for the strict mapper and balance tests.

## Playing Generated ROMs

Open any generated `.nes` file in Mesen 2, FCEUX, or Nestopia, or print flash-cart instructions with:

```bash
cargo run -- flash games/solar_drift/solar_drift.nes --target everdrive
```


## Reproducible showcase collections

CI, Pages and release workflows pin Ubuntu 26.04, Rust 1.101.0 and cc65 package 2.19-2build1. CI, release and the native Pages acceptance gate also use Mesen 2.1.1 (the download is SHA-256 verified by setup). Local setup can use another platform, but byte-identical hashes across machines require matching compiler inputs and tools. The runner image itself may receive OS updates.

```bash
cargo build --locked --release
python3 scripts/build_showcases.py --output release_dist --verify
(cd release_dist && sha256sum -c SHA256SUMS.txt)
```

The source collection contains ten original games, a second Starlight Paws build using `--mapper uxrom`, and four native expansion examples: fifteen ROMs in total. It records exact tool versions, source commit, ROM sizes and SHA-256 values in `manifest.json` and uses a timestamp-normalized ZIP. `--verify` requires each real campaign to finish under strict emulator checks and a byte-identical second build. Verified collections include a JSON report for each ROM. The manifest links it by hash and records the replay hash, observed frames, peak logic and NMI cycles, sprite and OAM counts, cumulative lag and rendered-stage mask. The replay must observe play in every authored stage. GitHub Pages builds the same ROM inputs and labels its manifest `build_only`; it separately gates deployment on native controller regressions, the served WASM pair, and Chromium. Main and tag release Actions artifacts are `strict_campaign`. An explicit `v*` tag or a deliberate version change in `release-request.json` requests publication; ordinary pushes only upload CI artifacts. The release tag, Cargo package, plugin manifests and `server.json` version must agree. The main-branch request creates the tag at the verified commit, never at a moving branch head. Existing releases are not overwritten. [GitHub Releases](https://github.com/medlabib/makeNES/releases/latest) provides versioned ROMs, the manifest, checksums and the ZIP containing reports. No automated result attests physical hardware.


### Maintaining a versioned release

Update `Cargo.toml`, `Cargo.lock`, the Claude and Gemini manifests, `server.json` (including its tagged `websiteUrl`) and the changelog together. An explicit version tag works as before; for a main-only release, change `release-request.json` to the same version. A manual Release workflow run on `main` may also specify the matching `release_tag`; leave it empty for artifacts only. The release workflow never replaces a different commit's tag or overwrites existing published assets. Retry a failed job rather than moving an existing tag.

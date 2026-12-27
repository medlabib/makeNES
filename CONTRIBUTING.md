# Contributing to makeNES

Contributions are welcome, from Rust and 6502 fixes to example games, art tooling, documentation and bug reports. Keep changes within the NES hardware constraints and preserve deterministic builds.

## Development Setup

1. Install the Rust toolchain pinned in [`rust-toolchain.toml`](rust-toolchain.toml), with Clippy and LLVM tools:
   ```bash
   rustup component add clippy llvm-tools-preview
   ```
2. Install `cc65` (`ca65` and `ld65`), `xvfb`, SDL2 (`libsdl2-2.0-0`), and Mesen 2.1.1:
   ```bash
   sudo apt-get install -y cc65 xvfb libsdl2-2.0-0 curl unzip jq
   ./scripts/setup.sh
   ```
   > Reference toolchain for reproducible ROM hashes: `rustc 1.101.0` (pinned by `rust-toolchain.toml`), `cc65 V2.18 (Ubuntu 2.19-2build1)`, and Mesen 2.1.1 (SHA-256 `7a9947575cc198209f743fef83fb2b702b786ea705506bdf3f2aea01ab7c1ce9`). Different `ca65`/`ld65` versions can change object layout and output hashes.
3. Run the checks before opening a PR:
   ```bash
   cargo clippy --locked --all-targets -- -D warnings
   cargo test --locked
   ```

## Quality Gates

Every pull request must pass CI (`.github/workflows/ci.yml`):

- Zero clippy warnings: `cargo clippy --locked --all-targets -- -D warnings`
- All unit, integration, and live Mesen 2 tests pass: `cargo test --locked`
- 100.00% Rust line and function coverage via `llvm-cov` across `src/` (exact command is in `.github/workflows/ci.yml`)
- Deterministic ROM builds: identical inputs produce byte-identical `.nes` SHA-256 hashes
- Legal NES palette bytes only: never emit `$0D` ("blacker than black") or values `> $3F`
- No committed ROM binaries: `*.nes` and `*.dbg` are gitignored; the release workflow publishes verified builds on explicit version tags

## Making Changes

1. Fork [medlabib/makeNES](https://github.com/medlabib/makeNES) and create a focused branch (`feat/...`, `fix/...`, `docs/...`).
2. Keep commits short and scoped with Conventional Commits (`feat:`, `fix:`, `docs:`, `test:`, `refactor:`).
3. If you edit `asm/*.s`:
   - Check 6502 branch distances (`Range error`), register preservation across `jsr` calls (especially `X`/`Y` inside loops), and segment sizes in `.dbg`.
   - Confirm `emu_lag_frames` stays `0` and `emu_sprite_limit` stays `<= 8` in headless Mesen 2.
4. If you add or edit example game art, follow [`skills/nes-pixel-art/SKILL.md`](skills/nes-pixel-art/SKILL.md) and audit every PNG with `cargo run -- art <file.png> --audit-only`.
5. Update `docs/wiki/` whenever CLI flags, GameSpec fields or level symbols change. If you change a schema or hardware limit, check the README, agent skills and examples against the compiler.

## Syncing the Wiki

Wiki source files live in [`docs/wiki/`](docs/wiki/). After creating the first page once in the GitHub Wiki tab, sync changes with:

```bash
git clone https://github.com/medlabib/makeNES.wiki.git /tmp/makeNES.wiki
cp docs/wiki/*.md /tmp/makeNES.wiki/
cd /tmp/makeNES.wiki && git add . && git commit -m "docs: sync wiki from docs/wiki" && git push
```

Convert relative links inside copied wiki files (`(Page.md)` to `(Page)` and `(../...)` to `https://github.com/medlabib/makeNES/blob/main/...`) when pushing to GitHub Wiki.

## Reporting Bugs and Requesting Features

Use the issue templates under `.github/ISSUE_TEMPLATE/`. Report security issues privately via [`SECURITY.md`](SECURITY.md).


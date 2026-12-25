# Contributing to makeNES

Thank you for helping improve **makeNES**! Contributions of Rust engine code, 6502 assembly improvements, pixel-art tooling, example games, documentation, and bug reports are all welcome.

## Development Setup

1. Install **Rust** (`stable`, with `clippy` and `llvm-tools` components):
   ```bash
   rustup component add clippy llvm-tools-preview
   ```
2. Install **cc65** (`ca65` and `ld65`), **xvfb**, **SDL2** (`libsdl2-2.0-0`), and **Mesen 2.1.1**:
   ```bash
   sudo apt-get install -y cc65 xvfb libsdl2-2.0-0 curl unzip jq
   ./scripts/setup.sh
   ```
   > Reference reproducible build toolchain: `rustc 1.100.0` (stable), `cc65 V2.18 (Ubuntu 2.19-1)`, and `Mesen 2.1.1` (SHA-256 `7a9947575cc198209f743fef83fb2b702b786ea705506bdf3f2aea01ab7c1ce9`). Different `ca65`/`ld65` versions can alter object layout and ROM hashes.
3. Run the verification suite before opening a PR:
   ```bash
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```

## Quality Gates

Every pull request must pass CI (`.github/workflows/ci.yml`):

- **Zero clippy warnings:** `cargo clippy --all-targets -- -D warnings`
- **All unit, integration & live Mesen 2 tests pass:** `cargo test`
- **100% Rust line and function coverage:** enforced via `llvm-cov` across `src/` (see `.github/workflows/ci.yml` for the exact command).
- **Deterministic ROM builds:** identical inputs must produce byte-identical `.nes` SHA-256 outputs.
- **No illegal NES palette bytes:** never emit `$0D` ("blacker than black") or bytes `> $3F`.
- **No committed ROM binaries:** `*.nes` and `*.dbg` are gitignored; attach playable builds to GitHub Releases instead.

## Making Changes

1. Fork [medlabib/makeNES](https://github.com/medlabib/makeNES) and create a focused branch (`feat/...`, `fix/...`, `docs/...`).
2. Keep commits concise and scoped using Conventional Commits (`feat:`, `fix:`, `docs:`, `test:`, `refactor:`).
3. If you touch `asm/*.s`:
   - Check 6502 branch distances (`Range error`), register preservation across `jsr` calls (especially `X`/`Y` inside loops), and segment usage in `.dbg`.
   - Confirm `emu_lag_frames` stays at `0` and `emu_sprite_limit` stays `<= 8` in headless Mesen 2.
4. If you add or change showcase game art, follow [`skills/nes-pixel-art/SKILL.md`](skills/nes-pixel-art/SKILL.md) and audit every PNG with `cargo run -- art <file.png> --audit-only`.
5. Update `docs/wiki/` whenever CLI flags, `GameSpec` fields, or level symbols change.

## Syncing the Wiki

Version-controlled wiki sources live in [`docs/wiki/`](docs/wiki/). After creating the initial page once in the GitHub **Wiki** tab to initialize the backing repository, sync updates with:

```bash
git clone https://github.com/medlabib/makeNES.wiki.git /tmp/makeNES.wiki
cp docs/wiki/*.md /tmp/makeNES.wiki/
cd /tmp/makeNES.wiki && git add . && git commit -m "docs: sync wiki from docs/wiki" && git push
```

## Reporting Bugs & Requesting Features

Please use the structured issue templates under `.github/ISSUE_TEMPLATE/`. For security vulnerabilities, see [`SECURITY.md`](SECURITY.md).

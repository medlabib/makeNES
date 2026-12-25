## Summary

<!-- Describe what this PR changes and why. -->

## Type of Change

- [ ] Bug fix
- [ ] New feature / engine enhancement
- [ ] Art pipeline / showcase game
- [ ] Documentation / wiki update
- [ ] Refactor / CI / tests

## Checklist

- [ ] `cargo clippy --all-targets -- -D warnings` passes with 0 warnings
- [ ] `cargo test` passes (including live headless Mesen 2 runs)
- [ ] LLVM coverage stays **100.00% lines and 100.00% functions** across `src/`
- [ ] No illegal NES palette bytes (`$0D` or `> $3F`) and no committed `*.nes` / `*.dbg` binaries
- [ ] Updated `docs/wiki/` or `CHANGELOG.md` if behavior, flags, or schemas changed

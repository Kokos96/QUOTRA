# QUOTRA v1.0.1 — BASELINE

- **Original Branch**: `main`
- **Working Branch**: `hotfix/v1.0.1-reliability`
- **Baseline Commit SHA**: `75e3823b430a260e32abacc17750e2b4de80af78`
- **Baseline Version**: `1.0.0`
- **Existing Git Tags**: `v1.0.0`
- **Remote Origin**: `https://github.com/Kokos96/quotra.git` (redirects to `Kokos96/QUOTRA.git`)
- **Working Tree Before Changes**: 1 untracked local archive `QUOTRA-Design-Lab.zip` (preserved untouched)
- **Toolchain**: `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1`
- **Installed Targets**: `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-gnu`
- **Baseline Tests**: 8 tests passing
- **Baseline Release Binary**: `2,803,200 bytes` (`2.67 MiB`), SHA-256 `ee6e02cc44eb445cf093c289541b9c0de50ed486a4c9d326abdb6eb041f76fd7`
- **Baseline Issues Confirmed**:
  1. `Cargo.lock` ignored via `.gitignore`.
  2. GitHub Releases API returned `[]` and `/releases/latest` returned HTTP 404.
  3. `src/providers/codex.rs`: `w.used_percent.unwrap_or(0.0)` converted missing `used_percent` into fake `100%` remaining.
  4. `src/config.rs` and `src/history.rs`: direct `std::fs::write` without atomic replacement or `.bak` recovery.
  5. `src/updater.rs`: treated HTTP 404 as `UpToDate`.
  6. `assets/resources.rc`: missing `VERSIONINFO` block; hardcoded `"QUOTRA v1.0.0"` in `flyout.rs`.

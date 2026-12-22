# QUOTRA v1.0.1 — PROGRESS LOG

- Branch: `hotfix/v1.0.1-reliability`
- Baseline SHA: `75e3823b430a260e32abacc17750e2b4de80af78` (v1.0.0)
- Date: 2026-12-21

## Completed Checkpoints
- [x] Phase 0: Preflight audit, branch creation, GitHub Releases API check (HTTP 404 / `[]`), `.gitignore` & `Cargo.lock` check.
- [x] P0-01 / P0-02 / P0-03: GitHub Release audit completed; prepared `dist/v1.0.1/quotra.exe`, `SHA256SUMS.txt`, `RELEASE_NOTES.md`.
- [x] P0-04 / P0-05: Fixed Codex `used_percent` Unknown != 0%/100%, Partial/Stale handling, 5h-only taskbar window (`primary_5h_window()`), fresh-only notifications & history.
- [x] P0-06 / P0-07 / P0-11: Implemented `src/storage.rs` atomic write-through persistence + bounded `.bak` / `.corrupt.bak` recovery for config, cache, history.
- [x] P0-08: Hardened `src/updater.rs` (`NoReleases`, `RateLimited`, draft/prerelease filtering, strict SemVer).
- [x] P0-09: Removed `Cargo.lock` from `.gitignore`, verified `--locked` check/test/clippy/build.
- [x] P0-10: Added `src/privacy.rs` centralized redaction in provider errors, poller stale notes, and `crash.log` panic hook.
- [x] P0-12: Bounded ConPTY stdout to 512 KiB, full timer + hotkey cleanup on `WM_DESTROY`.
- [x] Version `1.0.1` unified across `Cargo.toml`, `Cargo.lock`, `assets/resources.rc` (`VERSIONINFO`), UI footer (`env!("CARGO_PKG_VERSION")`), `README.md`, `CHANGELOG.md`.
- [x] All 22 host regression tests PASS, Windows `--locked` release build PASS (`2,826,752 bytes`).
- [x] Reports generated in `reports/v1.0.1/`.

## MP-002.2 takeover

The current evidence is in [TAKEOVER.md](TAKEOVER.md), [BENCHMARK.md](BENCHMARK.md) and [RELEASE_NOTES.md](RELEASE_NOTES.md). Earlier acceptance and verification reports apply only to the builds they identify. Use dist/v1.0.1-candidate for this review. The older dist/v1.0.1 executable was running during validation.

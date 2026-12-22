# QUOTRA v1.0.1 — P0 AUDIT

| ID | Issue | Status | Notes |
| :--- | :--- | :--- | :--- |
| P0-01 | GitHub Release Audit | READY FOR PUBLICATION | Tag `v1.0.0` exists; API `/releases` returns `[]` and `/releases/latest` returns 404. Local release notes & checklist prepared. |
| P0-02 | Executable Distribution | READY FOR PUBLICATION | `dist/v1.0.1/quotra.exe`, `SHA256SUMS.txt`, `RELEASE_NOTES.md` generated. README link updated to `/releases`. |
| P0-03 | Binary Integrity | PASS | Final EXE `2,826,752 bytes` (`2.70 MiB`), SHA-256 verified via `sha256sum -c`. |
| P0-04 | Codex Quota Correctness | FIXED | Removed `unwrap_or(0.0)`; missing/null/out-of-range values return `None` / `QuotaUnavailable`; partial windows preserved. |
| P0-05 | Unknown, Stale & Partial Data | FIXED | `primary_5h_window()` prevents weekly substitution on taskbar; startup cache marked `Stale`; alerts & history require fresh finite data. |
| P0-06 | Atomic History Storage | FIXED | `storage::atomic_write_json` uses temp file + `sync_all()` + `MoveFileExW` / POSIX `rename`. |
| P0-07 | Config & Cache Integrity | FIXED | `config.json` and `cache.json` migrated to shared atomic persistence + `.bak` recovery. |
| P0-08 | Update Checker | FIXED | Added `NoReleases` (404/empty), `RateLimited` (403/429), draft/prerelease filtering, strict SemVer tests. |
| P0-09 | Cargo.lock & Reproducibility | FIXED | Removed `Cargo.lock` from `.gitignore`; `--locked` check, test, clippy, and Windows release build pass. |
| P0-10 | Privacy & Sensitive Data | FIXED | Added `src/privacy.rs` redacting Bearer/JWT/API keys/cookies/account_id in errors, stale notes, and `crash.log`. |
| P0-11 | Corrupted Data Recovery | FIXED | Bounded `.corrupt.bak` + `.bak` recovery + 16 MiB cap + safe `Default` fallback, covered by unit tests. |
| P0-12 | Runtime Stability | PARTIAL | Bounded ConPTY stdout (512 KiB), full timer/hotkey cleanup on `WM_DESTROY`, `try_borrow_mut` audited; live Windows runtime requires manual verification. |

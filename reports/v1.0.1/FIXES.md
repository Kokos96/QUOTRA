# QUOTRA v1.0.1 — IMPLEMENTED FIXES

1. **Provider Data Correctness (`src/providers/codex.rs`, `src/providers/antigravity.rs`, `src/providers/mod.rs`, `src/ui/taskbar.rs`, `src/notifications.rs`)**:
   - `parse_window` now returns `Option<QuotaWindow>` and rejects `None`, `NaN`, `Infinity`, `< 0.0`, and `> 100.0`.
   - Partial responses keep valid windows and attach a partial-data note; empty/all-invalid windows return `AvailabilityStatus::QuotaUnavailable`.
   - Added `QuotaInfo::primary_5h_window()` so the taskbar never silently displays a weekly limit when the 5-hour window is absent.
   - `NotificationEngine::evaluate` skips non-fresh (`Stale`, `Offline`, `QuotaUnavailable`) entries.
   - `UsageHistory::record_snapshot` rejects non-finite or out-of-range percentages.

2. **Atomic Persistence & Recovery (`src/storage.rs`, `src/config.rs`, `src/history.rs`)**:
   - Added `atomic_write_json` (serialize first -> unique `.tmp.<pid>.<seq>` -> `sync_all()` -> Windows `MoveFileExW(MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)` with lock retry / POSIX `rename`).
   - Added `load_json_with_recovery` (16 MiB size cap, single bounded `.corrupt.bak`, automatic recovery from `.bak`, safe `Default` fallback).
   - Startup cache loaded from `cache.json` is downgraded to `AvailabilityStatus::Stale` until refreshed.

3. **Update Checker (`src/updater.rs`, `src/ui/flyout.rs`)**:
   - Uses `/repos/Kokos96/QUOTRA/releases?per_page=10`, filters out drafts and prereleases, returns `NoReleases` on HTTP 404 or empty list, `RateLimited` on 403/429, and strictly compares numeric SemVer tuples.

4. **Privacy Sanitization (`src/privacy.rs`, `src/main.rs`)**:
   - Centralized `sanitize_sensitive` masks Bearer tokens, JWTs (`eyJ...`), API keys (`sk-`, `ghp_`, `AIza`, `ya29.`), cookies, `account_id`, and truncates to 240 chars.
   - Wired into `panic::set_hook` (`crash.log`), Codex/Antigravity error paths, and poller stale notes.

5. **Runtime Hardening & Reproducibility (`src/providers/antigravity.rs`, `src/main.rs`, `.gitignore`, `Cargo.toml`, `Cargo.lock`, `assets/resources.rc`)**:
   - Capped ConPTY stdout read buffer to 512 KiB.
   - Added full `KillTimer` cleanup on `WM_DESTROY`.
   - Tracked `Cargo.lock` in Git and added Windows `VS_VERSION_INFO` (`1.0.1.0`) in `assets/resources.rc`.

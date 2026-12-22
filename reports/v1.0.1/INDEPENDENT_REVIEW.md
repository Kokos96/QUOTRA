# QUOTRA v1.0.1 — Independent Code Review Report

## Scope
Independent diff and source review of all changes on branch `hotfix/v1.0.1-reliability` between baseline `v1.0.0` (`75e3823`) and MP-002 commit `2283aad`, plus runtime verification findings on Windows 11 x64.

Reviewed modules:
- `src/storage.rs`
- `src/privacy.rs`
- `src/providers/codex.rs`
- `src/providers/antigravity.rs`
- `src/providers/mod.rs`
- `src/updater.rs`
- `src/history.rs`
- `src/config.rs`
- `src/main.rs`
- `src/ui/taskbar.rs`, `src/ui/quickview.rs`, `src/ui/layouts.rs`, `src/ui/flyout.rs`
- `src/notifications.rs`
- `assets/resources.rc`

## Defects Found & Fixed in MP-002.1

| ID | Severity | Location | Finding | Resolution | Regression Test |
|---|---|---|---|---|---|
| IR-01 | High | `src/storage.rs` | `atomic_write_json` copied existing primary file to `.bak` whenever `0 < len <= 16 MiB` without validating JSON first; a corrupted primary file could overwrite a valid `.bak`. Also `.corrupt.bak` copy had no size cap, and Windows UTF-8 BOM (`\u{FEFF}`) caused valid user-edited JSON to fail parsing. | Validate `read_and_parse_bounded::<serde_json::Value>(path).is_ok()` before updating `.bak`; enforce `<= 16 MiB` cap on `.corrupt.bak`; strip optional leading UTF-8 BOM before `serde_json::from_str`. | `test_corrupted_main_does_not_overwrite_valid_backup_on_save`, `test_both_main_and_backup_corrupted_resets_to_default`, `test_utf8_bom_json_loads_cleanly`, `test_windows_locked_file_preserves_original_and_cleans_tmp` |
| IR-02 | High | `src/providers/antigravity.rs` | (a) Windows ConPTY merges stderr into stdout (`stderr: String::new()`), so checking only `out.stderr` made `AuthRequired` detection unreachable on Windows. (b) On timeout, `TerminateProcess` did not wait or use a Win32 Job Object (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`), risking orphan grandchildren. (c) Without `STARTF_USESTDHANDLES`, redirected parent pipes could bypass ConPTY stdout capture. | Inspect `out.stderr` with fallback to `out.stdout` for `AuthRequired`/error extraction; attach child to Job Object with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` and `WaitForSingleObject(2000ms)` after `TerminateProcess`; set `STARTF_USESTDHANDLES` in `STARTUPINFOEXW`. | `test_conpty_mock_child_lifecycle_and_512k_cap` (native Windows) |
| IR-03 | High | `src/providers/mod.rs`, `src/ui/quickview.rs`, `src/ui/layouts.rs` | `quickview.rs` and 12 renderers in `layouts.rs` indexed `q.windows.first()` / `q.windows.get(1)` instead of explicit 5h/weekly helpers, substituting weekly `%` as 5h when 5h was missing. `render_bento` and `render_signal` also used `p5.unwrap_or(50.0)`, drawing fabricated 50% graphs and `~10.0%/год` burn rate when quota was `Unknown`. | Added `QuotaInfo::weekly_window()`; switched `quickview.rs` and all 12 renderers in `layouts.rs` to `primary_5h_window()` and `weekly_window()`; replaced fabricated `50.0` fallback with muted flat baseline and `"—"`. | `test_all_23_styles_and_13_quota_edge_cases` |
| IR-04 | Medium | `src/privacy.rs` | `Authorization: Bearer <opaque>` redacted `"Bearer"` instead of `<opaque>`; `Cookie: a=1; session=secret` only redacted the first token; spaced JSON `"access_token": "secret"` missed the value; `Basic`, `x-api-key`, `github_pat_`, and `token=` were not covered. | Rewrote line/token redactor to redact opaque `Bearer`/`Basic` tokens, full `Cookie:`/`Set-Cookie:` header tails, spaced JSON `"key": "val"`, `x-api-key`, `github_pat_`, and `token=`. | `test_redacts_opaque_bearer_basic_cookies_json_and_github_pat` |
| IR-05 | Medium | `src/updater.rs` | `parse_semver_parts` stripped `-rc.1` (treating prerelease tags with `prerelease: false` as stable), rejected `+build` metadata, and accepted bare numbers like `"2026"` via `unwrap_or("0")`. | Require explicit 3-part `major.minor.patch`, strip `+build` metadata, and reject any tag containing `-` as non-stable. | `test_semver_rejects_prerelease_and_bare_number_and_handles_build_metadata` |
| IR-06 | Medium | `src/main.rs` | 13 remaining unguarded `APP.borrow()` / `APP.borrow_mut()` calls in Win32 callbacks could panic on re-entrancy; `FlyoutAction::ResetSettings` did not propagate reset values to `refresh_interval`, `history_enabled`, or hotkey registration; Portable Mode shared the global single-instance mutex with normal mode. | Converted all remaining `.borrow()`/`.borrow_mut()` to `try_borrow()`/`try_borrow_mut()`; propagated `ResetSettings` to atomics + `RegisterHotKey`/`UnregisterHotKey`; scoped single-instance mutex per portable directory when `quotra.portable` exists. | Verified via Windows clippy + native isolated Portable Mode single-instance test |
| IR-07 | Low | `assets/resources.rc` | UTF-8 em-dash `—` in `FileDescription` compiled via `windres` as mojibake (`QUOTRA â€” ...`) in Windows File Properties. | Replaced with ASCII `-` (`QUOTRA - Native Windows AI Usage & Quota Monitor`). | Verified via `(Get-Item dist\v1.0.1\quotra.exe).VersionInfo` on Windows 11 |

## What Passed Independent Review Without Defects
- `src/providers/codex.rs`: Missing/null/out-of-range `used_percent` properly rejected; valid 0% remains 100% remaining; valid 100% used becomes 0% remaining (`Exhausted`); partial responses preserve valid windows.
- `src/ui/taskbar.rs`: Strictly uses `primary_5h_window()`, never substitutes weekly window, never renders `Unknown` as `0%` or `100%`.
- `src/notifications.rs`: Deduplication and threshold restoration verified; never emits false critical alerts on `Unknown`/`Offline`/`Stale`.
- `src/history.rs`: Bounded retention and atomic persistence verified.

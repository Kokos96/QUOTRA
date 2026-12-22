# QUOTRA v1.0.1 — Test Coverage Matrix

## Summary
- Baseline tests before MP-002.1: **22** (Linux host only; 0 Windows-native executions)
- Final tests after MP-002.1: **29** (Linux/WSL host) / **31** (Native Windows x64 `quotra_tests.exe`)
- Pass rate: **31/31 (100%)** on Windows 11 x64, **29/29 (100%)** on WSL2 host

## Requirement → Test → Result → Evidence Matrix

| Requirement | Test / Verification | Result | Evidence |
|---|---|---|---|
| P0-01 GitHub Release Audit | Read-only check of Git tags & GitHub Releases API + `dist/v1.0.1/RELEASE_NOTES.md` | PASS | `reports/v1.0.1/RELEASE_AUDIT.md`, `dist/v1.0.1/RELEASE_NOTES.md` |
| P0-02 Executable Distribution | Windows x64 `--release --locked` build + Portable Mode isolated launch | PASS | `dist/v1.0.1/quotra.exe` (`2,839,040` bytes), `RUNTIME_VERIFICATION.md` |
| P0-03 Binary Integrity | `sha256sum -c SHA256SUMS.txt` (WSL) + `Get-FileHash` (Windows 11) + `VersionInfo` | PASS | `60e9ae23396a57bc85e93f13c9acc543520b77863b6058b0117611574b5072fb` |
| P0-04 Codex Quota Correctness | `test_parse_wham_usage_dual_windows`, `test_parse_wham_usage_exhausted`, `test_parse_wham_usage_missing_or_null_used_percent_is_not_100`, `test_parse_wham_usage_valid_zero_usage_is_100_remaining`, `test_parse_wham_usage_out_of_range_rejected_and_partial_preserved`, `test_parse_wham_usage_missing_rate_limit_and_malformed_json` | PASS | 6/6 passed on host & Windows 11 |
| P0-05 Unknown / Stale / Partial / 23 Styles | `test_all_23_styles_and_13_quota_edge_cases`, `test_parse_agy_usage_empty_invalid_and_partial`, `test_notification_deduplication_and_restore`, `test_quota_level_thresholds` | PASS | All 23 styles × Dark/Light × 13 quota edge cases verified; zero weekly-for-5h substitution; zero fabricated 50% graphs |
| P0-06 Atomic History Storage | `test_atomic_save_and_reload_leaves_no_tmp`, `test_1000_sequential_writes_atomic_and_clean`, `test_concurrent_saves_do_not_corrupt`, `test_windows_locked_file_preserves_original_and_cleans_tmp` | PASS | 1,000 sequential Win32 `MoveFileExW` writes + exclusive file lock verified on Windows 11 |
| P0-07 Config & Cache Integrity | `test_config_backward_compat_multi_alias`, `test_corrupted_json_preserves_backup_and_recovers_last_valid`, `test_corrupted_main_does_not_overwrite_valid_backup_on_save`, `test_both_main_and_backup_corrupted_resets_to_default`, `test_empty_and_missing_file_fallback_to_default`, `test_utf8_bom_json_loads_cleanly`, `test_history_records_and_prunes` | PASS | 7/7 passed; valid `.bak` preserved; UTF-8 BOM handled |
| P0-08 Update Checker | `test_semver_comparison_rules`, `test_releases_empty_draft_prerelease_and_invalid`, `test_semver_rejects_prerelease_and_bare_number_and_handles_build_metadata` | PASS | 3/3 passed; rejects `-rc.1` and bare `"2026"`, supports `+build` |
| P0-09 ConPTY & Process Lifecycle | `test_conpty_mock_child_lifecycle_and_512k_cap`, `test_parse_agy_usage`, `test_parse_agy_usage_ansi_and_spaces_conpty` | PASS | Verified natively on Windows 11 (success, empty, crash/AuthRequired, >620 KiB capped at 512 KiB without deadlock, 600ms timeout + Job Object) |
| P0-10 Privacy & Redaction | `test_redacts_bearer_jwt_and_api_keys`, `test_redacts_kv_secrets_and_truncates_long_body`, `test_redacts_opaque_bearer_basic_cookies_json_and_github_pat` | PASS | 3/3 passed; redacts opaque Bearer/Basic, full Cookie headers, spaced JSON, `x-api-key`, `github_pat_`, `token=` |
| P0-11 Reproducible Builds | `Cargo.lock` tracked + `cargo check/test/clippy/build --locked` on host & `x86_64-pc-windows-gnu` | PASS | Exit code 0 across all `--locked` commands |
| P0-12 Win32 Stability & Portable Mode | Unguarded `RefCell::borrow` eliminated + `ResetSettings` propagation + Portable Mode isolated mutex & launch test | PASS | Verified on Windows 11 (`SecondInstance ExitedImmediately=True`) |

# QUOTRA v1.0.1 — Windows Runtime Verification & Performance Benchmark

## Environment
- Host OS: Windows 11 x64 (native PowerShell 5.1 + WSL2 Ubuntu build host)
- Rust toolchain: `rustc 1.100.1 (20ddd0171 2026-11-25)` / `cargo 1.100.1 (3acc79c0c 2026-11-05)`
- Target triple: `x86_64-pc-windows-gnu`
- Final release binary: `dist/v1.0.1/quotra.exe` (`2,839,040` bytes / `2.71 MiB`)
- Final SHA-256: `60e9ae23396a57bc85e93f13c9acc543520b77863b6058b0117611574b5072fb`

## 1. Binary & Metadata Verification (Windows 11)
Verified natively via PowerShell `Get-FileHash` and `(Get-Item ...).VersionInfo`:
- `SHA256`: `60e9ae23396a57bc85e93f13c9acc543520b77863b6058b0117611574b5072fb` (matches `dist/v1.0.1/SHA256SUMS.txt` and root `SHA256SUMS.txt`)
- `FileVersion`: `1.0.1.0`
- `ProductVersion`: `1.0.1`
- `FileDescription`: `QUOTRA - Native Windows AI Usage & Quota Monitor` (clean ASCII, zero mojibake)
- `ProductName`: `QUOTRA`
- `CompanyName`: `Kokos96`

## 2. Native Windows Test Binary Execution (`quotra_tests.exe`)
Cross-compiled with `cargo test --locked --no-run --target x86_64-pc-windows-gnu` and executed directly on Windows 11 NTFS (`%TEMP%\quotra_win_test_final\quotra_tests.exe`):
- **Total native Windows tests**: **31 passed; 0 failed; 0 ignored**
- **Host Linux/WSL tests**: **29 passed; 0 failed; 0 ignored**
- **Windows-only native tests verified**:
  1. `storage::tests::test_windows_locked_file_preserves_original_and_cleans_tmp` — Held exclusive Win32 file lock (`share_mode(0)`), verified `MoveFileExW` retries fail cleanly without corrupting the original file and leave `0` `.tmp.*` files.
  2. `providers::antigravity::tests::test_conpty_mock_child_lifecycle_and_512k_cap` — Executed controlled mock child processes via real Win32 `CreatePseudoConsole` + `CreateJobObjectW(JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE)`:
     - Normal output capture (`QUOTRA_MOCK_OK`)
     - Empty output handling
     - Non-zero exit with merged stderr/stdout `Authentication required` detection
     - Large stdout (`620,000` bytes) capped cleanly at `512 KiB` without pipe deadlock
     - Hanging child (`ping -n 20`) terminated cleanly after `600 ms` timeout in `< 5 s` with zero orphan processes
  3. `storage::tests::test_1000_sequential_writes_atomic_and_clean` — 1,000 sequential `MoveFileExW` atomic writes on Windows NTFS completed with `0` leftover `.tmp.*` files.
  4. `qa_render_tests::test_all_23_styles_and_13_quota_edge_cases` — Rendered all 23 `StylePreset`s × Dark & Light × 13 quota edge cases (`0%`, `1%`, `5%`, `10%`, `50%`, `99%`, `100%`, `Unknown`, `Offline`, `Stale`, missing 5h, missing weekly, missing reset) using real Windows system fonts (`segoeui.ttf` / `consola.ttf`).

## 3. Isolated Portable Mode Runtime & Performance Benchmark (Windows 11)
Executed `dist/v1.0.1/quotra.exe` in an isolated temporary Portable Mode directory (`quotra.portable` present, `USERPROFILE`/`LOCALAPPDATA` redirected to empty temp folder, `PATH` restricted so real tokens and real `agy.exe` were never touched; user's existing `quotra.exe` PID `15364` remained untouched):

| Metric | Isolated v1.0.1 (`T+1.5s`) | Isolated v1.0.1 (`T+10.7s` Idle) | Existing User Instance (PID 15364, read-only) |
|---|---|---|---|
| Working Set (RAM) | `26.22 MB` | `26.24 MB` | `20.77 MB` |
| Private Memory | `14.55 MB` | `14.53 MB` | `15.80 MB` |
| Peak Working Set | `26.28 MB` | `26.30 MB` | `37.44 MB` |
| Thread Count | `6` | `6` | `3` |
| Handle Count | `173` | `173` (0 growth) | `240` |
| Cumulative CPU | `0.094 s` | `0.094 s` (`0.000 s` delta = `0.0%` idle CPU) | `4.98 s` (long-running) |
| Shutdown Duration | — | `18 ms` (clean exit) | Not touched |
| Single-Instance Second Launch | Exited immediately (`ExitCode = 0`) | Verified | Unaffected |
| Leftover `.tmp.*` files | `0` | `0` | N/A |

## 4. Scope Boundary for Manual GUI Checks
Automated Windows runtime tests verified startup, Portable Mode isolation, single-instance mutex, idle CPU/RAM/handles, ConPTY child lifecycle, Win32 file locking, and full pixel rendering of all 23 styles × 13 quota states. Interactive desktop pointer/keyboard gestures on the live Windows taskbar (`Ctrl+Shift+Q`, hover Quick View, `Escape`/`F5`, live click-through of Settings/Style Gallery, and 5-minute interactive soak) remain listed as a short manual owner checklist in `ACCEPTANCE_REPORT.md`.

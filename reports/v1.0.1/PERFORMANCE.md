# QUOTRA v1.0.1 — PERFORMANCE COMPARISON

| Metric | Baseline (v1.0.0) | Candidate (v1.0.1) | Delta / Notes |
| :--- | :--- | :--- | :--- |
| Release Binary Size | 2,803,200 bytes (2.67 MiB) | 2,826,752 bytes (2.70 MiB) | +23,552 bytes (+0.84%, includes VERSIONINFO + storage/privacy modules) |
| Host Test Suite Duration | 1.53s (8 tests) | 1.99s (22 tests) | +0.46s for 14 additional regression tests |
| Startup Time (Windows) | NOT MEASURED | NOT MEASURED | Requires live Windows runtime benchmark |
| Idle CPU (Windows) | NOT MEASURED | NOT MEASURED | Event-driven architecture preserved (no render loop) |
| Idle RAM / Peak RAM | NOT MEASURED | NOT MEASURED | ConPTY stdout now capped at 512 KiB |
| Thread / Handle Count | NOT MEASURED | NOT MEASURED | All Win32 timers & hotkey explicitly cleaned on `WM_DESTROY` |
| Storage Write Duration | NOT MEASURED | NOT MEASURED | Atomic temp write + `sync_all()` + `MoveFileExW` |

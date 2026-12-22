# MP-004 handoff

The local refactor/v1.0.2-foundation branch starts at ec1a562. Tested source 57ee94d. Check the actual branch tip, status and both diffs before proceeding. Keep the untracked Design Lab archive intact.

The package remains at 1.0.1 until release preparation. No merge, push, tag, publication or CI changes were authorized for this phase. Start MP-004 only on a new instruction.

Read [verification](QUALITY_GATES.md) and [architecture](../../docs/ARCHITECTURE.md). Baseline for further work is 40 WSL and 48 Windows tests, strict Clippy on both targets, 35 matched PNGs and a 2,845,184-byte local Windows build.

Polling is sequential. Measure independent provider refresh, shutdown latency, memory and CPU under isolated synthetic workloads before optimizing. Preserve account boundaries, stale semantics, notification deduplication and the five-hour taskbar rule. Keep synchronous exports, UI responsiveness, delayed worker completion and long-lived handles under observation. Plan automation separately. Windows 10, real CLI flashes and live account behavior remain manual checks. Avoid altering real credentials, active processes or user files.

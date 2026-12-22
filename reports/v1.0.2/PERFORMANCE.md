# MP-004 performance and validation

Compared the local MP-003 baseline 0951d58 with application source 00c7a60 on the same Windows 11 x64 machine. The package remains 1.0.1. This is development evidence, not a published release.

## Windows measurements

Each release-mode test copy used its own writable portable directory. Provider fixtures returned 81.5% after 50 ms and 30% after 350 ms. Polling was set to 900 seconds to isolate idle from network activity. The harness disabled credentials, external requests, real CLI calls, global shortcut registration, activation and notifications. It exercised the real renderer, layered-window transfer and message loop with hidden windows. It never trimmed memory.

After startup, each run included 240 one-second timer ticks without interaction, followed by 60 two-tick cycles. Each cycle opened the flyout and requested a refresh, then toggled bold numbers and hid the flyout. The process returned to rest before a posted WM_CLOSE at tick 610. The two runs overlapped only during rest. Other system work was not controlled.

Sampled each PID about every five seconds. Idle uses samples in seconds 30–230. Load uses seconds 240–363. Recovery uses seconds 385–610. CPU is the change in process CPU seconds divided by elapsed seconds, as a percentage of one logical core. Working set and private bytes are arithmetic means in MiB. The opening measure times the toggle handler through synchronous frame preparation and hidden presentation. It does not measure compositor latency or the full animation.

| Metric | Before | After |
| --- | ---: | ---: |
| Idle CPU | 0.1117% | 0.0159% |
| Idle working set | 24.40 | 16.60 |
| Idle private memory | 14.25 | 6.61 |
| Load CPU | 19.14% | 19.41% |
| Load working set | 26.49 | 18.71 |
| Load private memory | 15.12 | 7.60 |
| Load maximum sampled working set | 27.74 | 20.45 |
| Flyout opening p95, ms | 20.43 | 22.30 |
| Flyout opening maximum, ms | 30.50 | 36.90 |
| Stable handles during load | 141 | 143 |
| Production EXE, bytes | 2,845,184 | 2,877,440 |

Idle CPU and memory fell. The two 1024 × 1024 logos previously retained 8 MiB of raw pixels. Lossless runs now preserve channel values and sampling geometry. Stable shell checks no longer rasterize the pill. Animation frames share history through immutable snapshots. The additional writer thread increases steady handle count. Load CPU and opening p95 were slightly higher in this pair of runs. A single comparison cannot establish a repeatable change in those metrics.

## Recovery and shutdown

Runs lasted 613.12 and 613.50 seconds, respectively, with 123 samples per process. The harnesses overlapped during rest only. Build and test work elsewhere on the machine could affect timing. Neither run used forced working-set trimming.

| Metric | Before | After |
| --- | ---: | ---: |
| Recovery mean working set, MiB | 23.39 | 17.77 |
| Recovery mean private bytes, MiB | 14.83 | 7.37 |
| Private change over 221 seconds, MiB | -0.004 | -0.008 |
| Recovery handles | 141 | 143 |
| Sampled GDI objects | 0 | 0 |
| USER objects during load | 7–8 | 7–8 |
| USER objects during recovery | 7 | 7 |
| Shutdown marker to process exit, ms | 6.72 | 6.34 |
| Exit code | 0 | 0 |

No temporary files remained. Sampling cannot rule out transient peaks or slow leaks. Real providers, visible desktop interaction and Windows 10 remain untested in this phase.

## Correctness checks

- Strict formatting, both all-target checks, both Clippy runs with warnings denied, locked x64 GUI release build and Git whitespace checks passed. WSL passed 46/46 and native Windows passed 55/55. Coverage includes parallel completion, coalesced refresh, cooldown, scope rejection, cancellation of an active CLI job, storage failure recovery, redaction and updater behavior.
- The 598 style, scenario and theme combinations passed construction checks. All 35 fixed-clock WSL PNGs matched the MP-003 set byte for byte. The reference images were not changed.
- A separate Windows debug probe observed the first UI update for Codex and the second for both providers 299 ms later. Two config writes and one CSV export each incurred a synthetic 300 ms delay. Dispatching these plus a backup took 9.317 ms. Immediate close drained the queue. The final offset was 8, the previous backup 4 and the exported backup 8. The CSV contained both synthetic readings. No temporary files remained.
- Initial shared Cargo output reused instrumented builds. Those test and size results were discarded. Recompilation from the actual repository produced clean test and release logs. The PE contains the QUOTRA version resource. Local packaging verified ZIP contents and both SHA-256 values.

## Automation

The read-only workflow in .github/workflows/ci.yml pins checkout, cache and artifact upload by commit. It cancels superseded runs, checks Linux and native Windows, audits dependencies, and retains Windows artifacts for seven days. There is no release job. Local actionlint 1.7.12, YAML and shell syntax checks, PowerShell parsing and package verification passed. Remote CI is **NOT RUN**.

cargo-audit 0.23.0 reported zero known vulnerabilities and two unmaintained dependencies, chrono 0.4.46 (RUSTSEC-2026-0543) and ttf-parser 0.25.1 (RUSTSEC-2026-0192). No dependency changes or advisory suppressions were made.

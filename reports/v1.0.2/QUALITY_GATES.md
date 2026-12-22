# Foundation verification

Source 57ee94d compared with published ec1a562. Physical line counts include comments, blank lines and tests under src. Commit a0b4323 isolated formatting and accounted for 3,720 added lines. Subsequent changes added a net 496 lines.

| Metric | Before | After | Difference |
| --- | ---: | ---: | ---: |
| main.rs | 2,122 | 11 | -2,111 |
| Largest source file | 2,122 | 1,134 | -988 |
| Rust lines | 11,472 | 15,688 | +4,216 |
| Linux Clippy warnings | 16 | 0 | -16 |
| Windows Clippy warnings | 21 | 0 | -21 |
| rustfmt output lines | 7,194 | 0 | -7,194 |
| Linux dependency packages | 124 | 124 | 0 |
| Windows dependency packages | 137 | 137 | 0 |
| Linux tests passed | 35 | 40 | +5 |
| Native Windows tests passed | 38 | 48 | +10 |
| Windows release bytes | 2,840,064 | 2,845,184 | +5,120 |
| Explicit unsafe blocks | 25 | 29 | +4 |

## Results

- PASS. cargo fmt --all -- --check, git diff --check and locked all-target checks on Linux and Windows GNU. Strict Clippy passed on both targets. Forty local too_many_arguments exceptions explain explicit drawing inputs. No global warning suppression.
- PASS. WSL 40/40 and native Windows 11 x64 48/48. The entry point has zero separate tests. Coverage includes storage stress, native locks, ConPTY limits and descendants, redaction, update parsing, account scoping, recovery, timer transitions and nested events.
- PASS. All 23 styles, 13 quota scenarios and two themes exercised. In separate WSL copies, UTC reads were fixed to Unix second 1800000000. All 35 named PNGs matched byte for byte. The matrix checks construction and selected invariants, not a PNG for every combination.
- PASS. Locked release build for x86_64-pc-windows-gnu with path remapping. Verified x64 GUI subsystem. No release packaging or publication.
- PASS. Two consecutive Windows launches of the final isolated debug harness exited with code zero. Hidden windows, synthetic readings of 81.5% and 30%, portable storage, flyout preparation, manual refresh, hide and WM_CLOSE. Transport, activation, tray notifications and hotkey registration were disabled. Temporary clock and smoke substitutions produced unused-item warnings only in those test copies.
- Dependency counts use unique package and version pairs from cargo tree excluding QUOTRA. Both trees are unchanged. Cargo.lock is unchanged. Removed Win32_Graphics_Dwm and Win32_System_StationsAndDesktops. Transitive duplicates include png, bitflags, base64, syn and windows-sys. No direct dependency could be removed without affecting a supported path.

No new CPU or memory benchmark, Windows 10 session, visible desktop QA or live provider check was performed. The previous isolated soak remains historical evidence only.

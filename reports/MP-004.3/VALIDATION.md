# MP-004.3 · Foundation acceptance record

Status: local candidate, awaiting owner acceptance and hosted CI. [Checklist and integration sequence](ACCEPTANCE.md). [Release notes](../v1.0.2/RELEASE_NOTES.md).

## Identity and inherited evidence

Verified 5c0a522a9e5f40b059a0040faf8595f4dd9d1fe7 with both worktrees intact. It contains H1 49ff628, H2 6d1435e and H3 85c7943. Foundation a0545f2 is a direct ancestor, with no foundation-only commits. No v1.1.0 feature branch or pending design source edits found. The untracked Design Lab ZIP remains untouched.

Windows x64 VERSIONINFO 1.0.2.0, product 1.0.2. The active EXE matched the release build and sole ZIP entry byte for byte. Both package digests matched [SHA256SUMS.txt](../../SHA256SUMS.txt). The frozen H3 package keeps its original local acceptance notes. Current public-facing text is maintained separately.

Documentation only since [H3](../H3/VALIDATION.md). Inherited locked build, rustfmt, strict Clippy on both targets, Linux 47/47, native Windows 57/57, 598 rendering cases and 35 matched PNGs. H3 covered 100 Alt+Tab transitions, 50 minimize/restore cycles, Win+D, borderless fullscreen, hotkeys, CSV and settings. No new CI evidence. Remote status NOT RUN for this revision.

## Independent 20-minute observation

2026-12-23 12:11:44–12:31:44 local time, Windows 11, one 2880×1800 display at 168 DPI. Observed the already-running H3 binary without input injection, restarting it, a second instance, trimming memory or changing settings. The earlier 310-second portable run had different load and is excluded. This was a live desktop with user activity, not a fixed workload.

241 observations at five-second intervals. Each had a valid visible non-minimized and uncloaked pill, a visible tray, a center hit on the pill and no foreground pill. Six observed agy /usage children exited. No observed version child or Terminal window flash. A window-show hook and sampled process lineage cannot exclude all brief events. This test does not independently certify quota accuracy.

| Metric | First | Median | Peak | Last |
| --- | ---: | ---: | ---: | ---: |
| Working set, MiB | 25.746 | 22.070 | 29.926 | 21.523 |
| Private bytes, MiB | 8.535 | 8.844 | 10.492 | 8.855 |
| Private resident, MiB | 7.414 | 2.934 | 9.438 | 2.336 |
| Handles | 238 | 237 | 253 | 239 |
| GDI objects | 7 | 7 | 7 | 7 |

CPU consumed 10.453 s or 0.871% of one logical core over the mixed run. In 835 s of sampled quiet intervals, CPU averaged 0.0374%, working set 22.614 MiB. The estimate selects intervals with nearby pill-only observations and excludes intervals near CLI starts (15 s after, 10 s before). It includes ordinary OS scheduling noise. No clear sustained leak emerged. This duration cannot rule out slower growth.

The 20 MiB working-set goal remains unmet. The original 25.48 MiB sample cannot be decomposed retroactively. At a comparable 25.746 MiB, 18.301 MiB consisted of shared pages. A separate 27.836 MiB snapshot using QueryWorkingSet and VirtualQueryEx attributed 14.699 MiB to shared DLL pages, 2.762 MiB to shared executable pages and 2.977 MiB to shared mapped pages. Classification follows [Windows working-set flags](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-psapi_working_set_block). Private bytes include nonresident allocations. Neither subtract shared pages from the target nor infer allocation leaks from total residency alone. No production change was justified by these measurements.

NOT VERIFIED: taskbar auto-hide transitions, Explorer restart, monitor and DPI changes, virtual desktops, exclusive fullscreen and Windows 10. The release decision remains with the owner.

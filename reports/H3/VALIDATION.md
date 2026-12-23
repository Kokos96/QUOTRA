# H3 handoff · 2026-12-23

Source 85c7943 on top of H2 6d1435e, H1 retained. Foundation a0545f2
is an ancestor. Start future design work from the accepted integrated
revision. No merge, remote CI, publication or design work in this phase.

H2 detected shell occlusion on a one-second timer. The original four
transient misses were across attempts, not four persistent failures.
One sample involved XamlExplorerHostIslandWindow. Individual causes of all
four cannot be reconstructed. Exclude shell switcher surfaces from the
fullscreen heuristic. Out-of-context events and WM_WINDOWPOSCHANGED now
request one coalesced UI sync, suppressing reentrant requests during repair.
The old timer remains fallback. No new polling or TOPMOST promotion.

Windows 11 x64, 168 DPI, one monitor, visible taskbar. The portable EXE
recovered in at most 12.2 ms across ten alternating lower/hide injections
on the running soak process versus H2's single 1.015 s lowering observation.
This measures center hit testing, not compositor frame latency. 100 Alt+Tab
transitions with zero missed center samples or widget activations; 50/50
minimize/restore; Win+D and borderless fullscreen return passed. Hotkey,
F5, Escape and CSV (11 rows, five columns, two providers) passed.
Rustfmt, strict Clippy both targets, Linux 47/47, Windows 57/57, locked
release build. The 598-case matrix passed. All 35 PNGs matched H2 when
the two harnesses started together; separate runs differed in time labels.

Auto-hide off. Changing DPI/monitors, Explorer restart, virtual desktops,
exclusive fullscreen and Windows 10 unverified. Do not infer leak freedom
or continuous pixel visibility from discrete samples.

Combined run 310.22 s with 60 s refresh interval, normal exit 0.
Ignoring initial on-disk records, six fresh Connected readings per provider
including F5. Independent publication, no comparison with billing portals.
Six agy usage launches and no observed version or visible terminal events.
Settings persisted across relaunch (bold switched off, reloaded, then toggled
on). Test export remained local in the user's Downloads directory.
Total process CPU 5.25 s including startup and UI activity. Over the idle
interval 241.72–277.03 s there was no measurable CPU time increase; WS
25.48 MiB exceeds the previous 20 MiB target. Final private 8.12 MiB,
234 handles and 7 GDI objects. Real desktop and CLI workload, not directly
comparable with the earlier hidden-window benchmark. Investigate the working
set separately before treating performance goals as met.

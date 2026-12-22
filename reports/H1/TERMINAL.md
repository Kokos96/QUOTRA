# MP-005.H1 · Windows Terminal flash

Base a0545f2, change 49ff628. Windows 11, agy 1.6.1, local time 2026-12-22.
The owner screenshot showed agy --version with 0x800700e8. The CLI logged
an updater launch at 20:34:07. The exact HRESULT was not captured again.

## Observed control

At 22:43:43 the existing unmodified QUOTRA PID 22060 launched agy /usage
PID 2580. At 22:43:44 its updater PID 5752 (also confirmed by the CLI log)
launched agy --version PID 15704 with conhost 15952. OpenConsole 3172 and
WindowsTerminal 16284 started under svchost 1360. EVENT_OBJECT_SHOW recorded
CASCADIA_HOSTING_WINDOW_CLASS for 16284 in the same second. Terminal exited
after about one second. The direct parent of the version check was the updater.
No Terminal settings were changed and the existing instance stayed running.

## Boundary

Startup, timer and manual refresh share the provider launcher. There is no
runtime discovery or diagnostics version probe in this revision. The build
script runs windres, the updater opens a URL via ShellExecuteW, and other
application spawns are workers. The Windows launcher passes STARTUPINFOEXW,
explicit stdio handling, a Unicode environment, pseudoconsole and kill-on-close
job attributes at creation. A reader drains bounded merged output. Timeout
and cancellation stop the child and close the job. CREATE_NO_WINDOW on the
first process would not control a later independent console request.

Override AGY_CLI_DISABLE_AUTO_UPDATE=true only in the child environment.
The existing PTY and quota parser are unchanged. No persistent setting or
extra version probe is required. Future CLI builds may change the opt-out.
Other independently launched CLI instances and configured plugins can
still create windows. Recheck both process lineage and visible events
when upgrading agy.

## Local verification

- Rustfmt, Clippy with warnings denied on Linux and Windows GNU, Linux 47/47,
  native Windows 57/57, including the UI matrix and snapshot generation.
- Portable release build, 22:37:58–22:54:03 (965.4 seconds). Initial read
  plus 20 refreshes per provider, including WM_KEYDOWN F5 sent to the test
  flyout at 22:39:25. Timer delay 46 seconds, normal provider backoff.
  Both caches reported Connected with populated in-range windows 21/21.
  No independent comparison to provider dashboards.
- All 21 agy starts correlated with opt-out messages, zero observed version
  subprocesses or Terminal flashes attributed to H1. One flash from the
  unmodified control above. Process sampling and a window-show hook are
  observational, not exhaustive tracing. The extra descendant monitor
  covered the last 19 cycles. Normal shutdown exit code 0.
- Separate diagnostic harness using the same ConPTY functions and real
  CLI read version 1.6.1, captured nonzero invalid-option output, completed
  a 120 ms timeout in 164 ms and cancellation in 250 ms.
- Test EXE SHA-256
  `343bbb89191253efbace2398c3c4c4ba2457284120f109f6bd059381bd0dcdd4`.
- Separate WM_CLOSE during active polling returned code 0 in 47 ms.
  All four observed descendants (conhost, agy, cmd and StudioMCP) exited.

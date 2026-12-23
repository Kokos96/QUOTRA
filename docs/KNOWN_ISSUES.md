# Known issues for the v1.0.2 foundation update

- The [H2 recovery](../reports/H2/TASKBAR.md) and [H3 event handling](../reports/H3/VALIDATION.md) target a horizontal primary taskbar. If a Windows event is unavailable, recovery may wait for the existing one-second timer. Hit testing measures input availability, not continuous frame visibility.
- Auto-hide, Explorer restart, changing monitor layout or DPI, virtual desktop switching and exclusive fullscreen lack live coverage. Win+D and borderless fullscreen were tested on one Windows 11 display.
- Live Working Set exceeded the 20 MiB goal. Review [the memory breakdown](../reports/MP-004.3/VALIDATION.md) before drawing conclusions about growth. The earlier hidden-window benchmark used different conditions.
- See [H1 desktop evidence](../reports/H1/TERMINAL.md) for agy 1.6.1. ConPTY does not constrain every window another process may create. Test Windows 10 separately. A Windows build with ConPTY support is required.
- The CLI usage format supplies no verified account key. Antigravity history is provider-wide. Use separate portable directories for distinct profiles. Provider visibility controls presentation only.
- Legacy Codex samples without a matching account digest are excluded from current charts and CSV. They remain subject to normal retention. Without an account ID, current quotas can display but Codex history and stale reuse are skipped. Back up existing history before upgrading. A session change is detected on refresh.
- Only one process can own Ctrl+Shift+Q. Registration failure leaves the displayed toggle off. Windows autostart is a shared per-user setting. Portable mode does not isolate the registry or Downloads.
- Some Win32 rendering, shell and persistence failures still lack user-facing diagnostics. A blocked backup rotation can prevent saving a new primary. The updater checks the first ten releases and groups HTTP 403 and 429 together.
- Disk work is queued. A slow or locked destination may delay export completion and shutdown. The FIFO has no hard size limit. Polling cancellation waits for native CLI cleanup. Local credential reads still use synchronous filesystem calls.
- The isolated smoke test uses synthetic readings and hidden windows. It cannot establish real provider availability, desktop focus behavior or pixel accuracy on every DPI setting.
- The latest local dependency check reported maintenance warnings for chrono and ttf-parser. Review replacement options before future dependency changes.

# Runtime architecture

## Entry and boundaries

The Windows GUI entry point in src/main.rs calls the library in src/lib.rs. Other targets print a platform notice and can test the portable modules. The app module composes the Windows host. There is no service or web runtime.

| Module | Responsibility |
| --- | --- |
| app/bootstrap | Install the privacy-safe panic hook, acquire a per-installation mutex, create windows, load data and run the message loop. |
| app/platform and app/messages | Own HWND lifetimes, hotkeys and menus. Translate Win32 input, timer and worker messages into commands. |
| app/state and app/actions | Keep UI state on its owner thread. Change settings, navigate, export and initiate update checks. |
| app/presentation | Prepare owned snapshots, interpolate display values and apply rendered frames. |
| runtime and app/poller | Define refresh policy and account-safe fallback. Execute the polling loop on Windows. |
| providers | Parse transport-specific data and own quota semantics. No renderer dependency. |
| ui | Render taskbar, Quick View and flyout. Layout families share drawing primitives. render/layered owns the GDI transfer. |
| config, history and storage | Normalize settings, select scoped samples and persist typed snapshots. |

## Data and threading

A dedicated thread runs a current-thread Tokio runtime. Codex reads a local session and requests usage over HTTPS. Antigravity starts agy in a pseudoconsole. Polling remains sequential. Refresh.wake coalesces requests and the delay is at least 30 seconds. A resume timer schedules a refresh. The updater runs independently on demand.

The worker takes a short read lock to copy the previous quota vector, releases it before transport calls, then replaces the vector after cache and history processing. Failed readings may reuse a matching nonempty snapshot as stale. Missing five-hour data stays unknown even when weekly data exists. Only fresh readings participate in alerts and history. A local account digest scopes Codex samples and is excluded from CSV. Antigravity has no verified account key.

SharedState lives in thread-local APP. AppConfig owns user preferences. Refresh mirrors just the interval and history switch for the worker. Actual hotkey registration is independent of the saved preference. Animation holds transition timing and interpolation data. The UI clones a local Rc to the renderer and releases the state borrow before painting. Nested scalar commands can be posted back to the message queue. Never defer pointers borrowed from a message.

## Persistence and errors

Normal data lives in %LOCALAPPDATA%\QUOTRA. The quotra.portable marker selects quotra_data and a directory-specific mutex. It does not isolate provider sign-ins, autostart or global shortcuts. Exports prefer Downloads.

The unversioned 1.0.1 format is schema v1. AppConfig::load_from applies defaults and aliases and reconciles autostart. For a future schema, read the version before normalization, reject unsupported versions without overwriting data, and test migration and rollback on synthetic fixtures. Keep defaults for absent optional fields. Validate each snapshot before atomic replacement and backup rotation.

HistoryStore copies data under a write guard and persists after releasing it. Overlapping edits mark the snapshot dirty so the active writer persists the newest value. A coalesced caller sees the in-memory change before disk completion. The active writer receives the final result.

Provider adapters distinguish authentication and invalid data from transport errors. Sanitize failure notes before caching. Config, cache and history failures use fixed diagnostics. Startup propagates Windows errors and update failures have an explicit state. Crash logs omit payloads and paths. Never attach user data or recovery files to public reports.

## Ownership and shutdown

The UI thread owns three Window guards. WM_NCDESTROY removes live handles before guard cleanup. Shell windows, stock cursors and the module handle are borrowed. The popup menu is destroyed after tracking. The GDI surface restores the previous selection and releases its private DC and bitmap. System font files are read into memory.

WM_DESTROY closes the worker endpoint, wakes the poller for shutdown, removes the tray icon, cancels all four timers and unregisters the hotkey. The loop also invalidates the endpoint on exit. Only asynchronous posts hold the endpoint mutex. Workers may finish in-flight work after a stop request. The CLI job binds the child at creation, drains bounded output and terminates descendants during cleanup.

## Extension points

- For a provider, implement QuotaProvider with a stable ID, explicit window lengths and synthetic parser fixtures. Register it in app/poller. Define scope, cache, visibility, alerts and export behavior. Test missing, stale, partial and switched-account data before enabling it.
- For a style, extend StylePreset and ALL, define layout and bar mappings, match measurement to drawing in ui/layouts and check taskbar and gallery previews. Expand the scenario matrix and compare both themes with the same fonts and clock.

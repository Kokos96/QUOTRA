# Runtime architecture

## Entry and boundaries

The Windows GUI entry point in src/main.rs calls the library in src/lib.rs. Other targets print a platform notice and can test the portable modules. The app module composes the Windows host. There is no service or web runtime.

| Module | Responsibility |
| --- | --- |
| app/bootstrap | Install the privacy-safe panic hook, acquire a per-installation mutex, create windows, load data and run the message loop. |
| app/platform and app/messages | Own HWND lifetimes, hotkeys and menus. Translate Win32 input, timer and worker messages into commands. |
| app/state and app/actions | Keep UI state on its owner thread. Change settings, navigate, export and initiate update checks. |
| app/presentation | Prepare owned snapshots, interpolate display values and apply rendered frames. |
| runtime and app/poller | Define refresh policy and account-safe fallback. Run one independent polling loop per provider. |
| providers | Parse transport-specific data and own quota semantics. No renderer dependency. |
| ui | Render taskbar, Quick View and flyout. Layout families share drawing primitives. render/layered owns the GDI transfer. |
| app/io, config, history and storage | Normalize settings, select scoped samples and persist typed snapshots. |

## Data and threading

A dedicated thread runs a current-thread Tokio runtime. Two concurrent futures each own a serial request stream. One slow provider cannot delay a completed peer while awaiting HTTP or a blocking CLI task. Each completion replaces its provider slot, restores deterministic ordering, queues persistence and posts a UI update. The active count drives the spinner until both streams settle.

Normal polling uses the configured interval after each completion, with a minimum of 30 seconds. Each stream observes its own watch version. Refresh bursts during a fetch count as that fetch. Idle subscribers wake immediately. A resume timer uses the same path. Transport errors back off independently from 5 to 300 seconds. A valid HTTP Retry-After value in seconds or HTTP date sets a longer floor. Manual refresh cannot bypass the cooldown. The CLI has no HTTP headers.

Codex reads local session metadata before and after a request. Discard a reply when the scope changed or a fresh reply belongs to a different account. The HTTP client timeout is 10 seconds with an outer 11-second deadline. Antigravity uses an 18-second native wait and a 21-second outer deadline. The Windows wait checks cancellation every 100 ms. Dropping the future signals the blocking task to run job, process and pipe cleanup.

Failed readings may reuse a matching nonempty snapshot as stale. Missing five-hour data stays unknown even when weekly data exists. Only fresh readings participate in alerts and history. A local account digest scopes Codex samples and is excluded from CSV. Antigravity has no verified account key.

SharedState lives in thread-local APP. AppConfig owns user preferences. Refresh mirrors just the interval and history switch for the worker. Actual hotkey registration is independent of the saved preference. Animation holds transition timing and interpolation data. The UI clones a local Rc to the renderer and releases the state borrow before painting. Nested scalar commands can be posted back to the message queue. Never defer pointers borrowed from a message.

The one-second sync timer checks the shell anchor, fullscreen state and theme. A stable pill skips rasterization and GDI transfer. Data, input and Explorer restart messages still force a redraw. The two 1024-pixel logos use lossless runs of identical RGBA values. Sampling retains the original interpolation and clipping.

## Persistence and errors

Normal data lives in %LOCALAPPDATA%\QUOTRA. The quotra.portable marker selects quotra_data and a directory-specific mutex. It does not isolate provider sign-ins, autostart or global shortcuts. Exports prefer Downloads.

The unversioned 1.0.1 format is schema v1. AppConfig::load_from applies defaults and aliases and reconciles autostart. For a future schema, read the version before normalization, reject unsupported versions without overwriting data, and test migration and rollback on synthetic fixtures. Keep defaults for absent optional fields. Validate each snapshot before atomic replacement and backup rotation.

A FIFO worker handles config, cache, history, clear and export commands. The UI submits owned snapshots. The worker resolves the current Codex scope for CSV and acknowledges exports only after atomic replacement. A provider completion records only its own fresh reading. Identical validated JSON skips backup rotation and disk replacement.

HistoryStore shares immutable snapshots through Arc. A writer copies on mutation only while another reader retains a snapshot. Persistence runs outside the lock. Overlapping edits mark the snapshot dirty so the active writer persists the newest value. A coalesced caller sees the in-memory change before disk completion. The active writer receives the final result.

Provider adapters distinguish authentication and invalid data from transport errors. Sanitize failure notes before caching. Config, cache and history failures use fixed diagnostics. Startup propagates Windows errors and update failures have an explicit state. Crash logs omit payloads and paths. Never attach user data or recovery files to public reports.

## Ownership and shutdown

The UI thread owns three Window guards. WM_NCDESTROY removes live handles before guard cleanup. Shell windows, stock cursors and the module handle are borrowed. The popup menu is destroyed after tracking. The GDI surface restores the previous selection and releases its private DC and bitmap. System font files are read into memory.

WM_DESTROY closes the worker endpoint, wakes the poller for shutdown, removes the tray icon, cancels all four timers and unregisters the hotkey. The loop also invalidates the endpoint on exit. Only asynchronous posts hold the endpoint mutex. Shutdown cancels pending fetches and update checks, joins the poll thread and drains the storage queue before releasing the instance mutex. The CLI job binds the child at creation, drains bounded output and terminates descendants during cleanup.

## Extension points

- For a provider, implement QuotaProvider with a stable ID, explicit window lengths and synthetic parser fixtures. Register it in app/poller. Define scope, cache, visibility, alerts and export behavior. Test missing, stale, partial and switched-account data before enabling it.
- For a style, extend StylePreset and ALL, define layout and bar mappings, match measurement to drawing in ui/layouts and check taskbar and gallery previews. Expand the scenario matrix and compare both themes with the same fonts and clock.

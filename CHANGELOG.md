# Changelog

All notable changes to QUOTRA are documented in this file.

## [1.0.2] — Unreleased

### Foundation Update
- Poll providers concurrently, publish results independently and honor HTTP Retry-After alongside per-provider backoff. Reject Codex readings when the account changes during a request.
- Queue settings, cache, history and exports on a dedicated writer. Drain accepted writes on normal exit and replace exports atomically.
- Reuse unchanged taskbar frames, share immutable history snapshots and store logo pixels losslessly in less memory.
- Separate Win32 lifecycle, rendering and polling. Cancel pending refreshes and signal native CLI cleanup during shutdown.
- Add Linux and Windows checks, dependency auditing and checksummed CI artifacts. See the [release notes](reports/v1.0.2/RELEASE_NOTES.md).

### Windows fixes

- Stop background Antigravity quota checks from invoking the CLI self-updater and flashing Windows Terminal. Interactive CLI updates remain available.
- Recover the widget when Explorer covers it even though its window still reports itself visible. Keep focus with the current app.
- Respond to shell, foreground and widget position events. Coalesce repeated notifications and retain the existing one-second fallback. Distinguish the desktop switcher from a fullscreen app.

## [1.0.1] — 2026-12-22

### Fixed
- Explicit window lengths override Codex slot order. A local account digest separates Codex history, cached readings and alerts. Older unscoped samples are excluded from active charts and exports.
- Backups rotate atomically after schema validation. The Windows job now includes the CLI from process creation. Shortcut conflicts are reflected in Settings.
- Panic logs omit payloads and file paths. The manifest version matches the executable metadata.
- **Codex & Antigravity Quota Correctness (P0-04, P0-05)**: Missing, null, NaN, or out-of-range `used_percent` values are no longer converted to `0%` or `100%` remaining. Partial windows preserve valid entries while marking invalid windows unavailable; the taskbar strictly displays the 5-hour window (`primary_5h_window()`) and never silently substitutes a weekly window.
- **Atomic Storage & Corrupted Data Recovery (P0-06, P0-07, P0-11)**: Replaced direct `std::fs::write` in `config.json`, `cache.json`, and `history.json` with atomic write-through replacement (`MoveFileExW` on Windows / atomic `rename` on Unix), single bounded `.bak` / `.corrupt.bak` preservation, 16 MiB safety cap, and automatic fallback recovery. Startup cache entries are explicitly marked `Stale` until refreshed.
- **Update Checker Hardening (P0-08)**: Distinguished `NoReleases` (HTTP 404 / empty release list) and `RateLimited` (HTTP 403/429) from `UpToDate`, added draft/prerelease filtering, strict semantic version comparison, and hardcoded `RELEASES_URL` so arbitrary API URLs are never opened.
- **Privacy & Error Sanitization (P0-10)**: Added centralized `src/privacy.rs` redacting Bearer tokens, JWTs, API keys, cookies, `account_id`, and truncating long diagnostic strings in provider errors and `crash.log`.
- **Runtime Lifecycle & ConPTY Safety (P0-12)**: Bounded ConPTY stdout capture to 512 KiB and ensured full timer + global hotkey cleanup on `WM_DESTROY`.
- **Reproducible Builds & Windows Metadata (P0-09)**: Tracked `Cargo.lock` in Git, verified `--locked` builds, and embedded `VS_VERSION_INFO` (`1.0.1.0`) in `assets/resources.rc` with unified version display via `env!("CARGO_PKG_VERSION")`.

## [1.0.0] - 2026-12-19

### Added
- **23 Distinct Native Design Layouts**: `Pure`, `Fluent`, `Liquid`, `Graphite`, `Island`, `Dot`, `Instrument`, `Orbit`, `Swiss`, `Terminal`, `HUD`, `Paper`, `Bento`, `Signal`, `Monolith`, `Capsule`, `Ambient`, `Modular`, `Horizon`, `Signature`, `QUOTRA ONE`, `QUOTRA PRO`, and `QUOTRA X`.
- **Style-Matched Taskbar Widgets**: Each of the 23 presets adapts its taskbar pill geometry, indicators (mini rings, 5-dot matrix, 4-bar signal, capsules, monospace TUI), and typography.
- **Live Dual Style Picker**: Real-time preview rendering both the actual Taskbar widget and the actual Flyout layout on hover, with one-click Dark/Light theme toggle.
- **4-Tab Settings Redesign**: Clean segmented tabs (`Appearance`, `Taskbar`, `Data`, `System`) with Accent override, Panel Radius override, Panel Opacity (`100% / 95% / 88%`), Bold numbers toggle, Quick View toggle, Quiet DND mode, provider visibility & order swap, CSV history export, JSON config backup, and Reset to Defaults.
- **First-Run Welcome Onboarding**: Detects connected providers and lets new users choose a starting style on first launch.
- **Quick View Hover Card**: Non-activating hover popup above the taskbar showing 5-hour/weekly quotas and nearest reset timers.
- **Native Windows Toast Notifications**: Deduplicated alerts at `20%`, `10%`, `5%`, `0%`, and confirmed quota reset restoration.
- **ETA Exhaustion Forecast & 24h/7d History**: Burn-rate estimation (`%/h` and estimated time remaining) based strictly on real post-reset history samples.
- **Windows 11 Native Integration**: Global hotkey (`Ctrl+Shift+Q`), keyboard navigation (`Esc`, `F5`/`R`, `Left`/`Right`), automatic refresh on system resume (`WM_POWERBROADCAST`), Explorer restart recovery (`TaskbarCreated`), fullscreen auto-hide, and portable mode (`quotra.portable`).
- **Localization**: Full Ukrainian (`UA`) and English (`EN`) UI language toggle.
- **GitHub Releases Update Checker**: Async check against `Kokos96/QUOTRA` releases.
- **Event-Driven 60fps Animations**: Smooth open slide+fade, horizontal screen transitions, number/bar tweening, pressed feedback, and spinning refresh icon with timer-based updates.

### Fixed
- **Background CLI polling**: Migrated Antigravity CLI invocation to headless Windows ConPTY (`CreatePseudoConsole`) with ANSI code stripping. Live CLI window behavior remains under observation.
- **Taskbar Quota Accuracy**: Taskbar now consistently displays the 5-hour quota window for both Codex and Antigravity.
- **Typography & Icon Quality**: DirectWrite-style stem darkening for crisp bold digits (`Segoe UI Bold`, `Consolas Bold`, `Georgia Serif`) and official Windows 11 `SegoeIcons.ttf` glyphs.
- **Stability**: Eliminated Win32 `RefCell` re-entrancy panics and added panic logging to `crash.log`.

# Changelog

## [Unreleased] — `feature/premium-desktop-experience`
### Added
- Centralized Design System (`src/ui/theme.rs`) with System / Dark / Light themes synced to Windows Registry (`AppsUseLightTheme` / `SystemUsesLightTheme`).
- True vector icon renderer (`tiny-skia`) eliminating missing-glyph boxes (`□`).
- 3 Taskbar Pill modes: `Minimal`, `Compact`, `Detailed` (`CDX 82% | AGY —`) with Idle / Hover / Pressed / Active states and automatic Light/Dark taskbar logo switching.
- Critical Quota Summary banner (`<= 10%`), Pin Window toggle, and Provider Detail View with 24h real usage history sparkline (`src/history.rs`).
- Stale-data preservation on transient fetch errors.
- Redesigned Settings screen with grouped sections, Fluent toggle switches, and compact secondary Quit action.
- Automated Visual QA PNG snapshot suite (`cargo test`).
- Documentation: `docs/DESIGN_SYSTEM.md`, `docs/PROVIDER_CAPABILITIES.md`.

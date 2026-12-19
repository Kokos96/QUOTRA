# Changelog

All notable changes to QUOTRA are documented in this file.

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
- **Event-Driven 60fps Animations**: Smooth open slide+fade, horizontal screen transitions, number/bar tweening, pressed feedback, and spinning refresh icon with `0%` idle CPU.

### Fixed
- **Zero Console Flashes**: Migrated Antigravity CLI invocation to headless Windows ConPTY (`CreatePseudoConsole`) with ANSI code stripping, completely eliminating 1ms `cmd.exe`/`conhost.exe` terminal flashes.
- **Taskbar Quota Accuracy**: Taskbar now consistently displays the 5-hour quota window for both Codex and Antigravity.
- **Typography & Icon Quality**: DirectWrite-style stem darkening for crisp bold digits (`Segoe UI Bold`, `Consolas Bold`, `Georgia Serif`) and official Windows 11 `SegoeIcons.ttf` glyphs.
- **Stability**: Eliminated Win32 `RefCell` re-entrancy panics and added panic logging to `crash.log`.

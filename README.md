<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/white/QUOTRA_White.png" />
    <source media="(prefers-color-scheme: light)" srcset="logo/black/QUOTRA.png" />
    <img src="logo/white/QUOTRA_White.png" alt="QUOTRA Logo" width="84" />
  </picture>
  <h1>QUOTRA</h1>
  <p><strong>Native Windows 10 / 11 AI Usage &amp; Quota Control Center</strong></p>
  <p>Track OpenAI Codex and Google Antigravity limits directly in your Windows taskbar — even when all IDEs and terminals are closed.</p>
  <p>
    <img src="https://img.shields.io/badge/version-1.0.1-2ea043?style=flat-square" alt="v1.0.1" />
    <img src="https://img.shields.io/badge/stack-Rust%20%2B%20Win32%20%2B%20tiny--skia-1f2328?style=flat-square" alt="Rust + Win32" />
    <img src="https://img.shields.io/badge/binary-2.7%20MB-1f2328?style=flat-square" alt="2.7 MB" />
    <img src="https://img.shields.io/badge/idle%20CPU-0%25-1f2328?style=flat-square" alt="0% Idle CPU" />
    <img src="https://img.shields.io/badge/license-MIT-1f2328?style=flat-square" alt="MIT" />
  </p>
</div>

---

## Why QUOTRA

Most AI quota monitors run Electron or browser extensions that eat 200-400 MB of RAM and only work while your editor is open. **QUOTRA** is a single self-contained native Rust executable (`2.7 MB`, zero runtime dependencies, `0%` idle CPU) anchored right inside the Windows 11 / 10 taskbar next to the system tray.

---

## Gallery (23 Built-in Styles)

Switch between **23 distinct native layouts** with live Taskbar + Flyout preview in `Settings -> Style Gallery`, each supporting **System / Dark / Light** themes, custom accents, corner radius, and panel opacity.

| 02 Fluent (Default) | 10 Terminal | 08 Orbit |
| :---: | :---: | :---: |
| ![Fluent](docs/screenshots/overview_dark.png) | ![Terminal](docs/screenshots/overview_terminal_dark.png) | ![Orbit](docs/screenshots/overview_orbit_dark.png) |

| 14 Signal | 12 Paper (Georgia Serif) | 18 Modular |
| :---: | :---: | :---: |
| ![Signal](docs/screenshots/overview_signal_dark.png) | ![Paper](docs/screenshots/overview_paper_dark.png) | ![Modular](docs/screenshots/overview_modular_dark.png) |

| Live Style Gallery (23) | 4-Tab Settings | Quick View (Hover) |
| :---: | :---: | :---: |
| ![Style Picker](docs/screenshots/style_picker_terminal_preview.png) | ![Settings](docs/screenshots/settings_dark.png) | ![Quick View](docs/screenshots/quickview_dark.png) |

---

## Key Features (v1.0.1)

- **Native Windows 11 / 10 Taskbar Widget**:
  - Anchors cleanly to the left of the system tray (`TrayNotifyWnd`) with configurable pixel offset.
  - Three taskbar modes: `Detailed` (5-hour quota per provider), `Compact` (most critical limit), and `Minimal` (logo + status dot).
  - Auto-hides in fullscreen games and videos, and recovers automatically if Windows Explorer restarts (`TaskbarCreated`).
- **23 Distinct Visual Layouts + Style-Matched Taskbar Widgets**:
  - `Pure`, `Fluent`, `Liquid`, `Graphite`, `Island`, `Dot`, `Instrument`, `Orbit`, `Swiss`, `Terminal`, `HUD`, `Paper`, `Bento`, `Signal`, `Monolith`, `Capsule`, `Ambient`, `Modular`, `Horizon`, `Signature`, `QUOTRA ONE`, `QUOTRA PRO`, `QUOTRA X`.
  - Curated Windows 11 `SegoeIcons.ttf` glyphs, `Segoe UI Bold`, `Consolas Bold`, and `Georgia Serif` typography.
- **Quick View & Global Hotkey**:
  - Hover over the taskbar widget for a non-intrusive Quick View summary.
  - Press `Ctrl + Shift + Q` anywhere to toggle QUOTRA.
  - Full keyboard navigation inside the panel: `Esc` (back/close), `F5` / `R` (refresh), `Left` / `Right` (switch tabs and gallery pages).
- **Analytics, ETA Forecast & Native Toast Alerts**:
  - Local 30-day usage history with `24h` / `7d` sparkline charts and real burn-rate ETA exhaustion estimate (`~%/h`).
  - Native Windows Toast notifications at `20%`, `10%`, `5%`, `0%`, and quota restoration (with deduplication and Quiet / DND mode).
  - One-click CSV history export and JSON config backup.
- **Zero Console Flashes**:
  - Runs Antigravity CLI inside a headless Windows ConPTY (`CreatePseudoConsole`), ensuring zero terminal flashes at startup or during background refreshes.
- **Privacy & Portability**:
  - 100% local processing, zero telemetry, no third-party servers.
  - Portable mode: place an empty file named `quotra.portable` next to `quotra.exe` to store all config and history locally.
  - Built-in Ukrainian (`UA`) and English (`EN`) localization.

---

## Provider Support

| Provider | 5-Hour Limit | Weekly Limit | Reset Timer | Source |
| :--- | :---: | :---: | :---: | :--- |
| **OpenAI Codex** | Supported | Supported | Supported | Local Codex session (`chatgpt.com/backend-api/wham/usage`) |
| **Google Antigravity** | Supported | Supported | Supported | Local Antigravity CLI (`agy -p "/usage"` via headless ConPTY) |
| **Claude Code / Cursor / Copilot** | Planned | Planned | Planned | Modular adapter architecture ready |

---

## Installation

1. Download `quotra.exe` (Windows x64) from [GitHub Releases](https://github.com/Kokos96/QUOTRA/releases).
2. Run `quotra.exe` — no installer, no Rust, no .NET, no WebView2 required.
3. Optional: enable **Start with Windows** in `Settings -> System`.

Verify integrity using `SHA256SUMS.txt`:

```powershell
Get-FileHash .\quotra.exe -Algorithm SHA256
```

---

## Building from Source

Requires Rust toolchain with `x86_64-pc-windows-gnu` (or MSVC on Windows):

```bash
cargo test --locked
cargo build --release --locked --target x86_64-pc-windows-gnu
```

Output binary: `target/x86_64-pc-windows-gnu/release/quotra.exe`.

---

## License

MIT License. See [LICENSE](LICENSE) for details.

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/white/QUOTRA_White.png" />
    <source media="(prefers-color-scheme: light)" srcset="logo/black/QUOTRA.png" />
    <img src="logo/black/QUOTRA.png" alt="QUOTRA Logo" width="84" />
  </picture>
  <h1>QUOTRA</h1>
  <p>See Codex and Antigravity limits beside the Windows system tray.</p>
  <p>
    <img src="https://img.shields.io/badge/Windows-x64-0969da" alt="Windows x64" />
    <img src="https://img.shields.io/badge/Rust-Win32-24292f" alt="Rust and Win32" />
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-238636" alt="MIT license" /></a>
  </p>
</div>

## v1.0.2 — Foundation Update

Codex and Antigravity now refresh independently. The panel can show the first reading while the other provider is still responding. Settings and exports use a background writer. Existing v1.0.1 configurations are supported.

[Foundation release notes](reports/v1.0.2/RELEASE_NOTES.md) · [Performance measurements](reports/v1.0.2/PERFORMANCE.md)

## Download the latest stable release

[**Windows x64 EXE**](https://github.com/Kokos96/QUOTRA/releases/latest/download/quotra.exe) · [ZIP and release details](https://github.com/Kokos96/QUOTRA/releases/latest) · [SHA-256 checksums](https://github.com/Kokos96/QUOTRA/releases/latest/download/SHA256SUMS.txt)

These links follow the latest published release. Download the checksum file from the same release as your binary.

## A closer look

| Overview | Quick View | Style Gallery |
|:---:|:---:|:---:|
| ![Fluent overview](docs/screenshots/overview_dark.png) | ![Hover summary](docs/screenshots/quickview_dark.png) | ![Terminal preview](docs/screenshots/style_picker_terminal_preview.png) |

Screenshots show the Ukrainian interface. English is also available.

## Reading the widget

Hover for Quick View or click the widget to open the full panel. The taskbar shows five-hour limits. Open the panel for weekly limits, reset times and local usage charts. A dash means the value is unavailable. A tilde marks a cached estimate in percentage views.

| Provider | How QUOTRA gets the data | What you need |
|---|---|---|
| OpenAI Codex | Reads the local Codex session and requests usage over HTTPS from ChatGPT | Sign in to Codex locally |
| Google Antigravity | Runs the installed `agy` CLI with the `/usage` prompt and parses its output | Configure and sign in to the CLI |

Availability depends on your session, network, provider response and CLI format. [Provider details](docs/PROVIDER_CAPABILITIES.md)

## Design presets

Choose from 23 layouts in **Settings → Style Gallery**. Preview the taskbar and panel together, follow the system theme or choose light or dark mode.

| Orbit | Paper | Signal |
|:---:|:---:|:---:|
| ![Orbit](docs/screenshots/overview_orbit_dark.png) | ![Paper](docs/screenshots/overview_paper_dark.png) | ![Signal](docs/screenshots/overview_signal_dark.png) |

## Installation

1. Use Windows x64. Runtime tests covered Windows 11. Windows 10 needs ConPTY support and remains unverified.
2. Exit any previous instance and back up your data. Download the EXE or ZIP and the checksum file.
3. In PowerShell, run `Get-FileHash .\quotra.exe -Algorithm SHA256` or substitute the exact ZIP filename if you downloaded the archive. Compare the entire result with the matching line in `SHA256SUMS.txt`. Stop if it differs.
4. Extract the ZIP if needed. Start `quotra.exe` from a writable folder.

### Portable mode

Before starting QUOTRA, create an empty file named `quotra.portable` next to the EXE. Settings, cache and history then live in `quotra_data` beside it. The default location is `%LOCALAPPDATA%\QUOTRA`. Provider sign-ins, Windows autostart and the global shortcut are shared across portable folders.

## Keyboard shortcuts

| Keys | Action |
|---|---|
| Ctrl + Shift + Q | Toggle the panel when the global shortcut is enabled and available |
| F5 or R | Refresh readings |
| Left or Right | Switch tabs or gallery pages |
| Esc | Go back or close the panel |

## Privacy and limitations

QUOTRA stores usage history locally and checks GitHub Releases for updates. Treat backups and CSV exports as private. Never share session files or raw provider responses.

- Codex uses a local account digest to separate readings. Older unmatched history stays out of charts and exports. Without an account ID, fresh readings can appear but history and cached fallback are disabled.
- Antigravity history is shared across accounts. Use separate portable folders for separate histories.
- [Known issues](docs/KNOWN_ISSUES.md) cover shortcut conflicts, CLI behavior and recovery limits.

## Build from source

In Ubuntu or WSL with Rust and MinGW-w64 (including windres), run the following from the repository root.

~~~sh
rustup target add x86_64-pc-windows-gnu
cargo test --locked --all-targets
cargo build --release --locked --target x86_64-pc-windows-gnu
~~~

Find the executable in `target/x86_64-pc-windows-gnu/release/`. See the [testing guide](docs/TESTING.md) for native Windows checks.

## Architecture and roadmap

The Win32 message loop owns the windows. tiny-skia draws the interface without a web runtime. On this development branch, a Tokio worker polls providers concurrently and sends each result to the UI. A separate worker serializes local writes and exports.

[Architecture](docs/ARCHITECTURE.md) · [Roadmap](docs/ROADMAP.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

## License and acknowledgements

[MIT © 2026 Kokos96](LICENSE). Thanks to the Rust, tiny-skia, Tokio and windows-rs contributors. Provider names and logos belong to their respective owners. QUOTRA is independent of the providers. See [third-party notices](THIRD_PARTY_NOTICES.md).

<div align="center">
  <img src="logo/white/QUOTRA_White.png" alt="QUOTRA Logo" width="84" />
  <h1>QUOTRA</h1>
  <p><strong>Minimalist Windows taskbar widget for tracking AI usage limits</strong></p>

  <p>
    <img src="https://img.shields.io/badge/Rust-1.100%2B-orange?style=flat-square&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/Platform-Windows%2011%2F10-0078D6?style=flat-square&logo=windows" alt="Windows" />
    <img src="https://img.shields.io/badge/Binary-~2.5%20MB-success?style=flat-square&logo=windows" alt="Binary Size" />
    <img src="https://img.shields.io/badge/RAM-~4--8%20MB-blueviolet?style=flat-square" alt="RAM Usage" />
  </p>
</div>

---

## Overview

**QUOTRA** is a native Windows desktop utility written in **Rust** that monitors remaining usage quotas and reset timers across AI coding environments directly from the Windows taskbar, even when those environments are closed.

### Key Capabilities
- **Native Taskbar Integration**: Anchors cleanly next to the Windows system tray (`^`), supports `Minimal`, `Compact`, and `Detailed` modes, adapts to light/dark taskbar themes, and auto-hides during fullscreen applications.
- **Zero-Bloat Architecture**: Built on pure Win32 (`UpdateLayeredWindow`) + `tiny-skia` + native `Segoe UI` typography. No Electron, no WebView2, no OpenGL runtime.
- **Fluent Flyout & Provider Details**: Overview with critical quota alerts (`<= 10%`), window pinning, per-provider detail view with 24-hour usage history, and `System / Dark / Light` themes.
- **Resilient Local Data**: Preserves last valid quotas as `Stale` during transient network errors, caches state locally in `%LOCALAPPDATA%\QUOTRA`, and supports Windows Registry autostart.
- **Single Portable Executable**: Ships as one self-contained ~2.5 MB `.exe` with embedded icon and Per-Monitor DPI v2 support.

---

## Providers

| Provider | Status | Capabilities | Data Source |
| :--- | :--- | :--- | :--- |
| **OpenAI Codex** | Supported | 5-hour & Weekly windows, plan badge, reset timers | `%USERPROFILE%\.codex\auth.json` + usage API |
| **Google Antigravity** | Supported | Gemini 5-hour & Weekly limits, reset timers | Official `agy -p "/usage"` CLI (silent) |
| **Claude Code / Cursor / Copilot** | Planned | Modular `QuotaProvider` adapter interface | — |

See [docs/PROVIDER_CAPABILITIES.md](docs/PROVIDER_CAPABILITIES.md) and [docs/DESIGN_SYSTEM.md](docs/DESIGN_SYSTEM.md) for technical specifications.

---

## Project Structure

```text
quotra/
├── assets/                # Windows DPI manifest and .rc icon resources
├── docs/                  # Design system and provider capability matrix
├── logo/                  # QUOTRA brand assets (dark & light SVG/PNG/ICO)
├── src/
│   ├── main.rs            # Win32 message loop, single-instance guard, tokio poller
│   ├── config.rs          # Config/cache persistence and Windows autostart
│   ├── history.rs         # Local 24h/30d quota history storage
│   ├── providers/         # Modular QuotaProvider adapters (Codex, Antigravity)
│   └── ui/                # Theme tokens, vector renderer, taskbar pill, flyout
├── build.rs               # Embeds icon and PerMonitorV2 manifest via windres
└── Cargo.toml             # Dependencies and size-optimized LTO release profile
```

---

## Building from Source

### Cross-compiling from WSL (Ubuntu) to Windows `.exe`

Prerequisites:
- Rust (`rustup`) with `x86_64-pc-windows-gnu` target
- `mingw-w64` (`sudo apt install -y mingw-w64`)

```bash
cargo test
cargo build --release --target x86_64-pc-windows-gnu
```

Output binary:
```text
target/x86_64-pc-windows-gnu/release/quotra.exe
```

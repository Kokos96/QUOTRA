<div align="center">
  <img src="logo/white/QUOTRA_White.png" alt="QUOTRA Logo" width="84" />
  <h1>QUOTRA</h1>
  <p><strong>Minimalist Windows system tray widget for tracking AI usage limits</strong></p>

  <p>
    <img src="https://img.shields.io/badge/Rust-1.100%2B-orange?style=flat-square&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/Platform-Windows%2011%2F10-0078D6?style=flat-square&logo=windows" alt="Windows" />
    <img src="https://img.shields.io/badge/Binary-~2.5%20MB-success?style=flat-square" alt="Binary Size" />
    <img src="https://img.shields.io/badge/RAM-~4--8%20MB-blueviolet?style=flat-square" alt="RAM Usage" />
  </p>
</div>

---

## Про проєкт

**QUOTRA** — це ультралегкий нативний Windows-віджет (`.exe`) на **Rust**, який живе в системному треї поруч із годинником і показує залишок квот (`%`) та точний час до скидання для **Codex**, **Antigravity** та інших AI-інструментів — **навіть коли самі IDE та агентні середовища повністю закриті**.

### Чому QUOTRA?
- **Нативний віджет прямо в панелі завдань Windows 11** (зліва від `^`), який автоматично ховається під час повноекранних ігор та відео.
- **Майже нульове навантаження**: чистий Win32 + `tiny-skia` + `Segoe UI` (без Electron та без OpenGL), ~4–8 MB RAM, ~0% CPU у простої.
- **Один автономний `.exe` (~2.5 MB)**: із вшитим логотипом QUOTRA та Per-Monitor DPI v2 — не потребує встановленого Rust, Node.js чи .NET.
- **Windows 11 Flyout + Налаштування**: 5-годинний і тижневий ліміти Codex, таймери скидання, автозапуск з Windows, перемикач вигляду (`Компактний` / `Детальний`), кешування та підгонка позиції в барі.

---

## Підтримувані провайдери

| Провайдер | Статус | Джерело даних |
| :--- | :---: | :--- |
| **Codex (OpenAI)** | ✅ Працює | Локальний `%USERPROFILE%\.codex\auth.json` + usage API |
| **Antigravity** | 🚧 В процесі | Локальна сесія `%USERPROFILE%\.gemini\antigravity` |

---

## Структура проєкту

```text
quotra/
├── logo/                  # Логотипи (white / black у SVG, PNG, ICO)
├── src/
│   ├── main.rs            # Точка входу, фоновий поллер (tokio) та цикл вікна
│   ├── providers/         # Модулі отримання квот (Codex, Antigravity)
│   └── ui/                # Системний трей (tray-icon) та поповер (egui)
└── Cargo.toml             # Залежності та release-профіль (LTO + strip)
```

---

## Збірка з вихідного коду (WSL -> Windows `.exe`)

Передумови в WSL (Ubuntu):
- Rust (`rustup`) з target `x86_64-pc-windows-gnu`
- `mingw-w64` (`sudo apt install -y mingw-w64`)

```bash
cargo build --release --target x86_64-pc-windows-gnu
```

Готовий файл з'явиться за шляхом:
```text
target/x86_64-pc-windows-gnu/release/quotra.exe
```

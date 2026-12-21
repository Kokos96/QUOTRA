# QUOTRA v1.0.1 — MANUAL WINDOWS QA CHECKLIST

Because automated tests ran on the WSL Linux host and cross-compiled to `x86_64-pc-windows-gnu`, please verify the following on Windows 10 / 11 before publishing `v1.0.1`:

1. **File Properties & Metadata**: Right-click `dist/v1.0.1/quotra.exe` -> Properties -> Details -> confirm File/Product Version `1.0.1` and Product Name `QUOTRA`.
2. **SHA-256 Check**: Run `Get-FileHash .\dist\v1.0.1\quotra.exe -Algorithm SHA256` and match against `dist/v1.0.1/SHA256SUMS.txt`.
3. **Zero Console Flash**: Launch `quotra.exe`, wait through initial Antigravity fetch and one scheduled refresh — confirm zero terminal/conhost flashes.
4. **Taskbar & Flyout**:
   - Confirm 5-hour quota displays for Codex and Antigravity (never weekly substituted for 5h).
   - Confirm Hover Quick View, Left-click Flyout, Right-click Context Menu, `Ctrl+Shift+Q` global hotkey.
   - Verify keyboard shortcuts inside Flyout: `Esc`, `F5`/`R`, `Left`/`Right`.
5. **Settings & Update Checker**:
   - Open `Settings -> System -> Updates`: confirm it shows `Немає релізів` / `No releases` (not `Актуально` / `Latest`) while no GitHub Release is published.
   - Verify footer displays `QUOTRA v1.0.1 · MIT`.
6. **Corrupted File Recovery**: Back up `%LOCALAPPDATA%\QUOTRA\history.json`, intentionally write truncated JSON `{bad`, relaunch `quotra.exe` — confirm app starts cleanly, creates `history.json.corrupt.bak`, and recovers from `history.json.bak`.
7. **System Events**: Test sleep/resume auto-refresh and clean exit (`Settings -> System -> Вийти`) with zero lingering `quotra.exe` or `agy.exe` processes in Task Manager.

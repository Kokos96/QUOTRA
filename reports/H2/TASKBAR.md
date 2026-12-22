# H2 · Native taskbar recovery

Baseline 320e663, Windows 11, one primary display 2880×1800 at 168 DPI.
The installed process was the original 1.0.2 candidate, not H1. A separate
portable H1 reproduced the same failure. No screenshots were available
for this incident. PID-scoped native observations on 2026-12-22 follow.

At 22:59:23 after Show Desktop and restore the original HWND 263760 still
had WS_VISIBLE, WS_EX_TOOLWINDOW, WS_EX_NOACTIVATE, WS_EX_LAYERED and
WS_EX_TOPMOST. It was valid, not iconic, DWM cloaking zero, unowned and
unparented. Bounds [2110,1723,2390,1793] were inside Shell_TrayWnd.
The shell moved ahead of the pill in EnumWindows order (7 vs 8). The
center returned Shell_TrayWnd via WindowFromPoint. The problem persisted
at 23:00:37. A later occlusion at 23:04:57 was followed by agy /usage
from the same original PID 22060 at 23:05:03. Polling remained live.
The old widget was returned immediately above the tray without activation
after the experiment. Its binary and lifecycle were left untouched.

The cached geometry/theme shortcut missed real Z-order and visibility.
The existing one-second sync now reconciles the window even on cache hits.
It repairs stacking only when the shell is higher and uses the preceding
sibling as insertion point. No focus request, new timer or extra TOPMOST
promotion. Keep the existing renderer on the UI thread, release APP borrows
before dispatch and invalidate metrics after failed layered transfer.
Use the foreground monitor geometry rather than notification suppression.
Hide on unavailable/off-screen tray; recalculate after shell recreation,
display or DPI changes. This targets a horizontal primary taskbar.

## Reproduction and validation

Run python scripts/taskbar_visibility.py path/to/quotra.exe on a visible
desktop with configured providers. It performs real startup requests and
lowers only its temporary portable widget behind Explorer. H1 failed after
2.5 s, H2 recovered in 1.015 s. A separate hidden-window injection recovered
on H2. The test checks the center hit, not every composited pixel.

- Alt+Tab between two temporary native windows: 17+65+15+3 confirmed
  changes. Interrupted attempts excluded. No sampled widget focus during
  switching. Four transient missed hit tests across attempts including
  shell transitions; no persistent occlusion at the end of each batch.
  No direct enumeration of the Alt+Tab thumbnails.
- 50 minimize/restore cycles, Win+D and restore, borderless fullscreen
  hide/return, flyout, Escape and F5 passed. Both providers Connected
  with two windows each. No observed H2 agy --version or Terminal flash.
- Post-refresh 35 s idle sample: no measurable process CPU increment,
  working set 22.49 → 2.22 MiB, private 7.86 → 7.79 MiB, handles 210 → 205,
  GDI 7 → 7. A short sample under OS paging is not a leak or CPU bound.
- Rustfmt, Linux and Windows GNU Clippy -D warnings, Linux 47/47 and native
  Windows 57/57 including the style matrix. 35 PNGs generated, no new
  pixel comparison. Auto-hide, Explorer restart, changing monitor/DPI,
  virtual desktops and exclusive fullscreen remain unverified.
- Portable test SHA-256
  `e5ad3ca01fb998276a3fd8b900720485da3cae597d66a76ef0d5436598ef925d`.

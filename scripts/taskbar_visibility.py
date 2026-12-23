"""Opt-in native Windows regression. Runs real providers in a fresh portable folder.

Run python scripts/taskbar_visibility.py path/to/quotra.exe on an unlocked
desktop with a visible taskbar. Does not activate windows or touch Explorer.
"""
import ctypes as c
from ctypes import wintypes as w
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

ui = c.windll.user32
ui.SetProcessDpiAwarenessContext(c.c_void_p(-4))


def owner(hwnd):
    pid = w.DWORD()
    ui.GetWindowThreadProcessId(hwnd, c.byref(pid))
    return pid.value


def pill(pid):
    hwnd = 0
    while True:
        hwnd = ui.FindWindowExW(0, hwnd, "QuotraTaskbarPillClass", None)
        if not hwnd or owner(hwnd) == pid:
            return hwnd


def exposed(hwnd):
    rect = w.RECT()
    if not ui.GetWindowRect(hwnd, c.byref(rect)) or not ui.IsWindowVisible(hwnd):
        return False
    x = (rect.left + rect.right) // 2
    y = (rect.top + rect.bottom) // 2
    point = c.c_longlong((x & 0xffffffff) | ((y & 0xffffffff) << 32))
    return ui.WindowFromPoint(point) == hwnd


def exercise(proc):
    deadline = time.monotonic() + 12
    while time.monotonic() < deadline:
        hwnd = pill(proc.pid)
        if hwnd and exposed(hwnd):
            break
        time.sleep(0.05)
    else:
        raise RuntimeError("Test pill must be exposed at baseline")
    time.sleep(5)  # allow initial provider updates to settle
    tray = ui.FindWindowW("Shell_TrayWnd", None)
    if not tray or not ui.IsWindowVisible(tray) or not exposed(hwnd):
        raise RuntimeError("Baseline obscured or taskbar unavailable")
    # A successful synchronous move can already have been repaired by
    # the time WindowFromPoint runs. Include the call itself in the bound.
    timings = []
    for i in range(10):
        if owner(hwnd) != proc.pid or not exposed(hwnd):
            raise RuntimeError("Test pill no longer exposed")
        start = time.perf_counter()
        if i % 2:
            ui.ShowWindow(hwnd, 0)
        elif not ui.SetWindowPos(hwnd, tray, 0, 0, 0, 0, 0x13):
            raise c.WinError()
        while True:
            if proc.poll() is not None or owner(hwnd) != proc.pid:
                raise RuntimeError("Test process or HWND lost")
            if not ui.IsWindowVisible(tray):
                raise RuntimeError("Taskbar disappeared")
            if ui.GetForegroundWindow() == hwnd:
                raise AssertionError("Widget activated")
            elapsed = time.perf_counter() - start
            if elapsed > 0.5:
                raise AssertionError("PROCESS ALIVE + TASKBAR VISIBLE + WIDGET MISSING")
            if exposed(hwnd):
                timings.append(elapsed)
                break
            time.sleep(0.01)
        time.sleep(0.15)
    print(f"Recovered {len(timings)} times, max {max(timings)*1000:.1f} ms")


def main(source):
    with tempfile.TemporaryDirectory(prefix="quotra-h2-") as folder:
        path = Path(folder)
        exe = path / "quotra.exe"
        shutil.copyfile(source, exe)
        (path / "quotra.portable").touch()
        data = path / "quotra_data"
        data.mkdir()
        config = dict(x_offset=-195, notifications_enabled=False,
                      hotkey_enabled=False, onboarding_done=True)
        (data / "config.json").write_text(json.dumps(config), encoding="utf8")
        proc = subprocess.Popen([str(exe)], cwd=folder)
        try:
            exercise(proc)
        finally:
            hwnd = pill(proc.pid)
            if hwnd and proc.poll() is None:
                ui.PostMessageW(hwnd, 0x10, 0, 0)
            proc.wait(timeout=15)


if __name__ == "__main__":
    main(sys.argv[1])

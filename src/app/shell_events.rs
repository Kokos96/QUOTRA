//! Observe shell transitions on the UI thread. A lost notification or an
//! unavailable hook still has the existing one-second sync as a safety net.
use super::*;
use std::cell::Cell;
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::WindowsAndMessaging::{
    GetDesktopWindow, EVENT_OBJECT_REORDER, EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND,
    EVENT_SYSTEM_SWITCHEND, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS,
};

pub(super) const SYNC: u32 = WM_APP + 7;
thread_local! {
    static TARGET: Cell<Option<HWND>> = const { Cell::new(None) };
    static PENDING: Cell<bool> = const { Cell::new(false) };
}

pub(super) struct Hooks([HWINEVENTHOOK; 3]);

impl Hooks {
    pub(super) fn install(hwnd: HWND) -> Self {
        TARGET.set(Some(hwnd));
        // SAFETY: out-of-context delivery uses the installing message-loop
        // thread. No app pointers cross process boundaries.
        Self(
            [
                (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
                (EVENT_SYSTEM_SWITCHEND, EVENT_SYSTEM_MINIMIZEEND),
                (EVENT_OBJECT_REORDER, EVENT_OBJECT_REORDER),
            ]
            .map(|(lo, hi)| unsafe {
                SetWinEventHook(
                    lo,
                    hi,
                    None,
                    Some(notify),
                    0,
                    0,
                    WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                )
            }),
        )
    }
}

impl Drop for Hooks {
    fn drop(&mut self) {
        TARGET.set(None);
        PENDING.set(false);
        for hook in self.0 {
            if !hook.is_invalid() {
                // SAFETY: this guard owns all installed hooks on this thread.
                unsafe {
                    let _ = UnhookWinEvent(hook);
                }
            }
        }
    }
}

unsafe extern "system" fn notify(
    _: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    object: i32,
    child: i32,
    _: u32,
    _: u32,
) {
    if event == EVENT_OBJECT_REORDER && (object != 0 || child != 0 || hwnd != GetDesktopWindow()) {
        return;
    }
    request();
}

pub(super) fn request() {
    if let Some(target) = TARGET.get() {
        // SAFETY: queue only a scalar, never render inside the callback.
        if !PENDING.replace(true)
            && unsafe { PostMessageW(target, SYNC, WPARAM(0), LPARAM(0)) }.is_err()
        {
            PENDING.set(false);
        }
    }
}

pub(super) fn dispatch(hwnd: HWND) {
    if TARGET.get() == Some(hwnd) && PENDING.get() {
        // Keep synchronous WM_WINDOWPOSCHANGED from re-queuing our own repair.
        sync_pill();
        PENDING.set(false);
    }
}

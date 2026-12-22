use super::*;

pub(super) fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub(super) fn sync_hotkey(app: &mut SharedState) {
    let enabled = app.config.hotkey_enabled;
    if enabled == app.hotkey_registered {
        return;
    }
    // SAFETY: the UI thread owns the pill and uses one stable hotkey ID.
    let result = unsafe {
        if enabled {
            RegisterHotKey(
                app.pill_hwnd,
                HOTKEY_ID,
                HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_SHIFT.0),
                b'Q' as u32,
            )
        } else {
            UnregisterHotKey(app.pill_hwnd, HOTKEY_ID)
        }
    };
    if !commit_registration(&mut app.hotkey_registered, enabled, result.is_ok()) {
        app.backup_note = Some(if app.config.language == crate::i18n::Lang::Uk {
            "Ctrl+Shift+Q недоступно".into()
        } else {
            "Ctrl+Shift+Q unavailable".into()
        });
    }
}

pub(super) fn show_context_menu(hwnd: HWND) {
    let (mode_lbl, is_auto) = APP.with(|cell| {
        cell.try_borrow()
            .ok()
            .and_then(|b| {
                b.as_ref()
                    .map(|a| (a.config.display_mode.next().label_uk(), a.config.autostart))
            })
            .unwrap_or(("Компактний", false))
    });

    // SAFETY: menu strings survive insertion. TrackPopupMenu can dispatch messages,
    // so no state borrow spans it and the owner is checked on return.
    unsafe {
        let Ok(menu): Result<HMENU, _> = CreatePopupMenu() else {
            return;
        };

        let s_refresh = wide("Оновити зараз");
        let s_mode = wide(&format!("Режим: {}", mode_lbl));
        let s_auto = wide("Автозапуск з Windows");
        let s_quit = wide("Вихід");

        let _ = AppendMenuW(
            menu,
            MF_STRING,
            CMD_REFRESH as usize,
            PCWSTR(s_refresh.as_ptr()),
        );
        let _ = AppendMenuW(
            menu,
            MF_STRING,
            CMD_CYCLE_MODE as usize,
            PCWSTR(s_mode.as_ptr()),
        );
        let _ = AppendMenuW(
            menu,
            MF_STRING | if is_auto { MF_CHECKED } else { MF_UNCHECKED },
            CMD_AUTOSTART as usize,
            PCWSTR(s_auto.as_ptr()),
        );
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, MF_STRING, CMD_QUIT as usize, PCWSTR(s_quit.as_ptr()));

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);

        let cmd = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD | TPM_NONOTIFY,
            pt.x,
            pt.y,
            0,
            hwnd,
            None,
        );
        let _ = DestroyMenu(menu);

        if !is_live(hwnd) {
            return;
        }
        match cmd.0 as u32 {
            CMD_REFRESH => trigger_refresh(),
            CMD_CYCLE_MODE => handle_flyout_action(FlyoutAction::CycleDisplayMode),
            CMD_AUTOSTART => handle_flyout_action(FlyoutAction::ToggleAutostart),
            CMD_QUIT => {
                let _ = DestroyWindow(hwnd);
            }
            _ => {}
        }
    }
}

/// A borrowed destination, never an owning window handle. Serialize invalidation
/// with asynchronous posts only. Never send a synchronous message under this lock.
#[derive(Clone)]
pub(super) struct Endpoint(Arc<std::sync::Mutex<Option<isize>>>);
impl Endpoint {
    pub(super) fn new(hwnd: HWND) -> Self {
        Self(Arc::new(std::sync::Mutex::new(Some(hwnd.0 as isize))))
    }
    pub(super) fn close(&self) {
        self.0.lock().unwrap_or_else(|p| p.into_inner()).take();
    }
    pub(super) fn post(&self, msg: u32) {
        let guard = self.0.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(raw) = *guard {
            // SAFETY: WM_DESTROY invalidates the endpoint under this lock. No pointer payload.
            if unsafe { PostMessageW(HWND(raw as *mut _), msg, WPARAM(0), LPARAM(0)) }.is_err() {
                eprintln!("UI notification failed");
            }
        }
    }
}

fn commit_registration(registered: &mut bool, requested: bool, success: bool) -> bool {
    if success {
        *registered = requested;
    }
    success
}

// Created and destroyed on one UI thread. WM_NCDESTROY removes a handle
// even when Windows initiates destruction before its Rust owner drops.
thread_local! {static LIVE:RefCell<Vec<HWND>>=const {RefCell::new(Vec::new())};}
pub(super) fn is_live(hwnd: HWND) -> bool {
    LIVE.with_borrow(|windows| windows.contains(&hwnd))
}
pub(super) fn forget_window(hwnd: HWND) {
    LIVE.with_borrow_mut(|windows| windows.retain(|h| *h != hwnd));
}

pub(super) struct Window(pub(super) HWND);
impl Window {
    pub(super) fn create(
        class: &str,
        proc: windows::Win32::UI::WindowsAndMessaging::WNDPROC,
        width: i32,
        height: i32,
        no_activate: bool,
    ) -> windows::core::Result<Self> {
        let class = wide(class);
        let title = wide("QUOTRA");
        // SAFETY: cursor and module are borrowed. Win32 copies the class name.
        // The callback is static, and strings remain valid throughout creation.
        unsafe {
            let module = GetModuleHandleW(None)?;
            let wc = WNDCLASSW {
                lpfnWndProc: proc,
                hInstance: module.into(),
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                lpszClassName: PCWSTR(class.as_ptr()),
                ..Default::default()
            };
            if RegisterClassW(&wc) == 0 {
                return Err(windows::core::Error::from_win32());
            }
            let mut style = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
            if no_activate {
                style |= WS_EX_NOACTIVATE;
            }
            let hwnd = CreateWindowExW(
                style,
                wc.lpszClassName,
                PCWSTR(title.as_ptr()),
                WS_POPUP,
                0,
                0,
                width,
                height,
                None,
                None,
                module,
                None,
            )?;
            LIVE.with_borrow_mut(|windows| windows.push(hwnd));
            Ok(Self(hwnd))
        }
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        if is_live(self.0) {
            // SAFETY: ownership stays on the creating thread. No LIVE borrow spans destruction.
            unsafe {
                let _ = DestroyWindow(self.0);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_hotkey_change_keeps_previous_registration() {
        let mut registered = false;
        assert!(!commit_registration(&mut registered, true, false));
        assert!(!registered);
        assert!(commit_registration(&mut registered, true, true));
        assert!(!commit_registration(&mut registered, false, false));
        assert!(registered);
    }
    #[test]
    fn shutdown_invalidates_all_worker_handles() {
        let endpoint = Endpoint::new(HWND::default());
        let worker = endpoint.clone();
        endpoint.close();
        endpoint.close();
        assert!(worker.0.lock().unwrap().is_none());
    }
}

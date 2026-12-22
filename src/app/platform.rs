use super::*;

pub(super) fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub(super) fn sync_hotkey(app: &mut SharedState) {
    let enabled = app.config.hotkey_enabled;
    if enabled == app.hotkey_registered {
        return;
    }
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
    if result.is_ok() {
        app.hotkey_registered = enabled;
    } else {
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

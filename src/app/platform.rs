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

pub(super) fn notify_ui(hwnd_raw: isize) {
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);
        let _ = PostMessageW(hwnd, WM_APP_DATA_UPDATED, WPARAM(0), LPARAM(0));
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
            CMD_CYCLE_MODE => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.config.cycle_display_mode();
                            app.config.save();
                        }
                    }
                });
                redraw_pill();
                redraw_flyout();
            }
            CMD_AUTOSTART => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            let next = !app.config.autostart;
                            if set_autostart(next) {
                                app.config.autostart = next;
                                app.config.save();
                            }
                        }
                    }
                });
                redraw_flyout();
            }
            CMD_QUIT => {
                let _ = DestroyWindow(hwnd);
            }
            _ => {}
        }
    }
}

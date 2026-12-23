use super::*;

pub(super) fn cursor_xy(lparam: LPARAM) -> (f32, f32) {
    let x = (lparam.0 & 0xFFFF) as i16 as f32;
    let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
    (x, y)
}

// SAFETY: Win32 supplies the callback parameters. Only scalar events are deferred.
pub(super) unsafe extern "system" fn pill_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == windows::Win32::UI::WindowsAndMessaging::WM_NCDESTROY {
        forget_window(hwnd);
    }
    if defer_if_busy(hwnd, msg, wparam, lparam) {
        return LRESULT(0);
    }
    if matches!(
        msg,
        windows::Win32::UI::WindowsAndMessaging::WM_DISPLAYCHANGE
            | windows::Win32::UI::WindowsAndMessaging::WM_DPICHANGED
    ) {
        // Query fresh shell geometry after the synchronous transition. Never queue the borrowed DPI RECT.
        shell_events::request();
        return LRESULT(0);
    }
    if msg == windows::Win32::UI::WindowsAndMessaging::WM_WINDOWPOSCHANGED {
        // The shell may reorder or hide the widget without a focus transition.
        // Keep DefWindowProc handling for WM_SIZE/WM_MOVE below.
        shell_events::request();
    }
    let tb_created = APP.with(|c| {
        c.try_borrow()
            .ok()
            .and_then(|b| b.as_ref().map(|a| a.taskbar_created_msg))
            .unwrap_or(0)
    });
    if tb_created != 0 && msg == tb_created {
        redraw_pill();
        return LRESULT(0);
    }

    match msg {
        shell_events::SYNC => {
            shell_events::dispatch(hwnd);
            LRESULT(0)
        }
        WM_HOTKEY => {
            if wparam.0 as i32 == HOTKEY_ID {
                toggle_flyout();
            }
            LRESULT(0)
        }
        WM_POWERBROADCAST => {
            if wparam.0 == PBT_APMRESUMEAUTOMATIC || wparam.0 == PBT_APMRESUMESUSPEND {
                let _ = SetTimer(hwnd, TIMER_RESUME_ID, 3000, None);
            }
            LRESULT(1)
        }
        WM_MOUSEMOVE => {
            let needs_redraw = APP.with(|cell| {
                let Ok(mut b) = cell.try_borrow_mut() else {
                    return false;
                };
                if let Some(app) = b.as_mut() {
                    if !app.pill_hovered {
                        app.pill_hovered = true;
                        return true;
                    }
                }
                false
            });
            if needs_redraw {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
                let _ = SetTimer(hwnd, TIMER_HOVER_ID, 320, None);
                redraw_pill();
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            let _ = KillTimer(hwnd, TIMER_HOVER_ID);
            APP.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(app) = b.as_mut() {
                        app.pill_hovered = false;
                        app.pill_pressed = false;
                    }
                }
            });
            hide_quickview();
            redraw_pill();
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let _ = KillTimer(hwnd, TIMER_HOVER_ID);
            hide_quickview();
            APP.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(app) = b.as_mut() {
                        app.pill_pressed = true;
                    }
                }
            });
            redraw_pill();
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            APP.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(app) = b.as_mut() {
                        app.pill_pressed = false;
                    }
                }
            });
            toggle_flyout();
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            hide_quickview();
            hide_flyout(true);
            show_context_menu(hwnd);
            LRESULT(0)
        }
        WM_APP_CSV | WM_APP_BACKUP => {
            APP.with_borrow_mut(|state| {
                if let Some(app) = state {
                    let uk = app.config.language == crate::i18n::Lang::Uk;
                    app.backup_note = Some(
                        match (msg, uk) {
                            (WM_APP_CSV, true) => "CSV збережено у Downloads",
                            (WM_APP_CSV, false) => "CSV saved to Downloads",
                            (_, true) => "Бекап збережено у Downloads",
                            (_, false) => "Backup saved to Downloads",
                        }
                        .into(),
                    );
                }
            });
            redraw_flyout();
            LRESULT(0)
        }
        WM_APP_UPDATE_CHECKED | WM_APP_HISTORY => {
            redraw_flyout();
            LRESULT(0)
        }
        WM_APP_REFRESHING => {
            if APP.with_borrow(|a| a.as_ref().is_some_and(|app| app.flyout_open)) {
                redraw_flyout();
                ensure_anim_timer();
            }
            LRESULT(0)
        }
        WM_APP_DATA_UPDATED => {
            let (toasts, need_anim) = APP.with(|c| {
                let Ok(mut b) = c.try_borrow_mut() else {
                    return (Vec::new(), false);
                };
                let Some(app) = b.as_mut() else {
                    return (Vec::new(), false);
                };
                let raw = app.quotas.read().map(|g| g.clone()).unwrap_or_default();
                let is_ref = app.refresh.active();
                let mut toasts = Vec::new();
                if !raw.is_empty() {
                    let toasts_on = app.config.notifications_enabled && !app.config.quiet_mode;
                    toasts = app
                        .notif_engine
                        .evaluate(&raw, toasts_on, app.config.language);
                    if app.flyout_open {
                        app.animation.tween_started_at = Some(std::time::Instant::now());
                    } else {
                        app.animation.tween_from = app.config.filter_and_order_quotas(&raw);
                    }
                }
                let need = app.flyout_open && (is_ref || app.animation.tween_started_at.is_some());
                (toasts, need)
            });
            for toast in &toasts {
                show_windows_toast(hwnd, toast);
            }
            redraw_pill();
            redraw_flyout();
            if APP.with_borrow(|a| a.as_ref().is_some_and(|app| app.quickview_open)) {
                show_quickview();
            }
            if need_anim {
                ensure_anim_timer();
            }
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_HOVER_ID {
                let _ = KillTimer(hwnd, TIMER_HOVER_ID);
                show_quickview();
            } else if wparam.0 == TIMER_RESUME_ID {
                let _ = KillTimer(hwnd, TIMER_RESUME_ID);
                trigger_refresh();
            } else if wparam.0 == TIMER_ANIM_ID {
                let keep_going = APP.with(|c| {
                    let Ok(mut b) = c.try_borrow_mut() else {
                        return false;
                    };
                    let Some(app) = b.as_mut() else { return false };
                    if !app.flyout_open {
                        app.animation.flyout_opened_at = None;
                        app.animation.view_changed_at = None;
                        app.animation.tween_started_at = None;
                        return false;
                    }
                    let is_ref = app.refresh.active();
                    if is_ref {
                        app.animation.refresh_angle =
                            (app.animation.refresh_angle + 0.22) % std::f32::consts::TAU;
                    } else {
                        app.animation.refresh_angle = 0.0;
                    }
                    app.animation.flyout_opened_at.is_some()
                        || app.animation.view_changed_at.is_some()
                        || app.animation.tween_started_at.is_some()
                        || is_ref
                });
                redraw_flyout();
                if !keep_going {
                    stop_anim_timer();
                }
            } else {
                sync_pill();
                let open = APP.with(|c| {
                    c.try_borrow()
                        .ok()
                        .and_then(|b| b.as_ref().map(|a| a.flyout_open))
                        .unwrap_or(false)
                });
                if open {
                    redraw_flyout();
                }
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            APP.with(|c| {
                if let Ok(b) = c.try_borrow() {
                    if let Some(app) = b.as_ref() {
                        app.endpoint.close();
                        app.refresh.stop();
                    }
                }
            });
            crate::notifications::remove_windows_toast(hwnd);
            for timer in TIMERS {
                let _ = KillTimer(hwnd, timer);
            }
            let _ = UnregisterHotKey(hwnd, HOTKEY_ID);
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

// SAFETY: Win32 supplies the callback parameters. Only scalar events are deferred.
pub(super) unsafe extern "system" fn quickview_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == windows::Win32::UI::WindowsAndMessaging::WM_NCDESTROY {
        forget_window(hwnd);
    }
    if defer_if_busy(hwnd, msg, wparam, lparam) {
        return LRESULT(0);
    }
    if msg == windows::Win32::UI::WindowsAndMessaging::WM_CLOSE {
        hide_quickview();
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

// SAFETY: Win32 supplies the callback parameters. Only scalar events are deferred.
pub(super) unsafe extern "system" fn flyout_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == windows::Win32::UI::WindowsAndMessaging::WM_NCDESTROY {
        forget_window(hwnd);
    }
    if defer_if_busy(hwnd, msg, wparam, lparam) {
        return LRESULT(0);
    }
    match msg {
        windows::Win32::UI::WindowsAndMessaging::WM_CLOSE => {
            hide_flyout(true);
            LRESULT(0)
        }
        WM_ACTIVATE => {
            let state = (wparam.0 & 0xFFFF) as u32;
            if state == WA_INACTIVE {
                hide_flyout(false);
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let vk = wparam.0 as u16;
            if vk == VK_ESCAPE.0 {
                let back = APP.with(|c| {
                    c.try_borrow().ok().and_then(|b| {
                        b.as_ref().map(|a| match a.view {
                            FlyoutView::StylePicker(_) => Some(FlyoutAction::ToggleSettings),
                            FlyoutView::Settings(_) | FlyoutView::ProviderDetail(_, _) => {
                                Some(FlyoutAction::BackToOverview)
                            }
                            _ => None,
                        })
                    })
                });
                if let Some(Some(act)) = back {
                    handle_flyout_action(act);
                } else {
                    hide_flyout(true);
                }
            } else if vk == VK_F5.0 || vk == b'R' as u16 {
                trigger_refresh();
            } else if vk == VK_LEFT.0 || vk == VK_RIGHT.0 {
                let nav = APP.with(|c| {
                    c.try_borrow().ok().and_then(|b| {
                        b.as_ref().and_then(|a| match a.view {
                            FlyoutView::StylePicker(p) => {
                                let next = if vk == VK_RIGHT.0 {
                                    (p + 1) % 3
                                } else {
                                    (p + 2) % 3
                                };
                                Some(FlyoutAction::StylePickerPage(next))
                            }
                            FlyoutView::Settings(tab) => {
                                let order = [
                                    SettingsTab::Appearance,
                                    SettingsTab::Taskbar,
                                    SettingsTab::Data,
                                    SettingsTab::System,
                                ];
                                let idx = order.iter().position(|t| *t == tab).unwrap_or(0);
                                let next = if vk == VK_RIGHT.0 {
                                    (idx + 1) % 4
                                } else {
                                    (idx + 3) % 4
                                };
                                Some(FlyoutAction::SettingsTab(order[next]))
                            }
                            _ => None,
                        })
                    })
                });
                if let Some(act) = nav {
                    handle_flyout_action(act);
                }
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let (px, py) = cursor_xy(lparam);
            let changed = APP.with(|cell| {
                let Ok(mut b) = cell.try_borrow_mut() else {
                    return false;
                };
                let Some(app) = b.as_mut() else { return false };
                let hit = app.flyout_layout.hit_test(px, py);
                if hit != app.flyout_hover {
                    app.flyout_hover = hit;
                    true
                } else {
                    false
                }
            });
            if changed {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
                redraw_flyout();
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            let changed = APP.with(|cell| {
                let Ok(mut b) = cell.try_borrow_mut() else {
                    return false;
                };
                if let Some(app) = b.as_mut() {
                    if app.flyout_hover.is_some() {
                        app.flyout_hover = None;
                        return true;
                    }
                }
                false
            });
            if changed {
                redraw_flyout();
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let (px, py) = cursor_xy(lparam);
            let changed = APP.with(|cell| {
                let Ok(mut b) = cell.try_borrow_mut() else {
                    return false;
                };
                let Some(app) = b.as_mut() else { return false };
                let hit = app.flyout_layout.hit_test(px, py);
                app.flyout_pressed = hit;
                app.flyout_pressed.is_some()
            });
            if changed {
                redraw_flyout();
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let (px, py) = cursor_xy(lparam);
            let action = APP.with(|cell| {
                let Ok(mut b) = cell.try_borrow_mut() else {
                    return None;
                };
                let app = b.as_mut()?;
                let pressed = app.flyout_pressed.take();
                let hit = app.flyout_layout.hit_test(px, py);
                if pressed.is_some() && pressed == hit {
                    hit
                } else {
                    None
                }
            });
            if let Some(act) = action {
                handle_flyout_action(act);
            } else {
                redraw_flyout();
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

const TIMERS: [usize; 4] = [
    TIMER_SYNC_ID,
    TIMER_ANIM_ID,
    TIMER_HOVER_ID,
    TIMER_RESUME_ID,
];

fn needs_deferral(msg: u32) -> bool {
    matches!(
        msg,
        WM_HOTKEY
            | shell_events::SYNC
            | WM_APP_REFRESHING
            | WM_APP_DATA_UPDATED
            | WM_APP_UPDATE_CHECKED
            | WM_APP_CSV
            | WM_APP_BACKUP
            | WM_APP_HISTORY
            | WM_KEYDOWN
            | WM_LBUTTONDOWN
            | WM_LBUTTONUP
            | WM_RBUTTONUP
            | WM_MOUSELEAVE
            | WM_ACTIVATE
            | windows::Win32::UI::WindowsAndMessaging::WM_CLOSE
    ) && APP.with(|c| c.try_borrow_mut().is_err())
}
fn defer_if_busy(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> bool {
    if !needs_deferral(msg) {
        return false;
    }
    // SAFETY: messages above carry no borrowed memory. WM_ACTIVATE's peer HWND is ignored.
    if unsafe { PostMessageW(hwnd, msg, w, l) }.is_err() {
        eprintln!("Deferred window event could not be queued");
    }
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested_actions_are_deferred_but_destroy_is_synchronous() {
        APP.with_borrow_mut(|_| {
            assert!(needs_deferral(WM_HOTKEY));
            assert!(needs_deferral(shell_events::SYNC));
            assert!(needs_deferral(WM_APP_DATA_UPDATED));
            assert!(needs_deferral(WM_LBUTTONUP));
            assert!(!needs_deferral(WM_DESTROY));
        });
        assert!(!needs_deferral(WM_HOTKEY));
    }
    #[test]
    fn teardown_includes_each_timer_once() {
        let mut ids = TIMERS;
        ids.sort_unstable();
        assert_eq!(ids, [1, 2, 3, 4]);
    }
}

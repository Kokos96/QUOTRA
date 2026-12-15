#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod providers;
mod ui;

#[cfg(windows)]
fn main() {
    win_app::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("QUOTRA is a Windows 11/10 native taskbar widget.");
}

#[cfg(windows)]
mod win_app {
    use crate::config::{set_autostart, AppConfig, DisplayMode};
    use crate::providers::{
        antigravity::AntigravityProvider, codex::CodexProvider, QuotaInfo, QuotaProvider,
    };
    use crate::ui::flyout::win::{render_flyout, FlyoutAction, FlyoutLayout};
    use crate::ui::render::Renderer;
    use crate::ui::taskbar::win::{render_taskbar_pill, TaskbarAnchor};
    use std::cell::RefCell;
    use std::sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc, RwLock,
    };
    use tokio::sync::Notify;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{
        GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, WPARAM,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::Win32::UI::HiDpi::{
        SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_ESCAPE,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
        DispatchMessageW, GetCursorPos, GetMessageW, LoadCursorW, PostMessageW, PostQuitMessage,
        RegisterClassW, SetForegroundWindow, SetTimer, ShowWindow, TrackPopupMenu,
        TranslateMessage, HMENU, IDC_ARROW, MF_CHECKED, MF_SEPARATOR, MF_STRING, MF_UNCHECKED,
        MSG, SW_HIDE, SW_SHOW, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_NONOTIFY, TPM_RETURNCMD,
        WA_INACTIVE, WM_ACTIVATE, WM_APP, WM_DESTROY, WM_KEYDOWN, WM_LBUTTONDOWN,
        WM_MOUSEMOVE, WM_RBUTTONUP, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
        WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    };

    const WM_MOUSELEAVE: u32 = 0x02A3;
    const WM_APP_DATA_UPDATED: u32 = WM_APP + 1;
    const TIMER_SYNC_ID: usize = 1;

    const CMD_REFRESH: u32 = 1001;
    const CMD_TOGGLE_MODE: u32 = 1002;
    const CMD_AUTOSTART: u32 = 1003;
    const CMD_QUIT: u32 = 1004;

    struct SharedState {
        quotas: Arc<RwLock<Vec<QuotaInfo>>>,
        refresh_notify: Arc<Notify>,
        refresh_interval: Arc<AtomicU64>,
        refreshing: Arc<AtomicBool>,
        config: AppConfig,
        renderer: Renderer,
        pill_hwnd: HWND,
        flyout_hwnd: HWND,
        pill_hovered: bool,
        flyout_open: bool,
        show_settings: bool,
        flyout_hover: Option<FlyoutAction>,
        flyout_layout: FlyoutLayout,
        last_anchor: Option<TaskbarAnchor>,
    }

    thread_local! {
        static APP: RefCell<Option<SharedState>> = const { RefCell::new(None) };
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn run() {
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

            // Single-instance guard
            let mutex_name = wide("Local\\QUOTRA_SingleInstance_Mutex");
            let _mutex = CreateMutexW(None, true, PCWSTR(mutex_name.as_ptr()));
            if GetLastError() == ERROR_ALREADY_EXISTS {
                return;
            }

            let hinstance = GetModuleHandleW(None).unwrap_or_default();
            let cursor = LoadCursorW(None, IDC_ARROW).unwrap_or_default();

            let pill_cls = wide("QuotraTaskbarPillClass");
            let flyout_cls = wide("QuotraFlyoutClass");

            let wc_pill = WNDCLASSW {
                lpfnWndProc: Some(pill_wnd_proc),
                hInstance: hinstance.into(),
                hCursor: cursor,
                lpszClassName: PCWSTR(pill_cls.as_ptr()),
                ..Default::default()
            };
            RegisterClassW(&wc_pill);

            let wc_flyout = WNDCLASSW {
                lpfnWndProc: Some(flyout_wnd_proc),
                hInstance: hinstance.into(),
                hCursor: cursor,
                lpszClassName: PCWSTR(flyout_cls.as_ptr()),
                ..Default::default()
            };
            RegisterClassW(&wc_flyout);

            let title = wide("QUOTRA");
            let pill_hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
                PCWSTR(pill_cls.as_ptr()),
                PCWSTR(title.as_ptr()),
                WS_POPUP,
                0,
                0,
                100,
                36,
                None,
                None,
                hinstance,
                None,
            )
            .expect("Failed to create taskbar pill window");

            let flyout_hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
                PCWSTR(flyout_cls.as_ptr()),
                PCWSTR(title.as_ptr()),
                WS_POPUP,
                0,
                0,
                320,
                220,
                None,
                None,
                hinstance,
                None,
            )
            .expect("Failed to create flyout window");

            let config = AppConfig::load();
            let cached = AppConfig::load_cache();
            let quotas = Arc::new(RwLock::new(cached));
            let refresh_notify = Arc::new(Notify::new());
            let refresh_interval = Arc::new(AtomicU64::new(config.refresh_interval_secs));
            let refreshing = Arc::new(AtomicBool::new(false));

            let state = SharedState {
                quotas: quotas.clone(),
                refresh_notify: refresh_notify.clone(),
                refresh_interval: refresh_interval.clone(),
                refreshing: refreshing.clone(),
                config,
                renderer: Renderer::new(),
                pill_hwnd,
                flyout_hwnd,
                pill_hovered: false,
                flyout_open: false,
                show_settings: false,
                flyout_hover: None,
                flyout_layout: FlyoutLayout::default(),
                last_anchor: None,
            };

            APP.with(|cell| {
                *cell.borrow_mut() = Some(state);
            });

            redraw_pill();
            let _ = SetTimer(pill_hwnd, TIMER_SYNC_ID, 1000, None);

            spawn_poller(
                pill_hwnd.0 as isize,
                quotas,
                refresh_notify,
                refresh_interval,
                refreshing,
            );

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }

    fn spawn_poller(
        pill_hwnd_raw: isize,
        quotas: Arc<RwLock<Vec<QuotaInfo>>>,
        refresh_notify: Arc<Notify>,
        refresh_interval: Arc<AtomicU64>,
        refreshing: Arc<AtomicBool>,
    ) {
        std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("tokio runtime");

            rt.block_on(async move {
                let providers: Vec<Box<dyn QuotaProvider>> = vec![
                    Box::new(CodexProvider::new()),
                    Box::new(AntigravityProvider::new()),
                ];

                loop {
                    refreshing.store(true, Ordering::Relaxed);
                    notify_ui(pill_hwnd_raw);

                    let mut results = Vec::with_capacity(providers.len());
                    for p in &providers {
                        match p.fetch_quota().await {
                            Ok(info) => results.push(info),
                            Err(e) => results.push(QuotaInfo {
                                id: p.id().to_string(),
                                short_name: p.short_name().to_string(),
                                provider_name: p.name().to_string(),
                                plan: None,
                                windows: Vec::new(),
                                last_updated: chrono::Utc::now(),
                                status_note: Some(format!("{}", e)),
                                is_error: true,
                            }),
                        }
                    }

                    AppConfig::save_cache(&results);
                    if let Ok(mut guard) = quotas.write() {
                        *guard = results;
                    }
                    refreshing.store(false, Ordering::Relaxed);
                    notify_ui(pill_hwnd_raw);

                    let secs = refresh_interval.load(Ordering::Relaxed).max(30);
                    tokio::select! {
                        _ = tokio::time::sleep(std::time::Duration::from_secs(secs)) => {}
                        _ = refresh_notify.notified() => {}
                    }
                }
            });
        });
    }

    fn notify_ui(hwnd_raw: isize) {
        unsafe {
            let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);
            let _ = PostMessageW(hwnd, WM_APP_DATA_UPDATED, WPARAM(0), LPARAM(0));
        }
    }

    fn redraw_pill() {
        APP.with(|cell| {
            let mut borrow = cell.borrow_mut();
            let Some(app) = borrow.as_mut() else { return };
            let snapshot = app.quotas.read().map(|g| g.clone()).unwrap_or_default();
            if let Some(anchor) = render_taskbar_pill(
                app.pill_hwnd,
                &app.renderer,
                &snapshot,
                &app.config,
                app.pill_hovered,
                app.flyout_open,
            ) {
                app.last_anchor = Some(anchor);
            }
        });
    }

    fn redraw_flyout() {
        APP.with(|cell| {
            let mut borrow = cell.borrow_mut();
            let Some(app) = borrow.as_mut() else { return };
            if !app.flyout_open {
                return;
            }
            let Some(anchor) = app.last_anchor else { return };
            let snapshot = app.quotas.read().map(|g| g.clone()).unwrap_or_default();
            let is_ref = app.refreshing.load(Ordering::Relaxed);
            app.flyout_layout = render_flyout(
                app.flyout_hwnd,
                &app.renderer,
                &snapshot,
                &app.config,
                &anchor,
                app.show_settings,
                is_ref,
                app.flyout_hover,
            );
        });
    }

    fn toggle_flyout() {
        let should_show = APP.with(|cell| {
            let mut borrow = cell.borrow_mut();
            let Some(app) = borrow.as_mut() else {
                return false;
            };
            app.flyout_open = !app.flyout_open;
            if !app.flyout_open {
                app.show_settings = false;
                app.flyout_hover = None;
            }
            app.flyout_open
        });

        redraw_pill();
        if should_show {
            redraw_flyout();
            APP.with(|cell| {
                if let Some(app) = cell.borrow().as_ref() {
                    unsafe {
                        let _ = ShowWindow(app.flyout_hwnd, SW_SHOW);
                        let _ = SetForegroundWindow(app.flyout_hwnd);
                    }
                }
            });
        } else {
            hide_flyout();
        }
    }

    fn hide_flyout() {
        APP.with(|cell| {
            let mut borrow = cell.borrow_mut();
            if let Some(app) = borrow.as_mut() {
                app.flyout_open = false;
                app.show_settings = false;
                app.flyout_hover = None;
                unsafe {
                    let _ = ShowWindow(app.flyout_hwnd, SW_HIDE);
                }
            }
        });
        redraw_pill();
    }

    fn show_context_menu(hwnd: HWND) {
        let (is_multi, is_auto) = APP.with(|cell| {
            cell.borrow()
                .as_ref()
                .map(|a| (a.config.display_mode == DisplayMode::Multi, a.config.autostart))
                .unwrap_or((false, false))
        });

        unsafe {
            let Ok(menu): Result<HMENU, _> = CreatePopupMenu() else {
                return;
            };

            let s_refresh = wide("Оновити зараз");
            let s_mode = wide(if is_multi {
                "Вигляд: Компактний"
            } else {
                "Вигляд: Детальний"
            });
            let s_auto = wide("Автозапуск з Windows");
            let s_quit = wide("Вихід");

            let _ = AppendMenuW(menu, MF_STRING, CMD_REFRESH as usize, PCWSTR(s_refresh.as_ptr()));
            let _ = AppendMenuW(menu, MF_STRING, CMD_TOGGLE_MODE as usize, PCWSTR(s_mode.as_ptr()));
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
                CMD_TOGGLE_MODE => {
                    APP.with(|cell| {
                        if let Some(app) = cell.borrow_mut().as_mut() {
                            app.config.toggle_display_mode();
                            app.config.save();
                        }
                    });
                    redraw_pill();
                    redraw_flyout();
                }
                CMD_AUTOSTART => {
                    APP.with(|cell| {
                        if let Some(app) = cell.borrow_mut().as_mut() {
                            let next = !app.config.autostart;
                            if set_autostart(next) {
                                app.config.autostart = next;
                                app.config.save();
                            }
                        }
                    });
                    redraw_flyout();
                }
                CMD_QUIT => PostQuitMessage(0),
                _ => {}
            }
        }
    }

    fn trigger_refresh() {
        APP.with(|cell| {
            if let Some(app) = cell.borrow().as_ref() {
                app.refresh_notify.notify_one();
            }
        });
    }

    fn handle_flyout_action(action: FlyoutAction) {
        match action {
            FlyoutAction::Refresh => trigger_refresh(),
            FlyoutAction::ToggleSettings => {
                APP.with(|cell| {
                    if let Some(app) = cell.borrow_mut().as_mut() {
                        app.show_settings = !app.show_settings;
                        app.flyout_hover = None;
                    }
                });
                redraw_flyout();
            }
            FlyoutAction::ToggleAutostart => {
                APP.with(|cell| {
                    if let Some(app) = cell.borrow_mut().as_mut() {
                        let next = !app.config.autostart;
                        if set_autostart(next) {
                            app.config.autostart = next;
                            app.config.save();
                        }
                    }
                });
                redraw_flyout();
            }
            FlyoutAction::ToggleDisplayMode => {
                APP.with(|cell| {
                    if let Some(app) = cell.borrow_mut().as_mut() {
                        app.config.toggle_display_mode();
                        app.config.save();
                    }
                });
                redraw_pill();
                redraw_flyout();
            }
            FlyoutAction::CycleInterval => {
                APP.with(|cell| {
                    if let Some(app) = cell.borrow_mut().as_mut() {
                        app.config.cycle_refresh_interval();
                        app.refresh_interval
                            .store(app.config.refresh_interval_secs, Ordering::Relaxed);
                        app.config.save();
                    }
                });
                redraw_flyout();
            }
            FlyoutAction::OffsetMinus => {
                APP.with(|cell| {
                    if let Some(app) = cell.borrow_mut().as_mut() {
                        app.config.x_offset = (app.config.x_offset - 4).max(-200);
                        app.config.save();
                    }
                });
                redraw_pill();
                redraw_flyout();
            }
            FlyoutAction::OffsetPlus => {
                APP.with(|cell| {
                    if let Some(app) = cell.borrow_mut().as_mut() {
                        app.config.x_offset = (app.config.x_offset + 4).min(200);
                        app.config.save();
                    }
                });
                redraw_pill();
                redraw_flyout();
            }
            FlyoutAction::Quit => unsafe { PostQuitMessage(0) },
        }
    }

    fn cursor_xy(lparam: LPARAM) -> (f32, f32) {
        let x = (lparam.0 & 0xFFFF) as i16 as f32;
        let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
        (x, y)
    }

    unsafe extern "system" fn pill_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_MOUSEMOVE => {
                let needs_redraw = APP.with(|cell| {
                    let mut b = cell.borrow_mut();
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
                    redraw_pill();
                }
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                APP.with(|cell| {
                    if let Some(app) = cell.borrow_mut().as_mut() {
                        app.pill_hovered = false;
                    }
                });
                redraw_pill();
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                toggle_flyout();
                LRESULT(0)
            }
            WM_RBUTTONUP => {
                hide_flyout();
                show_context_menu(hwnd);
                LRESULT(0)
            }
            WM_APP_DATA_UPDATED => {
                redraw_pill();
                redraw_flyout();
                LRESULT(0)
            }
            WM_TIMER => {
                redraw_pill();
                let open = APP.with(|c| c.borrow().as_ref().map(|a| a.flyout_open).unwrap_or(false));
                if open {
                    redraw_flyout();
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    unsafe extern "system" fn flyout_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_ACTIVATE => {
                let state = (wparam.0 & 0xFFFF) as u32;
                if state == WA_INACTIVE {
                    hide_flyout();
                }
                LRESULT(0)
            }
            WM_KEYDOWN => {
                if wparam.0 as u16 == VK_ESCAPE.0 {
                    hide_flyout();
                }
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let (px, py) = cursor_xy(lparam);
                let changed = APP.with(|cell| {
                    let mut b = cell.borrow_mut();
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
                    let mut b = cell.borrow_mut();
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
                let action = APP.with(|cell| {
                    cell.borrow()
                        .as_ref()
                        .and_then(|app| app.flyout_layout.hit_test(px, py))
                });
                if let Some(act) = action {
                    handle_flyout_action(act);
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

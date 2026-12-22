#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(dead_code)]

mod config;
mod history;
mod i18n;
mod notifications;
mod privacy;
mod providers;
mod storage;
mod ui;
mod updater;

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
    use crate::config::{set_autostart, AppConfig};
    use crate::history::UsageHistory;
    use crate::notifications::{show_windows_toast, NotificationEngine};
    use crate::providers::{
        antigravity::AntigravityProvider, codex::CodexProvider, AvailabilityStatus, QuotaInfo,
        QuotaProvider,
    };
    use crate::ui::flyout::win::{apply_flyout, prepare_flyout};
    use crate::ui::flyout::{FlyoutAction, FlyoutLayout, FlyoutView, SettingsTab};
    use crate::ui::quickview::win::{apply_quickview, prepare_quickview};
    use crate::ui::render::Renderer;
    use crate::ui::taskbar::win::{apply_taskbar_pill, prepare_taskbar_pill};
    use crate::ui::taskbar::{PillInteraction, TaskbarAnchor};
    use crate::updater::{check_latest_release, open_releases_page, open_url, UpdateState};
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
        RegisterHotKey, TrackMouseEvent, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_CONTROL,
        MOD_SHIFT, TME_LEAVE, TRACKMOUSEEVENT, VK_ESCAPE, VK_F5, VK_LEFT, VK_RIGHT,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
        DispatchMessageW, GetCursorPos, GetMessageW, KillTimer, LoadCursorW, PostMessageW,
        PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SetForegroundWindow, SetTimer,
        ShowWindow, TrackPopupMenu, TranslateMessage, HMENU, IDC_ARROW, MF_CHECKED, MF_SEPARATOR,
        MF_STRING, MF_UNCHECKED, MSG, SW_HIDE, SW_SHOW, SW_SHOWNOACTIVATE, TPM_BOTTOMALIGN,
        TPM_LEFTALIGN, TPM_NONOTIFY, TPM_RETURNCMD, WA_INACTIVE, WM_ACTIVATE, WM_APP, WM_DESTROY,
        WM_HOTKEY, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_POWERBROADCAST,
        WM_RBUTTONUP, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
        WS_EX_TOPMOST, WS_POPUP,
    };

    const WM_MOUSELEAVE: u32 = 0x02A3;
    const WM_APP_DATA_UPDATED: u32 = WM_APP + 1;
    const WM_APP_UPDATE_CHECKED: u32 = WM_APP + 2;
    const TIMER_SYNC_ID: usize = 1;
    const TIMER_ANIM_ID: usize = 2;
    const TIMER_HOVER_ID: usize = 3;
    const TIMER_RESUME_ID: usize = 4;
    const HOTKEY_ID: i32 = 777;
    const PBT_APMRESUMESUSPEND: usize = 0x0007;
    const PBT_APMRESUMEAUTOMATIC: usize = 0x0012;

    const CMD_REFRESH: u32 = 1001;
    const CMD_CYCLE_MODE: u32 = 1002;
    const CMD_AUTOSTART: u32 = 1003;
    const CMD_QUIT: u32 = 1004;

    struct SharedState {
        quotas: Arc<RwLock<Vec<QuotaInfo>>>,
        history: Arc<RwLock<UsageHistory>>,
        update_state: Arc<RwLock<UpdateState>>,
        refresh_notify: Arc<Notify>,
        refresh_interval: Arc<AtomicU64>,
        history_enabled: Arc<AtomicBool>,
        refreshing: Arc<AtomicBool>,
        config: AppConfig,
        hotkey_registered: bool,
        renderer: Renderer,
        notif_engine: NotificationEngine,
        pill_hwnd: HWND,
        flyout_hwnd: HWND,
        quickview_hwnd: HWND,
        taskbar_created_msg: u32,
        pill_hovered: bool,
        pill_pressed: bool,
        quickview_open: bool,
        flyout_open: bool,
        view: FlyoutView,
        flyout_hover: Option<FlyoutAction>,
        flyout_pressed: Option<FlyoutAction>,
        flyout_layout: FlyoutLayout,
        last_anchor: Option<TaskbarAnchor>,
        flyout_opened_at: Option<std::time::Instant>,
        view_changed_at: Option<std::time::Instant>,
        view_slide_dir: i32,
        tween_from: Vec<QuotaInfo>,
        tween_started_at: Option<std::time::Instant>,
        backup_note: Option<String>,
        refresh_angle: f32,
        anim_running: bool,
    }

    thread_local! {
        static APP: RefCell<Option<SharedState>> = const { RefCell::new(None) };
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn sync_hotkey(app: &mut SharedState) {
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

    pub fn run() {
        std::panic::set_hook(Box::new(|info| {
            if let Some(dir) = AppConfig::data_dir() {
                // Panic payloads may contain arbitrary user or provider data.
                let safe = info
                    .location()
                    .map(|l| format!("line {}:{}", l.line(), l.column()))
                    .unwrap_or_default();
                let msg = format!("[{}] PANIC: {}\n", chrono::Local::now(), safe);
                let _ = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(dir.join("crash.log"))
                    .and_then(|mut f| std::io::Write::write_all(&mut f, msg.as_bytes()));
            }
        }));

        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

            let mutex_str = if AppConfig::is_portable() {
                let mut h: u64 = 0xcbf29ce484222325;
                if let Some(dir) = AppConfig::data_dir() {
                    for b in dir.to_string_lossy().to_lowercase().as_bytes() {
                        h ^= *b as u64;
                        h = h.wrapping_mul(0x100000001b3);
                    }
                }
                format!("Local\\QUOTRA_Portable_{:016x}", h)
            } else {
                "Local\\QUOTRA_SingleInstance_Mutex".to_string()
            };
            let mutex_name = wide(&mutex_str);
            let Ok(handle) = CreateMutexW(None, false, PCWSTR(mutex_name.as_ptr())) else {
                return;
            };
            let _mutex = windows::core::Owned::new(handle);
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
                376,
                260,
                None,
                None,
                hinstance,
                None,
            )
            .expect("Failed to create flyout window");

            let qv_cls = wide("QuotraQuickViewClass");
            let wc_qv = WNDCLASSW {
                lpfnWndProc: Some(quickview_wnd_proc),
                hInstance: hinstance.into(),
                hCursor: cursor,
                lpszClassName: PCWSTR(qv_cls.as_ptr()),
                ..Default::default()
            };
            RegisterClassW(&wc_qv);
            let quickview_hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
                PCWSTR(qv_cls.as_ptr()),
                PCWSTR(title.as_ptr()),
                WS_POPUP,
                0,
                0,
                260,
                110,
                None,
                None,
                hinstance,
                None,
            )
            .expect("Failed to create quickview window");

            let tb_created_str = wide("TaskbarCreated");
            let taskbar_created_msg = RegisterWindowMessageW(PCWSTR(tb_created_str.as_ptr()));

            let config = AppConfig::load();
            let mut cached = AppConfig::load_cache();
            if cached.iter().any(|q| q.id == "codex") {
                let scope = CodexProvider::current_scope();
                cached.retain(|q| q.matches_scope(scope.as_deref()));
            }
            let quotas = Arc::new(RwLock::new(cached.clone()));
            let history = Arc::new(RwLock::new(UsageHistory::load()));
            let update_state = Arc::new(RwLock::new(UpdateState::Idle));
            let refresh_notify = Arc::new(Notify::new());
            let refresh_interval = Arc::new(AtomicU64::new(config.refresh_interval_secs));
            let history_enabled = Arc::new(AtomicBool::new(config.history_enabled));
            let refreshing = Arc::new(AtomicBool::new(false));
            let initial_view = if config.onboarding_done {
                FlyoutView::Overview
            } else {
                FlyoutView::Welcome
            };

            let mut state = SharedState {
                quotas: quotas.clone(),
                history: history.clone(),
                update_state,
                refresh_notify: refresh_notify.clone(),
                refresh_interval: refresh_interval.clone(),
                history_enabled: history_enabled.clone(),
                refreshing: refreshing.clone(),
                config,
                hotkey_registered: false,
                renderer: Renderer::new(),
                notif_engine: NotificationEngine::default(),
                pill_hwnd,
                flyout_hwnd,
                quickview_hwnd,
                taskbar_created_msg,
                pill_hovered: false,
                pill_pressed: false,
                quickview_open: false,
                flyout_open: false,
                view: initial_view,
                flyout_hover: None,
                flyout_pressed: None,
                flyout_layout: FlyoutLayout::default(),
                last_anchor: None,
                flyout_opened_at: None,
                view_changed_at: None,
                view_slide_dir: 1,
                tween_from: cached,
                tween_started_at: None,
                backup_note: None,
                refresh_angle: 0.0,
                anim_running: false,
            };

            sync_hotkey(&mut state);
            APP.with(|cell| {
                *cell.borrow_mut() = Some(state);
            });

            redraw_pill();
            if SetTimer(pill_hwnd, TIMER_SYNC_ID, 1000, None) == 0 {
                let _ = DestroyWindow(pill_hwnd);
                return;
            }

            spawn_poller(
                pill_hwnd.0 as isize,
                quotas,
                history,
                refresh_notify,
                refresh_interval,
                history_enabled,
                refreshing,
            );

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }

    fn spawn_poller(
        pill_hwnd_raw: isize,
        quotas: Arc<RwLock<Vec<QuotaInfo>>>,
        history: Arc<RwLock<UsageHistory>>,
        refresh_notify: Arc<Notify>,
        refresh_interval: Arc<AtomicU64>,
        history_enabled: Arc<AtomicBool>,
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

                    let previous = quotas.read().map(|g| g.clone()).unwrap_or_default();
                    let mut results = Vec::with_capacity(providers.len());

                    for p in &providers {
                        match p.fetch_quota().await {
                            Ok(info) => results.push(info),
                            Err(e) => {
                                // Preserve last known valid windows as Stale instead of wiping them out
                                let scope = if p.id() == "codex" {
                                    CodexProvider::current_scope()
                                } else {
                                    None
                                };
                                if let Some(prev) = previous.iter().find(|q| {
                                    q.id == p.id()
                                        && !q.windows.is_empty()
                                        && q.matches_scope(scope.as_deref())
                                }) {
                                    let mut stale = prev.clone();
                                    stale.status = AvailabilityStatus::Stale;
                                    stale.status_note =
                                        Some(crate::privacy::sanitize_sensitive(&format!("{}", e)));
                                    results.push(stale);
                                } else {
                                    results.push(QuotaInfo {
                                        account_scope: None,
                                        id: p.id().to_string(),
                                        short_name: p.short_name().to_string(),
                                        provider_name: p.name().to_string(),
                                        plan: None,
                                        windows: Vec::new(),
                                        last_updated: chrono::Utc::now(),
                                        data_source: p.data_source().to_string(),
                                        status: AvailabilityStatus::Offline,
                                        status_note: Some(crate::privacy::sanitize_sensitive(
                                            &format!("{}", e),
                                        )),
                                    });
                                }
                            }
                        }
                    }

                    AppConfig::save_cache(&results);
                    if history_enabled.load(Ordering::Relaxed) {
                        if let Ok(mut h) = history.write() {
                            h.record_snapshot(&results);
                            h.save();
                        }
                    }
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

    fn current_pill_interaction(app: &SharedState) -> PillInteraction {
        if app.pill_pressed {
            PillInteraction::Pressed
        } else if app.flyout_open {
            PillInteraction::Active
        } else if app.pill_hovered {
            PillInteraction::Hovered
        } else {
            PillInteraction::Idle
        }
    }

    fn interpolate_quotas(from: &[QuotaInfo], to: &[QuotaInfo], t: f32) -> Vec<QuotaInfo> {
        let ease = 1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3);
        to.iter()
            .map(|tq| {
                let mut out = tq.clone();
                if let Some(fq) = from
                    .iter()
                    .find(|p| p.id == tq.id && p.matches_scope(tq.account_scope.as_deref()))
                {
                    for tw in &mut out.windows {
                        if let Some(fw) = fq.windows.iter().find(|w| w.id == tw.id) {
                            tw.remaining_percent = fw.remaining_percent
                                + (tw.remaining_percent - fw.remaining_percent) * ease;
                            tw.used_percent = 100.0 - tw.remaining_percent;
                        }
                    }
                }
                out
            })
            .collect()
    }

    fn show_quickview() {
        let prepared = APP.with(|cell| {
            let Ok(mut b) = cell.try_borrow_mut() else {
                return None;
            };
            let app = b.as_mut()?;
            if app.flyout_open || !app.pill_hovered || !app.config.quickview_enabled {
                return None;
            }
            let anchor = app.last_anchor?;
            let raw = app.quotas.read().map(|g| g.clone()).unwrap_or_default();
            let filtered = app.config.filter_and_order_quotas(&raw);
            let (pm, x, y) = prepare_quickview(&app.renderer, &filtered, &app.config, &anchor)?;
            app.quickview_open = true;
            Some((app.quickview_hwnd, pm, x, y))
        });
        if let Some((hwnd, pm, x, y)) = prepared {
            apply_quickview(hwnd, &pm, x, y, 250);
            unsafe {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
        }
    }

    fn hide_quickview() {
        let hwnd = APP.with(|cell| {
            let Ok(mut b) = cell.try_borrow_mut() else {
                return None;
            };
            let app = b.as_mut()?;
            if app.quickview_open {
                app.quickview_open = false;
                return Some(app.quickview_hwnd);
            }
            None
        });
        if let Some(h) = hwnd {
            unsafe {
                let _ = ShowWindow(h, SW_HIDE);
            }
        }
    }

    fn redraw_pill() {
        let prepared = APP.with(|cell| {
            let Ok(mut borrow) = cell.try_borrow_mut() else {
                return None;
            };
            let app = borrow.as_mut()?;
            let raw = app.quotas.read().map(|g| g.clone()).unwrap_or_default();
            let snapshot = app.config.filter_and_order_quotas(&raw);
            let interaction = current_pill_interaction(app);
            let (anchor, pixmap) =
                prepare_taskbar_pill(&app.renderer, &snapshot, &app.config, interaction)?;
            app.last_anchor = Some(anchor);
            Some((app.pill_hwnd, anchor, pixmap))
        });

        if let Some((hwnd, anchor, pixmap)) = prepared {
            apply_taskbar_pill(hwnd, anchor, pixmap);
        }
    }

    fn ensure_anim_timer() {
        let hwnd = APP.with(|cell| {
            let Ok(mut b) = cell.try_borrow_mut() else {
                return None;
            };
            let app = b.as_mut()?;
            if !app.anim_running {
                app.anim_running = true;
                return Some(app.pill_hwnd);
            }
            None
        });
        if let Some(h) = hwnd {
            unsafe {
                if SetTimer(h, TIMER_ANIM_ID, 16, None) == 0 {
                    stop_anim_timer();
                }
            }
        }
    }

    fn stop_anim_timer() {
        let hwnd = APP.with(|cell| {
            let Ok(mut b) = cell.try_borrow_mut() else {
                return None;
            };
            let app = b.as_mut()?;
            if app.anim_running {
                app.anim_running = false;
                return Some(app.pill_hwnd);
            }
            None
        });
        if let Some(h) = hwnd {
            unsafe {
                let _ = KillTimer(h, TIMER_ANIM_ID);
            }
        }
    }

    fn redraw_flyout() {
        let prepared = APP.with(|cell| {
            let Ok(mut borrow) = cell.try_borrow_mut() else {
                return None;
            };
            let app = borrow.as_mut()?;
            if !app.flyout_open {
                return None;
            }
            let anchor = app.last_anchor?;
            let raw = app.quotas.read().map(|g| g.clone()).unwrap_or_default();
            let filtered = app.config.filter_and_order_quotas(&raw);
            let snapshot = if let Some(ts) = app.tween_started_at {
                let p = (ts.elapsed().as_secs_f32() / 0.22).clamp(0.0, 1.0);
                if p >= 1.0 {
                    app.tween_started_at = None;
                    app.tween_from = filtered.clone();
                    filtered
                } else {
                    interpolate_quotas(&app.tween_from, &filtered, p)
                }
            } else {
                filtered
            };
            let hist_snap = app.history.read().map(|h| h.clone()).unwrap_or_default();
            let upd_snap = app
                .update_state
                .read()
                .map(|u| u.clone())
                .unwrap_or(UpdateState::Idle);
            let is_ref = app.refreshing.load(Ordering::Relaxed);

            // Smooth 180ms ease-out-cubic open slide + fade
            let (mut alpha, slide_y) = if let Some(t0) = app.flyout_opened_at {
                let p = (t0.elapsed().as_secs_f32() / 0.18).clamp(0.0, 1.0);
                let ease = 1.0 - (1.0 - p).powi(3);
                if p >= 1.0 {
                    app.flyout_opened_at = None;
                }
                let a = (ease * 255.0).round() as u8;
                let dy = ((1.0 - ease) * 12.0 * anchor.dpi_scale).round() as i32;
                (a, dy)
            } else {
                (255u8, 0i32)
            };

            // Smooth 150ms horizontal screen transition slide + fade
            let slide_x = if let Some(tv) = app.view_changed_at {
                let p = (tv.elapsed().as_secs_f32() / 0.15).clamp(0.0, 1.0);
                let ease = 1.0 - (1.0 - p).powi(3);
                if p >= 1.0 {
                    app.view_changed_at = None;
                }
                alpha = alpha.min(((0.45 + 0.55 * ease) * 255.0).round() as u8);
                ((1.0 - ease) * 14.0 * anchor.dpi_scale * app.view_slide_dir as f32).round() as i32
            } else {
                0
            };

            // Show actual registration without overwriting the preference on startup conflicts.
            let mut displayed_config = app.config.clone();
            displayed_config.hotkey_enabled = app.hotkey_registered;
            let (pm_pos, layout) = prepare_flyout(
                &app.renderer,
                &snapshot,
                &hist_snap,
                &displayed_config,
                &anchor,
                &app.view,
                is_ref,
                app.flyout_hover.as_ref(),
                app.flyout_pressed.as_ref(),
                &upd_snap,
                app.backup_note.as_deref(),
                app.refresh_angle,
                slide_x,
                slide_y,
            );
            app.flyout_layout = layout;
            pm_pos.map(|(pm, x, y)| (app.flyout_hwnd, pm, x, y, alpha))
        });

        if let Some((hwnd, pm, x, y, alpha)) = prepared {
            apply_flyout(hwnd, &pm, x, y, alpha);
        }
    }

    fn toggle_flyout() {
        hide_quickview();
        let (should_show, flyout_hwnd) = APP.with(|cell| {
            let Ok(mut borrow) = cell.try_borrow_mut() else {
                return (false, None);
            };
            let Some(app) = borrow.as_mut() else {
                return (false, None);
            };
            app.flyout_open = !app.flyout_open;
            if app.flyout_open {
                app.flyout_opened_at = Some(std::time::Instant::now());
                // Subtle bar grow animation from 75% of current values on open!
                let raw = app.quotas.read().map(|g| g.clone()).unwrap_or_default();
                let mut zeroed = app.config.filter_and_order_quotas(&raw);
                for q in &mut zeroed {
                    for w in &mut q.windows {
                        w.remaining_percent *= 0.65;
                    }
                }
                app.tween_from = zeroed;
                app.tween_started_at = Some(std::time::Instant::now());
            } else {
                app.flyout_opened_at = None;
                app.view_changed_at = None;
                app.tween_started_at = None;
                app.view = FlyoutView::Overview;
                app.flyout_hover = None;
                app.flyout_pressed = None;
            }
            (app.flyout_open, Some(app.flyout_hwnd))
        });

        redraw_pill();
        if should_show {
            redraw_flyout();
            ensure_anim_timer();
            if let Some(hwnd) = flyout_hwnd {
                unsafe {
                    let _ = ShowWindow(hwnd, SW_SHOW);
                    let _ = SetForegroundWindow(hwnd);
                }
            }
        } else {
            hide_flyout(true);
        }
    }

    fn hide_flyout(force: bool) {
        let hwnd_to_hide = APP.with(|cell| {
            let Ok(mut borrow) = cell.try_borrow_mut() else {
                return None;
            };
            let app = borrow.as_mut()?;
            if !force && app.config.pinned {
                return None;
            }
            if !app.flyout_open && !force {
                return None;
            }
            app.flyout_open = false;
            app.view = FlyoutView::Overview;
            app.flyout_hover = None;
            Some(app.flyout_hwnd)
        });

        if let Some(hwnd) = hwnd_to_hide {
            unsafe {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            redraw_pill();
        }
    }

    fn show_context_menu(hwnd: HWND) {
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

    fn trigger_refresh() {
        APP.with(|cell| {
            if let Ok(b) = cell.try_borrow() {
                if let Some(app) = b.as_ref() {
                    app.refresh_notify.notify_one();
                }
            }
        });
    }

    fn handle_flyout_action(action: FlyoutAction) {
        match action {
            FlyoutAction::Refresh => trigger_refresh(),
            FlyoutAction::TogglePin => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.config.pinned = !app.config.pinned;
                            app.config.save();
                        }
                    }
                });
                redraw_flyout();
            }
            FlyoutAction::ToggleSettings => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            let to_overview = matches!(app.view, FlyoutView::Settings(_));
                            app.view = if to_overview {
                                FlyoutView::Overview
                            } else {
                                FlyoutView::Settings(SettingsTab::Appearance)
                            };
                            app.view_slide_dir = if to_overview { -1 } else { 1 };
                            app.view_changed_at = Some(std::time::Instant::now());
                            app.flyout_hover = None;
                            app.backup_note = None;
                        }
                    }
                });
                redraw_flyout();
                ensure_anim_timer();
            }
            FlyoutAction::SettingsTab(tab) => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.view = FlyoutView::Settings(tab);
                            app.flyout_hover = None;
                            app.backup_note = None;
                        }
                    }
                });
                redraw_flyout();
            }
            FlyoutAction::FinishOnboarding => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.config.onboarding_done = true;
                            app.config.save();
                            app.view = FlyoutView::Overview;
                            app.view_slide_dir = 1;
                            app.view_changed_at = Some(std::time::Instant::now());
                            app.flyout_hover = None;
                        }
                    }
                });
                redraw_pill();
                redraw_flyout();
                ensure_anim_timer();
            }
            FlyoutAction::BackToOverview => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.view = FlyoutView::Overview;
                            app.view_slide_dir = -1;
                            app.view_changed_at = Some(std::time::Instant::now());
                            app.flyout_hover = None;
                        }
                    }
                });
                redraw_flyout();
                ensure_anim_timer();
            }
            FlyoutAction::OpenProvider(pid) => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.view = FlyoutView::ProviderDetail(pid, 24);
                            app.view_slide_dir = 1;
                            app.view_changed_at = Some(std::time::Instant::now());
                            app.flyout_hover = None;
                        }
                    }
                });
                redraw_flyout();
                ensure_anim_timer();
            }
            FlyoutAction::DetailRange(pid, hours) => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.view = FlyoutView::ProviderDetail(pid, hours);
                            app.flyout_hover = None;
                        }
                    }
                });
                redraw_flyout();
            }
            FlyoutAction::OpenProviderService(pid) => {
                let url = match pid.as_str() {
                    "codex" => "https://chatgpt.com/codex",
                    "antigravity" => "https://antigravity.google",
                    _ => "https://github.com/Kokos96/QUOTRA",
                };
                open_url(url);
            }
            FlyoutAction::ToggleAutostart => {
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
            FlyoutAction::OpenStylePicker => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            let idx = crate::ui::theme::StylePreset::ALL
                                .iter()
                                .position(|p| *p == app.config.style_preset)
                                .unwrap_or(1);
                            app.view = FlyoutView::StylePicker(idx / 8);
                            app.flyout_hover = None;
                        }
                    }
                });
                redraw_flyout();
            }
            FlyoutAction::SelectStylePreset(preset) => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.config.style_preset = preset;
                            app.config.save();
                        }
                    }
                });
                redraw_pill();
                redraw_flyout();
            }
            FlyoutAction::StylePickerPage(page) => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.view = FlyoutView::StylePicker(page);
                            app.flyout_hover = None;
                        }
                    }
                });
                redraw_flyout();
            }
            FlyoutAction::CycleTheme => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.config.cycle_theme_mode();
                            app.config.save();
                        }
                    }
                });
                redraw_pill();
                redraw_flyout();
            }
            FlyoutAction::CycleAccent => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.config.accent_override = app.config.accent_override.next();
                            app.config.save();
                        }
                    }
                });
                redraw_pill();
                redraw_flyout();
            }
            FlyoutAction::CycleRadius => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.config.radius_override = app.config.radius_override.next();
                            app.config.save();
                        }
                    }
                });
                redraw_pill();
                redraw_flyout();
            }
            FlyoutAction::CycleDisplayMode => {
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
            FlyoutAction::CycleInterval => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.config.cycle_refresh_interval();
                            app.refresh_interval
                                .store(app.config.refresh_interval_secs, Ordering::Relaxed);
                            app.refresh_notify.notify_one();
                            app.config.save();
                        }
                    }
                });
                redraw_flyout();
            }
            FlyoutAction::ToggleHistory => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.config.history_enabled = !app.config.history_enabled;
                            app.history_enabled
                                .store(app.config.history_enabled, Ordering::Relaxed);
                            app.config.save();
                        }
                    }
                });
                redraw_flyout();
            }
            FlyoutAction::ClearHistory => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            if let Ok(mut h) = app.history.write() {
                                h.clear();
                            }
                        }
                    }
                });
                redraw_flyout();
            }
            FlyoutAction::CycleLanguage => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.config.language = app.config.language.next();
                            app.config.save();
                        }
                    }
                });
                redraw_pill();
                redraw_flyout();
            }
            FlyoutAction::ToggleNotifications => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.config.notifications_enabled = !app.config.notifications_enabled;
                            app.config.save();
                        }
                    }
                });
                redraw_flyout();
            }
            FlyoutAction::ToggleQuietMode => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.config.quiet_mode = !app.config.quiet_mode;
                            app.config.save();
                        }
                    }
                });
                redraw_flyout();
            }
            FlyoutAction::ToggleQuickView => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.config.quickview_enabled = !app.config.quickview_enabled;
                            app.config.save();
                        }
                    }
                });
                redraw_flyout();
            }
            FlyoutAction::CyclePanelOpacity => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.config.cycle_panel_opacity();
                            app.config.save();
                        }
                    }
                });
                redraw_flyout();
            }
            FlyoutAction::ToggleBoldNumbers => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.config.bold_numbers = !app.config.bold_numbers;
                            app.config.save();
                        }
                    }
                });
                redraw_flyout();
            }
            FlyoutAction::OffsetReset => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.config.x_offset = 0;
                            app.config.save();
                        }
                    }
                });
                redraw_pill();
                redraw_flyout();
            }
            FlyoutAction::ExportHistoryCsv => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            let ok = app
                                .history
                                .read()
                                .ok()
                                .and_then(|h| {
                                    h.export_csv(CodexProvider::current_scope().as_deref())
                                })
                                .is_some();
                            if ok {
                                app.backup_note =
                                    Some(if app.config.language == crate::i18n::Lang::Uk {
                                        "CSV збережено у Downloads".into()
                                    } else {
                                        "CSV saved to Downloads".into()
                                    });
                            }
                        }
                    }
                });
                redraw_flyout();
            }
            FlyoutAction::ResetSettings => {
                APP.with(|cell| {
                    let Ok(mut b) = cell.try_borrow_mut() else {
                        return;
                    };
                    let Some(app) = b.as_mut() else { return };
                    app.config.reset_to_defaults();
                    app.refresh_interval
                        .store(app.config.refresh_interval_secs, Ordering::Relaxed);
                    app.history_enabled
                        .store(app.config.history_enabled, Ordering::Relaxed);
                    app.backup_note = Some(if app.config.language == crate::i18n::Lang::Uk {
                        "Налаштування скинуто".into()
                    } else {
                        "Settings reset".into()
                    });
                    sync_hotkey(app);
                    app.config.save();
                    app.refresh_notify.notify_one();
                });
                redraw_pill();
                redraw_flyout();
            }
            FlyoutAction::OpenRepo => {
                open_url("https://github.com/Kokos96/QUOTRA");
            }
            FlyoutAction::ToggleHotkey => {
                APP.with(|cell| {
                    let Ok(mut b) = cell.try_borrow_mut() else {
                        return;
                    };
                    let Some(app) = b.as_mut() else { return };
                    app.config.hotkey_enabled = !app.hotkey_registered;
                    app.backup_note = None;
                    sync_hotkey(app);
                    if app.config.hotkey_enabled == app.hotkey_registered {
                        app.config.save();
                    } else {
                        app.config.hotkey_enabled = app.hotkey_registered;
                    }
                });
                redraw_flyout();
            }
            FlyoutAction::SwapProviders => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.config.swap_providers = !app.config.swap_providers;
                            app.config.save();
                        }
                    }
                });
                redraw_pill();
                redraw_flyout();
            }
            FlyoutAction::ToggleProvider(pid) => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            match pid.as_str() {
                                "codex" => app.config.show_codex = !app.config.show_codex,
                                "antigravity" => {
                                    app.config.show_antigravity = !app.config.show_antigravity
                                }
                                _ => {}
                            }
                            if !app.config.show_codex && !app.config.show_antigravity {
                                app.config.show_codex = true;
                            }
                            app.config.save();
                        }
                    }
                });
                redraw_pill();
                redraw_flyout();
            }
            FlyoutAction::CheckUpdates => {
                let info = APP.with(|cell| {
                    let Ok(b) = cell.try_borrow() else {
                        return None;
                    };
                    let app = b.as_ref()?;
                    let cur = app
                        .update_state
                        .read()
                        .map(|u| u.clone())
                        .unwrap_or(UpdateState::Idle);
                    Some((app.pill_hwnd.0 as isize, app.update_state.clone(), cur))
                });
                if let Some((hwnd_raw, upd_arc, cur)) = info {
                    if matches!(cur, UpdateState::Available(_)) {
                        open_releases_page();
                    } else if cur != UpdateState::Checking {
                        if let Ok(mut g) = upd_arc.write() {
                            *g = UpdateState::Checking;
                        }
                        redraw_flyout();
                        std::thread::spawn(move || {
                            let rt = tokio::runtime::Builder::new_current_thread()
                                .enable_all()
                                .build();
                            let state = if let Ok(r) = rt {
                                r.block_on(check_latest_release())
                            } else {
                                UpdateState::Failed
                            };
                            if let Ok(mut g) = upd_arc.write() {
                                *g = state;
                            }
                            unsafe {
                                let _ = PostMessageW(
                                    HWND(hwnd_raw as *mut std::ffi::c_void),
                                    WM_APP_UPDATE_CHECKED,
                                    WPARAM(0),
                                    LPARAM(0),
                                );
                            }
                        });
                    }
                }
            }
            FlyoutAction::ExportBackup => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            if app.config.export_backup().is_some() {
                                app.backup_note =
                                    Some(if app.config.language == crate::i18n::Lang::Uk {
                                        "Бекап збережено у Downloads".into()
                                    } else {
                                        "Backup saved to Downloads".into()
                                    });
                            }
                        }
                    }
                });
                redraw_flyout();
            }
            FlyoutAction::OffsetMinus => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.config.x_offset = (app.config.x_offset - 4).max(-200);
                            app.config.save();
                        }
                    }
                });
                redraw_pill();
                redraw_flyout();
            }
            FlyoutAction::OffsetPlus => {
                APP.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(app) = b.as_mut() {
                            app.config.x_offset = (app.config.x_offset + 4).min(200);
                            app.config.save();
                        }
                    }
                });
                redraw_pill();
                redraw_flyout();
            }
            FlyoutAction::Quit => {
                let pill = APP.with(|c| c.try_borrow().ok()?.as_ref().map(|app| app.pill_hwnd));
                if let Some(hwnd) = pill {
                    unsafe {
                        let _ = DestroyWindow(hwnd);
                    }
                }
            }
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
            WM_HOTKEY | WM_APP_DATA_UPDATED | WM_APP_UPDATE_CHECKED
                if APP.with(|c| c.try_borrow_mut().is_err()) =>
            {
                // Reentrant dispatch cannot mutate state until the outer callback returns.
                let _ = PostMessageW(hwnd, msg, wparam, lparam);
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
            WM_APP_UPDATE_CHECKED => {
                redraw_flyout();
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
                    let is_ref = app.refreshing.load(Ordering::Relaxed);
                    let mut toasts = Vec::new();
                    if !is_ref && !raw.is_empty() {
                        let toasts_on = app.config.notifications_enabled && !app.config.quiet_mode;
                        toasts = app
                            .notif_engine
                            .evaluate(&raw, toasts_on, app.config.language);
                        if app.flyout_open {
                            app.tween_started_at = Some(std::time::Instant::now());
                        } else {
                            app.tween_from = app.config.filter_and_order_quotas(&raw);
                        }
                    }
                    let need = app.flyout_open && (is_ref || app.tween_started_at.is_some());
                    (toasts, need)
                });
                for toast in &toasts {
                    show_windows_toast(hwnd, toast);
                }
                redraw_pill();
                redraw_flyout();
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
                            app.flyout_opened_at = None;
                            app.view_changed_at = None;
                            app.tween_started_at = None;
                            return false;
                        }
                        let is_ref = app.refreshing.load(Ordering::Relaxed);
                        if is_ref {
                            app.refresh_angle = (app.refresh_angle + 0.22) % std::f32::consts::TAU;
                        } else {
                            app.refresh_angle = 0.0;
                        }
                        app.flyout_opened_at.is_some()
                            || app.view_changed_at.is_some()
                            || app.tween_started_at.is_some()
                            || is_ref
                    });
                    redraw_flyout();
                    if !keep_going {
                        stop_anim_timer();
                    }
                } else {
                    redraw_pill();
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
                let _ = KillTimer(hwnd, TIMER_SYNC_ID);
                let _ = KillTimer(hwnd, TIMER_ANIM_ID);
                let _ = KillTimer(hwnd, TIMER_HOVER_ID);
                let _ = KillTimer(hwnd, TIMER_RESUME_ID);
                let _ = UnregisterHotKey(hwnd, HOTKEY_ID);
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    unsafe extern "system" fn quickview_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        DefWindowProcW(hwnd, msg, wparam, lparam)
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
}

#[cfg(test)]
mod qa_render_tests {
    use crate::config::{AppConfig, DisplayMode};
    use crate::history::{HistorySample, UsageHistory};
    use crate::providers::{AvailabilityStatus, QuotaInfo, QuotaWindow};
    use crate::ui::flyout::{render_flyout_pixmap, FlyoutView};
    use crate::ui::render::Renderer;
    use crate::ui::taskbar::{measure_pill_width_dip, render_taskbar_pixmap, PillInteraction};
    use crate::ui::theme::ThemePalette;
    use chrono::{Duration, Utc};

    fn sample_quotas(codex_primary_pct: f32) -> Vec<QuotaInfo> {
        vec![
            QuotaInfo {
                account_scope: Some("sample".into()),
                id: "codex".into(),
                short_name: "CDX".into(),
                provider_name: "Codex".into(),
                plan: Some("Plus".into()),
                windows: vec![
                    QuotaWindow {
                        id: "primary".into(),
                        label: "Ліміт 5г".into(),
                        remaining_percent: codex_primary_pct,
                        used_percent: 100.0 - codex_primary_pct,
                        reset_at: Some(Utc::now() + Duration::minutes(134)),
                    },
                    QuotaWindow {
                        id: "secondary".into(),
                        label: "Тижневий ліміт".into(),
                        remaining_percent: 64.0,
                        used_percent: 36.0,
                        reset_at: Some(Utc::now() + Duration::hours(58)),
                    },
                ],
                last_updated: Utc::now(),
                data_source: "chatgpt.com/backend-api/wham/usage".into(),
                status: AvailabilityStatus::Connected,
                status_note: None,
            },
            QuotaInfo {
                account_scope: None,
                id: "antigravity".into(),
                short_name: "AGY".into(),
                provider_name: "Antigravity".into(),
                plan: None,
                windows: Vec::new(),
                last_updated: Utc::now(),
                data_source: "Локальна директорія ~/.gemini/antigravity".into(),
                status: AvailabilityStatus::QuotaUnavailable,
                status_note: Some("Локальна сесія знайдена · публічний API квот відсутній".into()),
            },
        ]
    }

    #[test]
    fn test_render_visual_qa_snapshots() {
        let out_dir = std::path::PathBuf::from("target/qa");
        let _ = std::fs::create_dir_all(&out_dir);

        let renderer = Renderer::new();
        let cfg = AppConfig::default();
        let quotas_ok = sample_quotas(82.0);
        let quotas_crit = sample_quotas(6.0);

        let mut hist = UsageHistory::default();
        for i in 0..8 {
            hist.samples.push(HistorySample {
                account_scope: Some("sample".into()),
                recorded_at: Utc::now() - Duration::minutes((8 - i) * 15),
                provider_id: "codex".into(),
                window_id: "primary".into(),
                remaining_percent: (96.0 - i as f32 * 4.5).max(10.0),
                reset_at: None,
            });
        }

        let cases = vec![
            (
                "overview_dark.png",
                &quotas_ok,
                ThemePalette::dark(),
                FlyoutView::Overview,
            ),
            (
                "overview_light.png",
                &quotas_ok,
                ThemePalette::light(),
                FlyoutView::Overview,
            ),
            (
                "overview_critical_dark.png",
                &quotas_crit,
                ThemePalette::dark(),
                FlyoutView::Overview,
            ),
            (
                "welcome_dark.png",
                &quotas_ok,
                ThemePalette::dark(),
                FlyoutView::Welcome,
            ),
            (
                "detail_codex_dark.png",
                &quotas_ok,
                ThemePalette::dark(),
                FlyoutView::ProviderDetail("codex".into(), 24),
            ),
            (
                "settings_dark.png",
                &quotas_ok,
                ThemePalette::dark(),
                FlyoutView::Settings(crate::ui::flyout::SettingsTab::Appearance),
            ),
            (
                "settings_taskbar_dark.png",
                &quotas_ok,
                ThemePalette::dark(),
                FlyoutView::Settings(crate::ui::flyout::SettingsTab::Taskbar),
            ),
            (
                "settings_data_dark.png",
                &quotas_ok,
                ThemePalette::dark(),
                FlyoutView::Settings(crate::ui::flyout::SettingsTab::Data),
            ),
            (
                "settings_system_dark.png",
                &quotas_ok,
                ThemePalette::dark(),
                FlyoutView::Settings(crate::ui::flyout::SettingsTab::System),
            ),
            (
                "settings_light.png",
                &quotas_ok,
                ThemePalette::light(),
                FlyoutView::Settings(crate::ui::flyout::SettingsTab::Appearance),
            ),
            (
                "style_picker_dark.png",
                &quotas_ok,
                ThemePalette::resolve_preset(
                    crate::ui::theme::ThemeMode::Dark,
                    crate::ui::theme::StylePreset::Fluent,
                ),
                FlyoutView::StylePicker(0),
            ),
        ];

        for (file, q, pal, view) in cases {
            let (pm, layout) =
                render_flyout_pixmap(&renderer, q, &hist, &cfg, &pal, &view, false, None, 1.5);
            let pm = pm.expect("flyout pixmap");
            assert!(layout.width > 300 && layout.height > 150);
            pm.save_png(out_dir.join(file)).expect("save png");
        }

        // Render distinct Design Lab layout styles (Terminal, Orbit, Instrument Light, Swiss, Monolith, Bento)
        let mut quotas_dual = sample_quotas(73.0);
        quotas_dual[1].status = AvailabilityStatus::Connected;
        quotas_dual[1].plan = Some("Pro".into());
        quotas_dual[1].windows = vec![
            QuotaWindow {
                id: "5h".into(),
                label: "Gemini · 5г".into(),
                remaining_percent: 81.0,
                used_percent: 19.0,
                reset_at: Some(Utc::now() + Duration::minutes(222)),
            },
            QuotaWindow {
                id: "wk".into(),
                label: "Gemini · Тиждень".into(),
                remaining_percent: 26.0,
                used_percent: 74.0,
                reset_at: Some(Utc::now() + Duration::hours(59)),
            },
        ];

        for (file, preset, mode) in [
            (
                "overview_terminal_dark.png",
                crate::ui::theme::StylePreset::Terminal,
                crate::ui::theme::ThemeMode::Dark,
            ),
            (
                "overview_orbit_dark.png",
                crate::ui::theme::StylePreset::Orbit,
                crate::ui::theme::ThemeMode::Dark,
            ),
            (
                "overview_instrument_light.png",
                crate::ui::theme::StylePreset::Instrument,
                crate::ui::theme::ThemeMode::Light,
            ),
            (
                "overview_swiss_dark.png",
                crate::ui::theme::StylePreset::Swiss,
                crate::ui::theme::ThemeMode::Dark,
            ),
            (
                "overview_bento_dark.png",
                crate::ui::theme::StylePreset::Bento,
                crate::ui::theme::ThemeMode::Dark,
            ),
            (
                "overview_dot_dark.png",
                crate::ui::theme::StylePreset::Dot,
                crate::ui::theme::ThemeMode::Dark,
            ),
            (
                "overview_paper_dark.png",
                crate::ui::theme::StylePreset::Paper,
                crate::ui::theme::ThemeMode::Dark,
            ),
            (
                "overview_capsule_dark.png",
                crate::ui::theme::StylePreset::Capsule,
                crate::ui::theme::ThemeMode::Dark,
            ),
            (
                "overview_hud_dark.png",
                crate::ui::theme::StylePreset::Hud,
                crate::ui::theme::ThemeMode::Dark,
            ),
            (
                "overview_signal_dark.png",
                crate::ui::theme::StylePreset::Signal,
                crate::ui::theme::ThemeMode::Dark,
            ),
            (
                "overview_modular_dark.png",
                crate::ui::theme::StylePreset::Modular,
                crate::ui::theme::ThemeMode::Dark,
            ),
        ] {
            let mut c = cfg.clone();
            c.style_preset = preset;
            c.theme_mode = mode;
            let pal = ThemePalette::resolve_preset(mode, preset);
            let (pm, layout) = render_flyout_pixmap(
                &renderer,
                &quotas_dual,
                &hist,
                &c,
                &pal,
                &FlyoutView::Overview,
                false,
                None,
                1.5,
            );
            let pm = pm.expect("styled overview pixmap");
            assert!(layout.width > 300 && layout.height > 150);
            pm.save_png(out_dir.join(file)).expect("save styled png");
        }

        // Quick View hover card QA snapshot
        {
            let pal = ThemePalette::resolve_preset(
                crate::ui::theme::ThemeMode::Dark,
                crate::ui::theme::StylePreset::Fluent,
            );
            let qv = crate::ui::quickview::render_quickview_pixmap(
                &renderer,
                &quotas_dual,
                &cfg,
                &pal,
                1.5,
            )
            .expect("quickview pixmap");
            qv.save_png(out_dir.join("quickview_dark.png"))
                .expect("save quickview png");
        }

        // Style Picker hovering Terminal (verifies live real-layout preview!)
        {
            let mut c = cfg.clone();
            c.theme_mode = crate::ui::theme::ThemeMode::Dark;
            let pal = ThemePalette::resolve_preset(c.theme_mode, c.style_preset);
            let hov = crate::ui::flyout::FlyoutAction::SelectStylePreset(
                crate::ui::theme::StylePreset::Terminal,
            );
            let (pm, _) = render_flyout_pixmap(
                &renderer,
                &quotas_dual,
                &hist,
                &c,
                &pal,
                &FlyoutView::StylePicker(1),
                false,
                Some(&hov),
                1.5,
            );
            pm.expect("style picker hover pixmap")
                .save_png(out_dir.join("style_picker_terminal_preview.png"))
                .expect("save picker hover png");
        }

        // Render all 3 taskbar modes on dark taskbar + style-specific taskbar pills
        for (name, mode, preset) in [
            (
                "taskbar_minimal.png",
                DisplayMode::Minimal,
                crate::ui::theme::StylePreset::Fluent,
            ),
            (
                "taskbar_compact.png",
                DisplayMode::Compact,
                crate::ui::theme::StylePreset::Fluent,
            ),
            (
                "taskbar_detailed.png",
                DisplayMode::Detailed,
                crate::ui::theme::StylePreset::Fluent,
            ),
            (
                "taskbar_terminal.png",
                DisplayMode::Detailed,
                crate::ui::theme::StylePreset::Terminal,
            ),
            (
                "taskbar_orbit.png",
                DisplayMode::Detailed,
                crate::ui::theme::StylePreset::Orbit,
            ),
            (
                "taskbar_signal.png",
                DisplayMode::Detailed,
                crate::ui::theme::StylePreset::Signal,
            ),
            (
                "taskbar_dot.png",
                DisplayMode::Detailed,
                crate::ui::theme::StylePreset::Dot,
            ),
            (
                "taskbar_paper.png",
                DisplayMode::Detailed,
                crate::ui::theme::StylePreset::Paper,
            ),
            (
                "taskbar_capsule.png",
                DisplayMode::Detailed,
                crate::ui::theme::StylePreset::Capsule,
            ),
        ] {
            let w_dip = measure_pill_width_dip(&renderer, &quotas_dual, mode, preset);
            let pm = render_taskbar_pixmap(
                &renderer,
                &quotas_dual,
                mode,
                preset,
                false,
                PillInteraction::Hovered,
                (w_dip * 1.5).round() as u32,
                (38.0_f32 * 1.5).round() as u32,
                1.5,
            )
            .expect("taskbar pixmap");
            pm.save_png(out_dir.join(name)).expect("save taskbar png");
        }

        // Render provider icons sheet (Codex, Antigravity, Claude, DeepSeek)
        {
            use crate::ui::render::{fill_rounded_rect, ProviderIcon};
            let mut sheet = tiny_skia::Pixmap::new(320, 72).unwrap();
            let pal = ThemePalette::dark();
            fill_rounded_rect(&mut sheet, 0.0, 0.0, 320.0, 72.0, 10.0, pal.bg);
            for (i, icon) in [
                ProviderIcon::Codex,
                ProviderIcon::Antigravity,
                ProviderIcon::Claude,
                ProviderIcon::DeepSeek,
            ]
            .iter()
            .enumerate()
            {
                let cx = 44.0 + i as f32 * 76.0;
                renderer.draw_provider_brand(&mut sheet, *icon, cx, 36.0, 32.0, pal.text_primary);
            }
            sheet
                .save_png(out_dir.join("provider_icons_qa.png"))
                .expect("save icons sheet");
        }

        // Render all 8 style-specific UI icon sets (Pin, Refresh, Settings, Back)
        {
            use crate::ui::render::{fill_rounded_rect, IconStyle, VectorIcon};
            let styles = [
                ("Fluent", IconStyle::Fluent),
                ("Signature", IconStyle::Signature),
                ("Graphite", IconStyle::Graphite),
                ("Pro", IconStyle::Pro),
                ("Orbit", IconStyle::Orbit),
                ("Dot", IconStyle::Dot),
                ("Terminal", IconStyle::Terminal),
                ("Pure", IconStyle::Pure),
            ];
            let mut sheet = tiny_skia::Pixmap::new(340, 320).unwrap();
            let pal = ThemePalette::dark();
            fill_rounded_rect(&mut sheet, 0.0, 0.0, 340.0, 320.0, 12.0, pal.bg);
            for (row, (name, st)) in styles.iter().enumerate() {
                let cy = 24.0 + row as f32 * 38.0;
                renderer.draw_text(
                    &mut sheet,
                    name,
                    16.0,
                    cy - 8.0,
                    14.0,
                    pal.text_secondary,
                    true,
                );
                for (col, ic) in [
                    VectorIcon::Pin,
                    VectorIcon::Refresh,
                    VectorIcon::Settings,
                    VectorIcon::Back,
                ]
                .iter()
                .enumerate()
                {
                    let cx = 140.0 + col as f32 * 48.0;
                    renderer.draw_ui_icon(
                        &mut sheet,
                        *ic,
                        *st,
                        cx,
                        cy,
                        22.0,
                        pal.text_primary,
                        0.0,
                        false,
                    );
                }
            }
            sheet
                .save_png(out_dir.join("icon_sets_qa.png"))
                .expect("save icon sets sheet");
        }
    }

    #[test]
    fn test_all_23_styles_and_13_quota_edge_cases() {
        use crate::notifications::NotificationEngine;
        use crate::ui::quickview::render_quickview_pixmap;
        use crate::ui::theme::{StylePreset, ThemeMode};

        let renderer = Renderer::new();
        let hist = UsageHistory::default();

        // Build all 13 required quota edge-case scenarios
        let make_scenario = |pct_5h: Option<f32>,
                             pct_wk: Option<f32>,
                             status: AvailabilityStatus,
                             with_reset: bool|
         -> Vec<QuotaInfo> {
            let mut wins = Vec::new();
            if let Some(p5) = pct_5h {
                wins.push(QuotaWindow {
                    id: "primary".into(),
                    label: "Ліміт 5г".into(),
                    remaining_percent: p5,
                    used_percent: 100.0 - p5,
                    reset_at: if with_reset {
                        Some(Utc::now() + Duration::minutes(45))
                    } else {
                        None
                    },
                });
            }
            if let Some(pw) = pct_wk {
                wins.push(QuotaWindow {
                    id: "secondary".into(),
                    label: "Тижневий ліміт".into(),
                    remaining_percent: pw,
                    used_percent: 100.0 - pw,
                    reset_at: if with_reset {
                        Some(Utc::now() + Duration::hours(48))
                    } else {
                        None
                    },
                });
            }
            vec![
                QuotaInfo {
                    account_scope: None,
                    id: "codex".into(),
                    short_name: "CDX".into(),
                    provider_name: "Codex".into(),
                    plan: Some("Plus".into()),
                    windows: wins,
                    last_updated: Utc::now(),
                    data_source: "mock".into(),
                    status,
                    status_note: None,
                },
                QuotaInfo {
                    account_scope: None,
                    id: "antigravity".into(),
                    short_name: "AGY".into(),
                    provider_name: "Antigravity".into(),
                    plan: None,
                    windows: Vec::new(),
                    last_updated: Utc::now(),
                    data_source: "mock".into(),
                    status: AvailabilityStatus::QuotaUnavailable,
                    status_note: Some("Unknown".into()),
                },
            ]
        };

        let scenarios: Vec<(&str, Vec<QuotaInfo>)> = vec![
            (
                "0%",
                make_scenario(Some(0.0), Some(40.0), AvailabilityStatus::Exhausted, true),
            ),
            (
                "1%",
                make_scenario(Some(1.0), Some(40.0), AvailabilityStatus::Connected, true),
            ),
            (
                "5%",
                make_scenario(Some(5.0), Some(40.0), AvailabilityStatus::Connected, true),
            ),
            (
                "10%",
                make_scenario(Some(10.0), Some(40.0), AvailabilityStatus::Connected, true),
            ),
            (
                "50%",
                make_scenario(Some(50.0), Some(50.0), AvailabilityStatus::Connected, true),
            ),
            (
                "99%",
                make_scenario(Some(99.0), Some(99.0), AvailabilityStatus::Connected, true),
            ),
            (
                "100%",
                make_scenario(
                    Some(100.0),
                    Some(100.0),
                    AvailabilityStatus::Connected,
                    true,
                ),
            ),
            (
                "unknown",
                make_scenario(None, None, AvailabilityStatus::QuotaUnavailable, false),
            ),
            (
                "offline",
                make_scenario(None, None, AvailabilityStatus::Offline, false),
            ),
            (
                "stale",
                make_scenario(Some(25.0), Some(60.0), AvailabilityStatus::Stale, true),
            ),
            (
                "missing_5h",
                make_scenario(None, Some(72.0), AvailabilityStatus::Connected, true),
            ),
            (
                "missing_wk",
                make_scenario(Some(64.0), None, AvailabilityStatus::Connected, true),
            ),
            (
                "missing_reset",
                make_scenario(Some(42.0), Some(80.0), AvailabilityStatus::Connected, false),
            ),
        ];

        // Verify strict invariants on missing_5h: never substitute weekly for 5h!
        let missing_5h = &scenarios
            .iter()
            .find(|(n, _)| *n == "missing_5h")
            .unwrap()
            .1[0];
        assert!(missing_5h.primary_5h_window().is_none());
        assert!(missing_5h.primary_remaining().is_none());
        assert_eq!(missing_5h.weekly_window().unwrap().remaining_percent, 72.0);

        // Verify NotificationEngine never emits false critical alerts for Unknown / Offline / Stale
        let mut engine = NotificationEngine::default();
        for name in ["unknown", "offline", "stale"] {
            let q = &scenarios.iter().find(|(n, _)| *n == name).unwrap().1;
            let toasts = engine.evaluate(q, true, crate::i18n::Lang::Uk);
            assert!(
                toasts.is_empty(),
                "False toast emitted for scenario {}",
                name
            );
        }

        // Render ALL 23 StylePresets × key edge cases (Dark + Light) across Flyout, QuickView, Taskbar
        assert_eq!(StylePreset::ALL.len(), 23);
        for preset in StylePreset::ALL {
            for mode in [ThemeMode::Dark, ThemeMode::Light] {
                let cfg = AppConfig {
                    style_preset: preset,
                    theme_mode: mode,
                    ..Default::default()
                };
                let pal = ThemePalette::resolve_preset(mode, preset);

                for (name, quotas) in &scenarios {
                    let (pm, layout) = render_flyout_pixmap(
                        &renderer,
                        quotas,
                        &hist,
                        &cfg,
                        &pal,
                        &FlyoutView::Overview,
                        false,
                        None,
                        1.0,
                    );
                    assert!(
                        pm.is_some() && layout.width > 200 && layout.height > 100,
                        "Flyout failed for {:?} {:?} {}",
                        preset,
                        mode,
                        name
                    );
                }

                // Also verify QuickView & all 3 Taskbar modes for missing_5h & unknown
                for name in ["0%", "50%", "unknown", "missing_5h"] {
                    let quotas = &scenarios.iter().find(|(n, _)| *n == name).unwrap().1;
                    assert!(
                        render_quickview_pixmap(&renderer, quotas, &cfg, &pal, 1.0).is_some(),
                        "QuickView failed for {:?} {}",
                        preset,
                        name
                    );
                    for dm in [
                        DisplayMode::Minimal,
                        DisplayMode::Compact,
                        DisplayMode::Detailed,
                    ] {
                        let w_dip = measure_pill_width_dip(&renderer, quotas, dm, preset);
                        let pm = render_taskbar_pixmap(
                            &renderer,
                            quotas,
                            dm,
                            preset,
                            false,
                            PillInteraction::Idle,
                            w_dip.round().max(32.0) as u32,
                            38,
                            1.0,
                        );
                        assert!(
                            pm.is_some(),
                            "Taskbar failed for {:?} {:?} {}",
                            preset,
                            dm,
                            name
                        );
                    }
                }
            }
        }
    }
}

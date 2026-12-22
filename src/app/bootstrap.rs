use super::*;

pub(crate) fn run() {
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
        let history = Arc::new(crate::history::HistoryStore::new(UsageHistory::load()));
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

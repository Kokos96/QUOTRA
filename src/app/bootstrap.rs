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

    if start().is_err() {
        eprintln!("Windows initialization or message loop failed");
    }
}

fn start() -> windows::core::Result<()> {
    // SAFETY: bootstrap runs on the UI thread. The mutex is uniquely owned.
    // The message buffer stays alive through dispatch and no APP borrow spans it.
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
        let handle = CreateMutexW(None, false, PCWSTR(mutex_name.as_ptr()))?;
        let _mutex = windows::core::Owned::new(handle);
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return Ok(());
        }

        let pill = Window::create("QuotraTaskbarPillClass", Some(pill_wnd_proc), 100, 36, true)?;
        let pill_hwnd = pill.0;
        let flyout = Window::create("QuotraFlyoutClass", Some(flyout_wnd_proc), 376, 260, false)?;
        let flyout_hwnd = flyout.0;
        let quickview = Window::create(
            "QuotraQuickViewClass",
            Some(quickview_wnd_proc),
            260,
            110,
            true,
        )?;
        let quickview_hwnd = quickview.0;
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
        let refresh = Arc::new(Refresh::new(
            config.refresh_interval_secs,
            config.history_enabled,
        ));
        let endpoint = Endpoint::new(pill_hwnd);
        let initial_view = if config.onboarding_done {
            FlyoutView::Overview
        } else {
            FlyoutView::Welcome
        };

        let (writer, io_thread) = Writer::start(history.clone(), endpoint.clone())
            .map_err(|_| windows::core::Error::from_win32())?;
        let mut state = SharedState {
            writer: writer.clone(),
            quotas: quotas.clone(),
            history: history.clone(),
            update_state,
            refresh: refresh.clone(),
            endpoint: endpoint.clone(),
            config,
            pending_save: false,
            hotkey_registered: false,
            renderer: std::rc::Rc::new(Renderer::new()),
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
            pill_metrics: None,
            animation: Animation {
                view_slide_dir: 1,
                tween_from: cached,
                ..Default::default()
            },
            backup_note: None,
        };

        sync_hotkey(&mut state);
        APP.with(|cell| {
            *cell.borrow_mut() = Some(state);
        });

        redraw_pill();
        if SetTimer(pill_hwnd, TIMER_SYNC_ID, 1000, None) == 0 {
            APP.with(|c| c.take());
            return Err(windows::core::Error::from_win32());
        }

        let shell_hooks = shell_events::Hooks::install(pill_hwnd);
        let poll_thread = spawn_poller(endpoint.clone(), quotas, writer, refresh.clone());
        if poll_thread.is_err() {
            eprintln!("Poll worker unavailable");
        }

        let mut msg = MSG::default();
        let result = loop {
            match GetMessageW(&mut msg, None, 0, 0).0 {
                -1 => break Err(windows::core::Error::from_win32()),
                0 => break Ok(()),
                _ => {}
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        };
        drop(shell_hooks);
        endpoint.close();
        refresh.stop();
        APP.with(|c| c.take());
        if let Ok(thread) = poll_thread {
            if thread.join().is_err() {
                eprintln!("Poll worker failed");
            }
        }
        if io_thread.join().is_err() {
            eprintln!("Storage worker failed");
        }
        result
    }
}

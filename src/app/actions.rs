use super::*;

// Save only after releasing the UI borrow. A failed write must not roll back
// already applied native state (hotkeys, autostart).
fn edit(change: impl FnOnce(&mut SharedState)) {
    let pending = APP.with(|cell| {
        let Ok(mut state) = cell.try_borrow_mut() else {
            eprintln!("Reentrant action rejected");
            return None;
        };
        let app = state.as_mut()?;
        change(app);
        std::mem::take(&mut app.pending_save).then(|| app.config.clone())
    });
    if let Some(config) = pending {
        if config.save().is_err() {
            eprintln!("Configuration persistence failed");
        }
    }
}
pub(super) fn trigger_refresh() {
    APP.with(|cell| {
        if let Ok(b) = cell.try_borrow() {
            if let Some(app) = b.as_ref() {
                app.refresh.wake.notify_one();
            }
        }
    });
}

pub(super) fn handle_flyout_action(action: FlyoutAction) {
    match action {
        FlyoutAction::Refresh => trigger_refresh(),
        FlyoutAction::TogglePin => {
            edit(|app| {
                app.config.pinned = !app.config.pinned;
                app.pending_save = true;
            });
            redraw_flyout();
        }
        FlyoutAction::ToggleSettings => {
            edit(|app| {
                let to_overview = matches!(app.view, FlyoutView::Settings(_));
                app.view = if to_overview {
                    FlyoutView::Overview
                } else {
                    FlyoutView::Settings(SettingsTab::Appearance)
                };
                app.animation.view_slide_dir = if to_overview { -1 } else { 1 };
                app.animation.view_changed_at = Some(std::time::Instant::now());
                app.flyout_hover = None;
                app.backup_note = None;
            });
            redraw_flyout();
            ensure_anim_timer();
        }
        FlyoutAction::SettingsTab(tab) => {
            edit(|app| {
                app.view = FlyoutView::Settings(tab);
                app.flyout_hover = None;
                app.backup_note = None;
            });
            redraw_flyout();
        }
        FlyoutAction::FinishOnboarding => {
            edit(|app| {
                app.config.onboarding_done = true;
                app.pending_save = true;
                app.view = FlyoutView::Overview;
                app.animation.view_slide_dir = 1;
                app.animation.view_changed_at = Some(std::time::Instant::now());
                app.flyout_hover = None;
            });
            redraw_pill();
            redraw_flyout();
            ensure_anim_timer();
        }
        FlyoutAction::BackToOverview => {
            edit(|app| {
                app.view = FlyoutView::Overview;
                app.animation.view_slide_dir = -1;
                app.animation.view_changed_at = Some(std::time::Instant::now());
                app.flyout_hover = None;
            });
            redraw_flyout();
            ensure_anim_timer();
        }
        FlyoutAction::OpenProvider(pid) => {
            edit(|app| {
                app.view = FlyoutView::ProviderDetail(pid, 24);
                app.animation.view_slide_dir = 1;
                app.animation.view_changed_at = Some(std::time::Instant::now());
                app.flyout_hover = None;
            });
            redraw_flyout();
            ensure_anim_timer();
        }
        FlyoutAction::DetailRange(pid, hours) => {
            edit(|app| {
                app.view = FlyoutView::ProviderDetail(pid, hours);
                app.flyout_hover = None;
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
            edit(|app| {
                let next = !app.config.autostart;
                if set_autostart(next) {
                    app.config.autostart = next;
                    app.pending_save = true;
                }
            });
            redraw_flyout();
        }
        FlyoutAction::OpenStylePicker => {
            edit(|app| {
                let idx = crate::ui::theme::StylePreset::ALL
                    .iter()
                    .position(|p| *p == app.config.style_preset)
                    .unwrap_or(1);
                app.view = FlyoutView::StylePicker(idx / 8);
                app.flyout_hover = None;
            });
            redraw_flyout();
        }
        FlyoutAction::SelectStylePreset(preset) => {
            edit(|app| {
                app.config.style_preset = preset;
                app.pending_save = true;
            });
            redraw_pill();
            redraw_flyout();
        }
        FlyoutAction::StylePickerPage(page) => {
            edit(|app| {
                app.view = FlyoutView::StylePicker(page);
                app.flyout_hover = None;
            });
            redraw_flyout();
        }
        FlyoutAction::CycleTheme => {
            edit(|app| {
                app.config.cycle_theme_mode();
                app.pending_save = true;
            });
            redraw_pill();
            redraw_flyout();
        }
        FlyoutAction::CycleAccent => {
            edit(|app| {
                app.config.accent_override = app.config.accent_override.next();
                app.pending_save = true;
            });
            redraw_pill();
            redraw_flyout();
        }
        FlyoutAction::CycleRadius => {
            edit(|app| {
                app.config.radius_override = app.config.radius_override.next();
                app.pending_save = true;
            });
            redraw_pill();
            redraw_flyout();
        }
        FlyoutAction::CycleDisplayMode => {
            edit(|app| {
                app.config.cycle_display_mode();
                app.pending_save = true;
            });
            redraw_pill();
            redraw_flyout();
        }
        FlyoutAction::CycleInterval => {
            edit(|app| {
                app.config.cycle_refresh_interval();
                app.refresh
                    .interval
                    .store(app.config.refresh_interval_secs, Ordering::Relaxed);
                app.refresh.wake.notify_one();
                app.pending_save = true;
            });
            redraw_flyout();
        }
        FlyoutAction::ToggleHistory => {
            edit(|app| {
                app.config.history_enabled = !app.config.history_enabled;
                app.refresh
                    .history_enabled
                    .store(app.config.history_enabled, Ordering::Relaxed);
                app.pending_save = true;
            });
            redraw_flyout();
        }
        FlyoutAction::ClearHistory => {
            edit(|app| {
                if UsageHistory::update(&app.history, UsageHistory::clear).is_err() {
                    eprintln!("History clear failed");
                }
            });
            redraw_flyout();
        }
        FlyoutAction::CycleLanguage => {
            edit(|app| {
                app.config.language = app.config.language.next();
                app.pending_save = true;
            });
            redraw_pill();
            redraw_flyout();
        }
        FlyoutAction::ToggleNotifications => {
            edit(|app| {
                app.config.notifications_enabled = !app.config.notifications_enabled;
                app.pending_save = true;
            });
            redraw_flyout();
        }
        FlyoutAction::ToggleQuietMode => {
            edit(|app| {
                app.config.quiet_mode = !app.config.quiet_mode;
                app.pending_save = true;
            });
            redraw_flyout();
        }
        FlyoutAction::ToggleQuickView => {
            edit(|app| {
                app.config.quickview_enabled = !app.config.quickview_enabled;
                app.pending_save = true;
            });
            redraw_flyout();
        }
        FlyoutAction::CyclePanelOpacity => {
            edit(|app| {
                app.config.cycle_panel_opacity();
                app.pending_save = true;
            });
            redraw_flyout();
        }
        FlyoutAction::ToggleBoldNumbers => {
            edit(|app| {
                app.config.bold_numbers = !app.config.bold_numbers;
                app.pending_save = true;
            });
            redraw_flyout();
        }
        FlyoutAction::OffsetReset => {
            edit(|app| {
                app.config.x_offset = 0;
                app.pending_save = true;
            });
            redraw_pill();
            redraw_flyout();
        }
        FlyoutAction::ExportHistoryCsv => {
            edit(|app| {
                let ok = app
                    .history
                    .read()
                    .ok()
                    .map(|h| h.clone())
                    .and_then(|h| h.export_csv(CodexProvider::current_scope().as_deref()))
                    .is_some();
                if ok {
                    app.backup_note = Some(if app.config.language == crate::i18n::Lang::Uk {
                        "CSV збережено у Downloads".into()
                    } else {
                        "CSV saved to Downloads".into()
                    });
                }
            });
            redraw_flyout();
        }
        FlyoutAction::ResetSettings => {
            edit(|app| {
                app.config.reset_to_defaults();
                app.refresh
                    .interval
                    .store(app.config.refresh_interval_secs, Ordering::Relaxed);
                app.refresh
                    .history_enabled
                    .store(app.config.history_enabled, Ordering::Relaxed);
                app.backup_note = Some(if app.config.language == crate::i18n::Lang::Uk {
                    "Налаштування скинуто".into()
                } else {
                    "Settings reset".into()
                });
                sync_hotkey(app);
                app.pending_save = true;
                app.refresh.wake.notify_one();
            });
            redraw_pill();
            redraw_flyout();
        }
        FlyoutAction::OpenRepo => {
            open_url("https://github.com/Kokos96/QUOTRA");
        }
        FlyoutAction::ToggleHotkey => {
            edit(|app| {
                app.config.hotkey_enabled = !app.hotkey_registered;
                app.backup_note = None;
                sync_hotkey(app);
                if app.config.hotkey_enabled == app.hotkey_registered {
                    app.pending_save = true;
                } else {
                    app.config.hotkey_enabled = app.hotkey_registered;
                }
            });
            redraw_flyout();
        }
        FlyoutAction::SwapProviders => {
            edit(|app| {
                app.config.swap_providers = !app.config.swap_providers;
                app.pending_save = true;
            });
            redraw_pill();
            redraw_flyout();
        }
        FlyoutAction::ToggleProvider(pid) => {
            edit(|app| {
                match pid.as_str() {
                    "codex" => app.config.show_codex = !app.config.show_codex,
                    "antigravity" => app.config.show_antigravity = !app.config.show_antigravity,
                    _ => {}
                }
                if !app.config.show_codex && !app.config.show_antigravity {
                    app.config.show_codex = true;
                }
                app.pending_save = true;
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
                Some((app.endpoint.clone(), app.update_state.clone(), cur))
            });
            if let Some((endpoint, upd_arc, cur)) = info {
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
                        endpoint.post(WM_APP_UPDATE_CHECKED);
                    });
                }
            }
        }
        FlyoutAction::ExportBackup => {
            edit(|app| {
                if app.config.export_backup().is_some() {
                    app.backup_note = Some(if app.config.language == crate::i18n::Lang::Uk {
                        "Бекап збережено у Downloads".into()
                    } else {
                        "Backup saved to Downloads".into()
                    });
                }
            });
            redraw_flyout();
        }
        FlyoutAction::OffsetMinus => {
            edit(|app| {
                app.config.x_offset = (app.config.x_offset - 4).max(-200);
                app.pending_save = true;
            });
            redraw_pill();
            redraw_flyout();
        }
        FlyoutAction::OffsetPlus => {
            edit(|app| {
                app.config.x_offset = (app.config.x_offset + 4).min(200);
                app.pending_save = true;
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

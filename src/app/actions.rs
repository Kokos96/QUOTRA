use super::*;

pub(super) fn trigger_refresh() {
    APP.with(|cell| {
        if let Ok(b) = cell.try_borrow() {
            if let Some(app) = b.as_ref() {
                app.refresh_notify.notify_one();
            }
        }
    });
}

pub(super) fn handle_flyout_action(action: FlyoutAction) {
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
                        if UsageHistory::update(&app.history, UsageHistory::clear).is_err() {
                            eprintln!("History clear failed");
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
                            .map(|h| h.clone())
                            .and_then(|h| h.export_csv(CodexProvider::current_scope().as_deref()))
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

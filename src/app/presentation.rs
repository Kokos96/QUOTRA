use super::*;

pub(super) fn current_pill_interaction(app: &SharedState) -> PillInteraction {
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

pub(super) fn interpolate_quotas(from: &[QuotaInfo], to: &[QuotaInfo], t: f32) -> Vec<QuotaInfo> {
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

pub(super) fn show_quickview() {
    let prepared = APP.with(|cell| {
        let Ok(mut b) = cell.try_borrow_mut() else {
            return None;
        };
        let app = b.as_mut()?;
        if app.flyout_open || !app.pill_hovered || !app.config.quickview_enabled {
            return None;
        }
        let anchor = app.last_anchor?;
        let filtered = app.visible_quotas();
        let renderer = app.renderer.clone();
        let config = app.config.clone();
        drop(b);
        let (pm, x, y) = prepare_quickview(&renderer, &filtered, &config, &anchor)?;
        let mut state = cell.try_borrow_mut().ok()?;
        let app = state.as_mut()?;
        if app.flyout_open || !app.pill_hovered || !app.config.quickview_enabled {
            return None;
        }
        app.quickview_open = true;
        Some((app.quickview_hwnd, pm, x, y))
    });
    if let Some((hwnd, pm, x, y)) = prepared {
        apply_quickview(hwnd, &pm, x, y, 250);
        // SAFETY: the UI thread owns this window and no APP borrow spans dispatch.
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
    }
}

pub(super) fn hide_quickview() {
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
        // SAFETY: the UI thread owns this window and no APP borrow spans dispatch.
        unsafe {
            let _ = ShowWindow(h, SW_HIDE);
        }
    }
}

// Keep the one-second shell and theme checks. Content changes and
// Explorer restarts still invalidate the pill immediately via redraw_pill.
pub(super) fn sync_pill() {
    let previous = APP.with(|cell| {
        let b = cell.try_borrow().ok()?;
        let app = b.as_ref()?;
        Some((
            app.last_anchor?,
            app.pill_metrics?,
            app.config.x_offset,
            app.pill_hwnd,
        ))
    });
    if let Some((anchor, (width, light), offset, hwnd)) = previous {
        if crate::ui::taskbar::win::compute_anchor(width, offset) == Some(anchor)
            && (!anchor.visible || crate::ui::theme::system_taskbar_uses_light_theme() == light)
        {
            crate::ui::taskbar::win::reconcile(hwnd, anchor);
            return;
        }
    }
    redraw_pill();
}

pub(super) fn redraw_pill() {
    let prepared = APP.with(|cell| {
        let Ok(mut borrow) = cell.try_borrow_mut() else {
            return None;
        };
        let app = borrow.as_mut()?;
        let snapshot = app.visible_quotas();
        let interaction = current_pill_interaction(app);
        let renderer = app.renderer.clone();
        let config = app.config.clone();
        app.pill_metrics = None;
        drop(borrow);
        let Some(frame) = prepare_taskbar_pill(&renderer, &snapshot, &config, interaction) else {
            let hwnd = cell.try_borrow_mut().ok().and_then(|mut b| {
                let app = b.as_mut()?;
                app.last_anchor = None;
                Some(app.pill_hwnd)
            });
            if let Some(hwnd) = hwnd {
                crate::ui::taskbar::win::hide_pill(hwnd);
            }
            return None;
        };
        let mut state = cell.try_borrow_mut().ok()?;
        let app = state.as_mut()?;
        app.last_anchor = Some(frame.anchor);
        app.pill_metrics = Some((frame.width_dip, frame.light));
        Some((app.pill_hwnd, frame.anchor, frame.pixmap))
    });

    if let Some((hwnd, anchor, pixmap)) = prepared {
        if !apply_taskbar_pill(hwnd, anchor, pixmap) {
            APP.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(app) = b.as_mut() {
                        app.pill_metrics = None;
                    }
                }
            });
        }
    }
}

pub(super) fn ensure_anim_timer() {
    let hwnd = APP.with(|cell| {
        let Ok(mut b) = cell.try_borrow_mut() else {
            return None;
        };
        let app = b.as_mut()?;
        if app.animation.set_running(true) {
            return Some(app.pill_hwnd);
        }
        None
    });
    if let Some(h) = hwnd {
        // SAFETY: the UI thread owns this window and no APP borrow spans dispatch.
        unsafe {
            if SetTimer(h, TIMER_ANIM_ID, 16, None) == 0 {
                stop_anim_timer();
            }
        }
    }
}

pub(super) fn stop_anim_timer() {
    let hwnd = APP.with(|cell| {
        let Ok(mut b) = cell.try_borrow_mut() else {
            return None;
        };
        let app = b.as_mut()?;
        if app.animation.set_running(false) {
            return Some(app.pill_hwnd);
        }
        None
    });
    if let Some(h) = hwnd {
        // SAFETY: the UI thread owns this window and no APP borrow spans dispatch.
        unsafe {
            let _ = KillTimer(h, TIMER_ANIM_ID);
        }
    }
}

pub(super) fn redraw_flyout() {
    let prepared = APP.with(|cell| {
        let Ok(mut borrow) = cell.try_borrow_mut() else {
            return None;
        };
        let app = borrow.as_mut()?;
        if !app.flyout_open {
            return None;
        }
        let anchor = app.last_anchor?;
        let filtered = app.visible_quotas();
        let snapshot = if let Some(ts) = app.animation.tween_started_at {
            let p = (ts.elapsed().as_secs_f32() / 0.22).clamp(0.0, 1.0);
            if p >= 1.0 {
                app.animation.tween_started_at = None;
                app.animation.tween_from = filtered.clone();
                filtered
            } else {
                interpolate_quotas(&app.animation.tween_from, &filtered, p)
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
        let is_ref = app.refresh.active();

        // Smooth 180ms ease-out-cubic open slide + fade
        let (mut alpha, slide_y) = if let Some(t0) = app.animation.flyout_opened_at {
            let p = (t0.elapsed().as_secs_f32() / 0.18).clamp(0.0, 1.0);
            let ease = 1.0 - (1.0 - p).powi(3);
            if p >= 1.0 {
                app.animation.flyout_opened_at = None;
            }
            let a = (ease * 255.0).round() as u8;
            let dy = ((1.0 - ease) * 12.0 * anchor.dpi_scale).round() as i32;
            (a, dy)
        } else {
            (255u8, 0i32)
        };

        // Smooth 150ms horizontal screen transition slide + fade
        let slide_x = if let Some(tv) = app.animation.view_changed_at {
            let p = (tv.elapsed().as_secs_f32() / 0.15).clamp(0.0, 1.0);
            let ease = 1.0 - (1.0 - p).powi(3);
            if p >= 1.0 {
                app.animation.view_changed_at = None;
            }
            alpha = alpha.min(((0.45 + 0.55 * ease) * 255.0).round() as u8);
            ((1.0 - ease) * 14.0 * anchor.dpi_scale * app.animation.view_slide_dir as f32).round()
                as i32
        } else {
            0
        };

        // Show actual registration without overwriting the preference on startup conflicts.
        let mut displayed_config = app.config.clone();
        displayed_config.hotkey_enabled = app.hotkey_registered;
        let renderer = app.renderer.clone();
        let view = app.view.clone();
        let hover = app.flyout_hover.clone();
        let pressed = app.flyout_pressed.clone();
        let note = app.backup_note.clone();
        let angle = app.animation.refresh_angle;
        drop(borrow);
        let (pm_pos, layout) = prepare_flyout(
            &renderer,
            &snapshot,
            &hist_snap,
            &displayed_config,
            &anchor,
            &view,
            is_ref,
            hover.as_ref(),
            pressed.as_ref(),
            &upd_snap,
            note.as_deref(),
            angle,
            slide_x,
            slide_y,
        );
        let mut state = cell.try_borrow_mut().ok()?;
        let app = state.as_mut()?;
        if !app.flyout_open || app.view != view {
            return None;
        }
        app.flyout_layout = layout;
        pm_pos.map(|(pm, x, y)| (app.flyout_hwnd, pm, x, y, alpha))
    });

    if let Some((hwnd, pm, x, y, alpha)) = prepared {
        apply_flyout(hwnd, &pm, x, y, alpha);
    }
}

pub(super) fn toggle_flyout() {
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
            app.animation.flyout_opened_at = Some(std::time::Instant::now());
            // Subtle bar grow animation from 75% of current values on open!
            let mut zeroed = app.visible_quotas();
            for q in &mut zeroed {
                for w in &mut q.windows {
                    w.remaining_percent *= 0.65;
                }
            }
            app.animation.tween_from = zeroed;
            app.animation.tween_started_at = Some(std::time::Instant::now());
        } else {
            app.animation.flyout_opened_at = None;
            app.animation.view_changed_at = None;
            app.animation.tween_started_at = None;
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
            // SAFETY: the UI thread owns this window and no APP borrow spans dispatch.
            unsafe {
                let _ = ShowWindow(hwnd, SW_SHOW);
                let _ = SetForegroundWindow(hwnd);
            }
        }
    } else {
        hide_flyout(true);
    }
}

pub(super) fn hide_flyout(force: bool) {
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
        // SAFETY: the UI thread owns this window and no APP borrow spans dispatch.
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
        redraw_pill();
    }
}

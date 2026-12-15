#[cfg(windows)]
pub mod win {
    use crate::config::{AppConfig, DisplayMode};
    use crate::providers::QuotaInfo;
    use crate::ui::render::{
        fill_circle, fill_rounded_rect, format_reset_time, percent_color, stroke_rounded_rect,
        update_layered_window_from_pixmap, RectF, Renderer,
    };
    use crate::ui::taskbar::win::TaskbarAnchor;
    use chrono::Local;
    use tiny_skia::{Color, Pixmap};
    use windows::Win32::Foundation::HWND;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum FlyoutAction {
        Refresh,
        ToggleSettings,
        ToggleAutostart,
        ToggleDisplayMode,
        CycleInterval,
        OffsetMinus,
        OffsetPlus,
        Quit,
    }

    #[derive(Default)]
    pub struct FlyoutLayout {
        pub buttons: Vec<(RectF, FlyoutAction)>,
        pub width: i32,
        pub height: i32,
    }

    impl FlyoutLayout {
        pub fn hit_test(&self, px: f32, py: f32) -> Option<FlyoutAction> {
            self.buttons
                .iter()
                .find(|(r, _)| r.contains(px, py))
                .map(|(_, a)| *a)
        }
    }

    pub fn render_flyout(
        hwnd: HWND,
        renderer: &Renderer,
        quotas: &[QuotaInfo],
        config: &AppConfig,
        anchor: &TaskbarAnchor,
        show_settings: bool,
        refreshing: bool,
        hover_action: Option<FlyoutAction>,
    ) -> FlyoutLayout {
        let s = anchor.dpi_scale;
        let width_dip = 324.0_f32;

        // Calculate dynamic height based on content
        let height_dip = if show_settings {
            286.0_f32
        } else {
            let mut h = 54.0_f32; // header + top padding
            for q in quotas {
                if q.windows.is_empty() {
                    h += 66.0;
                } else {
                    h += 38.0 + (q.windows.len() as f32) * 44.0 + 10.0;
                }
                h += 8.0; // card gap
            }
            if quotas.is_empty() {
                h += 68.0;
            }
            h += 34.0; // footer
            h.max(170.0)
        };

        let w = (width_dip * s).round() as u32;
        let h = (height_dip * s).round() as u32;

        let mut layout = FlyoutLayout {
            buttons: Vec::new(),
            width: w as i32,
            height: h as i32,
        };

        let Some(mut pixmap) = Pixmap::new(w, h) else {
            return layout;
        };

        let wf = w as f32;
        let hf = h as f32;
        let pad = 14.0 * s;

        // Outer panel background (Windows 11 dark flyout style)
        fill_rounded_rect(
            &mut pixmap,
            1.0,
            1.0,
            wf - 2.0,
            hf - 2.0,
            12.0 * s,
            Color::from_rgba8(24, 24, 29, 248),
        );
        stroke_rounded_rect(
            &mut pixmap,
            1.0,
            1.0,
            wf - 2.0,
            hf - 2.0,
            12.0 * s,
            1.0 * s,
            Color::from_rgba8(62, 62, 74, 220),
        );

        // Header
        let logo_sz = (18.0 * s).round() as u32;
        renderer.draw_logo(&mut pixmap, pad.round() as i32, (14.0 * s).round() as i32, logo_sz);
        renderer.draw_text(
            &mut pixmap,
            "QUOTRA",
            pad + logo_sz as f32 + 8.0 * s,
            13.0 * s,
            14.5 * s,
            Color::from_rgba8(248, 248, 252, 255),
            true,
        );

        // Status dot next to title
        let title_w = renderer.measure_text("QUOTRA", 14.5 * s, true);
        let dot_color = if refreshing {
            Color::from_rgba8(96, 165, 250, 255)
        } else {
            Color::from_rgba8(61, 214, 140, 255)
        };
        fill_circle(
            &mut pixmap,
            pad + logo_sz as f32 + 8.0 * s + title_w + 9.0 * s,
            22.5 * s,
            3.2 * s,
            dot_color,
        );

        // Header buttons: Settings & Refresh
        let btn_sz = 26.0 * s;
        let settings_rect = RectF {
            x: wf - pad - btn_sz,
            y: 10.0 * s,
            w: btn_sz,
            h: btn_sz,
        };
        let refresh_rect = RectF {
            x: settings_rect.x - 6.0 * s - btn_sz,
            y: 10.0 * s,
            w: btn_sz,
            h: btn_sz,
        };

        draw_icon_button(
            &mut pixmap,
            renderer,
            refresh_rect,
            "↻",
            s,
            hover_action == Some(FlyoutAction::Refresh),
            false,
        );
        draw_icon_button(
            &mut pixmap,
            renderer,
            settings_rect,
            if show_settings { "←" } else { "⚙" },
            s,
            hover_action == Some(FlyoutAction::ToggleSettings),
            show_settings,
        );
        layout.buttons.push((refresh_rect, FlyoutAction::Refresh));
        layout
            .buttons
            .push((settings_rect, FlyoutAction::ToggleSettings));

        let mut y = 48.0 * s;

        if show_settings {
            y = render_settings_view(
                &mut pixmap,
                renderer,
                config,
                &mut layout,
                pad,
                y,
                wf - pad * 2.0,
                s,
                hover_action,
            );
            let _ = y;
        } else {
            if quotas.is_empty() {
                fill_rounded_rect(
                    &mut pixmap,
                    pad,
                    y,
                    wf - pad * 2.0,
                    56.0 * s,
                    8.0 * s,
                    Color::from_rgba8(34, 34, 42, 255),
                );
                renderer.draw_text(
                    &mut pixmap,
                    "Отримання даних...",
                    pad + 12.0 * s,
                    y + 19.0 * s,
                    13.0 * s,
                    Color::from_rgba8(170, 170, 185, 255),
                    false,
                );
            } else {
                for q in quotas {
                    let card_h = if q.windows.is_empty() {
                        66.0 * s
                    } else {
                        (38.0 + (q.windows.len() as f32) * 44.0 + 10.0) * s
                    };

                    fill_rounded_rect(
                        &mut pixmap,
                        pad,
                        y,
                        wf - pad * 2.0,
                        card_h,
                        9.0 * s,
                        Color::from_rgba8(35, 35, 43, 255),
                    );
                    stroke_rounded_rect(
                        &mut pixmap,
                        pad,
                        y,
                        wf - pad * 2.0,
                        card_h,
                        9.0 * s,
                        1.0,
                        Color::from_rgba8(52, 52, 64, 220),
                    );

                    let cx = pad + 12.0 * s;
                    let cw = wf - pad * 2.0 - 24.0 * s;
                    let mut cy = y + 10.0 * s;

                    // Provider title + optional plan badge
                    renderer.draw_text(
                        &mut pixmap,
                        &q.provider_name,
                        cx,
                        cy,
                        13.5 * s,
                        Color::from_rgba8(242, 242, 248, 255),
                        true,
                    );
                    if let Some(plan) = &q.plan {
                        let nw = renderer.measure_text(&q.provider_name, 13.5 * s, true);
                        let bx = cx + nw + 7.0 * s;
                        let pw = renderer.measure_text(plan, 10.5 * s, true) + 10.0 * s;
                        fill_rounded_rect(
                            &mut pixmap,
                            bx,
                            cy + 1.5 * s,
                            pw,
                            16.0 * s,
                            4.0 * s,
                            Color::from_rgba8(58, 58, 76, 255),
                        );
                        renderer.draw_text(
                            &mut pixmap,
                            plan,
                            bx + 5.0 * s,
                            cy + 2.5 * s,
                            10.5 * s,
                            Color::from_rgba8(205, 210, 230, 255),
                            true,
                        );
                    }

                    cy += 24.0 * s;

                    if q.windows.is_empty() {
                        let note = q
                            .status_note
                            .as_deref()
                            .unwrap_or("Немає даних");
                        let note_color = if q.is_error {
                            Color::from_rgba8(245, 130, 130, 255)
                        } else {
                            Color::from_rgba8(152, 154, 168, 255)
                        };
                        renderer.draw_text(
                            &mut pixmap,
                            note,
                            cx,
                            cy + 2.0 * s,
                            11.5 * s,
                            note_color,
                            false,
                        );
                    } else {
                        for win in &q.windows {
                            // Window label + %
                            renderer.draw_text(
                                &mut pixmap,
                                &win.label,
                                cx,
                                cy,
                                11.5 * s,
                                Color::from_rgba8(180, 182, 196, 255),
                                false,
                            );
                            let pct_str = format!("{:.0}%", win.remaining_percent);
                            let pct_w = renderer.measure_text(&pct_str, 12.0 * s, true);
                            renderer.draw_text(
                                &mut pixmap,
                                &pct_str,
                                cx + cw - pct_w,
                                cy - 0.5 * s,
                                12.0 * s,
                                Color::from_rgba8(245, 245, 250, 255),
                                true,
                            );

                            // Progress bar
                            let bar_y = cy + 16.5 * s;
                            let bar_h = 5.5 * s;
                            fill_rounded_rect(
                                &mut pixmap,
                                cx,
                                bar_y,
                                cw,
                                bar_h,
                                bar_h * 0.5,
                                Color::from_rgba8(54, 54, 66, 255),
                            );
                            let frac = (win.remaining_percent / 100.0).clamp(0.0, 1.0);
                            if frac > 0.01 {
                                fill_rounded_rect(
                                    &mut pixmap,
                                    cx,
                                    bar_y,
                                    (cw * frac).max(bar_h),
                                    bar_h,
                                    bar_h * 0.5,
                                    percent_color(win.remaining_percent),
                                );
                            }

                            // Reset timer
                            let reset_str = format!("Скидання: {}", format_reset_time(win.reset_at));
                            renderer.draw_text(
                                &mut pixmap,
                                &reset_str,
                                cx,
                                bar_y + 8.5 * s,
                                10.5 * s,
                                Color::from_rgba8(136, 138, 152, 255),
                                false,
                            );

                            cy += 44.0 * s;
                        }
                    }

                    y += card_h + 8.0 * s;
                }
            }

            // Footer: last updated
            let updated_str = quotas
                .first()
                .map(|q| {
                    let local_dt = q.last_updated.with_timezone(&Local);
                    format!("Оновлено о {}", local_dt.format("%H:%M:%S"))
                })
                .unwrap_or_else(|| "Очікування синхронізації...".to_string());

            renderer.draw_text(
                &mut pixmap,
                &updated_str,
                pad + 2.0 * s,
                hf - 25.0 * s,
                11.0 * s,
                Color::from_rgba8(126, 128, 142, 255),
                false,
            );
        }

        // Position flyout directly above the taskbar pill, clamped inside right screen edge
        let x = (anchor.x + anchor.width - w as i32).max(8);
        let y_pos = (anchor.taskbar_top - h as i32 - (10.0 * s).round() as i32).max(8);

        update_layered_window_from_pixmap(hwnd, &pixmap, x, y_pos);
        layout
    }

    fn draw_icon_button(
        pixmap: &mut Pixmap,
        renderer: &Renderer,
        rect: RectF,
        icon: &str,
        s: f32,
        hovered: bool,
        active: bool,
    ) {
        let bg = if active {
            Color::from_rgba8(68, 70, 88, 255)
        } else if hovered {
            Color::from_rgba8(52, 54, 66, 255)
        } else {
            Color::from_rgba8(38, 38, 46, 255)
        };
        fill_rounded_rect(pixmap, rect.x, rect.y, rect.w, rect.h, 6.0 * s, bg);
        let tw = renderer.measure_text(icon, 13.5 * s, false);
        renderer.draw_text(
            pixmap,
            icon,
            rect.x + (rect.w - tw) * 0.5,
            rect.y + 4.5 * s,
            13.5 * s,
            Color::from_rgba8(230, 232, 240, 255),
            false,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn render_settings_view(
        pixmap: &mut Pixmap,
        renderer: &Renderer,
        config: &AppConfig,
        layout: &mut FlyoutLayout,
        x: f32,
        mut y: f32,
        w: f32,
        s: f32,
        hover_action: Option<FlyoutAction>,
    ) -> f32 {
        let row_h = 38.0 * s;

        // 1. Autostart
        let r1 = RectF { x, y, w, h: row_h };
        draw_setting_row(
            pixmap,
            renderer,
            r1,
            "Автозапуск з Windows",
            if config.autostart { "Увімк" } else { "Вимк" },
            config.autostart,
            s,
            hover_action == Some(FlyoutAction::ToggleAutostart),
        );
        layout.buttons.push((r1, FlyoutAction::ToggleAutostart));
        y += row_h + 7.0 * s;

        // 2. Display Mode
        let r2 = RectF { x, y, w, h: row_h };
        let mode_label = match config.display_mode {
            DisplayMode::Compact => "Компактний",
            DisplayMode::Multi => "Детальний",
        };
        draw_setting_row(
            pixmap,
            renderer,
            r2,
            "Вигляд у панелі",
            mode_label,
            true,
            s,
            hover_action == Some(FlyoutAction::ToggleDisplayMode),
        );
        layout.buttons.push((r2, FlyoutAction::ToggleDisplayMode));
        y += row_h + 7.0 * s;

        // 3. Refresh interval
        let r3 = RectF { x, y, w, h: row_h };
        let int_label = format!("{} хв", config.refresh_interval_secs / 60);
        draw_setting_row(
            pixmap,
            renderer,
            r3,
            "Оновлення кожні",
            &int_label,
            true,
            s,
            hover_action == Some(FlyoutAction::CycleInterval),
        );
        layout.buttons.push((r3, FlyoutAction::CycleInterval));
        y += row_h + 7.0 * s;

        // 4. X offset
        fill_rounded_rect(
            pixmap,
            x,
            y,
            w,
            row_h,
            8.0 * s,
            Color::from_rgba8(35, 35, 43, 255),
        );
        renderer.draw_text(
            pixmap,
            "Зміщення в барі",
            x + 12.0 * s,
            y + 11.0 * s,
            12.5 * s,
            Color::from_rgba8(228, 230, 238, 255),
            false,
        );
        let btn_w = 24.0 * s;
        let btn_h = 24.0 * s;
        let plus_rect = RectF {
            x: x + w - 10.0 * s - btn_w,
            y: y + (row_h - btn_h) * 0.5,
            w: btn_w,
            h: btn_h,
        };
        let minus_rect = RectF {
            x: plus_rect.x - 44.0 * s - btn_w,
            y: plus_rect.y,
            w: btn_w,
            h: btn_h,
        };
        draw_icon_button(
            pixmap,
            renderer,
            minus_rect,
            "−",
            s,
            hover_action == Some(FlyoutAction::OffsetMinus),
            false,
        );
        draw_icon_button(
            pixmap,
            renderer,
            plus_rect,
            "+",
            s,
            hover_action == Some(FlyoutAction::OffsetPlus),
            false,
        );
        let off_str = format!("{}px", config.x_offset);
        let ow = renderer.measure_text(&off_str, 11.5 * s, true);
        renderer.draw_text(
            pixmap,
            &off_str,
            minus_rect.x + btn_w + (44.0 * s - ow) * 0.5,
            y + 11.5 * s,
            11.5 * s,
            Color::from_rgba8(205, 208, 222, 255),
            true,
        );
        layout.buttons.push((minus_rect, FlyoutAction::OffsetMinus));
        layout.buttons.push((plus_rect, FlyoutAction::OffsetPlus));
        y += row_h + 12.0 * s;

        // 5. Quit button
        let quit_rect = RectF {
            x,
            y,
            w,
            h: 34.0 * s,
        };
        let qbg = if hover_action == Some(FlyoutAction::Quit) {
            Color::from_rgba8(140, 42, 46, 255)
        } else {
            Color::from_rgba8(75, 32, 36, 255)
        };
        fill_rounded_rect(pixmap, quit_rect.x, quit_rect.y, quit_rect.w, quit_rect.h, 8.0 * s, qbg);
        let qt = "Вийти з QUOTRA";
        let qtw = renderer.measure_text(qt, 12.5 * s, true);
        renderer.draw_text(
            pixmap,
            qt,
            quit_rect.x + (quit_rect.w - qtw) * 0.5,
            quit_rect.y + 9.0 * s,
            12.5 * s,
            Color::from_rgba8(252, 225, 225, 255),
            true,
        );
        layout.buttons.push((quit_rect, FlyoutAction::Quit));
        y + 34.0 * s
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_setting_row(
        pixmap: &mut Pixmap,
        renderer: &Renderer,
        rect: RectF,
        title: &str,
        value: &str,
        accent: bool,
        s: f32,
        hovered: bool,
    ) {
        let bg = if hovered {
            Color::from_rgba8(44, 45, 56, 255)
        } else {
            Color::from_rgba8(35, 35, 43, 255)
        };
        fill_rounded_rect(pixmap, rect.x, rect.y, rect.w, rect.h, 8.0 * s, bg);
        renderer.draw_text(
            pixmap,
            title,
            rect.x + 12.0 * s,
            rect.y + 11.0 * s,
            12.5 * s,
            Color::from_rgba8(228, 230, 238, 255),
            false,
        );
        let vw = renderer.measure_text(value, 11.5 * s, true);
        let pill_w = vw + 16.0 * s;
        let pill_h = 22.0 * s;
        let px = rect.x + rect.w - 10.0 * s - pill_w;
        let py = rect.y + (rect.h - pill_h) * 0.5;
        let pill_bg = if accent {
            Color::from_rgba8(48, 120, 88, 255)
        } else {
            Color::from_rgba8(56, 56, 68, 255)
        };
        fill_rounded_rect(pixmap, px, py, pill_w, pill_h, 6.0 * s, pill_bg);
        renderer.draw_text(
            pixmap,
            value,
            px + 8.0 * s,
            py + 4.0 * s,
            11.5 * s,
            Color::from_rgba8(242, 245, 250, 255),
            true,
        );
    }
}

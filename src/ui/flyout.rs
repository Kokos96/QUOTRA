use crate::config::AppConfig;
use crate::history::UsageHistory;
use crate::providers::QuotaInfo;
use crate::ui::render::{
    draw_vector_icon, fill_circle, fill_rounded_rect, format_absolute_reset, format_reset_time,
    stroke_line, stroke_rounded_rect, IconStyle, ProviderIcon, RectF, Renderer, VectorIcon,
};
use crate::ui::theme::{radius, space, BarKind, QuotaLevel, StylePreset, ThemeMode, ThemePalette};
use chrono::Local;
use tiny_skia::{Color, Pixmap};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlyoutView {
    Overview,
    ProviderDetail(String),
    Settings,
    StylePicker(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlyoutAction {
    Refresh,
    TogglePin,
    ToggleSettings,
    BackToOverview,
    OpenProvider(String),
    OpenStylePicker,
    SelectStylePreset(StylePreset),
    StylePickerPage(usize),
    ToggleAutostart,
    CycleTheme,
    CycleDisplayMode,
    CycleInterval,
    ToggleHistory,
    ClearHistory,
    OffsetMinus,
    OffsetPlus,
    Quit,
}

#[derive(Default)]
pub struct FlyoutLayout {
    pub buttons: Vec<(RectF, FlyoutAction)>,
    pub width: u32,
    pub height: u32,
}

impl FlyoutLayout {
    pub fn hit_test(&self, px: f32, py: f32) -> Option<FlyoutAction> {
        // Reverse order so inner/top buttons win over card background
        self.buttons
            .iter()
            .rev()
            .find(|(r, _)| r.contains(px, py))
            .map(|(_, a)| a.clone())
    }
}

#[allow(clippy::too_many_arguments)]
pub fn render_flyout_pixmap(
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    history: &UsageHistory,
    config: &AppConfig,
    palette: &ThemePalette,
    view: &FlyoutView,
    refreshing: bool,
    hover_action: Option<&FlyoutAction>,
    s: f32,
) -> (Option<Pixmap>, FlyoutLayout) {
    render_flyout_pixmap_animated(
        renderer,
        quotas,
        history,
        config,
        palette,
        view,
        refreshing,
        hover_action,
        s,
        0.0,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn render_flyout_pixmap_animated(
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    history: &UsageHistory,
    config: &AppConfig,
    palette: &ThemePalette,
    view: &FlyoutView,
    refreshing: bool,
    hover_action: Option<&FlyoutAction>,
    s: f32,
    refresh_angle: f32,
) -> (Option<Pixmap>, FlyoutLayout) {
    let width_dip = 376.0_f32;
    let critical_alert = find_critical_alert(quotas);

    let height_dip = match view {
        FlyoutView::Overview => {
            let mut h = 58.0_f32; // header
            if critical_alert.is_some() {
                h += 54.0 + space::SM;
            }
            if quotas.is_empty() {
                h += 64.0 + space::SM;
            } else {
                for q in quotas {
                    h += measure_provider_card_dip(q) + space::SM;
                }
            }
            h += 38.0; // footer
            h.clamp(180.0, 560.0)
        }
        FlyoutView::ProviderDetail(pid) => {
            let mut h = 58.0_f32;
            if let Some(q) = quotas.iter().find(|p| p.id == *pid) {
                h += 66.0 + space::SM; // status/source card
                if q.windows.is_empty() {
                    h += 54.0 + space::SM;
                } else {
                    h += (q.windows.len() as f32) * 76.0 + space::SM;
                }
                h += 98.0 + space::MD; // history sparkline card
            } else {
                h += 80.0;
            }
            h.clamp(240.0, 560.0)
        }
        FlyoutView::Settings => 442.0_f32,
        FlyoutView::StylePicker(_) => 438.0_f32,
    };

    let w = (width_dip * s).round() as u32;
    let h = (height_dip * s).round() as u32;
    let mut layout = FlyoutLayout {
        buttons: Vec::new(),
        width: w,
        height: h,
    };

    let Some(mut pixmap) = Pixmap::new(w, h) else {
        return (None, layout);
    };

    let wf = w as f32;
    let hf = h as f32;
    let pad = space::LG * s;
    let content_w = wf - pad * 2.0;

    // Outer Windows 11 panel container
    let panel_r = config.style_preset.panel_radius() * s;
    fill_rounded_rect(&mut pixmap, 1.0, 1.0, wf - 2.0, hf - 2.0, panel_r, palette.bg);
    stroke_rounded_rect(&mut pixmap, 1.0, 1.0, wf - 2.0, hf - 2.0, panel_r, 1.0, palette.border);
    if matches!(config.style_preset, StylePreset::Fluent | StylePreset::QuotraOne) && palette.is_dark {
        stroke_line(
            &mut pixmap,
            panel_r,
            1.5,
            wf - panel_r,
            1.5,
            1.0,
            Color::from_rgba8(255, 255, 255, 36),
        );
    } else if config.style_preset == StylePreset::Signature {
        stroke_line(&mut pixmap, panel_r, 1.5, wf - panel_r, 1.5, 2.0 * s, palette.success);
    }

    let icon_style = IconStyle::from_preset(config.style_preset);

    // Header
    render_header(
        &mut pixmap,
        renderer,
        palette,
        icon_style,
        view,
        quotas,
        config.pinned,
        refreshing,
        refresh_angle,
        hover_action,
        &mut layout,
        pad,
        wf,
        s,
    );

    // Subtle header divider
    stroke_line(
        &mut pixmap,
        pad,
        50.0 * s,
        wf - pad,
        50.0 * s,
        1.0,
        palette.border_subtle,
    );

    let y_start = 58.0 * s;

    match view {
        FlyoutView::Overview => {
            render_overview(
                &mut pixmap,
                renderer,
                quotas,
                config,
                palette,
                critical_alert,
                hover_action,
                &mut layout,
                pad,
                y_start,
                content_w,
                hf,
                s,
            );
        }
        FlyoutView::ProviderDetail(pid) => {
            render_provider_detail(
                &mut pixmap,
                renderer,
                quotas,
                history,
                pid,
                palette,
                pad,
                y_start,
                content_w,
                s,
            );
        }
        FlyoutView::Settings => {
            render_settings(
                &mut pixmap,
                renderer,
                config,
                palette,
                hover_action,
                &mut layout,
                pad,
                y_start,
                content_w,
                hf,
                s,
            );
        }
        FlyoutView::StylePicker(page) => {
            render_style_picker(
                &mut pixmap,
                renderer,
                config,
                palette,
                *page,
                hover_action,
                &mut layout,
                pad,
                y_start,
                content_w,
                hf,
                s,
            );
        }
    }

    (Some(pixmap), layout)
}

#[allow(clippy::too_many_arguments)]
fn render_header(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    palette: &ThemePalette,
    icon_style: IconStyle,
    view: &FlyoutView,
    quotas: &[QuotaInfo],
    pinned: bool,
    refreshing: bool,
    refresh_angle: f32,
    hover_action: Option<&FlyoutAction>,
    layout: &mut FlyoutLayout,
    pad: f32,
    wf: f32,
    s: f32,
) {
    let btn_sz = 28.0 * s;
    let btn_y = 11.0 * s;

    match view {
        FlyoutView::Overview => {
            let logo_sz = (18.0 * s).round() as u32;
            renderer.draw_logo(
                pixmap,
                pad.round() as i32,
                (16.0 * s).round() as i32,
                logo_sz,
                palette.is_dark,
            );
            let title_x = pad + logo_sz as f32 + 8.0 * s;
            renderer.draw_text(
                pixmap,
                "QUOTRA",
                title_x,
                14.5 * s,
                16.0 * s,
                palette.text_primary,
                true,
            );

            // Subtle monitoring status pill
            let title_w = renderer.measure_text("QUOTRA", 16.0 * s, true);
            let status_x = title_x + title_w + 9.0 * s;
            let (dot_col, status_txt) = if refreshing {
                (palette.warning, "Оновлення")
            } else if quotas.iter().any(|q| q.status.is_problem()) {
                (palette.critical, "Увага")
            } else {
                (palette.success, "Активно")
            };
            fill_circle(pixmap, status_x + 3.0 * s, 25.0 * s, 3.0 * s, dot_col);
            renderer.draw_text(
                pixmap,
                status_txt,
                status_x + 9.0 * s,
                18.5 * s,
                11.0 * s,
                palette.text_muted,
                false,
            );
        }
        FlyoutView::ProviderDetail(pid) => {
            let back_rect = RectF {
                x: pad - 2.0 * s,
                y: btn_y,
                w: btn_sz,
                h: btn_sz,
            };
            draw_vec_button_styled(
                pixmap,
                renderer,
                back_rect,
                VectorIcon::Back,
                icon_style,
                palette,
                s,
                hover_action == Some(&FlyoutAction::BackToOverview),
                false,
                0.0,
            );
            layout
                .buttons
                .push((back_rect, FlyoutAction::BackToOverview));

            let name = quotas
                .iter()
                .find(|q| q.id == *pid)
                .map(|q| q.provider_name.as_str())
                .unwrap_or("Деталі");
            renderer.draw_text(
                pixmap,
                name,
                pad + btn_sz + 6.0 * s,
                15.0 * s,
                15.5 * s,
                palette.text_primary,
                true,
            );
        }
        FlyoutView::Settings | FlyoutView::StylePicker(_) => {
            let back_action = if matches!(view, FlyoutView::StylePicker(_)) {
                FlyoutAction::ToggleSettings
            } else {
                FlyoutAction::BackToOverview
            };
            let back_rect = RectF {
                x: pad - 2.0 * s,
                y: btn_y,
                w: btn_sz,
                h: btn_sz,
            };
            draw_vec_button_styled(
                pixmap,
                renderer,
                back_rect,
                VectorIcon::Back,
                icon_style,
                palette,
                s,
                hover_action == Some(&back_action),
                false,
                0.0,
            );
            layout.buttons.push((back_rect, back_action));

            let title = if matches!(view, FlyoutView::StylePicker(_)) {
                "Галерея стилів (23)"
            } else {
                "Налаштування"
            };
            renderer.draw_text(
                pixmap,
                title,
                pad + btn_sz + 6.0 * s,
                15.0 * s,
                15.5 * s,
                palette.text_primary,
                true,
            );
        }
    }

    // Right header actions: Pin, Refresh, Settings
    let settings_rect = RectF {
        x: wf - pad - btn_sz,
        y: btn_y,
        w: btn_sz,
        h: btn_sz,
    };
    let refresh_rect = RectF {
        x: settings_rect.x - 4.0 * s - btn_sz,
        y: btn_y,
        w: btn_sz,
        h: btn_sz,
    };
    let pin_rect = RectF {
        x: refresh_rect.x - 4.0 * s - btn_sz,
        y: btn_y,
        w: btn_sz,
        h: btn_sz,
    };

    draw_vec_button_styled(
        pixmap,
        renderer,
        pin_rect,
        VectorIcon::Pin,
        icon_style,
        palette,
        s,
        hover_action == Some(&FlyoutAction::TogglePin),
        pinned,
        0.0,
    );
    draw_vec_button_styled(
        pixmap,
        renderer,
        refresh_rect,
        VectorIcon::Refresh,
        icon_style,
        palette,
        s,
        hover_action == Some(&FlyoutAction::Refresh),
        refreshing,
        if refreshing { refresh_angle } else { 0.0 },
    );
    draw_vec_button_styled(
        pixmap,
        renderer,
        settings_rect,
        VectorIcon::Settings,
        icon_style,
        palette,
        s,
        hover_action == Some(&FlyoutAction::ToggleSettings),
        *view == FlyoutView::Settings,
        0.0,
    );

    layout.buttons.push((pin_rect, FlyoutAction::TogglePin));
    layout.buttons.push((refresh_rect, FlyoutAction::Refresh));
    layout
        .buttons
        .push((settings_rect, FlyoutAction::ToggleSettings));
}

#[allow(clippy::too_many_arguments)]
fn render_overview(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    config: &AppConfig,
    palette: &ThemePalette,
    critical_alert: Option<(&QuotaInfo, &crate::providers::QuotaWindow)>,
    hover_action: Option<&FlyoutAction>,
    layout: &mut FlyoutLayout,
    pad: f32,
    mut y: f32,
    content_w: f32,
    hf: f32,
    s: f32,
) {
    // Critical Quota Summary (shown only when <= 10%)
    if let Some((q, w)) = critical_alert {
        let ch = 52.0 * s;
        fill_rounded_rect(pixmap, pad, y, content_w, ch, radius::MD * s, palette.critical_bg);
        stroke_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            ch,
            radius::MD * s,
            1.0,
            palette.critical_border,
        );
        draw_vector_icon(
            pixmap,
            VectorIcon::Warning,
            pad + 18.0 * s,
            y + ch * 0.5,
            15.0 * s,
            palette.critical,
        );
        let headline = format!("{} · {} — {:.0}%", q.provider_name, w.label, w.remaining_percent);
        renderer.draw_text(
            pixmap,
            &headline,
            pad + 34.0 * s,
            y + 10.0 * s,
            12.5 * s,
            palette.critical,
            true,
        );
        let sub = format!("Скидання: {}", format_reset_time(w.reset_at));
        renderer.draw_text(
            pixmap,
            &sub,
            pad + 34.0 * s,
            y + 28.0 * s,
            11.0 * s,
            palette.text_secondary,
            false,
        );
        y += ch + space::SM * s;
    }

    if quotas.is_empty() {
        let ch = 62.0 * s;
        fill_rounded_rect(pixmap, pad, y, content_w, ch, radius::MD * s, palette.surface);
        stroke_rounded_rect(pixmap, pad, y, content_w, ch, radius::MD * s, 1.0, palette.border_subtle);
        renderer.draw_text(
            pixmap,
            "Завантаження даних про квоти...",
            pad + 14.0 * s,
            y + 22.0 * s,
            13.0 * s,
            palette.text_secondary,
            false,
        );
    } else {
        for q in quotas {
            let card_h = measure_provider_card_dip(q) * s;
            let card_rect = RectF {
                x: pad,
                y,
                w: content_w,
                h: card_h,
            };
            let action = FlyoutAction::OpenProvider(q.id.clone());
            let hovered = hover_action == Some(&action);

            fill_rounded_rect(
                pixmap,
                pad,
                y,
                content_w,
                card_h,
                radius::MD * s,
                if hovered { palette.hover } else { palette.surface },
            );
            stroke_rounded_rect(
                pixmap,
                pad,
                y,
                content_w,
                card_h,
                radius::MD * s,
                1.0,
                if hovered { palette.border } else { palette.border_subtle },
            );

            let cx = pad + 12.0 * s;
            let cw = content_w - 24.0 * s;
            let mut cy = y + 11.0 * s;

            // Provider icon + name + Plan badge
            let p_icon_sz = 16.0 * s;
            renderer.draw_provider_brand(
                pixmap,
                ProviderIcon::from_id(&q.id),
                cx + p_icon_sz * 0.5,
                cy + 9.0 * s,
                p_icon_sz,
                palette.text_primary,
            );
            let name_x = cx + p_icon_sz + 7.0 * s;
            renderer.draw_text(
                pixmap,
                &q.provider_name,
                name_x,
                cy,
                14.5 * s,
                palette.text_primary,
                true,
            );
            let mut bx = name_x + renderer.measure_text(&q.provider_name, 14.5 * s, true) + 7.0 * s;

            if let Some(plan) = &q.plan {
                let pw = renderer.measure_text(plan, 10.5 * s, true) + 10.0 * s;
                fill_rounded_rect(
                    pixmap,
                    bx,
                    cy + 2.0 * s,
                    pw,
                    16.0 * s,
                    radius::XS * s,
                    palette.badge_bg,
                );
                renderer.draw_text(
                    pixmap,
                    plan,
                    bx + 5.0 * s,
                    cy + 3.0 * s,
                    10.5 * s,
                    palette.text_secondary,
                    true,
                );
                bx += pw + 6.0 * s;
            }
            let _ = bx;

            // Right side: Availability status + chevron
            let chev_cx = cx + cw - 5.0 * s;
            draw_vector_icon(
                pixmap,
                VectorIcon::ChevronRight,
                chev_cx,
                cy + 9.0 * s,
                11.0 * s,
                palette.text_muted,
            );
            let status_str = q.status.label_uk();
            let sw = renderer.measure_text(status_str, 11.0 * s, false);
            let status_x = chev_cx - 12.0 * s - sw;
            let status_color = if q.status.is_problem() {
                palette.critical
            } else if q.status == crate::providers::AvailabilityStatus::Stale {
                palette.warning
            } else if q.status.has_fresh_data() {
                palette.success
            } else {
                palette.text_muted
            };
            fill_circle(pixmap, status_x - 6.5 * s, cy + 9.0 * s, 2.5 * s, status_color);
            renderer.draw_text(
                pixmap,
                status_str,
                status_x,
                cy + 2.5 * s,
                11.0 * s,
                palette.text_muted,
                false,
            );

            cy += 27.0 * s;

            if q.windows.is_empty() {
                let note = q.status_note.as_deref().unwrap_or("Дані про квоти недоступні");
                renderer.draw_text_ellipsis(
                    pixmap,
                    note,
                    cx,
                    cy,
                    cw,
                    11.5 * s,
                    if q.status.is_problem() {
                        palette.critical
                    } else {
                        palette.text_muted
                    },
                    false,
                );
            } else {
                for (idx, win) in q.windows.iter().enumerate() {
                    let level = QuotaLevel::from_remaining(Some(win.remaining_percent));
                    let bar_col = palette.level_color(level);

                    if idx == 0 {
                        // Primary window with prominent percentage
                        renderer.draw_text(
                            pixmap,
                            &win.label,
                            cx,
                            cy + 3.0 * s,
                            12.0 * s,
                            palette.text_secondary,
                            false,
                        );
                        let pct_str = format!("{:.0}%", win.remaining_percent);
                        let pct_w = renderer.measure_text(&pct_str, 20.0 * s, true);
                        renderer.draw_text(
                            pixmap,
                            &pct_str,
                            cx + cw - pct_w,
                            cy - 3.5 * s,
                            20.0 * s,
                            palette.text_primary,
                            true,
                        );
                        cy += 21.0 * s;
                    } else {
                        renderer.draw_text(
                            pixmap,
                            &win.label,
                            cx,
                            cy,
                            11.5 * s,
                            palette.text_secondary,
                            false,
                        );
                        let pct_str = format!("{:.0}%", win.remaining_percent);
                        let pct_w = renderer.measure_text(&pct_str, 13.0 * s, true);
                        renderer.draw_text(
                            pixmap,
                            &pct_str,
                            cx + cw - pct_w,
                            cy - 1.0 * s,
                            13.0 * s,
                            palette.text_primary,
                            true,
                        );
                        cy += 17.0 * s;
                    }

                    // Progress bar (preset-aware across all 23 styles!)
                    let frac = (win.remaining_percent / 100.0).clamp(0.0, 1.0);
                    draw_styled_bar(pixmap, config.style_preset.bar_kind(), cx, cy, cw, frac, bar_col, palette.track_bg, s);
                    cy += 9.0 * s;

                    let reset_str = format!("Скидання: {}", format_reset_time(win.reset_at));
                    renderer.draw_text(
                        pixmap,
                        &reset_str,
                        cx,
                        cy,
                        11.0 * s,
                        palette.text_muted,
                        false,
                    );
                    cy += 20.0 * s;
                }
            }

            layout.buttons.push((card_rect, action));
            y += card_h + space::SM * s;
        }
    }

    // Footer
    stroke_line(
        pixmap,
        pad,
        hf - 32.0 * s,
        pad + content_w,
        hf - 32.0 * s,
        1.0,
        palette.border_subtle,
    );
    let updated_str = quotas
        .first()
        .map(|q| {
            let local_dt = q.last_updated.with_timezone(&Local);
            format!("Оновлено о {}", local_dt.format("%H:%M:%S"))
        })
        .unwrap_or_else(|| "Очікування оновлення...".to_string());
    renderer.draw_text(
        pixmap,
        &updated_str,
        pad,
        hf - 23.0 * s,
        11.0 * s,
        palette.text_muted,
        false,
    );

    let int_str = format!("авто: {} хв", config.refresh_interval_secs / 60);
    let iw = renderer.measure_text(&int_str, 11.0 * s, false);
    renderer.draw_text(
        pixmap,
        &int_str,
        pad + content_w - iw,
        hf - 23.0 * s,
        11.0 * s,
        palette.text_muted,
        false,
    );
}

#[allow(clippy::too_many_arguments)]
fn render_provider_detail(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    history: &UsageHistory,
    pid: &str,
    palette: &ThemePalette,
    pad: f32,
    mut y: f32,
    content_w: f32,
    s: f32,
) {
    let Some(q) = quotas.iter().find(|p| p.id == pid) else {
        renderer.draw_text(
            pixmap,
            "Провайдера не знайдено",
            pad,
            y + 12.0 * s,
            13.0 * s,
            palette.text_muted,
            false,
        );
        return;
    };

    // Connection & Diagnostics card
    let info_h = 64.0 * s;
    fill_rounded_rect(pixmap, pad, y, content_w, info_h, radius::MD * s, palette.surface);
    stroke_rounded_rect(pixmap, pad, y, content_w, info_h, radius::MD * s, 1.0, palette.border_subtle);

    let cx = pad + 12.0 * s;
    let cw = content_w - 24.0 * s;
    let status_line = match &q.plan {
        Some(p) => format!("Статус: {}  ·  Тариф: {}", q.status.label_uk(), p),
        None => format!("Статус: {}", q.status.label_uk()),
    };
    renderer.draw_text(pixmap, &status_line, cx, y + 10.0 * s, 12.0 * s, palette.text_primary, true);
    let src_line = format!("Джерело: {}", q.data_source);
    renderer.draw_text_ellipsis(
        pixmap,
        &src_line,
        cx,
        y + 29.0 * s,
        cw,
        11.0 * s,
        palette.text_muted,
        false,
    );
    let upd = q.last_updated.with_timezone(&Local).format("%d.%m.%Y о %H:%M:%S");
    renderer.draw_text(
        pixmap,
        &format!("Останній запит: {}", upd),
        cx,
        y + 44.0 * s,
        10.5 * s,
        palette.text_muted,
        false,
    );
    y += info_h + space::SM * s;

    // Quota windows detail
    if q.windows.is_empty() {
        let nh = 52.0 * s;
        fill_rounded_rect(pixmap, pad, y, content_w, nh, radius::MD * s, palette.surface);
        stroke_rounded_rect(pixmap, pad, y, content_w, nh, radius::MD * s, 1.0, palette.border_subtle);
        let note = q.status_note.as_deref().unwrap_or("Дані про квоти недоступні");
        renderer.draw_text_ellipsis(pixmap, note, cx, y + 18.0 * s, cw, 11.5 * s, palette.text_muted, false);
        y += nh + space::SM * s;
    } else {
        for win in &q.windows {
            let wh = 70.0 * s;
            fill_rounded_rect(pixmap, pad, y, content_w, wh, radius::MD * s, palette.surface);
            stroke_rounded_rect(pixmap, pad, y, content_w, wh, radius::MD * s, 1.0, palette.border_subtle);

            let level = QuotaLevel::from_remaining(Some(win.remaining_percent));
            renderer.draw_text(pixmap, &win.label, cx, y + 10.0 * s, 12.5 * s, palette.text_primary, true);

            let pct = format!("{:.0}%", win.remaining_percent);
            let pw = renderer.measure_text(&pct, 18.0 * s, true);
            renderer.draw_text(pixmap, &pct, cx + cw - pw, y + 5.0 * s, 18.0 * s, palette.text_primary, true);

            let bar_y = y + 31.0 * s;
            let bar_h = 5.0 * s;
            fill_rounded_rect(pixmap, cx, bar_y, cw, bar_h, bar_h * 0.5, palette.track_bg);
            let frac = (win.remaining_percent / 100.0).clamp(0.0, 1.0);
            if frac > 0.005 {
                fill_rounded_rect(
                    pixmap,
                    cx,
                    bar_y,
                    (cw * frac).max(bar_h),
                    bar_h,
                    bar_h * 0.5,
                    palette.level_color(level),
                );
            }

            let abs_str = format!(
                "Скидання: {} ({})",
                format_reset_time(win.reset_at),
                format_absolute_reset(win.reset_at)
            );
            renderer.draw_text_ellipsis(
                pixmap,
                &abs_str,
                cx,
                bar_y + 10.0 * s,
                cw,
                10.5 * s,
                palette.text_muted,
                false,
            );
            y += wh + 6.0 * s;
        }
        y += 2.0 * s;
    }

    // Usage History Sparkline (24h, real samples only)
    let hist_h = 94.0 * s;
    fill_rounded_rect(pixmap, pad, y, content_w, hist_h, radius::MD * s, palette.surface);
    stroke_rounded_rect(pixmap, pad, y, content_w, hist_h, radius::MD * s, 1.0, palette.border_subtle);

    renderer.draw_text(
        pixmap,
        "Історія залишку (24г)",
        cx,
        y + 10.0 * s,
        12.0 * s,
        palette.text_secondary,
        true,
    );

    let primary_id = q.windows.first().map(|w| w.id.as_str()).unwrap_or("primary");
    let samples = history.recent_for_window(&q.id, primary_id, 24);

    if samples.len() < 2 {
        renderer.draw_text_ellipsis(
            pixmap,
            "Історія ще накопичується — графік з'явиться після 2+ вимірів",
            cx,
            y + 42.0 * s,
            cw,
            11.0 * s,
            palette.text_muted,
            false,
        );
    } else {
        let gx = cx;
        let gy = y + 32.0 * s;
        let gw = cw;
        let gh = 48.0 * s;

        // Subtle baseline grid (0% and 100%)
        stroke_line(pixmap, gx, gy, gx + gw, gy, 1.0, palette.border_subtle);
        stroke_line(pixmap, gx, gy + gh, gx + gw, gy + gh, 1.0, palette.border_subtle);

        let t0 = samples.first().unwrap().recorded_at.timestamp() as f64;
        let t1 = samples.last().unwrap().recorded_at.timestamp() as f64;
        let span = (t1 - t0).max(1.0);

        let mut prev_pt: Option<(f32, f32, i64)> = None;
        for smp in &samples {
            let ts = smp.recorded_at.timestamp();
            let nx = ((ts as f64 - t0) / span) as f32;
            let ny = 1.0 - (smp.remaining_percent.clamp(0.0, 100.0) / 100.0);
            let px = gx + nx * gw;
            let py = gy + ny * gh;

            // Do not connect across gaps > 30 minutes
            if let Some((lx, ly, lts)) = prev_pt {
                if ts - lts <= 1800 {
                    stroke_line(pixmap, lx, ly, px, py, 1.8 * s, palette.success);
                }
            }
            fill_circle(pixmap, px, py, 2.2 * s, palette.success);
            prev_pt = Some((px, py, ts));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_settings(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    config: &AppConfig,
    palette: &ThemePalette,
    hover_action: Option<&FlyoutAction>,
    layout: &mut FlyoutLayout,
    pad: f32,
    mut y: f32,
    content_w: f32,
    hf: f32,
    s: f32,
) {
    let row_h = 34.0 * s;

    // Section: ЗАГАЛЬНІ
    renderer.draw_text(pixmap, "ЗАГАЛЬНІ", pad + 2.0 * s, y, 10.0 * s, palette.text_muted, true);
    y += 16.0 * s;

    let r_auto = RectF { x: pad, y, w: content_w, h: row_h };
    draw_toggle_row(
        pixmap,
        renderer,
        r_auto,
        "Автозапуск з Windows",
        config.autostart,
        palette,
        s,
        hover_action == Some(&FlyoutAction::ToggleAutostart),
    );
    layout.buttons.push((r_auto, FlyoutAction::ToggleAutostart));
    y += row_h + 12.0 * s;

    // Section: ВИГЛЯД
    renderer.draw_text(pixmap, "ВИГЛЯД", pad + 2.0 * s, y, 10.0 * s, palette.text_muted, true);
    y += 16.0 * s;

    let r_style = RectF { x: pad, y, w: content_w, h: row_h };
    draw_value_row(
        pixmap,
        renderer,
        r_style,
        "Стиль інтерфейсу (23)",
        &format!("{}  ›", config.style_preset.label()),
        palette,
        s,
        hover_action == Some(&FlyoutAction::OpenStylePicker),
    );
    layout.buttons.push((r_style, FlyoutAction::OpenStylePicker));
    y += row_h + 4.0 * s;

    let r_theme = RectF { x: pad, y, w: content_w, h: row_h };
    let theme_lbl = match config.theme_mode {
        ThemeMode::System => "Системна",
        ThemeMode::Dark => "Темна",
        ThemeMode::Light => "Світла",
    };
    draw_value_row(
        pixmap,
        renderer,
        r_theme,
        "Тема оформлення",
        theme_lbl,
        palette,
        s,
        hover_action == Some(&FlyoutAction::CycleTheme),
    );
    layout.buttons.push((r_theme, FlyoutAction::CycleTheme));
    y += row_h + 4.0 * s;

    let r_mode = RectF { x: pad, y, w: content_w, h: row_h };
    draw_value_row(
        pixmap,
        renderer,
        r_mode,
        "Режим у панелі завдань",
        config.display_mode.label_uk(),
        palette,
        s,
        hover_action == Some(&FlyoutAction::CycleDisplayMode),
    );
    layout.buttons.push((r_mode, FlyoutAction::CycleDisplayMode));
    y += row_h + 4.0 * s;

    // Offset row
    fill_rounded_rect(pixmap, pad, y, content_w, row_h, radius::SM * s, palette.surface);
    stroke_rounded_rect(pixmap, pad, y, content_w, row_h, radius::SM * s, 1.0, palette.border_subtle);
    renderer.draw_text(
        pixmap,
        "Зміщення в панелі",
        pad + 12.0 * s,
        y + 9.5 * s,
        12.5 * s,
        palette.text_primary,
        false,
    );
    let bsz = 22.0 * s;
    let plus_r = RectF {
        x: pad + content_w - 8.0 * s - bsz,
        y: y + (row_h - bsz) * 0.5,
        w: bsz,
        h: bsz,
    };
    let minus_r = RectF {
        x: plus_r.x - 44.0 * s - bsz,
        y: plus_r.y,
        w: bsz,
        h: bsz,
    };
    draw_vec_button(
        pixmap,
        renderer,
        minus_r,
        VectorIcon::Minus,
        palette,
        s,
        hover_action == Some(&FlyoutAction::OffsetMinus),
        false,
    );
    draw_vec_button(
        pixmap,
        renderer,
        plus_r,
        VectorIcon::Plus,
        palette,
        s,
        hover_action == Some(&FlyoutAction::OffsetPlus),
        false,
    );
    let off_txt = format!("{}px", config.x_offset);
    let ow = renderer.measure_text(&off_txt, 11.5 * s, true);
    renderer.draw_text(
        pixmap,
        &off_txt,
        minus_r.x + bsz + (44.0 * s - ow) * 0.5,
        y + 10.0 * s,
        11.5 * s,
        palette.text_secondary,
        true,
    );
    layout.buttons.push((minus_r, FlyoutAction::OffsetMinus));
    layout.buttons.push((plus_r, FlyoutAction::OffsetPlus));
    y += row_h + 12.0 * s;

    // Section: ДАНІ
    renderer.draw_text(pixmap, "ДАНІ ТА ІСТОРІЯ", pad + 2.0 * s, y, 10.0 * s, palette.text_muted, true);
    y += 16.0 * s;

    let r_int = RectF { x: pad, y, w: content_w, h: row_h };
    draw_value_row(
        pixmap,
        renderer,
        r_int,
        "Інтервал оновлення",
        &format!("{} хв", config.refresh_interval_secs / 60),
        palette,
        s,
        hover_action == Some(&FlyoutAction::CycleInterval),
    );
    layout.buttons.push((r_int, FlyoutAction::CycleInterval));
    y += row_h + 4.0 * s;

    let hist_w = content_w - 78.0 * s;
    let r_hist = RectF { x: pad, y, w: hist_w, h: row_h };
    draw_toggle_row(
        pixmap,
        renderer,
        r_hist,
        "Збирати історію",
        config.history_enabled,
        palette,
        s,
        hover_action == Some(&FlyoutAction::ToggleHistory),
    );
    layout.buttons.push((r_hist, FlyoutAction::ToggleHistory));

    let r_clear = RectF {
        x: pad + hist_w + 6.0 * s,
        y,
        w: 72.0 * s,
        h: row_h,
    };
    let clr_hov = hover_action == Some(&FlyoutAction::ClearHistory);
    fill_rounded_rect(
        pixmap,
        r_clear.x,
        r_clear.y,
        r_clear.w,
        r_clear.h,
        radius::SM * s,
        if clr_hov { palette.hover } else { palette.surface },
    );
    stroke_rounded_rect(
        pixmap,
        r_clear.x,
        r_clear.y,
        r_clear.w,
        r_clear.h,
        radius::SM * s,
        1.0,
        palette.border_subtle,
    );
    let cl_txt = "Очистити";
    let clw = renderer.measure_text(cl_txt, 11.0 * s, false);
    renderer.draw_text(
        pixmap,
        cl_txt,
        r_clear.x + (r_clear.w - clw) * 0.5,
        r_clear.y + 10.5 * s,
        11.0 * s,
        palette.text_secondary,
        false,
    );
    layout.buttons.push((r_clear, FlyoutAction::ClearHistory));

    // Compact footer: version left + subtle secondary Quit action right
    stroke_line(
        pixmap,
        pad,
        hf - 36.0 * s,
        pad + content_w,
        hf - 36.0 * s,
        1.0,
        palette.border_subtle,
    );
    renderer.draw_text(
        pixmap,
        "QUOTRA v1.0.0",
        pad,
        hf - 25.0 * s,
        11.0 * s,
        palette.text_muted,
        false,
    );

    let quit_txt = "Вийти";
    let qw = renderer.measure_text(quit_txt, 11.5 * s, true);
    let quit_rect = RectF {
        x: pad + content_w - qw - 14.0 * s,
        y: hf - 30.0 * s,
        w: qw + 14.0 * s,
        h: 22.0 * s,
    };
    let q_hov = hover_action == Some(&FlyoutAction::Quit);
    if q_hov {
        fill_rounded_rect(
            pixmap,
            quit_rect.x,
            quit_rect.y,
            quit_rect.w,
            quit_rect.h,
            radius::XS * s,
            palette.critical_bg,
        );
    }
    renderer.draw_text(
        pixmap,
        quit_txt,
        quit_rect.x + 7.0 * s,
        quit_rect.y + 4.5 * s,
        11.5 * s,
        if q_hov { palette.critical } else { palette.text_muted },
        true,
    );
    layout.buttons.push((quit_rect, FlyoutAction::Quit));
}

#[allow(clippy::too_many_arguments)]
fn draw_styled_bar(
    pixmap: &mut Pixmap,
    kind: BarKind,
    cx: f32,
    cy: f32,
    cw: f32,
    frac: f32,
    bar_col: Color,
    track_bg: Color,
    s: f32,
) {
    match kind {
        BarKind::DotMatrix => {
            let dots = 20;
            let filled = (frac * dots as f32).round() as usize;
            let step = cw / dots as f32;
            let dr = (2.6 * s).min(step * 0.36);
            for i in 0..dots {
                let col = if i < filled { bar_col } else { track_bg };
                fill_circle(pixmap, cx + i as f32 * step + step * 0.5, cy + 2.5 * s, dr, col);
            }
        }
        BarKind::Hairline => {
            let bar_h = 2.0 * s;
            fill_rounded_rect(pixmap, cx, cy + 1.5 * s, cw, bar_h, bar_h * 0.5, track_bg);
            if frac > 0.005 {
                fill_rounded_rect(pixmap, cx, cy + 1.5 * s, (cw * frac).max(bar_h), bar_h, bar_h * 0.5, bar_col);
            }
        }
        BarKind::Segmented => {
            let segs = 16;
            let filled = (frac * segs as f32).round() as usize;
            let gap = 2.0 * s;
            let sw = (cw - gap * (segs as f32 - 1.0)) / segs as f32;
            for i in 0..segs {
                let col = if i < filled { bar_col } else { track_bg };
                fill_rounded_rect(pixmap, cx + i as f32 * (sw + gap), cy, sw, 5.2 * s, 1.0, col);
            }
        }
        BarKind::SharpBlock => {
            let bar_h = 5.0 * s;
            fill_rounded_rect(pixmap, cx, cy, cw, bar_h, 0.5, track_bg);
            if frac > 0.005 {
                fill_rounded_rect(pixmap, cx, cy, (cw * frac).max(bar_h), bar_h, 0.5, bar_col);
            }
        }
        BarKind::DualTrack => {
            let bar_h = 4.6 * s;
            fill_rounded_rect(pixmap, cx, cy, cw, bar_h, 2.0 * s, track_bg);
            if frac > 0.005 {
                fill_rounded_rect(pixmap, cx, cy, (cw * frac).max(bar_h), bar_h, 2.0 * s, bar_col);
            }
            let sub_y = cy + bar_h + 1.6 * s;
            fill_rounded_rect(pixmap, cx, sub_y, cw, 1.6 * s, 0.8 * s, track_bg);
            fill_rounded_rect(pixmap, cx, sub_y, (cw * (frac * 0.72)).max(2.0), 1.6 * s, 0.8 * s, bar_col);
        }
        BarKind::Standard => {
            let bar_h = 5.0 * s;
            fill_rounded_rect(pixmap, cx, cy, cw, bar_h, bar_h * 0.5, track_bg);
            if frac > 0.005 {
                fill_rounded_rect(pixmap, cx, cy, (cw * frac).max(bar_h), bar_h, bar_h * 0.5, bar_col);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_style_picker(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    config: &AppConfig,
    palette: &ThemePalette,
    page: usize,
    hover_action: Option<&FlyoutAction>,
    layout: &mut FlyoutLayout,
    pad: f32,
    mut y: f32,
    content_w: f32,
    hf: f32,
    s: f32,
) {
    // Live preview shows the hovered preset in real time, or the currently active preset!
    let preview_preset = match hover_action {
        Some(FlyoutAction::SelectStylePreset(p)) => *p,
        _ => config.style_preset,
    };
    let prev_pal = ThemePalette::resolve_preset(config.theme_mode, preview_preset);
    let prev_icons = IconStyle::from_preset(preview_preset);
    let prev_r = (preview_preset.panel_radius() * 0.75).max(2.0) * s;

    // 1. Live Mini-Preview Card
    let prev_h = 112.0 * s;
    fill_rounded_rect(pixmap, pad, y, content_w, prev_h, prev_r, prev_pal.bg);
    stroke_rounded_rect(pixmap, pad, y, content_w, prev_h, prev_r, 1.2 * s, prev_pal.border);
    if matches!(preview_preset, StylePreset::Signature) {
        stroke_line(pixmap, pad + prev_r, y + 1.5, pad + content_w - prev_r, y + 1.5, 2.0 * s, prev_pal.success);
    }

    let px = pad + 12.0 * s;
    let pw = content_w - 24.0 * s;

    // Mini preview header: logo + preset label + live style-matched icons (Pin, Refresh, Settings)
    renderer.draw_logo(pixmap, px.round() as i32, (y + 10.0 * s).round() as i32, (14.0 * s).round() as u32, prev_pal.is_dark);
    renderer.draw_text(
        pixmap,
        &format!("Прев'ю · {}", preview_preset.label()),
        px + 20.0 * s,
        y + 10.0 * s,
        12.0 * s,
        prev_pal.text_primary,
        true,
    );
    for (idx, ic) in [VectorIcon::Pin, VectorIcon::Refresh, VectorIcon::Settings].iter().enumerate() {
        let icx = px + pw - (2 - idx) as f32 * 22.0 * s - 8.0 * s;
        renderer.draw_ui_icon(pixmap, *ic, prev_icons, icx, y + 17.0 * s, 13.5 * s, prev_pal.text_secondary, 0.0, false);
    }

    // Mini provider card inside preview
    let mc_y = y + 34.0 * s;
    let mc_h = 66.0 * s;
    let mc_r = (preview_preset.panel_radius() * 0.55).max(2.0) * s;
    fill_rounded_rect(pixmap, px, mc_y, pw, mc_h, mc_r, prev_pal.surface);
    stroke_rounded_rect(pixmap, px, mc_y, pw, mc_h, mc_r, 1.0, prev_pal.border_subtle);

    let mcx = px + 10.0 * s;
    let mcw = pw - 20.0 * s;
    renderer.draw_provider_brand(pixmap, ProviderIcon::Codex, mcx + 7.5 * s, mc_y + 16.0 * s, 15.0 * s, prev_pal.text_primary);
    renderer.draw_text(pixmap, "Codex", mcx + 21.0 * s, mc_y + 9.0 * s, 12.5 * s, prev_pal.text_primary, true);
    let pct_w = renderer.measure_text("73%", 15.0 * s, true);
    renderer.draw_text(pixmap, "73%", mcx + mcw - pct_w, mc_y + 6.5 * s, 15.0 * s, prev_pal.text_primary, true);

    draw_styled_bar(
        pixmap,
        preview_preset.bar_kind(),
        mcx,
        mc_y + 32.0 * s,
        mcw,
        0.73,
        prev_pal.success,
        prev_pal.track_bg,
        s,
    );
    renderer.draw_text(
        pixmap,
        "Скидання: через 2г 14хв · 20:28",
        mcx,
        mc_y + 45.0 * s,
        10.5 * s,
        prev_pal.text_muted,
        false,
    );

    y += prev_h + 12.0 * s;

    // 2. 2-Column Style Grid (8 per page x 3 pages = all 23 styles)
    let per_page = 8usize;
    let total_pages = (StylePreset::ALL.len() + per_page - 1) / per_page;
    let cur_page = page.min(total_pages.saturating_sub(1));
    let start = cur_page * per_page;
    let end = (start + per_page).min(StylePreset::ALL.len());

    let col_gap = 8.0 * s;
    let row_gap = 7.0 * s;
    let tile_w = (content_w - col_gap) * 0.5;
    let tile_h = 34.0 * s;

    for (i, &preset) in StylePreset::ALL[start..end].iter().enumerate() {
        let col = i % 2;
        let row = i / 2;
        let tx = pad + col as f32 * (tile_w + col_gap);
        let ty = y + row as f32 * (tile_h + row_gap);
        let rect = RectF { x: tx, y: ty, w: tile_w, h: tile_h };
        let action = FlyoutAction::SelectStylePreset(preset);
        let is_selected = config.style_preset == preset;
        let is_hovered = hover_action == Some(&action);
        let p_pal = ThemePalette::resolve_preset(config.theme_mode, preset);

        fill_rounded_rect(
            pixmap,
            tx,
            ty,
            tile_w,
            tile_h,
            radius::SM * s,
            if is_selected {
                palette.accent_bg
            } else if is_hovered {
                palette.hover
            } else {
                palette.surface
            },
        );
        stroke_rounded_rect(
            pixmap,
            tx,
            ty,
            tile_w,
            tile_h,
            radius::SM * s,
            if is_selected { 1.4 } else { 1.0 },
            if is_selected { palette.success } else { palette.border_subtle },
        );

        // Color swatch dot representing the preset's accent/bg
        fill_circle(pixmap, tx + 13.0 * s, ty + tile_h * 0.5, 4.5 * s, p_pal.success);
        renderer.draw_text_ellipsis(
            pixmap,
            preset.label(),
            tx + 24.0 * s,
            ty + 9.5 * s,
            tile_w - 30.0 * s,
            12.0 * s,
            if is_selected { palette.text_primary } else { palette.text_secondary },
            is_selected,
        );
        layout.buttons.push((rect, action));
    }

    // 3. Pagination Footer (<  1 / 3  >)
    stroke_line(pixmap, pad, hf - 38.0 * s, pad + content_w, hf - 38.0 * s, 1.0, palette.border_subtle);
    let pbtn_w = 64.0 * s;
    let pbtn_h = 24.0 * s;
    let pbtn_y = hf - 31.0 * s;

    let prev_p = if cur_page == 0 { total_pages - 1 } else { cur_page - 1 };
    let next_p = (cur_page + 1) % total_pages;

    let r_prev = RectF { x: pad, y: pbtn_y, w: pbtn_w, h: pbtn_h };
    let r_next = RectF { x: pad + content_w - pbtn_w, y: pbtn_y, w: pbtn_w, h: pbtn_h };

    for (rect, txt, target_p) in [
        (r_prev, "‹ Назад", prev_p),
        (r_next, "Далі ›", next_p),
    ] {
        let act = FlyoutAction::StylePickerPage(target_p);
        let hov = hover_action == Some(&act);
        fill_rounded_rect(pixmap, rect.x, rect.y, rect.w, rect.h, radius::XS * s, if hov { palette.hover } else { palette.surface });
        stroke_rounded_rect(pixmap, rect.x, rect.y, rect.w, rect.h, radius::XS * s, 1.0, palette.border_subtle);
        let tw = renderer.measure_text(txt, 11.0 * s, true);
        renderer.draw_text(pixmap, txt, rect.x + (rect.w - tw) * 0.5, rect.y + 5.5 * s, 11.0 * s, palette.text_primary, true);
        layout.buttons.push((rect, act));
    }

    let page_txt = format!("Сторінка {} / {}  (23 стилі)", cur_page + 1, total_pages);
    let ptw = renderer.measure_text(&page_txt, 11.0 * s, false);
    renderer.draw_text(
        pixmap,
        &page_txt,
        pad + (content_w - ptw) * 0.5,
        pbtn_y + 5.5 * s,
        11.0 * s,
        palette.text_muted,
        false,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_vec_button(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    rect: RectF,
    icon: VectorIcon,
    palette: &ThemePalette,
    s: f32,
    hovered: bool,
    active: bool,
) {
    draw_vec_button_styled(
        pixmap,
        renderer,
        rect,
        icon,
        IconStyle::Fluent,
        palette,
        s,
        hovered,
        active,
        0.0,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_vec_button_styled(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    rect: RectF,
    icon: VectorIcon,
    style: IconStyle,
    palette: &ThemePalette,
    s: f32,
    hovered: bool,
    active: bool,
    rotation: f32,
) {
    let bg = if active {
        palette.accent_bg
    } else if hovered {
        palette.hover
    } else {
        Color::from_rgba8(0, 0, 0, 0)
    };
    if bg.alpha() > 0.0 {
        fill_rounded_rect(pixmap, rect.x, rect.y, rect.w, rect.h, radius::SM * s, bg);
    }
    let icon_col = if active {
        palette.success
    } else if hovered {
        palette.text_primary
    } else {
        palette.text_secondary
    };
    renderer.draw_ui_icon(
        pixmap,
        icon,
        style,
        rect.x + rect.w * 0.5,
        rect.y + rect.h * 0.5,
        15.0 * s,
        icon_col,
        rotation,
        active,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_value_row(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    rect: RectF,
    title: &str,
    value: &str,
    palette: &ThemePalette,
    s: f32,
    hovered: bool,
) {
    fill_rounded_rect(
        pixmap,
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::SM * s,
        if hovered { palette.hover } else { palette.surface },
    );
    stroke_rounded_rect(
        pixmap,
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::SM * s,
        1.0,
        palette.border_subtle,
    );
    renderer.draw_text(
        pixmap,
        title,
        rect.x + 12.0 * s,
        rect.y + 9.5 * s,
        12.5 * s,
        palette.text_primary,
        false,
    );
    let vw = renderer.measure_text(value, 11.5 * s, true);
    let pill_w = vw + 14.0 * s;
    let pill_h = 20.0 * s;
    let px = rect.x + rect.w - 8.0 * s - pill_w;
    let py = rect.y + (rect.h - pill_h) * 0.5;
    fill_rounded_rect(pixmap, px, py, pill_w, pill_h, radius::XS * s, palette.badge_bg);
    renderer.draw_text(
        pixmap,
        value,
        px + 7.0 * s,
        py + 3.5 * s,
        11.5 * s,
        palette.text_secondary,
        true,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_toggle_row(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    rect: RectF,
    title: &str,
    enabled: bool,
    palette: &ThemePalette,
    s: f32,
    hovered: bool,
) {
    fill_rounded_rect(
        pixmap,
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::SM * s,
        if hovered { palette.hover } else { palette.surface },
    );
    stroke_rounded_rect(
        pixmap,
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::SM * s,
        1.0,
        palette.border_subtle,
    );
    renderer.draw_text(
        pixmap,
        title,
        rect.x + 12.0 * s,
        rect.y + 9.5 * s,
        12.5 * s,
        palette.text_primary,
        false,
    );

    // Compact Fluent-style toggle switch
    let tw = 34.0 * s;
    let th = 18.0 * s;
    let tx = rect.x + rect.w - 10.0 * s - tw;
    let ty = rect.y + (rect.h - th) * 0.5;
    fill_rounded_rect(
        pixmap,
        tx,
        ty,
        tw,
        th,
        th * 0.5,
        if enabled { palette.success } else { palette.track_bg },
    );
    let knob_r = 6.0 * s;
    let kx = if enabled { tx + tw - 9.0 * s } else { tx + 9.0 * s };
    fill_circle(
        pixmap,
        kx,
        ty + th * 0.5,
        knob_r,
        if enabled { palette.bg } else { palette.text_muted },
    );
}

fn measure_provider_card_dip(q: &QuotaInfo) -> f32 {
    if q.windows.is_empty() {
        62.0
    } else {
        // Header (36) + Primary window (50) + each secondary window (46) + bottom pad (4)
        38.0 + 50.0 + ((q.windows.len().saturating_sub(1)) as f32) * 46.0 + 4.0
    }
}

fn find_critical_alert<'a>(
    quotas: &'a [QuotaInfo],
) -> Option<(&'a QuotaInfo, &'a crate::providers::QuotaWindow)> {
    quotas
        .iter()
        .filter_map(|q| {
            q.most_critical_window().and_then(|w| {
                if QuotaLevel::from_remaining(Some(w.remaining_percent)) == QuotaLevel::Critical {
                    Some((q, w))
                } else {
                    None
                }
            })
        })
        .min_by(|(_, a), (_, b)| {
            a.remaining_percent
                .partial_cmp(&b.remaining_percent)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
}

#[cfg(windows)]
pub mod win {
    use super::{render_flyout_pixmap_animated, FlyoutAction, FlyoutLayout, FlyoutView};
    use crate::config::AppConfig;
    use crate::history::UsageHistory;
    use crate::providers::QuotaInfo;
    use crate::ui::render::{update_layered_window_from_pixmap_alpha, Renderer};
    use crate::ui::taskbar::TaskbarAnchor;
    use crate::ui::theme::ThemePalette;
    use windows::Win32::Foundation::HWND;

    #[allow(clippy::too_many_arguments)]
    pub fn prepare_flyout(
        renderer: &Renderer,
        quotas: &[QuotaInfo],
        history: &UsageHistory,
        config: &AppConfig,
        anchor: &TaskbarAnchor,
        view: &FlyoutView,
        refreshing: bool,
        hover_action: Option<&FlyoutAction>,
        refresh_angle: f32,
        slide_offset_y: i32,
    ) -> (Option<(tiny_skia::Pixmap, i32, i32)>, FlyoutLayout) {
        let palette = ThemePalette::resolve_preset(config.theme_mode, config.style_preset);
        let (pixmap_opt, layout) = render_flyout_pixmap_animated(
            renderer,
            quotas,
            history,
            config,
            &palette,
            view,
            refreshing,
            hover_action,
            anchor.dpi_scale,
            refresh_angle,
        );

        let prepared = pixmap_opt.map(|pixmap| {
            let x = (anchor.x + anchor.width - layout.width as i32).max(8);
            let y_pos = (anchor.taskbar_top - layout.height as i32
                - (10.0 * anchor.dpi_scale).round() as i32
                + slide_offset_y)
                .max(8);
            (pixmap, x, y_pos)
        });

        (prepared, layout)
    }

    pub fn apply_flyout(hwnd: HWND, pixmap: &tiny_skia::Pixmap, x: i32, y: i32, alpha: u8) {
        update_layered_window_from_pixmap_alpha(hwnd, pixmap, x, y, alpha);
    }
}

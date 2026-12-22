use super::*;

#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn render_header(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    palette: &ThemePalette,
    config: &AppConfig,
    icon_style: IconStyle,
    view: &FlyoutView,
    quotas: &[QuotaInfo],
    pinned: bool,
    refreshing: bool,
    refresh_angle: f32,
    hover_action: Option<&FlyoutAction>,
    pressed_action: Option<&FlyoutAction>,
    layout: &mut FlyoutLayout,
    pad: f32,
    wf: f32,
    s: f32,
) {
    let preset = config.style_preset;
    let t = tr(config.language);
    let btn_sz = 28.0 * s;
    let btn_y = 11.0 * s;

    match view {
        FlyoutView::Overview | FlyoutView::Welcome => {
            let logo_sz = (18.0 * s).round() as u32;
            renderer.draw_logo(
                pixmap,
                pad.round() as i32,
                (16.0 * s).round() as i32,
                logo_sz,
                palette.is_dark,
            );
            let title_x = pad + logo_sz as f32 + 8.0 * s;
            let title_w = if preset == StylePreset::Paper {
                renderer.draw_serif(
                    pixmap,
                    "QUOTRA",
                    title_x,
                    14.5 * s,
                    16.0 * s,
                    palette.text_primary,
                    true,
                );
                renderer.measure_serif("QUOTRA", 16.0 * s, true)
            } else if matches!(
                preset,
                StylePreset::Terminal
                    | StylePreset::Hud
                    | StylePreset::Dot
                    | StylePreset::Instrument
            ) {
                renderer.draw_mono_bold(
                    pixmap,
                    "QUOTRA",
                    title_x,
                    15.0 * s,
                    16.0 * s,
                    palette.text_primary,
                );
                renderer.measure_mono_bold("QUOTRA", 16.0 * s)
            } else {
                renderer.draw_text(
                    pixmap,
                    "QUOTRA",
                    title_x,
                    14.5 * s,
                    16.0 * s,
                    palette.text_primary,
                    true,
                );
                renderer.measure_text("QUOTRA", 16.0 * s, true)
            };

            // Subtle monitoring status pill
            let status_x = title_x + title_w + 9.0 * s;
            let (dot_col, status_txt) = if refreshing {
                (palette.warning, t.updating)
            } else if quotas.iter().any(|q| q.status.is_problem()) {
                (palette.critical, t.attention)
            } else {
                (palette.success, t.active)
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
        FlyoutView::ProviderDetail(pid, _) => {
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
        FlyoutView::Settings(_) | FlyoutView::StylePicker(_) => {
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
                t.style_gallery
            } else {
                t.settings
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

    let _ = pressed_action;
    draw_vec_button_styled(
        pixmap,
        renderer,
        pin_rect,
        VectorIcon::Pin,
        icon_style,
        palette,
        s,
        hover_action == Some(&FlyoutAction::TogglePin)
            || pressed_action == Some(&FlyoutAction::TogglePin),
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
        matches!(view, FlyoutView::Settings(_)),
        0.0,
    );

    layout.buttons.push((pin_rect, FlyoutAction::TogglePin));
    layout.buttons.push((refresh_rect, FlyoutAction::Refresh));
    layout
        .buttons
        .push((settings_rect, FlyoutAction::ToggleSettings));
}

#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn render_overview(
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
        fill_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            ch,
            radius::MD * s,
            palette.critical_bg,
        );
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
        let headline = format!(
            "{} · {} — {:.0}%",
            q.provider_name, w.label, w.remaining_percent
        );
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
        fill_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            ch,
            radius::MD * s,
            palette.surface,
        );
        stroke_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            ch,
            radius::MD * s,
            1.0,
            palette.border_subtle,
        );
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
        layouts::render_providers_layout(
            pixmap,
            renderer,
            quotas,
            config.style_preset,
            palette,
            hover_action,
            layout,
            pad,
            y,
            content_w,
            s,
        );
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
    let is_mono_footer = matches!(
        config.style_preset,
        StylePreset::Terminal | StylePreset::Hud | StylePreset::Dot | StylePreset::Instrument
    );
    let is_serif_footer = config.style_preset == StylePreset::Paper;
    if is_mono_footer {
        renderer.draw_mono(
            pixmap,
            &updated_str,
            pad,
            hf - 22.0 * s,
            10.5 * s,
            palette.text_muted,
        );
    } else if is_serif_footer {
        renderer.draw_serif(
            pixmap,
            &updated_str,
            pad,
            hf - 23.0 * s,
            11.0 * s,
            palette.text_muted,
            false,
        );
    } else {
        renderer.draw_text(
            pixmap,
            &updated_str,
            pad,
            hf - 23.0 * s,
            11.0 * s,
            palette.text_muted,
            false,
        );
    }

    let int_str = format!("авто: {} хв", config.refresh_interval_secs / 60);
    if is_mono_footer {
        let iw = renderer.measure_mono(&int_str, 10.5 * s);
        renderer.draw_mono(
            pixmap,
            &int_str,
            pad + content_w - iw,
            hf - 22.0 * s,
            10.5 * s,
            palette.text_muted,
        );
    } else if is_serif_footer {
        let iw = renderer.measure_serif(&int_str, 11.0 * s, false);
        renderer.draw_serif(
            pixmap,
            &int_str,
            pad + content_w - iw,
            hf - 23.0 * s,
            11.0 * s,
            palette.text_muted,
            false,
        );
    } else {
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
}

#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn render_welcome(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    quotas: &[QuotaInfo],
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
    let uk = config.language == crate::i18n::Lang::Uk;
    renderer.draw_text(
        pixmap,
        if uk {
            "Ласкаво просимо до QUOTRA"
        } else {
            "Welcome to QUOTRA"
        },
        pad,
        y + 2.0 * s,
        15.0 * s,
        palette.text_primary,
        true,
    );
    y += 22.0 * s;
    renderer.draw_text(
        pixmap,
        if uk {
            "Моніторинг квот AI прямо у панелі завдань Windows."
        } else {
            "Native AI quota monitoring right in your Windows taskbar."
        },
        pad,
        y,
        11.2 * s,
        palette.text_secondary,
        false,
    );
    y += 24.0 * s;

    // Detected providers summary
    renderer.draw_text(
        pixmap,
        if uk {
            "ВИЯВЛЕНІ ПРОВАЙДЕРИ"
        } else {
            "DETECTED PROVIDERS"
        },
        pad + 2.0 * s,
        y,
        9.8 * s,
        palette.text_muted,
        true,
    );
    y += 15.0 * s;

    let gap = 6.0 * s;
    let half_w = (content_w - gap) * 0.5;
    let card_h = 44.0 * s;
    for (idx, (id, name)) in [("codex", "Codex"), ("antigravity", "Antigravity")]
        .iter()
        .enumerate()
    {
        let tx = pad + idx as f32 * (half_w + gap);
        let found = quotas.iter().find(|q| q.id == *id);
        let connected = found.map(|q| !q.windows.is_empty()).unwrap_or(false);
        fill_rounded_rect(
            pixmap,
            tx,
            y,
            half_w,
            card_h,
            radius::SM * s,
            palette.surface,
        );
        stroke_rounded_rect(
            pixmap,
            tx,
            y,
            half_w,
            card_h,
            radius::SM * s,
            1.0,
            if connected {
                palette.success
            } else {
                palette.border_subtle
            },
        );
        renderer.draw_provider_brand(
            pixmap,
            crate::ui::render::ProviderIcon::from_id(id),
            tx + 17.0 * s,
            y + card_h * 0.5,
            16.0 * s,
            palette.text_primary,
        );
        renderer.draw_text(
            pixmap,
            name,
            tx + 31.0 * s,
            y + 7.5 * s,
            12.2 * s,
            palette.text_primary,
            true,
        );
        let st = if connected {
            if uk {
                "Підключено"
            } else {
                "Connected"
            }
        } else if uk {
            "Очікування..."
        } else {
            "Waiting..."
        };
        renderer.draw_text(
            pixmap,
            st,
            tx + 31.0 * s,
            y + 23.0 * s,
            10.0 * s,
            if connected {
                palette.success
            } else {
                palette.text_muted
            },
            false,
        );
    }
    y += card_h + 16.0 * s;

    // Choose starting style (4 signature presets)
    renderer.draw_text(
        pixmap,
        if uk {
            "ОБЕРИ СТАРТОВИЙ СТИЛЬ (Всього 23 у налаштуваннях)"
        } else {
            "CHOOSE STARTING STYLE (23 total in Settings)"
        },
        pad + 2.0 * s,
        y,
        9.8 * s,
        palette.text_muted,
        true,
    );
    y += 15.0 * s;

    let starters = [
        (StylePreset::Fluent, "02 Fluent"),
        (StylePreset::Terminal, "10 Terminal"),
        (StylePreset::Orbit, "08 Orbit"),
        (StylePreset::Paper, "12 Paper"),
    ];
    let tile_h = 34.0 * s;
    for (i, (preset, label)) in starters.iter().enumerate() {
        let col = i % 2;
        let row = i / 2;
        let tx = pad + col as f32 * (half_w + gap);
        let ty = y + row as f32 * (tile_h + gap);
        let r = RectF {
            x: tx,
            y: ty,
            w: half_w,
            h: tile_h,
        };
        let act = FlyoutAction::SelectStylePreset(*preset);
        let active = config.style_preset == *preset;
        draw_compact_chip(
            pixmap,
            renderer,
            r,
            label,
            active,
            palette,
            s,
            hover_action == Some(&act),
        );
        layout.buttons.push((r, act));
    }

    // Start CTA button
    let btn_h = 36.0 * s;
    let btn_y = hf - pad - btn_h;
    let btn_r = RectF {
        x: pad,
        y: btn_y,
        w: content_w,
        h: btn_h,
    };
    let hov = hover_action == Some(&FlyoutAction::FinishOnboarding);
    fill_rounded_rect(
        pixmap,
        btn_r.x,
        btn_r.y,
        btn_r.w,
        btn_r.h,
        radius::SM * s,
        if hov {
            palette.hover
        } else {
            palette.accent_bg
        },
    );
    stroke_rounded_rect(
        pixmap,
        btn_r.x,
        btn_r.y,
        btn_r.w,
        btn_r.h,
        radius::SM * s,
        1.2,
        palette.success,
    );
    let cta = if uk {
        "Почати роботу  →"
    } else {
        "Get Started  →"
    };
    let cw = renderer.measure_text(cta, 13.0 * s, true);
    renderer.draw_text(
        pixmap,
        cta,
        btn_r.x + (btn_r.w - cw) * 0.5,
        btn_r.y + 9.5 * s,
        13.0 * s,
        palette.text_primary,
        true,
    );
    layout.buttons.push((btn_r, FlyoutAction::FinishOnboarding));
}

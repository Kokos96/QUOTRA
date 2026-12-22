use super::*;

fn make_preview_quotas(two_providers: bool) -> Vec<QuotaInfo> {
    let now = Utc::now();
    let mut v = vec![QuotaInfo {
        account_scope: None,
        id: "codex".to_string(),
        provider_name: "Codex".to_string(),
        short_name: "CDX".to_string(),
        plan: Some("Plus".to_string()),
        status: AvailabilityStatus::Connected,
        status_note: None,
        data_source: "preview".to_string(),
        windows: vec![
            QuotaWindow {
                id: "5h".to_string(),
                label: "Ліміт 5г".to_string(),
                remaining_percent: 73.0,
                used_percent: 27.0,
                reset_at: Some(now + Duration::minutes(134)),
            },
            QuotaWindow {
                id: "wk".to_string(),
                label: "Тижневий ліміт".to_string(),
                remaining_percent: 42.0,
                used_percent: 58.0,
                reset_at: Some(now + Duration::hours(78)),
            },
        ],
        last_updated: now,
    }];
    if two_providers {
        v.push(QuotaInfo {
            account_scope: None,
            id: "antigravity".to_string(),
            provider_name: "Antigravity".to_string(),
            short_name: "AGY".to_string(),
            plan: Some("Pro".to_string()),
            status: AvailabilityStatus::Connected,
            status_note: None,
            data_source: "preview".to_string(),
            windows: vec![
                QuotaWindow {
                    id: "5h".to_string(),
                    label: "Gemini · 5г".to_string(),
                    remaining_percent: 81.0,
                    used_percent: 19.0,
                    reset_at: Some(now + Duration::minutes(222)),
                },
                QuotaWindow {
                    id: "wk".to_string(),
                    label: "Gemini · Тиждень".to_string(),
                    remaining_percent: 26.0,
                    used_percent: 74.0,
                    reset_at: Some(now + Duration::hours(59)),
                },
            ],
            last_updated: now,
        });
    }
    v
}

#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn render_style_picker(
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
    let prev_pal = ThemePalette::resolve_preset(config.theme_mode, preview_preset)
        .with_accent(config.accent_override);
    let prev_icons = IconStyle::from_preset(preview_preset);
    let prev_r = (ThemePalette::effective_panel_radius(preview_preset, config.radius_override)
        * 0.85)
        .max(2.0)
        * s;

    // 1. REAL LIVE PREVIEW CARD (Taskbar Pill + Actual Flyout Layout + Quick Dark/Light toggle!)
    let prev_h = 234.0 * s;
    fill_rounded_rect(pixmap, pad, y, content_w, prev_h, prev_r, prev_pal.bg);
    stroke_rounded_rect(
        pixmap,
        pad,
        y,
        content_w,
        prev_h,
        prev_r,
        1.2 * s,
        prev_pal.border,
    );
    if matches!(preview_preset, StylePreset::Signature) {
        stroke_line(
            pixmap,
            pad + prev_r,
            y + 1.5,
            pad + content_w - prev_r,
            y + 1.5,
            2.0 * s,
            prev_pal.success,
        );
    }

    let px = pad + 10.0 * s;
    let pw = content_w - 20.0 * s;

    // Mini preview header: logo + preset label + Theme toggle chip + 3 style-matched icons
    renderer.draw_logo(
        pixmap,
        px.round() as i32,
        (y + 8.0 * s).round() as i32,
        (14.0 * s).round() as u32,
        prev_pal.is_dark,
    );
    let prev_title = preview_preset.label();
    if preview_preset == StylePreset::Paper {
        renderer.draw_serif(
            pixmap,
            prev_title,
            px + 20.0 * s,
            y + 8.0 * s,
            12.2 * s,
            prev_pal.text_primary,
            true,
        );
    } else if matches!(
        preview_preset,
        StylePreset::Terminal | StylePreset::Hud | StylePreset::Dot | StylePreset::Instrument
    ) {
        renderer.draw_mono_bold(
            pixmap,
            prev_title,
            px + 20.0 * s,
            y + 8.5 * s,
            11.8 * s,
            prev_pal.text_primary,
        );
    } else {
        renderer.draw_text(
            pixmap,
            prev_title,
            px + 20.0 * s,
            y + 8.0 * s,
            12.2 * s,
            prev_pal.text_primary,
            true,
        );
    }

    // Quick Dark/Light toggle button inside preview header
    let theme_chip_txt = if prev_pal.is_dark {
        "Темна"
    } else {
        "Світла"
    };
    let tcw = renderer.measure_text(theme_chip_txt, 10.0 * s, true) + 12.0 * s;
    let tc_rect = RectF {
        x: px + pw - 68.0 * s - tcw,
        y: y + 6.5 * s,
        w: tcw,
        h: 17.0 * s,
    };
    let tc_hov = hover_action == Some(&FlyoutAction::CycleTheme);
    fill_rounded_rect(
        pixmap,
        tc_rect.x,
        tc_rect.y,
        tc_rect.w,
        tc_rect.h,
        radius::XS * s,
        if tc_hov {
            prev_pal.hover
        } else {
            prev_pal.badge_bg
        },
    );
    renderer.draw_text(
        pixmap,
        theme_chip_txt,
        tc_rect.x + 6.0 * s,
        tc_rect.y + 2.5 * s,
        10.0 * s,
        prev_pal.text_secondary,
        true,
    );
    layout.buttons.push((tc_rect, FlyoutAction::CycleTheme));

    for (idx, ic) in [VectorIcon::Pin, VectorIcon::Refresh, VectorIcon::Settings]
        .iter()
        .enumerate()
    {
        let icx = px + pw - (2 - idx) as f32 * 20.0 * s - 8.0 * s;
        renderer.draw_ui_icon(
            pixmap,
            *ic,
            prev_icons,
            icx,
            y + 15.0 * s,
            13.0 * s,
            prev_pal.text_secondary,
            0.0,
            false,
        );
    }
    stroke_line(
        pixmap,
        px,
        y + 28.0 * s,
        px + pw,
        y + 28.0 * s,
        1.0,
        prev_pal.border_subtle,
    );

    // 1A. Real Taskbar Pill preview strip (like Design Lab!)
    let tb_strip_y = y + 32.0 * s;
    let tb_strip_h = 34.0 * s;
    let tb_bg = if prev_pal.is_dark {
        Color::from_rgba8(0x0D, 0x0F, 0x12, 230)
    } else {
        Color::from_rgba8(0xE6, 0xE9, 0xEE, 230)
    };
    fill_rounded_rect(pixmap, px, tb_strip_y, pw, tb_strip_h, 6.0 * s, tb_bg);
    let tb_demo = make_preview_quotas(true);
    let tb_s = s * 0.82;
    let tb_w_dip = crate::ui::taskbar::measure_pill_width_dip(
        renderer,
        &tb_demo,
        config.display_mode,
        preview_preset,
    );
    let tb_w_px = (tb_w_dip * tb_s).round().min(pw - 8.0 * s).max(40.0) as u32;
    let tb_h_px = (32.0 * tb_s).round().max(20.0) as u32;
    if let Some(tb_pm) = crate::ui::taskbar::render_taskbar_pixmap(
        renderer,
        &tb_demo,
        config.display_mode,
        preview_preset,
        !prev_pal.is_dark,
        crate::ui::taskbar::PillInteraction::Idle,
        tb_w_px,
        tb_h_px,
        tb_s,
    ) {
        let ox = px + (pw - tb_w_px as f32) * 0.5;
        let oy = tb_strip_y + (tb_strip_h - tb_h_px as f32) * 0.5;
        pixmap.draw_pixmap(
            ox.round() as i32,
            oy.round() as i32,
            tb_pm.as_ref(),
            &tiny_skia::PixmapPaint::default(),
            tiny_skia::Transform::identity(),
            None,
        );
    }

    // 1B. Real Flyout Layout preview below taskbar strip
    let two_prov = matches!(
        preview_preset.layout_kind(),
        LayoutKind::Terminal
            | LayoutKind::Orbit
            | LayoutKind::Instrument
            | LayoutKind::Swiss
            | LayoutKind::Modular
    );
    let demo_quotas = make_preview_quotas(two_prov);
    let body_dip = layouts::measure_overview_body_dip(&demo_quotas, preview_preset);
    let avail_dip = 160.0_f32;
    let body_y = tb_strip_y + tb_strip_h + 6.0 * s + ((avail_dip - body_dip).max(0.0) * 0.35) * s;
    let mut dummy_layout = FlyoutLayout::default();
    layouts::render_providers_layout(
        pixmap,
        renderer,
        &demo_quotas,
        preview_preset,
        &prev_pal,
        None,
        &mut dummy_layout,
        px,
        body_y,
        pw,
        s * 0.94,
    );

    y += prev_h + 10.0 * s;

    // 2. 2-Column Style Grid (8 per page x 3 pages = all 23 styles)
    let per_page = 8usize;
    let total_pages = StylePreset::ALL.len().div_ceil(per_page);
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
        let rect = RectF {
            x: tx,
            y: ty,
            w: tile_w,
            h: tile_h,
        };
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
            if is_selected {
                palette.success
            } else {
                palette.border_subtle
            },
        );

        // Color swatch dot representing the preset's accent/bg
        fill_circle(
            pixmap,
            tx + 13.0 * s,
            ty + tile_h * 0.5,
            4.5 * s,
            p_pal.success,
        );
        renderer.draw_text_ellipsis(
            pixmap,
            preset.label(),
            tx + 24.0 * s,
            ty + 9.5 * s,
            tile_w - 30.0 * s,
            12.0 * s,
            if is_selected {
                palette.text_primary
            } else {
                palette.text_secondary
            },
            is_selected,
        );
        layout.buttons.push((rect, action));
    }

    // 3. Pagination Footer (<  1 / 3  >)
    stroke_line(
        pixmap,
        pad,
        hf - 38.0 * s,
        pad + content_w,
        hf - 38.0 * s,
        1.0,
        palette.border_subtle,
    );
    let pbtn_w = 64.0 * s;
    let pbtn_h = 24.0 * s;
    let pbtn_y = hf - 31.0 * s;

    let prev_p = if cur_page == 0 {
        total_pages - 1
    } else {
        cur_page - 1
    };
    let next_p = (cur_page + 1) % total_pages;

    let r_prev = RectF {
        x: pad,
        y: pbtn_y,
        w: pbtn_w,
        h: pbtn_h,
    };
    let r_next = RectF {
        x: pad + content_w - pbtn_w,
        y: pbtn_y,
        w: pbtn_w,
        h: pbtn_h,
    };

    for (rect, txt, target_p) in [(r_prev, "‹ Назад", prev_p), (r_next, "Далі ›", next_p)]
    {
        let act = FlyoutAction::StylePickerPage(target_p);
        let hov = hover_action == Some(&act);
        fill_rounded_rect(
            pixmap,
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            radius::XS * s,
            if hov { palette.hover } else { palette.surface },
        );
        stroke_rounded_rect(
            pixmap,
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            radius::XS * s,
            1.0,
            palette.border_subtle,
        );
        let tw = renderer.measure_text(txt, 11.0 * s, true);
        renderer.draw_text(
            pixmap,
            txt,
            rect.x + (rect.w - tw) * 0.5,
            rect.y + 5.5 * s,
            11.0 * s,
            palette.text_primary,
            true,
        );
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

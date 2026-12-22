use super::*;

// 4. SWISS (Asymmetric 2-column typographic grid: giant 28px numeral left, crisp rules right!)
#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn render_swiss(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    palette: &ThemePalette,
    hover_action: Option<&FlyoutAction>,
    layout: &mut FlyoutLayout,
    pad: f32,
    mut y: f32,
    content_w: f32,
    s: f32,
) {
    for q in quotas {
        let row_h = 68.0 * s;
        let action = FlyoutAction::OpenProvider(q.id.clone());
        if hover_action == Some(&action) {
            fill_rounded_rect(pixmap, pad, y, content_w, row_h, 2.0, palette.hover);
        }

        let w0 = q.primary_5h_window();
        let w1 = q.weekly_window();
        let p5 = w0.map(|w| w.remaining_percent);
        let c5 = palette.level_color(QuotaLevel::from_remaining(p5));

        // Left: Giant 28px numeral
        let big = p5
            .map(|v| format!("{:.0}%", v))
            .unwrap_or_else(|| "—".into());
        let big_col = if p5.map(|v| v <= 10.0).unwrap_or(false) {
            palette.critical
        } else {
            palette.text_primary
        };
        renderer.draw_text(
            pixmap,
            &big,
            pad + 2.0 * s,
            y + 14.0 * s,
            28.0 * s,
            big_col,
            true,
        );

        // Right column
        let rx = pad + 88.0 * s;
        let rw = content_w - 90.0 * s;
        renderer.draw_provider_brand(
            pixmap,
            ProviderIcon::from_id(&q.id),
            rx + 7.0 * s,
            y + 16.0 * s,
            14.0 * s,
            palette.text_primary,
        );
        renderer.draw_text_ellipsis(
            pixmap,
            &q.provider_name,
            rx + 20.0 * s,
            y + 9.0 * s,
            rw - 20.0 * s,
            13.0 * s,
            palette.text_primary,
            true,
        );
        render_styled_bar(
            pixmap,
            BarKind::SharpBlock,
            rx,
            y + 31.0 * s,
            rw,
            p5.unwrap_or(0.0) / 100.0,
            c5,
            palette.track_bg,
            s,
        );

        let sub_l = format!("5г · {}", short_reset(w0.and_then(|w| w.reset_at)));
        renderer.draw_text(
            pixmap,
            &sub_l,
            rx,
            y + 43.0 * s,
            10.5 * s,
            palette.text_muted,
            false,
        );
        let sub_r = format!(
            "Тиж · {}",
            w1.map(|w| format!("{:.0}%", w.remaining_percent))
                .unwrap_or_else(|| "—".into())
        );
        let srw = renderer.measure_text(&sub_r, 10.5 * s, false);
        renderer.draw_text(
            pixmap,
            &sub_r,
            rx + rw - srw,
            y + 43.0 * s,
            10.5 * s,
            palette.text_muted,
            false,
        );

        stroke_line(
            pixmap,
            pad,
            y + row_h,
            pad + content_w,
            y + row_h,
            1.0,
            palette.border,
        );
        layout.buttons.push((
            RectF {
                x: pad,
                y,
                w: content_w,
                h: row_h,
            },
            action,
        ));
        y += row_h + 6.0 * s;
    }
}

// 5. MONOLITH (Vertical 10px slab column + massive 30px monochrome numeral!)
#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn render_monolith(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    palette: &ThemePalette,
    hover_action: Option<&FlyoutAction>,
    layout: &mut FlyoutLayout,
    pad: f32,
    mut y: f32,
    content_w: f32,
    s: f32,
) {
    for q in quotas {
        let ch = 80.0 * s;
        let action = FlyoutAction::OpenProvider(q.id.clone());
        let hov = hover_action == Some(&action);

        fill_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            ch,
            3.0 * s,
            if hov { palette.hover } else { palette.surface },
        );
        stroke_rounded_rect(pixmap, pad, y, content_w, ch, 3.0 * s, 1.0, palette.border);

        let w0 = q.primary_5h_window();
        let w1 = q.weekly_window();
        let p5 = w0.map(|w| w.remaining_percent);
        let c5 = palette.level_color(QuotaLevel::from_remaining(p5));

        // Vertical slab bar
        let sx = pad + 12.0 * s;
        let sy = y + 10.0 * s;
        let sh = 60.0 * s;
        fill_rounded_rect(pixmap, sx, sy, 10.0 * s, sh, 1.0, palette.track_bg);
        let fill_h = sh * (p5.unwrap_or(0.0) / 100.0).clamp(0.0, 1.0);
        if fill_h > 1.0 {
            fill_rounded_rect(pixmap, sx, sy + (sh - fill_h), 10.0 * s, fill_h, 1.0, c5);
        }

        let tx = pad + 34.0 * s;
        renderer.draw_text(
            pixmap,
            &q.provider_name,
            tx,
            y + 9.0 * s,
            12.0 * s,
            palette.text_secondary,
            false,
        );
        let rst = short_reset(w0.and_then(|w| w.reset_at));
        let rw = renderer.measure_text(&rst, 11.0 * s, false);
        renderer.draw_text(
            pixmap,
            &rst,
            pad + content_w - 12.0 * s - rw,
            y + 9.0 * s,
            11.0 * s,
            palette.text_muted,
            false,
        );

        let big = p5
            .map(|v| format!("{:.0}%", v))
            .unwrap_or_else(|| "—".into());
        renderer.draw_text(
            pixmap,
            &big,
            tx,
            y + 25.0 * s,
            28.0 * s,
            palette.text_primary,
            true,
        );

        let sub = format!(
            "WK {} · {}",
            w1.map(|w| format!("{:.0}%", w.remaining_percent))
                .unwrap_or_else(|| "—".into()),
            q.plan.as_deref().unwrap_or("—")
        );
        renderer.draw_text(
            pixmap,
            &sub,
            tx,
            y + 58.0 * s,
            10.5 * s,
            palette.text_muted,
            false,
        );

        layout.buttons.push((
            RectF {
                x: pad,
                y,
                w: content_w,
                h: ch,
            },
            action,
        ));
        y += ch + 8.0 * s;
    }
}

// 6. DOT (Nothing OS: uppercase mono + 20-dot circular matrix!)
#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn render_dot(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    palette: &ThemePalette,
    hover_action: Option<&FlyoutAction>,
    layout: &mut FlyoutLayout,
    pad: f32,
    mut y: f32,
    content_w: f32,
    s: f32,
) {
    for q in quotas {
        let ch = 74.0 * s;
        let action = FlyoutAction::OpenProvider(q.id.clone());
        let hov = hover_action == Some(&action);

        fill_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            ch,
            12.0 * s,
            if hov { palette.hover } else { palette.surface },
        );
        stroke_rounded_rect(pixmap, pad, y, content_w, ch, 12.0 * s, 1.0, palette.border);

        let cx = pad + 12.0 * s;
        let cw = content_w - 24.0 * s;
        let w0 = q.primary_5h_window();
        let w1 = q.weekly_window();
        let p5 = w0.map(|w| w.remaining_percent);
        let c5 = palette.level_color(QuotaLevel::from_remaining(p5));

        renderer.draw_mono(
            pixmap,
            &q.provider_name.to_uppercase(),
            cx,
            y + 11.0 * s,
            12.0 * s,
            palette.text_primary,
        );
        let pct = p5
            .map(|v| format!("{:.0}%", v))
            .unwrap_or_else(|| "—".into());
        let pw = renderer.measure_mono(&pct, 15.0 * s);
        renderer.draw_mono(
            pixmap,
            &pct,
            cx + cw - pw,
            y + 9.0 * s,
            15.0 * s,
            palette.text_primary,
        );

        render_styled_bar(
            pixmap,
            BarKind::DotMatrix,
            cx,
            y + 34.0 * s,
            cw,
            p5.unwrap_or(0.0) / 100.0,
            c5,
            palette.track_bg,
            s,
        );

        let sub_l = format!("5H RST {}", short_reset(w0.and_then(|w| w.reset_at)));
        renderer.draw_mono(
            pixmap,
            &sub_l,
            cx,
            y + 51.0 * s,
            10.0 * s,
            palette.text_muted,
        );
        let sub_r = format!(
            "WK {}",
            w1.map(|w| format!("{:.0}%", w.remaining_percent))
                .unwrap_or_else(|| "—".into())
        );
        let srw = renderer.measure_mono(&sub_r, 10.0 * s);
        renderer.draw_mono(
            pixmap,
            &sub_r,
            cx + cw - srw,
            y + 51.0 * s,
            10.0 * s,
            palette.text_muted,
        );

        layout.buttons.push((
            RectF {
                x: pad,
                y,
                w: content_w,
                h: ch,
            },
            action,
        ));
        y += ch + 8.0 * s;
    }
}

// 7. HORIZON (10px thick Time-Horizon ribbon with vertical white reset marker!)
#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn render_horizon(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    palette: &ThemePalette,
    hover_action: Option<&FlyoutAction>,
    layout: &mut FlyoutLayout,
    pad: f32,
    mut y: f32,
    content_w: f32,
    s: f32,
) {
    for q in quotas {
        let ch = 74.0 * s;
        let action = FlyoutAction::OpenProvider(q.id.clone());
        let hov = hover_action == Some(&action);

        fill_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            ch,
            12.0 * s,
            if hov { palette.hover } else { palette.surface },
        );
        stroke_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            ch,
            12.0 * s,
            1.0,
            palette.border_subtle,
        );

        let cx = pad + 12.0 * s;
        let cw = content_w - 24.0 * s;
        let w0 = q.primary_5h_window();
        let p5 = w0.map(|w| w.remaining_percent);
        let c5 = palette.level_color(QuotaLevel::from_remaining(p5));

        renderer.draw_provider_brand(
            pixmap,
            ProviderIcon::from_id(&q.id),
            cx + 7.5 * s,
            y + 17.0 * s,
            15.0 * s,
            palette.text_primary,
        );
        renderer.draw_text(
            pixmap,
            &q.provider_name,
            cx + 22.0 * s,
            y + 10.0 * s,
            13.0 * s,
            palette.text_primary,
            true,
        );
        let right = format!(
            "{} / {}",
            p5.map(|v| format!("{:.0}%", v))
                .unwrap_or_else(|| "—".into()),
            short_reset(w0.and_then(|w| w.reset_at))
        );
        let rw = renderer.measure_text(&right, 12.0 * s, true);
        renderer.draw_text(
            pixmap,
            &right,
            cx + cw - rw,
            y + 11.0 * s,
            12.0 * s,
            palette.text_primary,
            true,
        );

        // 10px thick horizon ribbon + vertical marker
        let ry = y + 34.0 * s;
        let rh = 10.0 * s;
        fill_rounded_rect(pixmap, cx, ry, cw, rh, rh * 0.5, palette.track_bg);
        let frac = (p5.unwrap_or(0.0) / 100.0).clamp(0.0, 1.0);
        if frac > 0.01 {
            fill_rounded_rect(pixmap, cx, ry, (cw * frac).max(rh), rh, rh * 0.5, c5);
        }
        stroke_line(
            pixmap,
            cx + cw * 0.65,
            ry - 1.0,
            cx + cw * 0.65,
            ry + rh + 1.0,
            2.0 * s,
            palette.text_primary,
        );

        renderer.draw_text(
            pixmap,
            "Зараз",
            cx,
            y + 51.0 * s,
            10.0 * s,
            palette.text_muted,
            false,
        );
        let r_end = format!("Скидання: {}", short_reset(w0.and_then(|w| w.reset_at)));
        let rew = renderer.measure_text(&r_end, 10.0 * s, false);
        renderer.draw_text(
            pixmap,
            &r_end,
            cx + cw - rew,
            y + 51.0 * s,
            10.0 * s,
            palette.text_muted,
            false,
        );

        layout.buttons.push((
            RectF {
                x: pad,
                y,
                w: content_w,
                h: ch,
            },
            action,
        ));
        y += ch + 8.0 * s;
    }
}

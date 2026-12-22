use super::*;

// 12. HUD (Technical monospace telemetry cards — matches Design Lab 11 HUD!)
#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn render_hud(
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
        let card_h = if q.windows.is_empty() {
            62.0 * s
        } else {
            (38.0 + 50.0 + ((q.windows.len().saturating_sub(1)) as f32) * 46.0 + 4.0) * s
        };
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
            3.0 * s,
            if hovered {
                palette.hover
            } else {
                palette.surface
            },
        );
        stroke_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            card_h,
            3.0 * s,
            1.0,
            if hovered {
                palette.success
            } else {
                palette.border
            },
        );

        let cx = pad + 12.0 * s;
        let cw = content_w - 24.0 * s;
        let mut cy = y + 11.0 * s;

        renderer.draw_provider_brand(
            pixmap,
            ProviderIcon::from_id(&q.id),
            cx + 8.0 * s,
            cy + 9.0 * s,
            16.0 * s,
            palette.text_primary,
        );
        let name_x = cx + 23.0 * s;
        renderer.draw_mono_bold(
            pixmap,
            &q.provider_name,
            name_x,
            cy + 1.0 * s,
            13.8 * s,
            palette.text_primary,
        );
        if let Some(plan) = &q.plan {
            let bx = name_x + renderer.measure_mono_bold(&q.provider_name, 13.8 * s) + 8.0 * s;
            let pw = renderer.measure_mono(plan, 10.5 * s) + 10.0 * s;
            fill_rounded_rect(
                pixmap,
                bx,
                cy + 2.0 * s,
                pw,
                16.0 * s,
                2.0 * s,
                palette.badge_bg,
            );
            renderer.draw_mono(
                pixmap,
                plan,
                bx + 5.0 * s,
                cy + 3.5 * s,
                10.5 * s,
                palette.text_secondary,
            );
        }

        let status_str = q.status.label_uk();
        let sw = renderer.measure_mono(status_str, 10.5 * s);
        let status_x = cx + cw - sw;
        let status_color = if q.status.is_problem() {
            palette.critical
        } else {
            palette.success
        };
        fill_circle(
            pixmap,
            status_x - 6.5 * s,
            cy + 9.0 * s,
            2.5 * s,
            status_color,
        );
        renderer.draw_mono(
            pixmap,
            status_str,
            status_x,
            cy + 3.5 * s,
            10.5 * s,
            palette.text_muted,
        );

        cy += 27.0 * s;

        for (idx, win) in q.windows.iter().enumerate() {
            let bar_col =
                palette.level_color(QuotaLevel::from_remaining(Some(win.remaining_percent)));
            let pct_str = format!("{:.0}%", win.remaining_percent);
            if idx == 0 {
                renderer.draw_mono(
                    pixmap,
                    &win.label,
                    cx,
                    cy + 3.0 * s,
                    11.5 * s,
                    palette.text_secondary,
                );
                let pct_w = renderer.measure_mono_bold(&pct_str, 21.0 * s);
                renderer.draw_mono_bold(
                    pixmap,
                    &pct_str,
                    cx + cw - pct_w,
                    cy - 3.0 * s,
                    21.0 * s,
                    palette.text_primary,
                );
                cy += 21.0 * s;
            } else {
                renderer.draw_mono(pixmap, &win.label, cx, cy, 11.0 * s, palette.text_secondary);
                let pct_w = renderer.measure_mono_bold(&pct_str, 13.5 * s);
                renderer.draw_mono_bold(
                    pixmap,
                    &pct_str,
                    cx + cw - pct_w,
                    cy - 0.5 * s,
                    13.5 * s,
                    palette.text_secondary,
                );
                cy += 17.0 * s;
            }

            render_styled_bar(
                pixmap,
                BarKind::Standard,
                cx,
                cy,
                cw,
                win.remaining_percent / 100.0,
                bar_col,
                palette.track_bg,
                s,
            );
            cy += 9.0 * s;
            renderer.draw_mono(
                pixmap,
                &format!("Скидання: {}", format_reset_time(win.reset_at)),
                cx,
                cy,
                10.2 * s,
                palette.text_muted,
            );
            cy += 20.0 * s;
        }

        layout.buttons.push((card_rect, action));
        y += card_h + space::SM * s;
    }
}

// 13. SIGNAL (Oscilloscope area waveform monitor — matches Design Lab 14 SIGNAL!)
#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn render_signal(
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
        let ch = 114.0 * s;
        let action = FlyoutAction::OpenProvider(q.id.clone());
        let hovered = hover_action == Some(&action);
        fill_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            ch,
            10.0 * s,
            if hovered {
                palette.hover
            } else {
                palette.surface
            },
        );
        stroke_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            ch,
            10.0 * s,
            1.0,
            if hovered {
                palette.border
            } else {
                palette.border_subtle
            },
        );

        let w0 = q.primary_5h_window();
        let p5 = w0.map(|w| w.remaining_percent);
        let pwk = q.weekly_window().map(|w| w.remaining_percent);
        let col = palette.level_color(QuotaLevel::from_remaining(p5));

        let cx = pad + 12.0 * s;
        let cw = content_w - 24.0 * s;

        // Top row: Icon + Name | Bold %
        renderer.draw_provider_brand(
            pixmap,
            ProviderIcon::from_id(&q.id),
            cx + 8.0 * s,
            y + 18.0 * s,
            16.0 * s,
            palette.text_primary,
        );
        renderer.draw_text(
            pixmap,
            &q.provider_name,
            cx + 22.0 * s,
            y + 10.0 * s,
            14.0 * s,
            palette.text_primary,
            true,
        );
        let ptxt = p5
            .map(|v| format!("{:.0}%", v))
            .unwrap_or_else(|| "—".into());
        let pw = renderer.measure_text(&ptxt, 16.5 * s, true);
        renderer.draw_text(
            pixmap,
            &ptxt,
            cx + cw - pw,
            y + 8.5 * s,
            16.5 * s,
            col,
            true,
        );

        // Full-width filled area waveform (only when 5h quota is known; never fabricate 50%)
        let gx = cx;
        let gy = y + 34.0 * s;
        let gw = cw;
        let gh = 48.0 * s;
        if let Some(cur) = p5 {
            let pts = [
                (cur + 16.0).min(100.0),
                (cur + 13.0).min(100.0),
                (cur + 9.0).min(100.0),
                (cur + 6.0).min(100.0),
                (cur + 3.0).min(100.0),
                cur,
            ];
            // Area polygon under curve
            let mut pb = tiny_skia::PathBuilder::new();
            pb.move_to(gx, gy + gh);
            for (i, &val) in pts.iter().enumerate() {
                let px = gx + (i as f32 / (pts.len() - 1) as f32) * gw;
                let py = gy + gh - (val / 100.0).clamp(0.08, 0.95) * gh;
                pb.line_to(px, py);
            }
            pb.line_to(gx + gw, gy + gh);
            pb.close();
            if let Some(path) = pb.finish() {
                let mut paint = tiny_skia::Paint::default();
                paint.set_color(
                    Color::from_rgba(col.red(), col.green(), col.blue(), 0.16).unwrap_or(col),
                );
                paint.anti_alias = true;
                pixmap.fill_path(
                    &path,
                    &paint,
                    tiny_skia::FillRule::Winding,
                    tiny_skia::Transform::identity(),
                    None,
                );
            }
            // Top waveform stroke + end dot
            for i in 0..pts.len() - 1 {
                let x1 = gx + (i as f32 / (pts.len() - 1) as f32) * gw;
                let y1 = gy + gh - (pts[i] / 100.0).clamp(0.08, 0.95) * gh;
                let x2 = gx + ((i + 1) as f32 / (pts.len() - 1) as f32) * gw;
                let y2 = gy + gh - (pts[i + 1] / 100.0).clamp(0.08, 0.95) * gh;
                stroke_line(pixmap, x1, y1, x2, y2, 2.0 * s, col);
            }
            let end_y = gy + gh - (cur / 100.0).clamp(0.08, 0.95) * gh;
            fill_circle(pixmap, gx + gw, end_y, 3.0 * s, col);
        } else {
            stroke_line(
                pixmap,
                gx,
                gy + gh * 0.72,
                gx + gw,
                gy + gh * 0.72,
                1.5 * s,
                palette.track_bg,
            );
        }

        // Bottom 3-column metrics: burn rate | weekly | reset
        let by = y + 90.0 * s;
        let burn_txt = p5
            .map(|cur| format!("~{:.1}%/год", ((100.0 - cur) / 5.0).max(0.0)))
            .unwrap_or_else(|| "—".to_string());
        renderer.draw_text(
            pixmap,
            &burn_txt,
            cx,
            by,
            10.5 * s,
            palette.text_muted,
            false,
        );
        if let Some(wk) = pwk {
            let wt = format!("Тиждень: {:.0}%", wk);
            let ww = renderer.measure_text(&wt, 10.5 * s, false);
            renderer.draw_text(
                pixmap,
                &wt,
                cx + (cw - ww) * 0.5,
                by,
                10.5 * s,
                palette.text_muted,
                false,
            );
        }
        let rst = w0
            .map(|w| format!("Скидання: {}", short_reset(w.reset_at)))
            .unwrap_or_else(|| "—".into());
        let rw = renderer.measure_text(&rst, 10.5 * s, false);
        renderer.draw_text(
            pixmap,
            &rst,
            cx + cw - rw,
            by,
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

// 14. MODULAR (2x2 numbered modular widget grid — clean, distinct 18 MODULAR!)
#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn render_modular(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    palette: &ThemePalette,
    hover_action: Option<&FlyoutAction>,
    layout: &mut FlyoutLayout,
    pad: f32,
    y_start: f32,
    content_w: f32,
    s: f32,
) {
    let gap = 8.0 * s;
    let cw = (content_w - gap) * 0.5;
    let ch = 78.0 * s;

    // Top row: Provider tiles [01], [02]
    for (idx, q) in quotas.iter().take(2).enumerate() {
        let tx = pad + idx as f32 * (cw + gap);
        let ty = y_start;
        let act = FlyoutAction::OpenProvider(q.id.clone());
        let hov = hover_action == Some(&act);
        let w0 = q.primary_5h_window();
        let p5 = w0.map(|w| w.remaining_percent);
        let col = palette.level_color(QuotaLevel::from_remaining(p5));

        fill_rounded_rect(
            pixmap,
            tx,
            ty,
            cw,
            ch,
            8.0 * s,
            if hov { palette.hover } else { palette.surface },
        );
        stroke_rounded_rect(
            pixmap,
            tx,
            ty,
            cw,
            ch,
            8.0 * s,
            1.0,
            if hov {
                palette.border
            } else {
                palette.border_subtle
            },
        );

        renderer.draw_mono(
            pixmap,
            &format!("0{}", idx + 1),
            tx + 10.0 * s,
            ty + 9.0 * s,
            9.5 * s,
            palette.text_muted,
        );
        renderer.draw_provider_brand(
            pixmap,
            ProviderIcon::from_id(&q.id),
            tx + cw - 16.0 * s,
            ty + 14.0 * s,
            14.0 * s,
            palette.text_primary,
        );
        renderer.draw_text_ellipsis(
            pixmap,
            &q.provider_name,
            tx + 28.0 * s,
            ty + 8.0 * s,
            cw - 54.0 * s,
            12.0 * s,
            palette.text_primary,
            true,
        );

        let ptxt = p5
            .map(|v| format!("{:.0}%", v))
            .unwrap_or_else(|| "—".into());
        renderer.draw_text(
            pixmap,
            &ptxt,
            tx + 10.0 * s,
            ty + 29.0 * s,
            22.0 * s,
            col,
            true,
        );
        render_styled_bar(
            pixmap,
            BarKind::Segmented,
            tx + 10.0 * s,
            ty + 59.0 * s,
            cw - 20.0 * s,
            p5.unwrap_or(0.0) / 100.0,
            col,
            palette.track_bg,
            s,
        );

        layout.buttons.push((
            RectF {
                x: tx,
                y: ty,
                w: cw,
                h: ch,
            },
            act,
        ));
    }

    // Bottom row: Module [03] Next Reset + Module [04] Weekly Reserves
    let y2 = y_start + ch + gap;
    let b_h = 78.0 * s;

    // [03] Nearest reset module
    fill_rounded_rect(pixmap, pad, y2, cw, b_h, 8.0 * s, palette.surface);
    stroke_rounded_rect(
        pixmap,
        pad,
        y2,
        cw,
        b_h,
        8.0 * s,
        1.0,
        palette.border_subtle,
    );
    renderer.draw_mono(
        pixmap,
        "03",
        pad + 10.0 * s,
        y2 + 9.0 * s,
        9.5 * s,
        palette.text_muted,
    );
    renderer.draw_text(
        pixmap,
        "Скидання",
        pad + 28.0 * s,
        y2 + 8.0 * s,
        11.5 * s,
        palette.text_secondary,
        true,
    );
    let mut ry = y2 + 30.0 * s;
    for q in quotas.iter().take(2) {
        let rst = q
            .primary_5h_window()
            .map(|w| short_reset(w.reset_at))
            .unwrap_or_else(|| "—".into());
        renderer.draw_text(
            pixmap,
            &q.short_name,
            pad + 10.0 * s,
            ry,
            11.0 * s,
            palette.text_muted,
            true,
        );
        let rw = renderer.measure_text(&rst, 11.5 * s, true);
        renderer.draw_text(
            pixmap,
            &rst,
            pad + cw - 10.0 * s - rw,
            ry,
            11.5 * s,
            palette.text_primary,
            true,
        );
        ry += 20.0 * s;
    }

    // [04] Weekly reserves module
    let x4 = pad + cw + gap;
    fill_rounded_rect(pixmap, x4, y2, cw, b_h, 8.0 * s, palette.surface);
    stroke_rounded_rect(pixmap, x4, y2, cw, b_h, 8.0 * s, 1.0, palette.border_subtle);
    renderer.draw_mono(
        pixmap,
        "04",
        x4 + 10.0 * s,
        y2 + 9.0 * s,
        9.5 * s,
        palette.text_muted,
    );
    renderer.draw_text(
        pixmap,
        "Тижневі",
        x4 + 28.0 * s,
        y2 + 8.0 * s,
        11.5 * s,
        palette.text_secondary,
        true,
    );
    let mut wy = y2 + 30.0 * s;
    for q in quotas.iter().take(2) {
        let wk = q.weekly_window().map(|w| w.remaining_percent);
        let wtxt = wk
            .map(|v| format!("{:.0}%", v))
            .unwrap_or_else(|| "—".into());
        let wcol = palette.level_color(QuotaLevel::from_remaining(wk));
        renderer.draw_text(
            pixmap,
            &q.short_name,
            x4 + 10.0 * s,
            wy,
            11.0 * s,
            palette.text_muted,
            true,
        );
        let ww = renderer.measure_text(&wtxt, 12.0 * s, true);
        renderer.draw_text(
            pixmap,
            &wtxt,
            x4 + cw - 10.0 * s - ww,
            wy,
            12.0 * s,
            wcol,
            true,
        );
        wy += 20.0 * s;
    }
}

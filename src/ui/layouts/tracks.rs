use super::*;

// 8. DUAL TRACK (20 QUOTRA SIGNATURE & 21 QUOTRA ONE — unified dual-track telemetry bar!)
#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn render_dual_track(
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
        let ch = if q.windows.is_empty() {
            60.0 * s
        } else {
            90.0 * s
        };
        let action = FlyoutAction::OpenProvider(q.id.clone());
        let hov = hover_action == Some(&action);

        fill_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            ch,
            10.0 * s,
            if hov { palette.hover } else { palette.surface },
        );
        stroke_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            ch,
            10.0 * s,
            1.0,
            if hov {
                palette.border
            } else {
                palette.border_subtle
            },
        );

        let cx = pad + 12.0 * s;
        let cw = content_w - 24.0 * s;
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
            cx + 23.0 * s,
            y + 10.0 * s,
            14.0 * s,
            palette.text_primary,
            true,
        );

        if let Some(w0) = q.primary_5h_window() {
            let w1 = q.weekly_window();
            let c5 = palette.level_color(QuotaLevel::from_remaining(Some(w0.remaining_percent)));
            let cw_col =
                palette.level_color(QuotaLevel::from_remaining(w1.map(|w| w.remaining_percent)));

            let pct = format!("{:.0}%", w0.remaining_percent);
            let pw = renderer.measure_text(&pct, 22.0 * s, true);
            renderer.draw_text(
                pixmap,
                &pct,
                cx + cw - pw,
                y + 8.0 * s,
                22.0 * s,
                palette.text_primary,
                true,
            );

            // Thick primary 5h track + micro-hairline weekly track directly beneath!
            let ty = y + 40.0 * s;
            fill_rounded_rect(pixmap, cx, ty, cw, 6.0 * s, 3.0 * s, palette.track_bg);
            if w0.remaining_percent > 0.0 {
                fill_rounded_rect(
                    pixmap,
                    cx,
                    ty,
                    (cw * (w0.remaining_percent / 100.0)).max(6.0 * s),
                    6.0 * s,
                    3.0 * s,
                    c5,
                );
            }

            if let Some(wk) = w1 {
                let wy = ty + 8.5 * s;
                fill_rounded_rect(pixmap, cx, wy, cw, 2.5 * s, 1.2 * s, palette.track_bg);
                if wk.remaining_percent > 0.0 {
                    fill_rounded_rect(
                        pixmap,
                        cx,
                        wy,
                        (cw * (wk.remaining_percent / 100.0)).max(3.0 * s),
                        2.5 * s,
                        1.2 * s,
                        cw_col,
                    );
                }
            }

            let left = format!("Скидання: {}", short_reset(w0.reset_at));
            renderer.draw_text(
                pixmap,
                &left,
                cx,
                y + 65.0 * s,
                11.0 * s,
                palette.text_muted,
                false,
            );
            if let Some(wk) = w1 {
                let right = format!("Тиж · {:.0}%", wk.remaining_percent);
                let rw = renderer.measure_text(&right, 11.0 * s, false);
                renderer.draw_text(
                    pixmap,
                    &right,
                    cx + cw - rw,
                    y + 65.0 * s,
                    11.0 * s,
                    palette.text_secondary,
                    false,
                );
            }
        } else if let Some(wk) = q.weekly_window() {
            let cw_col =
                palette.level_color(QuotaLevel::from_remaining(Some(wk.remaining_percent)));
            let pw = renderer.measure_text("—", 22.0 * s, true);
            renderer.draw_text(
                pixmap,
                "—",
                cx + cw - pw,
                y + 8.0 * s,
                22.0 * s,
                palette.text_muted,
                true,
            );

            let ty = y + 40.0 * s;
            fill_rounded_rect(pixmap, cx, ty, cw, 6.0 * s, 3.0 * s, palette.track_bg);
            let wy = ty + 8.5 * s;
            fill_rounded_rect(pixmap, cx, wy, cw, 2.5 * s, 1.2 * s, palette.track_bg);
            if wk.remaining_percent > 0.0 {
                fill_rounded_rect(
                    pixmap,
                    cx,
                    wy,
                    (cw * (wk.remaining_percent / 100.0)).max(3.0 * s),
                    2.5 * s,
                    1.2 * s,
                    cw_col,
                );
            }
            renderer.draw_text(
                pixmap,
                "5г: —",
                cx,
                y + 65.0 * s,
                11.0 * s,
                palette.text_muted,
                false,
            );
            let right = format!("Тиж · {:.0}%", wk.remaining_percent);
            let rw = renderer.measure_text(&right, 11.0 * s, false);
            renderer.draw_text(
                pixmap,
                &right,
                cx + cw - rw,
                y + 65.0 * s,
                11.0 * s,
                palette.text_secondary,
                false,
            );
        } else {
            let note = q.status_note.as_deref().unwrap_or("Дані недоступні");
            renderer.draw_text_ellipsis(
                pixmap,
                note,
                cx,
                y + 36.0 * s,
                cw,
                11.5 * s,
                palette.text_muted,
                false,
            );
        }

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

// 9. BENTO / SIGNAL / QUOTRA PRO (Hero card + inline sparkline + 2-col compact secondary tiles!)
#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn render_bento(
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
    let Some(hero) = quotas.first() else { return };
    let hh = 104.0 * s;
    let action = FlyoutAction::OpenProvider(hero.id.clone());
    let hov = hover_action == Some(&action);

    fill_rounded_rect(
        pixmap,
        pad,
        y_start,
        content_w,
        hh,
        11.0 * s,
        if hov { palette.hover } else { palette.surface },
    );
    stroke_rounded_rect(
        pixmap,
        pad,
        y_start,
        content_w,
        hh,
        11.0 * s,
        1.0,
        palette.border,
    );

    let cx = pad + 12.0 * s;
    let cw = content_w - 24.0 * s;
    let w0 = hero.primary_5h_window();
    let w1 = hero.weekly_window();
    let p5 = w0.map(|w| w.remaining_percent);
    let c5 = palette.level_color(QuotaLevel::from_remaining(p5));

    renderer.draw_provider_brand(
        pixmap,
        ProviderIcon::from_id(&hero.id),
        cx + 8.0 * s,
        y_start + 17.0 * s,
        16.0 * s,
        palette.text_primary,
    );
    renderer.draw_text(
        pixmap,
        &hero.provider_name,
        cx + 22.0 * s,
        y_start + 10.0 * s,
        13.5 * s,
        palette.text_primary,
        true,
    );

    let big = p5
        .map(|v| format!("{:.0}%", v))
        .unwrap_or_else(|| "—".into());
    renderer.draw_text(
        pixmap,
        &big,
        cx,
        y_start + 30.0 * s,
        26.0 * s,
        palette.text_primary,
        true,
    );

    // Inline mini telemetry trend line on right of Hero (only when 5h quota is known; never fabricate 50%)
    let sx = cx + cw - 110.0 * s;
    let sy = y_start + 34.0 * s;
    if let Some(cur) = p5 {
        let pts = [
            (cur + 16.0).min(100.0),
            (cur + 12.0).min(100.0),
            (cur + 9.0).min(100.0),
            (cur + 4.0).min(100.0),
            cur,
        ];
        for i in 0..pts.len() - 1 {
            let x1 = sx + i as f32 * 26.0 * s;
            let y1 = sy + (1.0 - pts[i] / 100.0) * 26.0 * s;
            let x2 = sx + (i + 1) as f32 * 26.0 * s;
            let y2 = sy + (1.0 - pts[i + 1] / 100.0) * 26.0 * s;
            stroke_line(pixmap, x1, y1, x2, y2, 1.8 * s, c5);
        }
        fill_circle(
            pixmap,
            sx + 104.0 * s,
            sy + (1.0 - cur / 100.0) * 26.0 * s,
            2.5 * s,
            c5,
        );
    } else {
        stroke_line(
            pixmap,
            sx,
            sy + 18.0 * s,
            sx + 104.0 * s,
            sy + 18.0 * s,
            1.5 * s,
            palette.track_bg,
        );
    }

    render_styled_bar(
        pixmap,
        BarKind::Standard,
        cx,
        y_start + 68.0 * s,
        cw,
        p5.unwrap_or(0.0) / 100.0,
        c5,
        palette.track_bg,
        s,
    );
    let foot_l = format!("5г · {}", short_reset(w0.and_then(|w| w.reset_at)));
    renderer.draw_text(
        pixmap,
        &foot_l,
        cx,
        y_start + 80.0 * s,
        10.5 * s,
        palette.text_muted,
        false,
    );
    if let Some(wk) = w1 {
        let foot_r = format!("Тиж · {:.0}%", wk.remaining_percent);
        let rw = renderer.measure_text(&foot_r, 10.5 * s, false);
        renderer.draw_text(
            pixmap,
            &foot_r,
            cx + cw - rw,
            y_start + 80.0 * s,
            10.5 * s,
            palette.text_muted,
            false,
        );
    }
    layout.buttons.push((
        RectF {
            x: pad,
            y: y_start,
            w: content_w,
            h: hh,
        },
        action,
    ));

    // Secondary tiles below
    let sub_y = y_start + hh + 8.0 * s;
    let rest = &quotas[1..];
    let gap = 8.0 * s;
    let cols = rest.len().clamp(1, 2);
    let tw = (content_w - gap * (cols as f32 - 1.0)) / cols as f32;
    let th = 70.0 * s;

    for (i, q) in rest.iter().enumerate() {
        let tx = pad + (i % 2) as f32 * (tw + gap);
        let ty = sub_y + (i / 2) as f32 * (th + gap);
        let act = FlyoutAction::OpenProvider(q.id.clone());
        let h2 = hover_action == Some(&act);
        let qw0 = q.primary_5h_window();
        let qp5 = qw0.map(|w| w.remaining_percent);
        let qc = palette.level_color(QuotaLevel::from_remaining(qp5));

        fill_rounded_rect(
            pixmap,
            tx,
            ty,
            tw,
            th,
            10.0 * s,
            if h2 { palette.hover } else { palette.surface },
        );
        stroke_rounded_rect(pixmap, tx, ty, tw, th, 10.0 * s, 1.0, palette.border_subtle);

        renderer.draw_provider_brand(
            pixmap,
            ProviderIcon::from_id(&q.id),
            tx + 16.0 * s,
            ty + 16.0 * s,
            14.0 * s,
            palette.text_primary,
        );
        renderer.draw_text_ellipsis(
            pixmap,
            &q.provider_name,
            tx + 27.0 * s,
            ty + 10.0 * s,
            tw - 36.0 * s,
            12.0 * s,
            palette.text_primary,
            true,
        );
        let ptxt = qp5
            .map(|v| format!("{:.0}%", v))
            .unwrap_or_else(|| "—".into());
        renderer.draw_text(
            pixmap,
            &ptxt,
            tx + 10.0 * s,
            ty + 29.0 * s,
            17.0 * s,
            qc,
            true,
        );
        render_styled_bar(
            pixmap,
            BarKind::Hairline,
            tx + 10.0 * s,
            ty + 52.0 * s,
            tw - 20.0 * s,
            qp5.unwrap_or(0.0) / 100.0,
            qc,
            palette.track_bg,
            s,
        );
        layout.buttons.push((
            RectF {
                x: tx,
                y: ty,
                w: tw,
                h: th,
            },
            act,
        ));
    }
}

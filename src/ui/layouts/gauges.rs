use super::*;

// 1. TERMINAL / HUD (Monospace developer TUI — matches Design Lab 10 TERMINAL!)
#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn render_terminal(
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
    let box_h = (16.0 + (quotas.len() as f32) * 66.0) * s;
    fill_rounded_rect(
        pixmap,
        pad,
        y_start,
        content_w,
        box_h,
        4.0 * s,
        palette.surface,
    );
    stroke_rounded_rect(
        pixmap,
        pad,
        y_start,
        content_w,
        box_h,
        4.0 * s,
        1.0,
        palette.border,
    );

    let cx = pad + 11.0 * s;
    let cw = content_w - 22.0 * s;
    let mut cy = y_start + 10.0 * s;

    for q in quotas {
        let row_h = 62.0 * s;
        let action = FlyoutAction::OpenProvider(q.id.clone());
        if hover_action == Some(&action) {
            fill_rounded_rect(
                pixmap,
                pad + 4.0 * s,
                cy - 3.0 * s,
                content_w - 8.0 * s,
                row_h,
                3.0 * s,
                palette.hover,
            );
        }

        // Line 1: CDX   OpenAI Codex   [ПІДКЛЮЧЕНО]
        renderer.draw_mono_bold(
            pixmap,
            &q.short_name,
            cx,
            cy,
            12.2 * s,
            palette.text_primary,
        );
        renderer.draw_mono(
            pixmap,
            &q.provider_name,
            cx + 38.0 * s,
            cy,
            11.5 * s,
            palette.text_secondary,
        );
        let st = format!("[{}]", q.status.label_uk().to_uppercase());
        let st_col = if q.status.is_problem() {
            palette.critical
        } else if q.status.has_fresh_data() {
            palette.success
        } else {
            palette.text_muted
        };
        let stw = renderer.measure_mono(&st, 10.5 * s);
        renderer.draw_mono(pixmap, &st, cx + cw - stw, cy + 0.5 * s, 10.5 * s, st_col);

        // Line 2: 5H [████████░░] 73%  rst:2г 14хв
        let w0 = q.primary_5h_window();
        let c5 = palette.level_color(QuotaLevel::from_remaining(w0.map(|w| w.remaining_percent)));
        let line5 = format!(
            "5H {}  rst:{}",
            ascii_bar(w0.map(|w| w.remaining_percent)),
            short_reset(w0.and_then(|w| w.reset_at))
        );
        renderer.draw_mono(pixmap, &line5, cx, cy + 19.0 * s, 11.2 * s, c5);

        // Line 3: WK [████░░░░░░] 42%  rst:3д 6г
        let w1 = q.weekly_window();
        let linew = format!(
            "WK {}  rst:{}",
            ascii_bar(w1.map(|w| w.remaining_percent)),
            short_reset(w1.and_then(|w| w.reset_at))
        );
        renderer.draw_mono(
            pixmap,
            &linew,
            cx,
            cy + 36.0 * s,
            11.2 * s,
            palette.text_secondary,
        );

        layout.buttons.push((
            RectF {
                x: pad,
                y: cy - 3.0 * s,
                w: content_w,
                h: row_h,
            },
            action,
        ));
        cy += 66.0 * s;
    }
}

// 2. ORBIT / QUOTRA X (2-column radial concentric dual-ring cards!)
#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn render_orbit(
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
    let card_w = (content_w - gap) * 0.5;
    let card_h = 140.0 * s;

    for (i, q) in quotas.iter().enumerate() {
        let col = i % 2;
        let row = i / 2;
        let x = pad + col as f32 * (card_w + gap);
        let y = y_start + row as f32 * (card_h + gap);
        let action = FlyoutAction::OpenProvider(q.id.clone());
        let hov = hover_action == Some(&action);

        fill_rounded_rect(
            pixmap,
            x,
            y,
            card_w,
            card_h,
            12.0 * s,
            if hov { palette.hover } else { palette.surface },
        );
        stroke_rounded_rect(
            pixmap,
            x,
            y,
            card_w,
            card_h,
            12.0 * s,
            1.0,
            if hov {
                palette.border
            } else {
                palette.border_subtle
            },
        );

        // Top: icon + name
        renderer.draw_provider_brand(
            pixmap,
            ProviderIcon::from_id(&q.id),
            x + 17.0 * s,
            y + 17.0 * s,
            14.0 * s,
            palette.text_primary,
        );
        renderer.draw_text_ellipsis(
            pixmap,
            &q.provider_name,
            x + 28.0 * s,
            y + 10.0 * s,
            card_w - 36.0 * s,
            12.5 * s,
            palette.text_primary,
            true,
        );

        // Center: dual concentric rings (outer = 5h, inner = weekly)
        let rcx = x + card_w * 0.5;
        let rcy = y + 70.0 * s;
        let r_out = 30.0 * s;
        let r_in = 22.0 * s;
        let w0 = q.primary_5h_window();
        let w1 = q.weekly_window();
        let p5 = w0.map(|w| w.remaining_percent);
        let pw = w1.map(|w| w.remaining_percent);
        let c5 = palette.level_color(QuotaLevel::from_remaining(p5));
        let cw_col = palette.level_color(QuotaLevel::from_remaining(pw));

        stroke_arc_ring(
            pixmap,
            rcx,
            rcy,
            r_out,
            4.5 * s,
            -PI * 0.5,
            std::f32::consts::TAU,
            palette.track_bg,
        );
        if let Some(v) = p5 {
            stroke_arc_ring(
                pixmap,
                rcx,
                rcy,
                r_out,
                4.5 * s,
                -PI * 0.5,
                std::f32::consts::TAU * (v / 100.0).clamp(0.0, 1.0),
                c5,
            );
        }
        stroke_arc_ring(
            pixmap,
            rcx,
            rcy,
            r_in,
            3.2 * s,
            -PI * 0.5,
            std::f32::consts::TAU,
            palette.track_bg,
        );
        if let Some(v) = pw {
            stroke_arc_ring(
                pixmap,
                rcx,
                rcy,
                r_in,
                3.2 * s,
                -PI * 0.5,
                std::f32::consts::TAU * (v / 100.0).clamp(0.0, 1.0),
                cw_col,
            );
        }

        let pct_str = p5
            .map(|v| format!("{:.0}%", v))
            .unwrap_or_else(|| "—".into());
        let tw = renderer.measure_text(&pct_str, 13.5 * s, true);
        renderer.draw_text(
            pixmap,
            &pct_str,
            rcx - tw * 0.5,
            rcy - 7.5 * s,
            13.5 * s,
            palette.text_primary,
            true,
        );

        // Bottom metadata
        let left_meta = format!("5г · {}", short_reset(w0.and_then(|w| w.reset_at)));
        renderer.draw_text(
            pixmap,
            &left_meta,
            x + 10.0 * s,
            y + 116.0 * s,
            10.0 * s,
            palette.text_muted,
            false,
        );
        let right_meta = format!(
            "Тиж · {}",
            pw.map(|v| format!("{:.0}%", v))
                .unwrap_or_else(|| "—".into())
        );
        let rmw = renderer.measure_text(&right_meta, 10.0 * s, false);
        renderer.draw_text(
            pixmap,
            &right_meta,
            x + card_w - 10.0 * s - rmw,
            y + 116.0 * s,
            10.0 * s,
            palette.text_muted,
            false,
        );

        layout.buttons.push((
            RectF {
                x,
                y,
                w: card_w,
                h: card_h,
            },
            action,
        ));
    }
}

// 3. INSTRUMENT (2-column Teenage Engineering / Braun analog semicircular dial gauges + LED!)
#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn render_instrument(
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
    let card_w = (content_w - gap) * 0.5;
    let card_h = 130.0 * s;

    for (i, q) in quotas.iter().enumerate() {
        let col = i % 2;
        let row = i / 2;
        let x = pad + col as f32 * (card_w + gap);
        let y = y_start + row as f32 * (card_h + gap);
        let action = FlyoutAction::OpenProvider(q.id.clone());
        let hov = hover_action == Some(&action);

        fill_rounded_rect(
            pixmap,
            x,
            y,
            card_w,
            card_h,
            7.0 * s,
            if hov { palette.hover } else { palette.surface },
        );
        stroke_rounded_rect(pixmap, x, y, card_w, card_h, 7.0 * s, 1.2, palette.border);

        let w0 = q.primary_5h_window();
        let w1 = q.weekly_window();
        let p5 = w0.map(|w| w.remaining_percent);
        let c5 = palette.level_color(QuotaLevel::from_remaining(p5));

        // LED + Short code
        fill_circle(pixmap, x + 14.0 * s, y + 16.0 * s, 3.5 * s, c5);
        renderer.draw_mono(
            pixmap,
            &q.short_name,
            x + 23.0 * s,
            y + 10.0 * s,
            12.0 * s,
            palette.text_primary,
        );
        if let Some(plan) = &q.plan {
            let pw = renderer.measure_mono(plan, 10.0 * s);
            renderer.draw_mono(
                pixmap,
                plan,
                x + card_w - 10.0 * s - pw,
                y + 11.0 * s,
                10.0 * s,
                palette.text_muted,
            );
        }

        // Semicircular 180-degree analog gauge
        let gcx = x + card_w * 0.5;
        let gcy = y + 84.0 * s;
        let gr = 34.0 * s;
        stroke_arc_ring(pixmap, gcx, gcy, gr, 5.5 * s, PI, PI, palette.track_bg);
        if let Some(v) = p5 {
            stroke_arc_ring(
                pixmap,
                gcx,
                gcy,
                gr,
                5.5 * s,
                PI,
                PI * (v / 100.0).clamp(0.0, 1.0),
                c5,
            );
        }

        let pct_str = p5
            .map(|v| format!("{:.0}%", v))
            .unwrap_or_else(|| "—".into());
        let tw = renderer.measure_mono(&pct_str, 16.0 * s);
        renderer.draw_mono(
            pixmap,
            &pct_str,
            gcx - tw * 0.5,
            gcy - 18.0 * s,
            16.0 * s,
            palette.text_primary,
        );

        // Footer telemetry
        let wk = format!(
            "W:{}",
            w1.map(|w| format!("{:.0}%", w.remaining_percent))
                .unwrap_or_else(|| "—".into())
        );
        renderer.draw_mono(
            pixmap,
            &wk,
            x + 10.0 * s,
            y + 106.0 * s,
            10.0 * s,
            palette.text_muted,
        );
        let rst = format!("RST {}", short_reset(w0.and_then(|w| w.reset_at)));
        let rw = renderer.measure_mono(&rst, 10.0 * s);
        renderer.draw_mono(
            pixmap,
            &rst,
            x + card_w - 10.0 * s - rw,
            y + 106.0 * s,
            10.0 * s,
            palette.text_muted,
        );

        layout.buttons.push((
            RectF {
                x,
                y,
                w: card_w,
                h: card_h,
            },
            action,
        ));
    }
}

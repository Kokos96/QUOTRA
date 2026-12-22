use super::*;

#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn render_provider_detail(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    history: &UsageHistory,
    config: &AppConfig,
    pid: &str,
    hours: i64,
    palette: &ThemePalette,
    hover_action: Option<&FlyoutAction>,
    layout: &mut FlyoutLayout,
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
    fill_rounded_rect(
        pixmap,
        pad,
        y,
        content_w,
        info_h,
        radius::MD * s,
        palette.surface,
    );
    stroke_rounded_rect(
        pixmap,
        pad,
        y,
        content_w,
        info_h,
        radius::MD * s,
        1.0,
        palette.border_subtle,
    );

    let cx = pad + 12.0 * s;
    let cw = content_w - 24.0 * s;
    let status_line = match &q.plan {
        Some(p) => format!("Статус: {}  ·  Тариф: {}", q.status.label_uk(), p),
        None => format!("Статус: {}", q.status.label_uk()),
    };
    renderer.draw_text(
        pixmap,
        &status_line,
        cx,
        y + 10.0 * s,
        12.0 * s,
        palette.text_primary,
        true,
    );

    // Quick "Open Service" link button in top-right of status card
    let open_act = FlyoutAction::OpenProviderService(q.id.clone());
    let open_lbl = if config.language == crate::i18n::Lang::Uk {
        "Відкрити ›"
    } else {
        "Open ›"
    };
    let ow = renderer.measure_text(open_lbl, 10.0 * s, true) + 12.0 * s;
    let open_r = RectF {
        x: cx + cw - ow,
        y: y + 7.5 * s,
        w: ow,
        h: 18.0 * s,
    };
    let open_hov = hover_action == Some(&open_act);
    fill_rounded_rect(
        pixmap,
        open_r.x,
        open_r.y,
        open_r.w,
        open_r.h,
        radius::XS * s,
        if open_hov {
            palette.hover
        } else {
            palette.badge_bg
        },
    );
    renderer.draw_text(
        pixmap,
        open_lbl,
        open_r.x + 6.0 * s,
        open_r.y + 3.0 * s,
        10.0 * s,
        palette.text_secondary,
        true,
    );
    layout.buttons.push((open_r, open_act));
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
    let upd = q
        .last_updated
        .with_timezone(&Local)
        .format("%d.%m.%Y о %H:%M:%S");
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
        fill_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            nh,
            radius::MD * s,
            palette.surface,
        );
        stroke_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            nh,
            radius::MD * s,
            1.0,
            palette.border_subtle,
        );
        let note = q
            .status_note
            .as_deref()
            .unwrap_or("Дані про квоти недоступні");
        renderer.draw_text_ellipsis(
            pixmap,
            note,
            cx,
            y + 18.0 * s,
            cw,
            11.5 * s,
            palette.text_muted,
            false,
        );
        y += nh + space::SM * s;
    } else {
        for win in &q.windows {
            let wh = 70.0 * s;
            fill_rounded_rect(
                pixmap,
                pad,
                y,
                content_w,
                wh,
                radius::MD * s,
                palette.surface,
            );
            stroke_rounded_rect(
                pixmap,
                pad,
                y,
                content_w,
                wh,
                radius::MD * s,
                1.0,
                palette.border_subtle,
            );

            let level = QuotaLevel::from_remaining(Some(win.remaining_percent));
            renderer.draw_text(
                pixmap,
                &win.label,
                cx,
                y + 10.0 * s,
                12.5 * s,
                palette.text_primary,
                true,
            );

            let pct = format!("{:.0}%", win.remaining_percent);
            let pw = renderer.measure_text(&pct, 18.0 * s, true);
            renderer.draw_text(
                pixmap,
                &pct,
                cx + cw - pw,
                y + 5.0 * s,
                18.0 * s,
                palette.text_primary,
                true,
            );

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

    // Usage History Sparkline (24h / 7d toggleable, real samples only)
    let hist_h = 100.0 * s;
    fill_rounded_rect(
        pixmap,
        pad,
        y,
        content_w,
        hist_h,
        radius::MD * s,
        palette.surface,
    );
    stroke_rounded_rect(
        pixmap,
        pad,
        y,
        content_w,
        hist_h,
        radius::MD * s,
        1.0,
        palette.border_subtle,
    );

    let uk = config.language == crate::i18n::Lang::Uk;
    let hist_title = if uk { "Історія" } else { "History" };
    renderer.draw_text(
        pixmap,
        hist_title,
        cx,
        y + 10.0 * s,
        12.0 * s,
        palette.text_secondary,
        true,
    );
    let htw = renderer.measure_text(hist_title, 12.0 * s, true);

    // 24h / 7d toggle pills next to title
    for (idx, (hrs, lbl)) in [
        (24i64, if uk { "24г" } else { "24h" }),
        (168i64, if uk { "7д" } else { "7d" }),
    ]
    .iter()
    .enumerate()
    {
        let bw = 28.0 * s;
        let bx = cx + htw + 8.0 * s + idx as f32 * (bw + 4.0 * s);
        let br = RectF {
            x: bx,
            y: y + 8.0 * s,
            w: bw,
            h: 16.0 * s,
        };
        let act = FlyoutAction::DetailRange(q.id.clone(), *hrs);
        let active = hours == *hrs;
        let hov = hover_action == Some(&act);
        fill_rounded_rect(
            pixmap,
            br.x,
            br.y,
            br.w,
            br.h,
            radius::XS * s,
            if active {
                palette.accent_bg
            } else if hov {
                palette.hover
            } else {
                palette.badge_bg
            },
        );
        let lw = renderer.measure_text(lbl, 9.5 * s, active);
        renderer.draw_text(
            pixmap,
            lbl,
            br.x + (br.w - lw) * 0.5,
            br.y + 2.5 * s,
            9.5 * s,
            if active {
                palette.success
            } else {
                palette.text_muted
            },
            active,
        );
        layout.buttons.push((br, act));
    }

    let t = tr(config.language);
    let primary_id = q
        .primary_5h_window()
        .map(|w| w.id.as_str())
        .unwrap_or("primary");
    let samples = history.recent_for_window(q, primary_id, hours);

    // ETA forecast badge in top-right of history card (real history only!)
    if let Some((rate_hr, eta_mins)) = q
        .fresh_primary()
        .and_then(|pct| history.estimate_exhaustion(q, primary_id, pct))
    {
        let eta_str = if eta_mins >= 60 {
            format!(
                "~{:.1}%/h · ~{}h {}m",
                rate_hr,
                eta_mins / 60,
                eta_mins % 60
            )
        } else {
            format!("~{:.1}%/h · ~{}m", rate_hr, eta_mins)
        };
        let ew = renderer.measure_text(&eta_str, 10.5 * s, true);
        renderer.draw_text(
            pixmap,
            &eta_str,
            cx + cw - ew,
            y + 10.5 * s,
            10.5 * s,
            palette.warning,
            true,
        );
    } else {
        let ew = renderer.measure_text(t.eta_not_enough, 9.5 * s, false);
        renderer.draw_text(
            pixmap,
            t.eta_not_enough,
            cx + cw - ew,
            y + 11.5 * s,
            9.5 * s,
            palette.text_muted,
            false,
        );
    }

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
        stroke_line(
            pixmap,
            gx,
            gy + gh,
            gx + gw,
            gy + gh,
            1.0,
            palette.border_subtle,
        );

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

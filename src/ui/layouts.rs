use crate::providers::QuotaInfo;
use crate::ui::flyout::{FlyoutAction, FlyoutLayout};
use crate::ui::render::{
    draw_vector_icon, fill_circle, fill_rounded_rect, format_reset_time, stroke_arc_ring,
    stroke_line, stroke_rounded_rect, ProviderIcon, RectF, Renderer, VectorIcon,
};
use crate::ui::theme::{radius, space, BarKind, LayoutKind, QuotaLevel, StylePreset, ThemePalette};
use std::f32::consts::PI;
use tiny_skia::{Color, Pixmap};

pub fn measure_overview_body_dip(quotas: &[QuotaInfo], preset: StylePreset) -> f32 {
    if quotas.is_empty() {
        return 68.0;
    }
    match preset.layout_kind() {
        LayoutKind::Orbit => {
            let rows = (quotas.len() + 1) / 2;
            (rows as f32) * 144.0 + (rows.saturating_sub(1) as f32) * 8.0
        }
        LayoutKind::Instrument => {
            let rows = (quotas.len() + 1) / 2;
            (rows as f32) * 134.0 + (rows.saturating_sub(1) as f32) * 8.0
        }
        LayoutKind::Terminal => 18.0 + (quotas.len() as f32) * 68.0,
        LayoutKind::Hud => {
            let mut h = 0.0_f32;
            for q in quotas {
                let ch = if q.windows.is_empty() {
                    62.0
                } else {
                    38.0 + 50.0 + ((q.windows.len().saturating_sub(1)) as f32) * 46.0 + 4.0
                };
                h += ch + space::SM;
            }
            h
        }
        LayoutKind::Signal => {
            (quotas.len() as f32) * 116.0 + (quotas.len().saturating_sub(1) as f32) * 8.0
        }
        LayoutKind::Modular => 168.0,
        LayoutKind::Swiss => (quotas.len() as f32) * 74.0,
        LayoutKind::Monolith => {
            (quotas.len() as f32) * 84.0 + (quotas.len().saturating_sub(1) as f32) * 8.0
        }
        LayoutKind::Dot => {
            (quotas.len() as f32) * 78.0 + (quotas.len().saturating_sub(1) as f32) * 8.0
        }
        LayoutKind::Horizon => {
            (quotas.len() as f32) * 78.0 + (quotas.len().saturating_sub(1) as f32) * 8.0
        }
        LayoutKind::DualTrack => {
            let mut h = 0.0_f32;
            for q in quotas {
                h += if q.windows.is_empty() { 60.0 } else { 92.0 } + 8.0;
            }
            h
        }
        LayoutKind::Bento => {
            let rest = quotas.len().saturating_sub(1);
            let sub_rows = (rest + 1) / 2;
            114.0 + (sub_rows as f32) * 78.0
        }
        LayoutKind::Pure | LayoutKind::Fluent => {
            if preset == StylePreset::Capsule {
                return (quotas.len() as f32) * 62.0
                    + (quotas.len().saturating_sub(1) as f32) * 8.0;
            }
            let mut h = 0.0_f32;
            for q in quotas {
                let ch = if q.windows.is_empty() {
                    62.0
                } else {
                    38.0 + 50.0 + ((q.windows.len().saturating_sub(1)) as f32) * 46.0 + 4.0
                };
                h += ch + space::SM;
            }
            h
        }
    }
}

fn ascii_bar(pct: Option<f32>) -> String {
    let Some(v) = pct else {
        return "[..........]  --%".to_string();
    };
    let filled = ((v.clamp(0.0, 100.0) / 10.0).round() as usize).min(10);
    format!(
        "[{}{}] {:>3.0}%",
        "█".repeat(filled),
        "░".repeat(10 - filled),
        v
    )
}

fn short_reset(reset_at: Option<chrono::DateTime<chrono::Utc>>) -> String {
    let s = format_reset_time(reset_at);
    s.strip_prefix("через ")
        .unwrap_or(&s)
        .split(" · ")
        .next()
        .unwrap_or("—")
        .to_string()
}

#[allow(clippy::too_many_arguments)]
pub fn render_styled_bar(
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
            let dr = (2.8 * s).min(step * 0.36);
            for i in 0..dots {
                let col = if i < filled { bar_col } else { track_bg };
                fill_circle(
                    pixmap,
                    cx + i as f32 * step + step * 0.5,
                    cy + 2.5 * s,
                    dr,
                    col,
                );
            }
        }
        BarKind::Hairline => {
            let bar_h = 2.0 * s;
            fill_rounded_rect(pixmap, cx, cy + 1.5 * s, cw, bar_h, bar_h * 0.5, track_bg);
            if frac > 0.005 {
                fill_rounded_rect(
                    pixmap,
                    cx,
                    cy + 1.5 * s,
                    (cw * frac).max(bar_h),
                    bar_h,
                    bar_h * 0.5,
                    bar_col,
                );
            }
        }
        BarKind::Segmented => {
            let segs = 14;
            let filled = (frac * segs as f32).round() as usize;
            let gap = 2.0 * s;
            let sw = (cw - gap * (segs as f32 - 1.0)) / segs as f32;
            for i in 0..segs {
                let col = if i < filled { bar_col } else { track_bg };
                fill_rounded_rect(
                    pixmap,
                    cx + i as f32 * (sw + gap),
                    cy,
                    sw,
                    5.2 * s,
                    1.0,
                    col,
                );
            }
        }
        BarKind::SharpBlock => {
            let bar_h = 4.8 * s;
            fill_rounded_rect(pixmap, cx, cy, cw, bar_h, 0.5, track_bg);
            if frac > 0.005 {
                fill_rounded_rect(pixmap, cx, cy, (cw * frac).max(bar_h), bar_h, 0.5, bar_col);
            }
        }
        BarKind::DualTrack => {
            let bar_h = 5.0 * s;
            fill_rounded_rect(pixmap, cx, cy, cw, bar_h, 2.5 * s, track_bg);
            if frac > 0.005 {
                fill_rounded_rect(
                    pixmap,
                    cx,
                    cy,
                    (cw * frac).max(bar_h),
                    bar_h,
                    2.5 * s,
                    bar_col,
                );
            }
        }
        BarKind::Standard => {
            let bar_h = 5.0 * s;
            fill_rounded_rect(pixmap, cx, cy, cw, bar_h, bar_h * 0.5, track_bg);
            if frac > 0.005 {
                fill_rounded_rect(
                    pixmap,
                    cx,
                    cy,
                    (cw * frac).max(bar_h),
                    bar_h,
                    bar_h * 0.5,
                    bar_col,
                );
            }
        }
    }
}

/// Renders all providers using the EXACT architecture of the chosen Design Lab concept!
#[allow(clippy::too_many_arguments)]
pub fn render_providers_layout(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    preset: StylePreset,
    palette: &ThemePalette,
    hover_action: Option<&FlyoutAction>,
    layout: &mut FlyoutLayout,
    pad: f32,
    y_start: f32,
    content_w: f32,
    s: f32,
) {
    match preset.layout_kind() {
        LayoutKind::Terminal => render_terminal(
            pixmap,
            renderer,
            quotas,
            palette,
            hover_action,
            layout,
            pad,
            y_start,
            content_w,
            s,
        ),
        LayoutKind::Hud => render_hud(
            pixmap,
            renderer,
            quotas,
            palette,
            hover_action,
            layout,
            pad,
            y_start,
            content_w,
            s,
        ),
        LayoutKind::Signal => render_signal(
            pixmap,
            renderer,
            quotas,
            palette,
            hover_action,
            layout,
            pad,
            y_start,
            content_w,
            s,
        ),
        LayoutKind::Modular => render_modular(
            pixmap,
            renderer,
            quotas,
            palette,
            hover_action,
            layout,
            pad,
            y_start,
            content_w,
            s,
        ),
        LayoutKind::Orbit => render_orbit(
            pixmap,
            renderer,
            quotas,
            palette,
            hover_action,
            layout,
            pad,
            y_start,
            content_w,
            s,
        ),
        LayoutKind::Instrument => render_instrument(
            pixmap,
            renderer,
            quotas,
            palette,
            hover_action,
            layout,
            pad,
            y_start,
            content_w,
            s,
        ),
        LayoutKind::Swiss => render_swiss(
            pixmap,
            renderer,
            quotas,
            palette,
            hover_action,
            layout,
            pad,
            y_start,
            content_w,
            s,
        ),
        LayoutKind::Monolith => render_monolith(
            pixmap,
            renderer,
            quotas,
            palette,
            hover_action,
            layout,
            pad,
            y_start,
            content_w,
            s,
        ),
        LayoutKind::Dot => render_dot(
            pixmap,
            renderer,
            quotas,
            palette,
            hover_action,
            layout,
            pad,
            y_start,
            content_w,
            s,
        ),
        LayoutKind::Horizon => render_horizon(
            pixmap,
            renderer,
            quotas,
            palette,
            hover_action,
            layout,
            pad,
            y_start,
            content_w,
            s,
        ),
        LayoutKind::DualTrack => render_dual_track(
            pixmap,
            renderer,
            quotas,
            palette,
            hover_action,
            layout,
            pad,
            y_start,
            content_w,
            s,
        ),
        LayoutKind::Bento => render_bento(
            pixmap,
            renderer,
            quotas,
            palette,
            hover_action,
            layout,
            pad,
            y_start,
            content_w,
            s,
        ),
        LayoutKind::Pure => render_pure(
            pixmap,
            renderer,
            quotas,
            palette,
            hover_action,
            layout,
            pad,
            y_start,
            content_w,
            s,
        ),
        LayoutKind::Fluent => render_fluent_cards(
            pixmap,
            renderer,
            quotas,
            preset,
            palette,
            hover_action,
            layout,
            pad,
            y_start,
            content_w,
            s,
        ),
    }
}

// 1. TERMINAL / HUD (Monospace developer TUI — matches Design Lab 10 TERMINAL!)
#[allow(clippy::too_many_arguments)]
fn render_terminal(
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
#[allow(clippy::too_many_arguments)]
fn render_orbit(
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
#[allow(clippy::too_many_arguments)]
fn render_instrument(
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

// 4. SWISS (Asymmetric 2-column typographic grid: giant 28px numeral left, crisp rules right!)
#[allow(clippy::too_many_arguments)]
fn render_swiss(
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
#[allow(clippy::too_many_arguments)]
fn render_monolith(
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
#[allow(clippy::too_many_arguments)]
fn render_dot(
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
#[allow(clippy::too_many_arguments)]
fn render_horizon(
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

// 8. DUAL TRACK (20 QUOTRA SIGNATURE & 21 QUOTRA ONE — unified dual-track telemetry bar!)
#[allow(clippy::too_many_arguments)]
fn render_dual_track(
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
#[allow(clippy::too_many_arguments)]
fn render_bento(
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
    let cols = rest.len().min(2).max(1);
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

// 10. PURE / PAPER (Frameless ultra-clean hairline rows, zero card boxes!)
#[allow(clippy::too_many_arguments)]
fn render_pure(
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
            54.0 * s
        } else {
            (34.0 + 48.0 + (q.windows.len().saturating_sub(1) as f32) * 44.0) * s
        };
        let action = FlyoutAction::OpenProvider(q.id.clone());
        if hover_action == Some(&action) {
            fill_rounded_rect(
                pixmap,
                pad - 4.0 * s,
                y,
                content_w + 8.0 * s,
                ch,
                6.0 * s,
                palette.hover,
            );
        }

        let mut cy = y + 6.0 * s;
        renderer.draw_provider_brand(
            pixmap,
            ProviderIcon::from_id(&q.id),
            pad + 7.5 * s,
            cy + 8.0 * s,
            15.0 * s,
            palette.text_primary,
        );
        renderer.draw_text(
            pixmap,
            &q.provider_name,
            pad + 22.0 * s,
            cy,
            14.0 * s,
            palette.text_primary,
            true,
        );
        cy += 24.0 * s;

        for (idx, win) in q.windows.iter().enumerate() {
            let col = palette.level_color(QuotaLevel::from_remaining(Some(win.remaining_percent)));
            renderer.draw_text(
                pixmap,
                &win.label,
                pad,
                cy,
                11.5 * s,
                palette.text_secondary,
                false,
            );
            let ptxt = format!("{:.0}%", win.remaining_percent);
            let sz = if idx == 0 { 18.0 * s } else { 13.0 * s };
            let pw = renderer.measure_text(&ptxt, sz, true);
            renderer.draw_text(
                pixmap,
                &ptxt,
                pad + content_w - pw,
                cy - 2.0 * s,
                sz,
                palette.text_primary,
                true,
            );
            cy += if idx == 0 { 20.0 * s } else { 16.0 * s };
            render_styled_bar(
                pixmap,
                BarKind::Hairline,
                pad,
                cy,
                content_w,
                win.remaining_percent / 100.0,
                col,
                palette.track_bg,
                s,
            );
            cy += 8.0 * s;
            renderer.draw_text(
                pixmap,
                &format!("Скидання: {}", format_reset_time(win.reset_at)),
                pad,
                cy,
                10.5 * s,
                palette.text_muted,
                false,
            );
            cy += 18.0 * s;
        }

        stroke_line(
            pixmap,
            pad,
            y + ch,
            pad + content_w,
            y + ch,
            1.0,
            palette.border_subtle,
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

// 11. FLUENT / LIQUID / GRAPHITE / ISLAND / CAPSULE / AMBIENT (Standard cards)
#[allow(clippy::too_many_arguments)]
fn render_fluent_cards(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    preset: StylePreset,
    palette: &ThemePalette,
    hover_action: Option<&FlyoutAction>,
    layout: &mut FlyoutLayout,
    pad: f32,
    mut y: f32,
    content_w: f32,
    s: f32,
) {
    if preset == StylePreset::Capsule {
        for q in quotas {
            let ch = 60.0 * s;
            let action = FlyoutAction::OpenProvider(q.id.clone());
            let hovered = hover_action == Some(&action);
            let cap_r = ch * 0.48;
            fill_rounded_rect(
                pixmap,
                pad,
                y,
                content_w,
                ch,
                cap_r,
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
                cap_r,
                1.1,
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

            // Left circular icon badge
            fill_circle(
                pixmap,
                pad + 26.0 * s,
                y + ch * 0.5,
                15.0 * s,
                palette.badge_bg,
            );
            renderer.draw_provider_brand(
                pixmap,
                ProviderIcon::from_id(&q.id),
                pad + 26.0 * s,
                y + ch * 0.5,
                17.0 * s,
                palette.text_primary,
            );

            let tx = pad + 48.0 * s;
            renderer.draw_text(
                pixmap,
                &q.provider_name,
                tx,
                y + 11.0 * s,
                13.5 * s,
                palette.text_primary,
                true,
            );
            let rst = w0
                .map(|w| short_reset(w.reset_at))
                .unwrap_or_else(|| "—".into());
            let sub = match pwk {
                Some(w) => format!("5г · {}  ·  Тиж {:.0}%", rst, w),
                None => format!("5г · {}", rst),
            };
            renderer.draw_text(
                pixmap,
                &sub,
                tx,
                y + 30.0 * s,
                10.5 * s,
                palette.text_muted,
                false,
            );

            // Right pill badge with %
            let ptxt = p5
                .map(|v| format!("{:.0}%", v))
                .unwrap_or_else(|| "—".into());
            let pw = renderer.measure_text(&ptxt, 16.0 * s, true);
            let pill_w = (pw + 20.0 * s).max(56.0 * s);
            let pill_h = 30.0 * s;
            let px = pad + content_w - pill_w - 14.0 * s;
            let py = y + (ch - pill_h) * 0.5;
            fill_rounded_rect(
                pixmap,
                px,
                py,
                pill_w,
                pill_h,
                pill_h * 0.5,
                palette.badge_bg,
            );
            stroke_rounded_rect(pixmap, px, py, pill_w, pill_h, pill_h * 0.5, 1.2, col);
            renderer.draw_text(
                pixmap,
                &ptxt,
                px + (pill_w - pw) * 0.5,
                py + 5.5 * s,
                16.0 * s,
                col,
                true,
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
        return;
    }

    let card_r = (preset.panel_radius() - 2.0).max(4.0) * s;
    let is_serif = preset == StylePreset::Paper;
    let is_liquid = preset == StylePreset::Liquid;
    let is_ambient = preset == StylePreset::Ambient;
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
            card_r,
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
            card_r,
            1.0,
            if hovered {
                palette.border
            } else {
                palette.border_subtle
            },
        );

        if is_liquid {
            // Specular glass top edge highlight
            let hi = if palette.is_dark {
                Color::from_rgba8(255, 255, 255, 48)
            } else {
                Color::from_rgba8(255, 255, 255, 180)
            };
            stroke_line(
                pixmap,
                pad + card_r,
                y + 1.2,
                pad + content_w - card_r,
                y + 1.2,
                1.2 * s,
                hi,
            );
        } else if is_ambient {
            // Soft ambient vertical glow bar along left edge
            let aura = palette.level_color(q.level());
            fill_rounded_rect(
                pixmap,
                pad + 3.0 * s,
                y + 10.0 * s,
                3.2 * s,
                card_h - 20.0 * s,
                1.6 * s,
                aura,
            );
        }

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
        let name_w = if is_serif {
            renderer.draw_serif(
                pixmap,
                &q.provider_name,
                name_x,
                cy,
                14.5 * s,
                palette.text_primary,
                true,
            );
            renderer.measure_serif(&q.provider_name, 14.5 * s, true)
        } else {
            renderer.draw_text(
                pixmap,
                &q.provider_name,
                name_x,
                cy,
                14.5 * s,
                palette.text_primary,
                true,
            );
            renderer.measure_text(&q.provider_name, 14.5 * s, true)
        };
        if let Some(plan) = &q.plan {
            let bx = name_x + name_w + 7.0 * s;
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
        }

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
        fill_circle(
            pixmap,
            status_x - 6.5 * s,
            cy + 9.0 * s,
            2.5 * s,
            status_color,
        );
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
            let note = q
                .status_note
                .as_deref()
                .unwrap_or("Дані про квоти недоступні");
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
                let bar_col =
                    palette.level_color(QuotaLevel::from_remaining(Some(win.remaining_percent)));
                if idx == 0 {
                    if is_serif {
                        renderer.draw_serif(
                            pixmap,
                            &win.label,
                            cx,
                            cy + 3.0 * s,
                            12.0 * s,
                            palette.text_secondary,
                            false,
                        );
                    } else {
                        renderer.draw_text(
                            pixmap,
                            &win.label,
                            cx,
                            cy + 3.0 * s,
                            12.0 * s,
                            palette.text_secondary,
                            false,
                        );
                    }
                    let pct_str = format!("{:.0}%", win.remaining_percent);
                    if is_serif {
                        let pct_w = renderer.measure_serif(&pct_str, 20.0 * s, true);
                        renderer.draw_serif(
                            pixmap,
                            &pct_str,
                            cx + cw - pct_w,
                            cy - 3.5 * s,
                            20.0 * s,
                            palette.text_primary,
                            true,
                        );
                    } else {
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
                    }
                    cy += 21.0 * s;
                } else {
                    if is_serif {
                        renderer.draw_serif(
                            pixmap,
                            &win.label,
                            cx,
                            cy,
                            11.5 * s,
                            palette.text_secondary,
                            false,
                        );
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
                    }
                    let pct_str = format!("{:.0}%", win.remaining_percent);
                    if is_serif {
                        let pct_w = renderer.measure_serif(&pct_str, 13.0 * s, true);
                        renderer.draw_serif(
                            pixmap,
                            &pct_str,
                            cx + cw - pct_w,
                            cy - 1.0 * s,
                            13.0 * s,
                            palette.text_primary,
                            true,
                        );
                    } else {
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
                    }
                    cy += 17.0 * s;
                }

                render_styled_bar(
                    pixmap,
                    preset.bar_kind(),
                    cx,
                    cy,
                    cw,
                    win.remaining_percent / 100.0,
                    bar_col,
                    palette.track_bg,
                    s,
                );
                cy += 9.0 * s;
                if is_serif {
                    renderer.draw_serif(
                        pixmap,
                        &format!("Скидання: {}", format_reset_time(win.reset_at)),
                        cx,
                        cy,
                        10.8 * s,
                        palette.text_muted,
                        false,
                    );
                } else {
                    renderer.draw_text(
                        pixmap,
                        &format!("Скидання: {}", format_reset_time(win.reset_at)),
                        cx,
                        cy,
                        11.0 * s,
                        palette.text_muted,
                        false,
                    );
                }
                cy += 20.0 * s;
            }
        }

        layout.buttons.push((card_rect, action));
        y += card_h + space::SM * s;
    }
}

// 12. HUD (Technical monospace telemetry cards — matches Design Lab 11 HUD!)
#[allow(clippy::too_many_arguments)]
fn render_hud(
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
#[allow(clippy::too_many_arguments)]
fn render_signal(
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
#[allow(clippy::too_many_arguments)]
fn render_modular(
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

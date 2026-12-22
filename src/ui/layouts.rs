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
            let rows = quotas.len().div_ceil(2);
            (rows as f32) * 144.0 + (rows.saturating_sub(1) as f32) * 8.0
        }
        LayoutKind::Instrument => {
            let rows = quotas.len().div_ceil(2);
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
            let sub_rows = rest.div_ceil(2);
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

#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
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
#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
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

mod gauges;
use gauges::*;
mod rows;
use rows::*;
mod tracks;
use tracks::*;
mod cards;
use cards::*;
mod panels;
use panels::*;

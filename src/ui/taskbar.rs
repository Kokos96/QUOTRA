use crate::config::DisplayMode;
use crate::providers::QuotaInfo;
use crate::ui::render::{
    fill_circle, fill_rounded_rect, stroke_arc_ring, stroke_line, stroke_rounded_rect,
    ProviderIcon, Renderer,
};
use crate::ui::theme::{QuotaLevel, StylePreset, ThemeMode, ThemePalette};
use std::f32::consts::PI;
use tiny_skia::{Color, Pixmap};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TaskbarAnchor {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub taskbar_top: i32,
    pub dpi_scale: f32,
    pub visible: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PillInteraction {
    Idle,
    Hovered,
    Pressed,
    Active,
}

#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
fn draw_styled_tb_text(
    renderer: &Renderer,
    pixmap: &mut Pixmap,
    preset: StylePreset,
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    color: Color,
) {
    if preset == StylePreset::Paper {
        renderer.draw_serif(pixmap, text, x, y, size, color, false);
    } else if matches!(
        preset,
        StylePreset::Terminal | StylePreset::Hud | StylePreset::Dot | StylePreset::Instrument
    ) {
        renderer.draw_mono_clean(pixmap, text, x, y + 0.8, size * 0.94, color);
    } else {
        renderer.draw_text_clean(pixmap, text, x, y, size, color, true);
    }
}

fn measure_styled_tb_text(renderer: &Renderer, preset: StylePreset, text: &str, size: f32) -> f32 {
    if preset == StylePreset::Paper {
        renderer.measure_serif(text, size, true)
    } else if matches!(
        preset,
        StylePreset::Terminal | StylePreset::Hud | StylePreset::Dot | StylePreset::Instrument
    ) {
        renderer.measure_mono_bold(text, size * 0.96)
    } else {
        renderer.measure_text(text, size, true)
    }
}

pub fn measure_pill_width_dip(
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    mode: DisplayMode,
    preset: StylePreset,
) -> f32 {
    let font_size = 14.5_f32;
    match mode {
        DisplayMode::Minimal => 38.0,
        DisplayMode::Compact => {
            let text = if matches!(preset, StylePreset::Terminal | StylePreset::Hud) {
                format!("[{}]", build_compact_text(quotas))
            } else {
                build_compact_text(quotas)
            };
            let tw = measure_styled_tb_text(renderer, preset, &text, font_size);
            let extra = match preset {
                StylePreset::Dot => 36.0,
                StylePreset::Orbit | StylePreset::QuotraX => 20.0,
                StylePreset::Signal | StylePreset::QuotraPro => 20.0,
                StylePreset::Terminal | StylePreset::Hud => 4.0,
                _ => 12.5,
            };
            (10.0 + extra + tw + 10.0).max(60.0)
        }
        DisplayMode::Detailed => {
            if quotas.is_empty() {
                return (20.0 + measure_styled_tb_text(renderer, preset, "—", font_size)).max(56.0);
            }
            let mut w = 10.0;
            for (idx, q) in quotas.iter().enumerate() {
                if idx > 0 {
                    w += if preset == StylePreset::Capsule {
                        8.0
                    } else {
                        12.0
                    };
                }
                let pct_txt = format_provider_pct(q);
                match preset {
                    StylePreset::Terminal => {
                        let chunk = format!("{}:{}", q.short_name, pct_txt);
                        w += measure_styled_tb_text(renderer, preset, &chunk, font_size);
                    }
                    StylePreset::Dot => {
                        w += 16.0
                            + 4.0
                            + 30.0
                            + 5.0
                            + measure_styled_tb_text(renderer, preset, &pct_txt, font_size);
                    }
                    StylePreset::Orbit | StylePreset::QuotraX => {
                        w += 16.0
                            + 4.0
                            + 15.0
                            + 4.0
                            + measure_styled_tb_text(renderer, preset, &pct_txt, font_size);
                    }
                    StylePreset::Signal | StylePreset::QuotraPro => {
                        w += 16.0
                            + 4.0
                            + 15.0
                            + 4.5
                            + measure_styled_tb_text(renderer, preset, &pct_txt, font_size);
                    }
                    StylePreset::Capsule => {
                        w += 8.0
                            + 17.0
                            + 5.0
                            + measure_styled_tb_text(renderer, preset, &pct_txt, font_size)
                            + 8.0;
                    }
                    StylePreset::Instrument => {
                        w += 7.0
                            + 4.5
                            + measure_styled_tb_text(
                                renderer,
                                preset,
                                &format!("{} {}", q.short_name, pct_txt),
                                font_size,
                            );
                    }
                    _ => {
                        w += 6.0
                            + 4.5
                            + 17.0
                            + 5.0
                            + measure_styled_tb_text(renderer, preset, &pct_txt, font_size);
                    }
                }
            }
            (w + 10.0).max(76.0)
        }
    }
}

#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub fn render_taskbar_pixmap(
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    mode: DisplayMode,
    preset: StylePreset,
    light_taskbar: bool,
    interaction: PillInteraction,
    width: u32,
    height: u32,
    s: f32,
) -> Option<Pixmap> {
    let mut pixmap = Pixmap::new(width.max(1), height.max(1))?;
    let wf = width as f32;
    let hf = height as f32;
    let palette = ThemePalette::resolve_preset(
        if light_taskbar {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        },
        preset,
    );

    let pill_r = match preset {
        StylePreset::Swiss | StylePreset::Monolith => 1.5 * s,
        StylePreset::Terminal | StylePreset::Hud => 3.0 * s,
        StylePreset::Instrument | StylePreset::Paper => 5.0 * s,
        StylePreset::Island | StylePreset::Capsule | StylePreset::Orbit | StylePreset::QuotraX => {
            (hf * 0.48).min(18.0 * s)
        }
        _ => 6.0 * s,
    };

    // Style-aware taskbar pill surface
    let (bg_color, border_color) = match preset {
        StylePreset::Island => (
            if light_taskbar {
                Color::from_rgba8(0xEC, 0xEE, 0xF2, 235)
            } else {
                Color::from_rgba8(0x0B, 0x0C, 0x0F, 240)
            },
            Some(palette.border),
        ),
        StylePreset::Hud => (
            if light_taskbar {
                Color::from_rgba8(0xF1, 0xF6, 0xF9, 220)
            } else {
                Color::from_rgba8(0x0D, 0x13, 0x19, 225)
            },
            Some(if interaction == PillInteraction::Idle {
                palette.border
            } else {
                palette.success
            }),
        ),
        StylePreset::Capsule => (Color::from_rgba8(0, 0, 0, 1), None),
        _ => {
            if light_taskbar {
                match interaction {
                    PillInteraction::Idle => (Color::from_rgba8(0, 0, 0, 2), None),
                    PillInteraction::Hovered => (
                        Color::from_rgba8(0, 0, 0, 14),
                        Some(Color::from_rgba8(0, 0, 0, 18)),
                    ),
                    PillInteraction::Pressed => (
                        Color::from_rgba8(0, 0, 0, 24),
                        Some(Color::from_rgba8(0, 0, 0, 24)),
                    ),
                    PillInteraction::Active => (
                        Color::from_rgba8(0, 0, 0, 20),
                        Some(Color::from_rgba8(0, 0, 0, 26)),
                    ),
                }
            } else {
                match interaction {
                    PillInteraction::Idle => (Color::from_rgba8(255, 255, 255, 2), None),
                    PillInteraction::Hovered => (
                        Color::from_rgba8(255, 255, 255, 16),
                        Some(Color::from_rgba8(255, 255, 255, 20)),
                    ),
                    PillInteraction::Pressed => (
                        Color::from_rgba8(255, 255, 255, 10),
                        Some(Color::from_rgba8(255, 255, 255, 16)),
                    ),
                    PillInteraction::Active => (
                        Color::from_rgba8(255, 255, 255, 24),
                        Some(Color::from_rgba8(255, 255, 255, 28)),
                    ),
                }
            }
        }
    };

    fill_rounded_rect(&mut pixmap, 1.0, 1.0, wf - 2.0, hf - 2.0, pill_r, bg_color);
    if let Some(bc) = border_color {
        stroke_rounded_rect(&mut pixmap, 1.0, 1.0, wf - 2.0, hf - 2.0, pill_r, 1.0, bc);
    }
    if matches!(preset, StylePreset::Signature | StylePreset::QuotraOne) {
        let lvl_col = palette.level_color(overall_level(quotas));
        stroke_line(
            &mut pixmap,
            8.0 * s,
            hf - 2.0,
            wf - 8.0 * s,
            hf - 2.0,
            1.6 * s,
            lvl_col,
        );
    }

    let use_white_logo = !light_taskbar;
    let logo_sz = (16.0 * s).round() as u32;
    let logo_y = ((hf - logo_sz as f32) * 0.5).round() as i32;
    let font_size = 14.5 * s;
    let text_y = (hf - font_size) * 0.5 - 1.2 * s;

    match mode {
        DisplayMode::Minimal => {
            let logo_x = ((wf - logo_sz as f32) * 0.5).round() as i32;
            renderer.draw_logo(&mut pixmap, logo_x, logo_y, logo_sz, use_white_logo);
            let dot_color = palette.level_color(overall_level(quotas));
            fill_circle(&mut pixmap, wf - 7.5 * s, hf - 7.5 * s, 2.8 * s, dot_color);
        }
        DisplayMode::Compact => {
            let mut cx = 10.0 * s;
            let level = overall_level(quotas);
            let col = palette.level_color(level);
            let min_pct = quotas
                .iter()
                .filter_map(|q| q.primary_5h_window().map(|w| w.remaining_percent))
                .fold(None::<f32>, |acc, v| Some(acc.map_or(v, |a| a.min(v))));
            let frac = min_pct.unwrap_or(0.0) / 100.0;

            match preset {
                StylePreset::Terminal | StylePreset::Hud => {
                    let text = format!("[{}]", build_compact_text(quotas));
                    draw_styled_tb_text(
                        renderer,
                        &mut pixmap,
                        preset,
                        &text,
                        cx,
                        text_y,
                        font_size,
                        col,
                    );
                    return Some(pixmap);
                }
                StylePreset::Dot => {
                    let filled = (frac * 5.0).round() as usize;
                    for i in 0..5 {
                        let dc = if i < filled { col } else { palette.track_bg };
                        fill_circle(
                            &mut pixmap,
                            cx + i as f32 * 6.0 * s + 2.5 * s,
                            hf * 0.5,
                            2.2 * s,
                            dc,
                        );
                    }
                    cx += 34.0 * s;
                }
                StylePreset::Orbit | StylePreset::QuotraX => {
                    stroke_arc_ring(
                        &mut pixmap,
                        cx + 7.0 * s,
                        hf * 0.5,
                        6.0 * s,
                        2.1 * s,
                        0.0,
                        2.0 * PI,
                        palette.track_bg,
                    );
                    if frac > 0.01 {
                        stroke_arc_ring(
                            &mut pixmap,
                            cx + 7.0 * s,
                            hf * 0.5,
                            6.0 * s,
                            2.1 * s,
                            -PI * 0.5,
                            2.0 * PI * frac,
                            col,
                        );
                    }
                    cx += 18.0 * s;
                }
                StylePreset::Signal | StylePreset::QuotraPro => {
                    for b in 0..4 {
                        let bh = (4.0 + b as f32 * 2.8) * s;
                        let active = (min_pct.unwrap_or(0.0)) >= (b as f32 * 25.0 + 10.0);
                        let bc = if active { col } else { palette.track_bg };
                        fill_rounded_rect(
                            &mut pixmap,
                            cx + b as f32 * 3.8 * s,
                            hf * 0.5 + 6.5 * s - bh,
                            2.4 * s,
                            bh,
                            1.0,
                            bc,
                        );
                    }
                    cx += 18.0 * s;
                }
                _ => {
                    let dot_r = 3.2 * s;
                    fill_circle(&mut pixmap, cx + dot_r, hf * 0.5, dot_r, col);
                    cx += dot_r * 2.0 + 6.0 * s;
                }
            }

            let text = build_compact_text(quotas);
            let txt_col = match level {
                QuotaLevel::Critical => palette.critical,
                QuotaLevel::Warning => palette.warning,
                _ => palette.text_primary,
            };
            draw_styled_tb_text(
                renderer,
                &mut pixmap,
                preset,
                &text,
                cx,
                text_y,
                font_size,
                txt_col,
            );
        }
        DisplayMode::Detailed => {
            let mut cx = 10.0 * s;

            if quotas.is_empty() {
                draw_styled_tb_text(
                    renderer,
                    &mut pixmap,
                    preset,
                    "—",
                    cx,
                    text_y,
                    font_size,
                    palette.text_muted,
                );
            } else {
                for (idx, q) in quotas.iter().enumerate() {
                    if idx > 0 {
                        if preset == StylePreset::Capsule {
                            cx += 8.0 * s;
                        } else if preset == StylePreset::Terminal {
                            let bar_col = if light_taskbar {
                                Color::from_rgba8(0, 0, 0, 110)
                            } else {
                                Color::from_rgba8(255, 255, 255, 110)
                            };
                            fill_rounded_rect(
                                &mut pixmap,
                                cx + 5.0 * s,
                                hf * 0.24,
                                1.6 * s,
                                hf * 0.52,
                                0.5,
                                bar_col,
                            );
                            cx += 12.0 * s;
                        } else {
                            let div_color = if light_taskbar {
                                Color::from_rgba8(0, 0, 0, 38)
                            } else {
                                Color::from_rgba8(255, 255, 255, 38)
                            };
                            fill_rounded_rect(
                                &mut pixmap,
                                cx + 5.0 * s,
                                hf * 0.25,
                                1.0 * s,
                                hf * 0.50,
                                0.5,
                                div_color,
                            );
                            cx += 12.0 * s;
                        }
                    }

                    let p_opt = q.primary_5h_window().map(|w| w.remaining_percent);
                    let frac = p_opt.unwrap_or(0.0) / 100.0;
                    let level = QuotaLevel::from_remaining(p_opt);
                    let col = palette.level_color(level);
                    let txt_col = if p_opt.is_none() {
                        palette.text_muted
                    } else {
                        match level {
                            QuotaLevel::Critical => palette.critical,
                            QuotaLevel::Warning => palette.warning,
                            _ => palette.text_primary,
                        }
                    };
                    let pct_txt = format_provider_pct(q);

                    match preset {
                        StylePreset::Terminal => {
                            let chunk = format!("{}:{}", q.short_name, pct_txt);
                            let c = if level == QuotaLevel::Normal {
                                palette.text_primary
                            } else {
                                txt_col
                            };
                            draw_styled_tb_text(
                                renderer,
                                &mut pixmap,
                                preset,
                                &chunk,
                                cx,
                                text_y,
                                font_size,
                                c,
                            );
                            cx += measure_styled_tb_text(renderer, preset, &chunk, font_size);
                        }
                        StylePreset::Dot => {
                            let isz = 16.0 * s;
                            renderer.draw_provider_brand(
                                &mut pixmap,
                                ProviderIcon::from_id(&q.id),
                                cx + isz * 0.5,
                                hf * 0.5,
                                isz,
                                txt_col,
                            );
                            cx += isz + 4.0 * s;
                            let filled = (frac * 5.0).round() as usize;
                            for i in 0..5 {
                                let dc = if i < filled { col } else { palette.track_bg };
                                fill_circle(
                                    &mut pixmap,
                                    cx + i as f32 * 5.6 * s + 2.2 * s,
                                    hf * 0.5,
                                    2.0 * s,
                                    dc,
                                );
                            }
                            cx += 30.0 * s + 5.0 * s;
                            draw_styled_tb_text(
                                renderer,
                                &mut pixmap,
                                preset,
                                &pct_txt,
                                cx,
                                text_y,
                                font_size,
                                txt_col,
                            );
                            cx += measure_styled_tb_text(renderer, preset, &pct_txt, font_size);
                        }
                        StylePreset::Orbit | StylePreset::QuotraX => {
                            let isz = 16.0 * s;
                            renderer.draw_provider_brand(
                                &mut pixmap,
                                ProviderIcon::from_id(&q.id),
                                cx + isz * 0.5,
                                hf * 0.5,
                                isz,
                                txt_col,
                            );
                            cx += isz + 4.0 * s;
                            stroke_arc_ring(
                                &mut pixmap,
                                cx + 6.5 * s,
                                hf * 0.5,
                                5.5 * s,
                                2.0 * s,
                                0.0,
                                2.0 * PI,
                                palette.track_bg,
                            );
                            if frac > 0.01 {
                                stroke_arc_ring(
                                    &mut pixmap,
                                    cx + 6.5 * s,
                                    hf * 0.5,
                                    5.5 * s,
                                    2.0 * s,
                                    -PI * 0.5,
                                    2.0 * PI * frac,
                                    col,
                                );
                            }
                            cx += 15.0 * s + 4.0 * s;
                            draw_styled_tb_text(
                                renderer,
                                &mut pixmap,
                                preset,
                                &pct_txt,
                                cx,
                                text_y,
                                font_size,
                                txt_col,
                            );
                            cx += measure_styled_tb_text(renderer, preset, &pct_txt, font_size);
                        }
                        StylePreset::Signal | StylePreset::QuotraPro => {
                            let isz = 16.0 * s;
                            renderer.draw_provider_brand(
                                &mut pixmap,
                                ProviderIcon::from_id(&q.id),
                                cx + isz * 0.5,
                                hf * 0.5,
                                isz,
                                txt_col,
                            );
                            cx += isz + 4.0 * s;
                            for b in 0..4 {
                                let bh = (4.0 + b as f32 * 2.6) * s;
                                let active = p_opt.unwrap_or(0.0) >= (b as f32 * 25.0 + 10.0);
                                let bc = if active { col } else { palette.track_bg };
                                fill_rounded_rect(
                                    &mut pixmap,
                                    cx + b as f32 * 3.4 * s,
                                    hf * 0.5 + 6.0 * s - bh,
                                    2.2 * s,
                                    bh,
                                    1.0,
                                    bc,
                                );
                            }
                            cx += 15.0 * s + 4.5 * s;
                            draw_styled_tb_text(
                                renderer,
                                &mut pixmap,
                                preset,
                                &pct_txt,
                                cx,
                                text_y,
                                font_size,
                                txt_col,
                            );
                            cx += measure_styled_tb_text(renderer, preset, &pct_txt, font_size);
                        }
                        StylePreset::Capsule => {
                            let pw = measure_styled_tb_text(renderer, preset, &pct_txt, font_size);
                            let cap_w = 8.0 * s + 17.0 * s + 5.0 * s + pw + 8.0 * s;
                            let cap_h = (hf - 6.0 * s).max(22.0 * s);
                            let cap_y = (hf - cap_h) * 0.5;
                            fill_rounded_rect(
                                &mut pixmap,
                                cx,
                                cap_y,
                                cap_w,
                                cap_h,
                                cap_h * 0.5,
                                palette.surface,
                            );
                            stroke_rounded_rect(
                                &mut pixmap,
                                cx,
                                cap_y,
                                cap_w,
                                cap_h,
                                cap_h * 0.5,
                                1.0,
                                col,
                            );
                            renderer.draw_provider_brand(
                                &mut pixmap,
                                ProviderIcon::from_id(&q.id),
                                cx + 16.5 * s,
                                hf * 0.5,
                                16.0 * s,
                                txt_col,
                            );
                            draw_styled_tb_text(
                                renderer,
                                &mut pixmap,
                                preset,
                                &pct_txt,
                                cx + 30.0 * s,
                                text_y,
                                font_size,
                                txt_col,
                            );
                            cx += cap_w;
                        }
                        StylePreset::Instrument => {
                            fill_circle(&mut pixmap, cx + 3.5 * s, hf * 0.5, 3.0 * s, col);
                            cx += 7.0 * s + 4.5 * s;
                            let chunk = format!("{} {}", q.short_name, pct_txt);
                            draw_styled_tb_text(
                                renderer,
                                &mut pixmap,
                                preset,
                                &chunk,
                                cx,
                                text_y,
                                font_size,
                                txt_col,
                            );
                            cx += measure_styled_tb_text(renderer, preset, &chunk, font_size);
                        }
                        _ => {
                            // Standard + Paper (Georgia Serif) + Island + Fluent + Swiss + Signature
                            fill_circle(&mut pixmap, cx + 3.0 * s, hf * 0.5, 2.7 * s, col);
                            cx += 6.0 * s + 4.5 * s;
                            let isz = 17.0 * s;
                            renderer.draw_provider_brand(
                                &mut pixmap,
                                ProviderIcon::from_id(&q.id),
                                cx + isz * 0.5,
                                hf * 0.5,
                                isz,
                                txt_col,
                            );
                            cx += isz + 5.0 * s;
                            draw_styled_tb_text(
                                renderer,
                                &mut pixmap,
                                preset,
                                &pct_txt,
                                cx,
                                text_y,
                                font_size,
                                txt_col,
                            );
                            cx += measure_styled_tb_text(renderer, preset, &pct_txt, font_size);
                        }
                    }
                }
            }
        }
    }

    Some(pixmap)
}

fn format_provider_pct(q: &QuotaInfo) -> String {
    match q.primary_5h_window() {
        Some(w) if !q.status.has_fresh_data() => format!("~{:.0}%", w.remaining_percent),
        Some(w) => format!("{:.0}%", w.remaining_percent),
        None => "—".to_string(),
    }
}

fn overall_level(quotas: &[QuotaInfo]) -> QuotaLevel {
    QuotaLevel::from_remaining(crate::providers::lowest_primary(quotas).map(|(pct, _)| pct))
}

fn build_compact_text(quotas: &[QuotaInfo]) -> String {
    match crate::providers::lowest_primary(quotas) {
        Some((v, true)) => format!("~{v:.0}%"),
        Some((v, false)) => format!("{v:.0}%"),
        None => "—".to_string(),
    }
}

#[cfg(windows)]
pub mod win {
    use super::{measure_pill_width_dip, render_taskbar_pixmap, PillInteraction, TaskbarAnchor};
    use crate::config::AppConfig;
    use crate::providers::QuotaInfo;
    use crate::ui::render::{update_layered_window_from_pixmap, Renderer};
    use crate::ui::theme::system_taskbar_uses_light_theme;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{HWND, RECT};
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONULL,
    };
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowExW, FindWindowW, GetClassNameW, GetForegroundWindow, GetShellWindow, GetWindow,
        GetWindowRect, IsIconic, IsWindowVisible, SetWindowPos, ShowWindow, GW_HWNDPREV, HWND_TOP,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SW_HIDE, SW_SHOWNOACTIVATE,
    };

    fn tray_window() -> Option<HWND> {
        // SAFETY: borrowed shell window, static class name.
        unsafe { FindWindowW(windows::core::w!("Shell_TrayWnd"), PCWSTR::null()).ok() }
    }

    fn fullscreen(tray: HWND, monitor: RECT) -> bool {
        // Notification suppression is global and may outlive an Alt+Tab.
        // Only a foreground surface covering this taskbar's monitor matters.
        // SAFETY: all handles are borrowed and the buffers are local.
        unsafe {
            let fg = GetForegroundWindow();
            let mut r = RECT::default();
            if fg.is_invalid()
                || fg == tray
                || fg == GetShellWindow()
                || IsIconic(fg).as_bool()
                || GetWindowRect(fg, &mut r).is_err()
                || r.left > monitor.left
                || r.top > monitor.top
                || r.right < monitor.right
                || r.bottom < monitor.bottom
            {
                return false;
            }
            let mut name = [0; 64];
            let n = GetClassNameW(fg, &mut name) as usize;
            ![
                "Progman",
                "WorkerW",
                "XamlExplorerHostIslandWindow",
                "MultitaskingViewFrame",
                "Shell_TrayWnd",
                "Shell_SecondaryTrayWnd",
            ]
            .iter()
            .any(|class| name[..n].iter().copied().eq(class.encode_utf16()))
        }
    }

    pub fn hide_pill(hwnd: HWND) {
        // SAFETY: the owning UI thread supplies the widget, never the shell.
        unsafe {
            if IsWindowVisible(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }
    }

    // Repair the existing layered surface without drawing or taking activation.
    pub fn reconcile(hwnd: HWND, anchor: TaskbarAnchor) {
        if !anchor.visible {
            hide_pill(hwnd);
            return;
        }
        let Some(tray) = tray_window() else {
            hide_pill(hwnd);
            return;
        };
        // SAFETY: no application state is borrowed across window dispatch.
        // The bounded walk tolerates concurrent shell destruction/reordering.
        unsafe {
            if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
            let mut r = RECT::default();
            if GetWindowRect(hwnd, &mut r).is_ok()
                && (r.left, r.top, r.right - r.left, r.bottom - r.top)
                    != (anchor.x, anchor.y, anchor.width, anchor.height)
            {
                let _ = SetWindowPos(
                    hwnd,
                    HWND::default(),
                    anchor.x,
                    anchor.y,
                    anchor.width,
                    anchor.height,
                    SWP_NOACTIVATE | SWP_NOZORDER,
                );
            }
            // Only move when Explorer is actually above us. Insert immediately
            // above the tray, preserving other applications above the tray.
            let mut cursor = hwnd;
            for _ in 0..128 {
                let Ok(prev) = GetWindow(cursor, GW_HWNDPREV) else {
                    break;
                };
                if prev == tray {
                    let after = GetWindow(tray, GW_HWNDPREV).unwrap_or(HWND_TOP);
                    if after != hwnd {
                        let _ = SetWindowPos(
                            hwnd,
                            after,
                            0,
                            0,
                            0,
                            0,
                            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                        );
                    }
                    break;
                }
                cursor = prev;
            }
        }
    }

    pub fn compute_anchor(desired_w_dip: f32, x_offset: i32) -> Option<TaskbarAnchor> {
        // SAFETY: The shell owns the HWNDs. NUL-terminated buffers outlive each call.
        unsafe {
            let tray_hwnd = tray_window()?;
            if !IsWindowVisible(tray_hwnd).as_bool() {
                return None;
            }

            let mut tray_rect = RECT::default();
            GetWindowRect(tray_hwnd, &mut tray_rect).ok()?;
            let tray_h = tray_rect.bottom - tray_rect.top;
            let mut info = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let monitor = MonitorFromWindow(tray_hwnd, MONITOR_DEFAULTTONULL);
            if !GetMonitorInfoW(monitor, &mut info).as_bool() {
                return None;
            }
            let bounds = info.rcMonitor;
            if tray_h <= 10
                || tray_rect.bottom > bounds.bottom
                || tray_rect.top < bounds.top
                || tray_h > tray_rect.right - tray_rect.left
            {
                return None;
            }

            let dpi = GetDpiForWindow(tray_hwnd);
            let scale = if dpi > 0 { dpi as f32 / 96.0 } else { 1.0 };

            let notify_hwnd = FindWindowExW(
                tray_hwnd,
                HWND::default(),
                windows::core::w!("TrayNotifyWnd"),
                PCWSTR::null(),
            )
            .ok();

            let right_edge = if let Some(nh) = notify_hwnd {
                let mut nr = RECT::default();
                if GetWindowRect(nh, &mut nr).is_ok() && nr.left > tray_rect.left {
                    nr.left
                } else {
                    tray_rect.right - (200.0 * scale) as i32
                }
            } else {
                tray_rect.right - (200.0 * scale) as i32
            };

            let w = (desired_w_dip * scale).round() as i32;
            let h = ((tray_h as f32) - (8.0 * scale)).max(28.0 * scale).round() as i32;
            if w > tray_rect.right - tray_rect.left || h > tray_h {
                return None;
            }
            let x = right_edge - w - (4.0 * scale).round() as i32
                + (x_offset.clamp(-200, 200) as f32 * scale).round() as i32;
            let x = x.clamp(tray_rect.left, tray_rect.right - w);
            let y = tray_rect.top + (tray_h - h) / 2;

            Some(TaskbarAnchor {
                x,
                y,
                width: w,
                height: h,
                taskbar_top: tray_rect.top,
                dpi_scale: scale,
                visible: !fullscreen(tray_hwnd, bounds),
            })
        }
    }

    pub struct PillFrame {
        pub anchor: TaskbarAnchor,
        pub light: bool,
        pub width_dip: f32,
        pub pixmap: Option<tiny_skia::Pixmap>,
    }

    pub fn prepare_taskbar_pill(
        renderer: &Renderer,
        quotas: &[QuotaInfo],
        config: &AppConfig,
        interaction: PillInteraction,
    ) -> Option<PillFrame> {
        let desired_w_dip =
            measure_pill_width_dip(renderer, quotas, config.display_mode, config.style_preset);
        let anchor = compute_anchor(desired_w_dip, config.x_offset)?;

        if !anchor.visible {
            return Some(PillFrame {
                anchor,
                light: false,
                width_dip: desired_w_dip,
                pixmap: None,
            });
        }

        let light_taskbar = system_taskbar_uses_light_theme();
        let pixmap = render_taskbar_pixmap(
            renderer,
            quotas,
            config.display_mode,
            config.style_preset,
            light_taskbar,
            interaction,
            anchor.width.max(1) as u32,
            anchor.height.max(1) as u32,
            anchor.dpi_scale,
        );

        Some(PillFrame {
            anchor,
            light: light_taskbar,
            width_dip: desired_w_dip,
            pixmap,
        })
    }

    pub fn apply_taskbar_pill(
        hwnd: HWND,
        anchor: TaskbarAnchor,
        pixmap: Option<tiny_skia::Pixmap>,
    ) -> bool {
        if anchor.visible {
            let Some(pm) = pixmap else {
                return false;
            };
            if !update_layered_window_from_pixmap(hwnd, &pm, anchor.x, anchor.y) {
                return false;
            }
        }
        reconcile(hwnd, anchor);
        true
    }
}

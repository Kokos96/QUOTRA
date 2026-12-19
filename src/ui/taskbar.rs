use crate::config::DisplayMode;
use crate::providers::QuotaInfo;
use crate::ui::render::{
    fill_circle, fill_rounded_rect, stroke_rounded_rect, ProviderIcon, Renderer,
};
use crate::ui::theme::{QuotaLevel, ThemePalette};
use tiny_skia::{Color, Pixmap};

#[derive(Debug, Clone, Copy)]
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

pub fn measure_pill_width_dip(
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    mode: DisplayMode,
) -> f32 {
    let font_size = 12.5_f32;
    match mode {
        DisplayMode::Minimal => 38.0,
        DisplayMode::Compact => {
            let text = build_compact_text(quotas);
            let tw = renderer.measure_text(&text, font_size, true);
            (9.0 + 15.0 + 7.0 + 6.0 + 5.0 + tw + 10.0).max(70.0)
        }
        DisplayMode::Detailed => {
            let mut w = 9.0 + 15.0 + 8.0;
            if quotas.is_empty() {
                w += renderer.measure_text("—", font_size, true) + 10.0;
            } else {
                for (idx, q) in quotas.iter().enumerate() {
                    if idx > 0 {
                        w += 10.0; // separator spacing
                    }
                    let pct_txt = format_provider_pct(q);
                    // dot (5.2) + gap (4) + icon (13) + gap (4.5) + pct text
                    w += 5.2 + 4.0 + 13.0 + 4.5 + renderer.measure_text(&pct_txt, font_size, true);
                }
                w += 10.0;
            }
            w.max(84.0)
        }
    }
}

pub fn render_taskbar_pixmap(
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    mode: DisplayMode,
    light_taskbar: bool,
    interaction: PillInteraction,
    width: u32,
    height: u32,
    s: f32,
) -> Option<Pixmap> {
    let mut pixmap = Pixmap::new(width.max(1), height.max(1))?;
    let wf = width as f32;
    let hf = height as f32;
    let palette = if light_taskbar {
        ThemePalette::light()
    } else {
        ThemePalette::dark()
    };

    // Per-pixel translucent hover/pressed/active pill matching Windows 11 taskbar buttons
    let (bg_color, border_color) = if light_taskbar {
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
    };

    fill_rounded_rect(&mut pixmap, 1.0, 1.0, wf - 2.0, hf - 2.0, 5.0 * s, bg_color);
    if let Some(bc) = border_color {
        stroke_rounded_rect(&mut pixmap, 1.0, 1.0, wf - 2.0, hf - 2.0, 5.0 * s, 1.0, bc);
    }

    let use_white_logo = !light_taskbar;
    let logo_sz = (15.0 * s).round() as u32;
    let logo_y = ((hf - logo_sz as f32) * 0.5).round() as i32;
    let font_size = 12.5 * s;
    let text_y = (hf - font_size) * 0.5 - 1.0 * s;

    match mode {
        DisplayMode::Minimal => {
            let logo_x = ((wf - logo_sz as f32) * 0.5).round() as i32;
            renderer.draw_logo(&mut pixmap, logo_x, logo_y, logo_sz, use_white_logo);
            let dot_color = palette.level_color(overall_level(quotas));
            fill_circle(
                &mut pixmap,
                wf - 7.5 * s,
                hf - 7.5 * s,
                2.8 * s,
                dot_color,
            );
        }
        DisplayMode::Compact => {
            let mut cx = 9.0 * s;
            renderer.draw_logo(&mut pixmap, cx.round() as i32, logo_y, logo_sz, use_white_logo);
            cx += logo_sz as f32 + 7.0 * s;

            let level = overall_level(quotas);
            let dot_r = 2.8 * s;
            fill_circle(&mut pixmap, cx + dot_r, hf * 0.5, dot_r, palette.level_color(level));
            cx += dot_r * 2.0 + 5.0 * s;

            let text = build_compact_text(quotas);
            renderer.draw_text(
                &mut pixmap,
                &text,
                cx,
                text_y,
                font_size,
                palette.text_primary,
                true,
            );
        }
        DisplayMode::Detailed => {
            let mut cx = 9.0 * s;
            renderer.draw_logo(&mut pixmap, cx.round() as i32, logo_y, logo_sz, use_white_logo);
            cx += logo_sz as f32 + 8.0 * s;

            if quotas.is_empty() {
                renderer.draw_text(
                    &mut pixmap,
                    "—",
                    cx,
                    text_y,
                    font_size,
                    palette.text_muted,
                    true,
                );
            } else {
                for (idx, q) in quotas.iter().enumerate() {
                    if idx > 0 {
                        // Subtle vertical divider
                        let div_color = if light_taskbar {
                            Color::from_rgba8(0, 0, 0, 35)
                        } else {
                            Color::from_rgba8(255, 255, 255, 35)
                        };
                        fill_rounded_rect(
                            &mut pixmap,
                            cx + 4.0 * s,
                            hf * 0.28,
                            1.0 * s,
                            hf * 0.44,
                            0.5,
                            div_color,
                        );
                        cx += 10.0 * s;
                    }
                    let dot_r = 2.6 * s;
                    fill_circle(
                        &mut pixmap,
                        cx + dot_r,
                        hf * 0.5,
                        dot_r,
                        palette.level_color(q.level()),
                    );
                    cx += dot_r * 2.0 + 4.0 * s;

                    let icon_sz = 14.0 * s;
                    let icon_col = if q.most_critical_window().is_some() {
                        palette.text_primary
                    } else {
                        palette.text_muted
                    };
                    renderer.draw_provider_brand(
                        &mut pixmap,
                        ProviderIcon::from_id(&q.id),
                        cx + icon_sz * 0.5,
                        hf * 0.5,
                        icon_sz,
                        icon_col,
                    );
                    cx += icon_sz + 4.5 * s;

                    let pct_txt = format_provider_pct(q);
                    renderer.draw_text(&mut pixmap, &pct_txt, cx, text_y, font_size, icon_col, true);
                    cx += renderer.measure_text(&pct_txt, font_size, true);
                }
            }
        }
    }

    Some(pixmap)
}

fn format_provider_pct(q: &QuotaInfo) -> String {
    match q.most_critical_window() {
        Some(w) => format!("{:.0}%", w.remaining_percent),
        None => "—".to_string(),
    }
}

fn overall_level(quotas: &[QuotaInfo]) -> QuotaLevel {
    let min_pct = quotas
        .iter()
        .filter_map(|q| q.most_critical_window().map(|w| w.remaining_percent))
        .fold(None::<f32>, |acc, v| Some(acc.map_or(v, |a| a.min(v))));
    QuotaLevel::from_remaining(min_pct)
}

fn build_compact_text(quotas: &[QuotaInfo]) -> String {
    let min_pct = quotas
        .iter()
        .filter_map(|q| q.most_critical_window().map(|w| w.remaining_percent))
        .fold(None::<f32>, |acc, v| Some(acc.map_or(v, |a| a.min(v))));
    match min_pct {
        Some(v) => format!("{:.0}%", v),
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
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::Shell::{
        SHQueryUserNotificationState, QUNS_BUSY, QUNS_PRESENTATION_MODE,
        QUNS_RUNNING_D3D_FULL_SCREEN,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowExW, FindWindowW, GetWindowRect, IsWindowVisible, SetWindowPos, ShowWindow,
        HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_HIDE, SW_SHOWNOACTIVATE,
    };

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn is_fullscreen_active() -> bool {
        unsafe {
            if let Ok(state) = SHQueryUserNotificationState() {
                return state == QUNS_BUSY
                    || state == QUNS_RUNNING_D3D_FULL_SCREEN
                    || state == QUNS_PRESENTATION_MODE;
            }
        }
        false
    }

    pub fn compute_anchor(desired_w_dip: f32, x_offset: i32) -> Option<TaskbarAnchor> {
        unsafe {
            let tray_cls = wide("Shell_TrayWnd");
            let tray_hwnd = FindWindowW(PCWSTR(tray_cls.as_ptr()), PCWSTR::null()).ok()?;
            if !IsWindowVisible(tray_hwnd).as_bool() {
                return None;
            }

            let mut tray_rect = RECT::default();
            GetWindowRect(tray_hwnd, &mut tray_rect).ok()?;
            let tray_h = tray_rect.bottom - tray_rect.top;
            if tray_h <= 10 {
                return None;
            }

            let dpi = GetDpiForWindow(tray_hwnd);
            let scale = if dpi > 0 { dpi as f32 / 96.0 } else { 1.0 };

            let notify_cls = wide("TrayNotifyWnd");
            let notify_hwnd = FindWindowExW(
                tray_hwnd,
                HWND::default(),
                PCWSTR(notify_cls.as_ptr()),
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
            let h = ((tray_h as f32) - (8.0 * scale))
                .max(28.0 * scale)
                .round() as i32;
            let x = right_edge
                - w
                - (4.0 * scale).round() as i32
                + (x_offset as f32 * scale).round() as i32;
            let y = tray_rect.top + (tray_h - h) / 2;

            Some(TaskbarAnchor {
                x,
                y,
                width: w,
                height: h,
                taskbar_top: tray_rect.top,
                dpi_scale: scale,
                visible: !is_fullscreen_active(),
            })
        }
    }

    pub fn prepare_taskbar_pill(
        renderer: &Renderer,
        quotas: &[QuotaInfo],
        config: &AppConfig,
        interaction: PillInteraction,
    ) -> Option<(TaskbarAnchor, Option<tiny_skia::Pixmap>)> {
        let desired_w_dip = measure_pill_width_dip(renderer, quotas, config.display_mode);
        let anchor = compute_anchor(desired_w_dip, config.x_offset)?;

        if !anchor.visible {
            return Some((anchor, None));
        }

        let light_taskbar = system_taskbar_uses_light_theme();
        let pixmap = render_taskbar_pixmap(
            renderer,
            quotas,
            config.display_mode,
            light_taskbar,
            interaction,
            anchor.width.max(1) as u32,
            anchor.height.max(1) as u32,
            anchor.dpi_scale,
        );

        Some((anchor, pixmap))
    }

    pub fn apply_taskbar_pill(
        hwnd: HWND,
        anchor: TaskbarAnchor,
        pixmap: Option<tiny_skia::Pixmap>,
    ) {
        unsafe {
            if !anchor.visible {
                let _ = ShowWindow(hwnd, SW_HIDE);
                return;
            }
            if let Some(pm) = pixmap {
                update_layered_window_from_pixmap(hwnd, &pm, anchor.x, anchor.y);
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                let _ = SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }
    }
}

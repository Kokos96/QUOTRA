#[cfg(windows)]
pub mod win {
    use crate::config::{AppConfig, DisplayMode};
    use crate::providers::QuotaInfo;
    use crate::ui::render::{
        fill_circle, fill_rounded_rect, percent_color, stroke_rounded_rect,
        update_layered_window_from_pixmap, Renderer,
    };
    use tiny_skia::{Color, Pixmap};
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
            let notify_hwnd =
                FindWindowExW(tray_hwnd, HWND::default(), PCWSTR(notify_cls.as_ptr()), PCWSTR::null())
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
            let x = right_edge - w - (4.0 * scale).round() as i32 + (x_offset as f32 * scale).round() as i32;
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

    pub fn render_taskbar_pill(
        hwnd: HWND,
        renderer: &Renderer,
        quotas: &[QuotaInfo],
        config: &AppConfig,
        hovered: bool,
        flyout_open: bool,
    ) -> Option<TaskbarAnchor> {
        let label_text = build_pill_text(quotas, config.display_mode);
        let dot_color = primary_status_color(quotas);

        let font_size_dip = 12.5_f32;
        let text_w_dip = renderer.measure_text(&label_text, font_size_dip, true);
        let desired_w_dip = (10.0 + 16.0 + 7.0 + 6.0 + 5.0 + text_w_dip + 10.0).max(74.0);

        let anchor = compute_anchor(desired_w_dip, config.x_offset)?;

        unsafe {
            if !anchor.visible {
                let _ = ShowWindow(hwnd, SW_HIDE);
                return Some(anchor);
            }
        }

        let s = anchor.dpi_scale;
        let w = anchor.width.max(1) as u32;
        let h = anchor.height.max(1) as u32;
        let mut pixmap = Pixmap::new(w, h)?;

        let wf = w as f32;
        let hf = h as f32;

        // Always keep a 1/255 alpha hit-target fill so mouse hover/clicks work cleanly across the entire pill
        let bg_color = if flyout_open {
            Color::from_rgba8(255, 255, 255, 28)
        } else if hovered {
            Color::from_rgba8(255, 255, 255, 18)
        } else {
            Color::from_rgba8(255, 255, 255, 2)
        };
        fill_rounded_rect(&mut pixmap, 1.0, 1.0, wf - 2.0, hf - 2.0, 5.0 * s, bg_color);

        if hovered || flyout_open {
            stroke_rounded_rect(
                &mut pixmap,
                1.0,
                1.0,
                wf - 2.0,
                hf - 2.0,
                5.0 * s,
                1.0,
                Color::from_rgba8(255, 255, 255, 24),
            );
        }

        let mut cursor_x = 9.0 * s;
        let logo_sz = (15.0 * s).round() as u32;
        let logo_y = ((hf - logo_sz as f32) * 0.5).round() as i32;
        renderer.draw_logo(&mut pixmap, cursor_x.round() as i32, logo_y, logo_sz);
        cursor_x += logo_sz as f32 + 7.0 * s;

        let dot_r = 3.0 * s;
        fill_circle(&mut pixmap, cursor_x + dot_r, hf * 0.5, dot_r, dot_color);
        cursor_x += dot_r * 2.0 + 5.5 * s;

        let text_size = font_size_dip * s;
        let text_y = (hf - text_size) * 0.5 - 1.0 * s;
        renderer.draw_text(
            &mut pixmap,
            &label_text,
            cursor_x,
            text_y,
            text_size,
            Color::from_rgba8(245, 245, 250, 255),
            true,
        );

        update_layered_window_from_pixmap(hwnd, &pixmap, anchor.x, anchor.y);

        unsafe {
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

        Some(anchor)
    }

    fn build_pill_text(quotas: &[QuotaInfo], mode: DisplayMode) -> String {
        match mode {
            DisplayMode::Compact => {
                let min_pct = quotas
                    .iter()
                    .filter(|q| !q.is_error)
                    .filter_map(|q| q.primary_remaining())
                    .fold(None::<f32>, |acc, v| Some(acc.map_or(v, |a| a.min(v))));
                match min_pct {
                    Some(v) => format!("{:.0}%", v),
                    None => "--%".to_string(),
                }
            }
            DisplayMode::Multi => {
                let parts: Vec<String> = quotas
                    .iter()
                    .map(|q| match q.primary_remaining() {
                        Some(v) => format!("{} {:.0}%", q.short_name, v),
                        None => format!("{} --", q.short_name),
                    })
                    .collect();
                if parts.is_empty() {
                    "--%".to_string()
                } else {
                    parts.join(" · ")
                }
            }
        }
    }

    fn primary_status_color(quotas: &[QuotaInfo]) -> Color {
        let min_pct = quotas
            .iter()
            .filter(|q| !q.is_error)
            .filter_map(|q| q.primary_remaining())
            .fold(None::<f32>, |acc, v| Some(acc.map_or(v, |a| a.min(v))));
        match min_pct {
            Some(v) => percent_color(v),
            None => Color::from_rgba8(140, 145, 160, 255),
        }
    }
}

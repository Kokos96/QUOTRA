use ab_glyph::{Font, FontArc, PxScale, ScaleFont};
use chrono::{DateTime, Local, Utc};
use tiny_skia::{Color, FillRule, Paint, Path, PathBuilder, Pixmap, Stroke, Transform};

const LOGO_PNG: &[u8] = include_bytes!("../../logo/white/QUOTRA_White.png");

#[derive(Debug, Clone, Copy)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl RectF {
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

pub struct Renderer {
    pub font_regular: Option<FontArc>,
    pub font_semibold: Option<FontArc>,
    pub logo_w: u32,
    pub logo_h: u32,
    pub logo_rgba: Vec<u8>,
}

impl Renderer {
    pub fn new() -> Self {
        let regular = load_windows_font(&[
            "C:\\Windows\\Fonts\\segoeui.ttf",
            "C:\\Windows\\Fonts\\arial.ttf",
        ]);
        let semibold = load_windows_font(&[
            "C:\\Windows\\Fonts\\seguisb.ttf",
            "C:\\Windows\\Fonts\\segoeuib.ttf",
            "C:\\Windows\\Fonts\\segoeui.ttf",
        ])
        .or_else(|| regular.clone());

        let (logo_w, logo_h, logo_rgba) = match image::load_from_memory(LOGO_PNG) {
            Ok(img) => {
                let rgba = img.into_rgba8();
                let (w, h) = rgba.dimensions();
                (w, h, rgba.into_raw())
            }
            Err(_) => (0, 0, Vec::new()),
        };

        Self {
            font_regular: regular,
            font_semibold: semibold,
            logo_w,
            logo_h,
            logo_rgba,
        }
    }

    pub fn measure_text(&self, text: &str, size: f32, semibold: bool) -> f32 {
        let font = if semibold {
            self.font_semibold.as_ref()
        } else {
            self.font_regular.as_ref()
        };
        let Some(font) = font else {
            return text.chars().count() as f32 * size * 0.55;
        };
        let scaled = font.as_scaled(PxScale::from(size));
        let mut width = 0.0_f32;
        let mut prev = None;
        for ch in text.chars() {
            let id = scaled.glyph_id(ch);
            if let Some(p) = prev {
                width += scaled.kern(p, id);
            }
            width += scaled.h_advance(id);
            prev = Some(id);
        }
        width
    }

    pub fn draw_text(
        &self,
        pixmap: &mut Pixmap,
        text: &str,
        x: f32,
        y: f32,
        size: f32,
        color: Color,
        semibold: bool,
    ) {
        let font = if semibold {
            self.font_semibold.as_ref()
        } else {
            self.font_regular.as_ref()
        };
        let Some(font) = font else {
            return;
        };

        let scaled = font.as_scaled(PxScale::from(size));
        let ascent = scaled.ascent();
        let mut caret_x = x;
        let baseline_y = y + ascent;
        let mut prev = None;

        let pw = pixmap.width() as i32;
        let ph = pixmap.height() as i32;
        let data = pixmap.data_mut();

        let cr = (color.red() * 255.0) as f32;
        let cg = (color.green() * 255.0) as f32;
        let cb = (color.blue() * 255.0) as f32;
        let ca = color.alpha();

        for ch in text.chars() {
            let id = scaled.glyph_id(ch);
            if let Some(p) = prev {
                caret_x += scaled.kern(p, id);
            }
            let glyph = id.with_scale_and_position(
                PxScale::from(size),
                ab_glyph::point(caret_x, baseline_y),
            );
            if let Some(outlined) = font.outline_glyph(glyph) {
                let bounds = outlined.px_bounds();
                outlined.draw(|gx, gy, v| {
                    let cov = (v * ca).clamp(0.0, 1.0);
                    if cov <= 0.004 {
                        return;
                    }
                    let px = bounds.min.x as i32 + gx as i32;
                    let py = bounds.min.y as i32 + gy as i32;
                    if px < 0 || py < 0 || px >= pw || py >= ph {
                        return;
                    }
                    let idx = ((py * pw + px) * 4) as usize;
                    let inv = 1.0 - cov;
                    let src_r = cr * cov;
                    let src_g = cg * cov;
                    let src_b = cb * cov;
                    let src_a = 255.0 * cov;

                    data[idx] = (src_r + data[idx] as f32 * inv).min(255.0) as u8;
                    data[idx + 1] = (src_g + data[idx + 1] as f32 * inv).min(255.0) as u8;
                    data[idx + 2] = (src_b + data[idx + 2] as f32 * inv).min(255.0) as u8;
                    data[idx + 3] = (src_a + data[idx + 3] as f32 * inv).min(255.0) as u8;
                });
            }
            caret_x += scaled.h_advance(id);
            prev = Some(id);
        }
    }

    pub fn draw_logo(&self, pixmap: &mut Pixmap, dx: i32, dy: i32, size: u32) {
        if self.logo_w == 0 || self.logo_h == 0 || size == 0 {
            return;
        }
        let pw = pixmap.width() as i32;
        let ph = pixmap.height() as i32;
        let data = pixmap.data_mut();

        for y in 0..size {
            let py = dy + y as i32;
            if py < 0 || py >= ph {
                continue;
            }
            let sy = ((y as f32 + 0.5) * self.logo_h as f32 / size as f32)
                .clamp(0.0, (self.logo_h - 1) as f32);
            let sy0 = sy.floor() as u32;
            let sy1 = (sy0 + 1).min(self.logo_h - 1);
            let fy = sy - sy0 as f32;

            for x in 0..size {
                let px = dx + x as i32;
                if px < 0 || px >= pw {
                    continue;
                }
                let sx = ((x as f32 + 0.5) * self.logo_w as f32 / size as f32)
                    .clamp(0.0, (self.logo_w - 1) as f32);
                let sx0 = sx.floor() as u32;
                let sx1 = (sx0 + 1).min(self.logo_w - 1);
                let fx = sx - sx0 as f32;

                let sample = |ux: u32, uy: u32| -> [f32; 4] {
                    let i = ((uy * self.logo_w + ux) * 4) as usize;
                    [
                        self.logo_rgba[i] as f32,
                        self.logo_rgba[i + 1] as f32,
                        self.logo_rgba[i + 2] as f32,
                        self.logo_rgba[i + 3] as f32,
                    ]
                };

                let c00 = sample(sx0, sy0);
                let c10 = sample(sx1, sy0);
                let c01 = sample(sx0, sy1);
                let c11 = sample(sx1, sy1);

                let mut c = [0.0_f32; 4];
                for ch in 0..4 {
                    let top = c00[ch] * (1.0 - fx) + c10[ch] * fx;
                    let bot = c01[ch] * (1.0 - fx) + c11[ch] * fx;
                    c[ch] = top * (1.0 - fy) + bot * fy;
                }

                let a = (c[3] / 255.0).clamp(0.0, 1.0);
                if a <= 0.004 {
                    continue;
                }
                let inv = 1.0 - a;
                let idx = ((py * pw + px) * 4) as usize;
                data[idx] = (c[0] * a + data[idx] as f32 * inv).min(255.0) as u8;
                data[idx + 1] = (c[1] * a + data[idx + 1] as f32 * inv).min(255.0) as u8;
                data[idx + 2] = (c[2] * a + data[idx + 2] as f32 * inv).min(255.0) as u8;
                data[idx + 3] = (c[3] + data[idx + 3] as f32 * inv).min(255.0) as u8;
            }
        }
    }
}

fn load_windows_font(paths: &[&str]) -> Option<FontArc> {
    for p in paths {
        if let Ok(bytes) = std::fs::read(p) {
            if let Ok(font) = FontArc::try_from_vec(bytes) {
                return Some(font);
            }
        }
    }
    None
}

pub fn rounded_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    let k = r * 0.5522848;
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
    pb.finish()
}

pub fn fill_rounded_rect(pixmap: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, color: Color) {
    if let Some(path) = rounded_rect_path(x, y, w, h, r) {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    }
}

pub fn stroke_rounded_rect(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    width: f32,
    color: Color,
) {
    if let Some(path) = rounded_rect_path(x, y, w, h, r) {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        let stroke = Stroke {
            width,
            ..Stroke::default()
        };
        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
}

pub fn fill_circle(pixmap: &mut Pixmap, cx: f32, cy: f32, r: f32, color: Color) {
    if let Some(path) = PathBuilder::from_circle(cx, cy, r) {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    }
}

pub fn percent_color(pct: f32) -> Color {
    if pct > 50.0 {
        Color::from_rgba8(61, 214, 140, 255)
    } else if pct > 20.0 {
        Color::from_rgba8(245, 180, 65, 255)
    } else {
        Color::from_rgba8(239, 83, 80, 255)
    }
}

pub fn format_reset_time(reset_at: Option<DateTime<Utc>>) -> String {
    let Some(dt) = reset_at else {
        return "—".to_string();
    };
    let now = Utc::now();
    if dt <= now {
        return "скидання зараз".to_string();
    }
    let diff = dt - now;
    let total_mins = diff.num_minutes();
    let days = total_mins / (60 * 24);
    let hours = (total_mins % (60 * 24)) / 60;
    let mins = total_mins % 60;
    let local_dt: DateTime<Local> = dt.with_timezone(&Local);

    if days > 0 {
        format!(
            "через {}д {}г · {}",
            days,
            hours,
            local_dt.format("%d.%m %H:%M")
        )
    } else if hours > 0 {
        format!("через {}г {}хв · {}", hours, mins, local_dt.format("%H:%M"))
    } else {
        format!("через {}хв · {}", mins, local_dt.format("%H:%M"))
    }
}

#[cfg(windows)]
pub fn update_layered_window_from_pixmap(
    hwnd: windows::Win32::Foundation::HWND,
    pixmap: &Pixmap,
    x: i32,
    y: i32,
) {
    use std::ffi::c_void;
    use windows::Win32::Foundation::{POINT, SIZE};
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject, AC_SRC_ALPHA,
        AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, HDC,
    };
    use windows::Win32::UI::WindowsAndMessaging::{UpdateLayeredWindow, ULW_ALPHA};

    let w = pixmap.width() as i32;
    let h = pixmap.height() as i32;
    if w <= 0 || h <= 0 {
        return;
    }

    unsafe {
        let hdc_mem = CreateCompatibleDC(HDC::default());
        if hdc_mem.is_invalid() {
            return;
        }

        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h, // top-down DIB
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };

        let mut bits: *mut c_void = std::ptr::null_mut();
        let Ok(hbmp) = CreateDIBSection(hdc_mem, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) else {
            let _ = DeleteDC(hdc_mem);
            return;
        };

        if !bits.is_null() {
            let src = pixmap.data();
            let dst = std::slice::from_raw_parts_mut(bits as *mut u8, src.len());
            // tiny-skia stores premultiplied RGBA; Win32 UpdateLayeredWindow expects premultiplied BGRA
            for (s, d) in src.chunks_exact(4).zip(dst.chunks_exact_mut(4)) {
                d[0] = s[2];
                d[1] = s[1];
                d[2] = s[0];
                d[3] = s[3];
            }
        }

        let old = SelectObject(hdc_mem, hbmp);
        let pt_dst = POINT { x, y };
        let size = SIZE { cx: w, cy: h };
        let pt_src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };

        let _ = UpdateLayeredWindow(
            hwnd,
            HDC::default(),
            Some(&pt_dst),
            Some(&size),
            hdc_mem,
            Some(&pt_src),
            windows::Win32::Foundation::COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        );

        SelectObject(hdc_mem, old);
        let _ = DeleteObject(hbmp);
        let _ = DeleteDC(hdc_mem);
    }
}

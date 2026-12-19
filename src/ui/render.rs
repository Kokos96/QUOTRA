use ab_glyph::{Font, FontArc, PxScale, ScaleFont};
use chrono::{DateTime, Local, Utc};
use std::f32::consts::PI;
use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Stroke, Transform,
};

const LOGO_WHITE_PNG: &[u8] = include_bytes!("../../logo/white/QUOTRA_White.png");
const LOGO_DARK_PNG: &[u8] = include_bytes!("../../logo/black/QUOTRA.png");
const ICON_CODEX_PNG: &[u8] = include_bytes!("../../assets/icons/codex.png");
const ICON_ANTIGRAVITY_PNG: &[u8] = include_bytes!("../../assets/icons/antigravity.png");
const ICON_CLAUDE_PNG: &[u8] = include_bytes!("../../assets/icons/claude.png");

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VectorIcon {
    Refresh,
    Settings,
    Pin,
    Back,
    ChevronRight,
    Minus,
    Plus,
    Warning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconStyle {
    Fluent,
    Precision,
    Dotted,
    Technical,
}

impl IconStyle {
    pub fn from_preset(preset: crate::ui::theme::StylePreset) -> Self {
        use crate::ui::theme::StylePreset;
        match preset {
            StylePreset::Fluent | StylePreset::Orbit | StylePreset::Pure => Self::Fluent,
            StylePreset::Signature | StylePreset::Graphite | StylePreset::Pro => Self::Precision,
            StylePreset::Dot => Self::Dotted,
            StylePreset::Terminal => Self::Technical,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderIcon {
    Codex,
    Antigravity,
    Claude,
    DeepSeek,
    Generic,
}

impl ProviderIcon {
    pub fn from_id(id: &str) -> Self {
        match id.to_lowercase().as_str() {
            "codex" | "openai" | "chatgpt" => Self::Codex,
            "antigravity" | "agy" | "gemini" => Self::Antigravity,
            "claude" | "claude-code" | "anthropic" => Self::Claude,
            "deepseek" => Self::DeepSeek,
            _ => Self::Generic,
        }
    }
}

struct DecodedImage {
    w: u32,
    h: u32,
    rgba: Vec<u8>,
}

impl DecodedImage {
    fn from_png(bytes: &[u8]) -> Self {
        match image::load_from_memory(bytes) {
            Ok(img) => {
                let rgba = img.into_rgba8();
                let (w, h) = rgba.dimensions();
                Self {
                    w,
                    h,
                    rgba: rgba.into_raw(),
                }
            }
            Err(_) => Self {
                w: 0,
                h: 0,
                rgba: Vec::new(),
            },
        }
    }
}

pub struct Renderer {
    pub font_regular: Option<FontArc>,
    pub font_semibold: Option<FontArc>,
    logo_white: DecodedImage,
    logo_dark: DecodedImage,
    icon_codex: DecodedImage,
    icon_antigravity: DecodedImage,
    icon_claude: DecodedImage,
}

impl Renderer {
    pub fn new() -> Self {
        let regular = load_system_font(&[
            "C:\\Windows\\Fonts\\SegUIVar.ttf",
            "C:\\Windows\\Fonts\\segoeui.ttf",
            "C:\\Windows\\Fonts\\arial.ttf",
            "/mnt/c/Windows/Fonts/segoeui.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ]);
        let semibold = load_system_font(&[
            "C:\\Windows\\Fonts\\seguisb.ttf",
            "C:\\Windows\\Fonts\\segoeuib.ttf",
            "C:\\Windows\\Fonts\\segoeui.ttf",
            "/mnt/c/Windows/Fonts/seguisb.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        ])
        .or_else(|| regular.clone());

        Self {
            font_regular: regular,
            font_semibold: semibold,
            logo_white: DecodedImage::from_png(LOGO_WHITE_PNG),
            logo_dark: DecodedImage::from_png(LOGO_DARK_PNG),
            icon_codex: DecodedImage::from_png(ICON_CODEX_PNG),
            icon_antigravity: DecodedImage::from_png(ICON_ANTIGRAVITY_PNG),
            icon_claude: DecodedImage::from_png(ICON_CLAUDE_PNG),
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

        let cr = color.red() * 255.0;
        let cg = color.green() * 255.0;
        let cb = color.blue() * 255.0;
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

    pub fn draw_text_ellipsis(
        &self,
        pixmap: &mut Pixmap,
        text: &str,
        x: f32,
        y: f32,
        max_w: f32,
        size: f32,
        color: Color,
        semibold: bool,
    ) {
        if self.measure_text(text, size, semibold) <= max_w {
            self.draw_text(pixmap, text, x, y, size, color, semibold);
            return;
        }
        let ell = "...";
        let ell_w = self.measure_text(ell, size, semibold);
        let mut out = String::new();
        for ch in text.chars() {
            let mut candidate = out.clone();
            candidate.push(ch);
            if self.measure_text(&candidate, size, semibold) + ell_w > max_w {
                break;
            }
            out.push(ch);
        }
        out.push_str(ell);
        self.draw_text(pixmap, &out, x, y, size, color, semibold);
    }

    pub fn draw_logo(&self, pixmap: &mut Pixmap, dx: i32, dy: i32, size: u32, use_white: bool) {
        let img = if use_white {
            &self.logo_white
        } else {
            &self.logo_dark
        };
        draw_decoded_image(pixmap, img, dx, dy, size);
    }

    pub fn draw_provider_brand(
        &self,
        pixmap: &mut Pixmap,
        icon: ProviderIcon,
        cx: f32,
        cy: f32,
        size: f32,
        fallback_color: Color,
    ) {
        let sz = size.round().max(1.0) as u32;
        let dx = (cx - sz as f32 * 0.5).round() as i32;
        let dy = (cy - sz as f32 * 0.5).round() as i32;
        match icon {
            ProviderIcon::Codex if self.icon_codex.w > 0 => {
                draw_decoded_image(pixmap, &self.icon_codex, dx, dy, sz);
            }
            ProviderIcon::Antigravity if self.icon_antigravity.w > 0 => {
                draw_decoded_image(pixmap, &self.icon_antigravity, dx, dy, sz);
            }
            ProviderIcon::Claude if self.icon_claude.w > 0 => {
                draw_decoded_image(pixmap, &self.icon_claude, dx, dy, sz);
            }
            _ => {
                draw_provider_icon(pixmap, icon, cx, cy, size, fallback_color);
            }
        }
    }
}

fn draw_decoded_image(pixmap: &mut Pixmap, img: &DecodedImage, dx: i32, dy: i32, size: u32) {
    if img.w == 0 || img.h == 0 || size == 0 {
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
        let sy = ((y as f32 + 0.5) * img.h as f32 / size as f32)
            .clamp(0.0, (img.h - 1) as f32);
        let sy0 = sy.floor() as u32;
        let sy1 = (sy0 + 1).min(img.h - 1);
        let fy = sy - sy0 as f32;

        for x in 0..size {
            let px = dx + x as i32;
            if px < 0 || px >= pw {
                continue;
            }
            let sx = ((x as f32 + 0.5) * img.w as f32 / size as f32)
                .clamp(0.0, (img.w - 1) as f32);
            let sx0 = sx.floor() as u32;
            let sx1 = (sx0 + 1).min(img.w - 1);
            let fx = sx - sx0 as f32;

            let sample = |ux: u32, uy: u32| -> [f32; 4] {
                let i = ((uy * img.w + ux) * 4) as usize;
                [
                    img.rgba[i] as f32,
                    img.rgba[i + 1] as f32,
                    img.rgba[i + 2] as f32,
                    img.rgba[i + 3] as f32,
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

fn load_system_font(paths: &[&str]) -> Option<FontArc> {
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

pub fn fill_rounded_rect(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    color: Color,
) {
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

pub fn stroke_line(
    pixmap: &mut Pixmap,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    width: f32,
    color: Color,
) {
    let mut pb = PathBuilder::new();
    pb.move_to(x1, y1);
    pb.line_to(x2, y2);
    if let Some(path) = pb.finish() {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        let stroke = Stroke {
            width,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
}

pub fn draw_vector_icon(
    pixmap: &mut Pixmap,
    icon: VectorIcon,
    cx: f32,
    cy: f32,
    size: f32,
    color: Color,
) {
    draw_vector_icon_styled(pixmap, icon, IconStyle::Fluent, cx, cy, size, color, 0.0);
}

/// Draws crisp style-adapted vector UI icons with optional rotation (for animated Refresh).
#[allow(clippy::too_many_arguments)]
pub fn draw_vector_icon_styled(
    pixmap: &mut Pixmap,
    icon: VectorIcon,
    style: IconStyle,
    cx: f32,
    cy: f32,
    size: f32,
    color: Color,
    rotation: f32,
) {
    let mut paint = Paint::default();
    paint.set_color(color);
    paint.anti_alias = true;
    let sw = match style {
        IconStyle::Precision => (size * 0.10).max(1.2),
        IconStyle::Technical => (size * 0.115).max(1.3),
        _ => (size * 0.12).max(1.35),
    };
    let (cap, join) = match style {
        IconStyle::Technical => (LineCap::Square, LineJoin::Miter),
        _ => (LineCap::Round, LineJoin::Round),
    };
    let stroke = Stroke {
        width: sw,
        line_cap: cap,
        line_join: join,
        ..Stroke::default()
    };

    let rot = |dx: f32, dy: f32| -> (f32, f32) {
        if rotation.abs() < 0.001 {
            (cx + dx, cy + dy)
        } else {
            let (s, c) = rotation.sin_cos();
            (cx + dx * c - dy * s, cy + dx * s + dy * c)
        }
    };

    match icon {
        VectorIcon::Refresh => {
            let r = size * 0.35;
            match style {
                IconStyle::Precision => {
                    // Sleek dual-arc sync arrows
                    for offset in [0.0_f32, PI] {
                        let mut pb = PathBuilder::new();
                        let start = -0.25 * PI + offset;
                        let end = 0.55 * PI + offset;
                        for i in 0..=14 {
                            let a = start + (end - start) * (i as f32 / 14.0);
                            let (px, py) = rot(r * a.cos(), r * a.sin());
                            if i == 0 { pb.move_to(px, py); } else { pb.line_to(px, py); }
                        }
                        if let Some(p) = pb.finish() {
                            pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
                        }
                        let (ax, ay) = rot(r * end.cos(), r * end.sin());
                        let (bx, by) = rot(r * (end - 0.38).cos() * 1.18, r * (end - 0.38).sin() * 1.18);
                        let (dx, dy) = rot(r * (end - 0.32).cos() * 0.72, r * (end - 0.32).sin() * 0.72);
                        let mut apb = PathBuilder::new();
                        apb.move_to(bx, by);
                        apb.line_to(ax, ay);
                        apb.line_to(dx, dy);
                        if let Some(p) = apb.finish() {
                            pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
                        }
                    }
                }
                IconStyle::Dotted => {
                    for i in 0..8 {
                        let a = (i as f32) * (PI / 4.0) + rotation;
                        let rad = if i == 0 { sw * 1.15 } else { sw * 0.75 };
                        fill_circle(pixmap, cx + r * a.cos(), cy + r * a.sin(), rad, color);
                    }
                }
                _ => {
                    // Crisp 275° circular arc + clean arrowhead
                    let mut pb = PathBuilder::new();
                    let start = -0.35 * PI;
                    let end = 1.20 * PI;
                    for i in 0..=22 {
                        let a = start + (end - start) * (i as f32 / 22.0);
                        let (px, py) = rot(r * a.cos(), r * a.sin());
                        if i == 0 { pb.move_to(px, py); } else { pb.line_to(px, py); }
                    }
                    if let Some(p) = pb.finish() {
                        pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
                    }
                    let (ax, ay) = rot(r * start.cos(), r * start.sin());
                    let (b1x, b1y) = rot(r * start.cos() - size * 0.17, r * start.sin() + size * 0.02);
                    let (b2x, b2y) = rot(r * start.cos() - size * 0.02, r * start.sin() - size * 0.16);
                    let mut apb = PathBuilder::new();
                    apb.move_to(b1x, b1y);
                    apb.line_to(ax, ay);
                    apb.line_to(b2x, b2y);
                    if let Some(p) = apb.finish() {
                        pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
                    }
                }
            }
        }
        VectorIcon::Settings => {
            match style {
                IconStyle::Precision => {
                    // Modern Linear/Raycast horizontal equalizer sliders
                    let ys = [-0.26, 0.0, 0.26];
                    let knobs = [0.16, -0.18, 0.10];
                    for (yo, ko) in ys.iter().zip(knobs.iter()) {
                        let y = cy + size * yo;
                        stroke_line(pixmap, cx - size * 0.36, y, cx + size * 0.36, y, sw, color);
                        fill_circle(pixmap, cx + size * ko, y, size * 0.105, color);
                    }
                }
                IconStyle::Dotted => {
                    // Nothing OS 3x3 micro-dot matrix
                    for r in -1..=1 {
                        for c in -1..=1 {
                            let rad = if r == 0 && c == 0 { sw * 0.55 } else { sw * 0.85 };
                            fill_circle(
                                pixmap,
                                cx + c as f32 * size * 0.26,
                                cy + r as f32 * size * 0.26,
                                rad,
                                color,
                            );
                        }
                    }
                }
                _ => {
                    // Clean Fluent / Technical 6-tooth sculpted gear
                    if let Some(inner) = PathBuilder::from_circle(cx, cy, size * 0.145) {
                        pixmap.stroke_path(&inner, &paint, &stroke, Transform::identity(), None);
                    }
                    if let Some(outer) = PathBuilder::from_circle(cx, cy, size * 0.30) {
                        pixmap.stroke_path(&outer, &paint, &stroke, Transform::identity(), None);
                    }
                    let teeth = if style == IconStyle::Technical { 4 } else { 6 };
                    let r0 = size * 0.30;
                    let r1 = size * 0.42;
                    for i in 0..teeth {
                        let ang = (i as f32) * (2.0 * PI / teeth as f32);
                        stroke_line(
                            pixmap,
                            cx + r0 * ang.cos(),
                            cy + r0 * ang.sin(),
                            cx + r1 * ang.cos(),
                            cy + r1 * ang.sin(),
                            sw * 1.25,
                            color,
                        );
                    }
                }
            }
        }
        VectorIcon::Pin => {
            match style {
                IconStyle::Dotted => {
                    // Dotted vertical pin
                    fill_circle(pixmap, cx, cy - size * 0.24, size * 0.14, color);
                    fill_circle(pixmap, cx, cy + size * 0.04, size * 0.08, color);
                    fill_circle(pixmap, cx, cy + size * 0.26, size * 0.06, color);
                }
                _ => {
                    // Sleek 45-degree tilted modern Fluent/Linear pushpin
                    let mut pb = PathBuilder::new();
                    // Head bar
                    pb.move_to(cx - size * 0.04, cy - size * 0.36);
                    pb.line_to(cx + size * 0.36, cy + size * 0.04);
                    // Body shoulders
                    pb.move_to(cx + size * 0.04, cy - size * 0.28);
                    pb.line_to(cx - size * 0.16, cy - size * 0.04);
                    pb.line_to(cx + size * 0.04, cy + size * 0.16);
                    pb.line_to(cx + size * 0.28, cy - size * 0.04);
                    // Base bar + needle
                    pb.move_to(cx - size * 0.24, cy - size * 0.10);
                    pb.line_to(cx + size * 0.10, cy + size * 0.24);
                    pb.move_to(cx - size * 0.07, cy + size * 0.07);
                    pb.line_to(cx - size * 0.34, cy + size * 0.34);
                    if let Some(p) = pb.finish() {
                        pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
                    }
                }
            }
        }
        VectorIcon::Back => {
            let mut pb = PathBuilder::new();
            pb.move_to(cx + size * 0.28, cy);
            pb.line_to(cx - size * 0.26, cy);
            pb.move_to(cx - size * 0.02, cy - size * 0.24);
            pb.line_to(cx - size * 0.26, cy);
            pb.line_to(cx - size * 0.02, cy + size * 0.24);
            if let Some(p) = pb.finish() {
                pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
            }
        }
        VectorIcon::ChevronRight => {
            let mut pb = PathBuilder::new();
            pb.move_to(cx - size * 0.14, cy - size * 0.26);
            pb.line_to(cx + size * 0.16, cy);
            pb.line_to(cx - size * 0.14, cy + size * 0.26);
            if let Some(p) = pb.finish() {
                pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
            }
        }
        VectorIcon::Minus => {
            stroke_line(pixmap, cx - size * 0.26, cy, cx + size * 0.26, cy, sw, color);
        }
        VectorIcon::Plus => {
            stroke_line(pixmap, cx - size * 0.26, cy, cx + size * 0.26, cy, sw, color);
            stroke_line(pixmap, cx, cy - size * 0.26, cx, cy + size * 0.26, sw, color);
        }
        VectorIcon::Warning => {
            let mut pb = PathBuilder::new();
            pb.move_to(cx, cy - size * 0.36);
            pb.line_to(cx + size * 0.36, cy + size * 0.30);
            pb.line_to(cx - size * 0.36, cy + size * 0.30);
            pb.close();
            if let Some(p) = pb.finish() {
                pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
            }
            stroke_line(pixmap, cx, cy - size * 0.12, cx, cy + size * 0.08, sw, color);
            fill_circle(pixmap, cx, cy + size * 0.20, sw * 0.65, color);
        }
    }
}

/// Draws crisp minimalist monochrome vector brand icons for AI providers.
pub fn draw_provider_icon(
    pixmap: &mut Pixmap,
    icon: ProviderIcon,
    cx: f32,
    cy: f32,
    size: f32,
    color: Color,
) {
    let mut paint = Paint::default();
    paint.set_color(color);
    paint.anti_alias = true;
    let sw = (size * 0.105).max(1.15);
    let stroke = Stroke {
        width: sw,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };

    match icon {
        ProviderIcon::Codex => {
            // OpenAI / ChatGPT-style 6-petal geometric rosette
            let r_orbit = size * 0.21;
            let r_petal = size * 0.17;
            for i in 0..6 {
                let ang = (i as f32) * (PI / 3.0) - PI / 6.0;
                let px = cx + r_orbit * ang.cos();
                let py = cy + r_orbit * ang.sin();
                if let Some(c) = PathBuilder::from_circle(px, py, r_petal) {
                    pixmap.stroke_path(&c, &paint, &stroke, Transform::identity(), None);
                }
            }
        }
        ProviderIcon::Antigravity => {
            // Stylized geometric Antigravity 'A' chevron with inner levitating bar
            let mut pb = PathBuilder::new();
            pb.move_to(cx - size * 0.34, cy + size * 0.34);
            pb.line_to(cx, cy - size * 0.36);
            pb.line_to(cx + size * 0.34, cy + size * 0.34);
            // Floating curved/angled crossbar
            pb.move_to(cx - size * 0.18, cy + size * 0.10);
            pb.quad_to(cx, cy - size * 0.02, cx + size * 0.18, cy + size * 0.10);
            if let Some(p) = pb.finish() {
                pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
            }
        }
        ProviderIcon::Claude => {
            // Anthropic / Claude 8-ray spark starburst
            let r_long = size * 0.40;
            let r_short = size * 0.28;
            let r_inner = size * 0.09;
            for i in 0..8 {
                let ang = (i as f32) * (PI / 4.0);
                let r_out = if i % 2 == 0 { r_long } else { r_short };
                stroke_line(
                    pixmap,
                    cx + r_inner * ang.cos(),
                    cy + r_inner * ang.sin(),
                    cx + r_out * ang.cos(),
                    cy + r_out * ang.sin(),
                    sw * 1.05,
                    color,
                );
            }
        }
        ProviderIcon::DeepSeek => {
            // Minimalist geometric whale silhouette (body + tail fin + eye dot)
            let mut pb = PathBuilder::new();
            // Rounded whale body
            pb.move_to(cx - size * 0.36, cy + size * 0.06);
            pb.cubic_to(
                cx - size * 0.36,
                cy - size * 0.30,
                cx + size * 0.14,
                cy - size * 0.30,
                cx + size * 0.18,
                cy + size * 0.04,
            );
            // Tail sweep up-right
            pb.cubic_to(
                cx + size * 0.24,
                cy - size * 0.12,
                cx + size * 0.38,
                cy - size * 0.16,
                cx + size * 0.40,
                cy - size * 0.24,
            );
            pb.cubic_to(
                cx + size * 0.36,
                cy + size * 0.02,
                cx + size * 0.26,
                cy + size * 0.24,
                cx + size * 0.02,
                cy + size * 0.26,
            );
            // Flat belly back to nose
            pb.cubic_to(
                cx - size * 0.24,
                cy + size * 0.28,
                cx - size * 0.36,
                cy + size * 0.20,
                cx - size * 0.36,
                cy + size * 0.06,
            );
            pb.close();
            if let Some(p) = pb.finish() {
                pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
            }
            fill_circle(pixmap, cx - size * 0.18, cy - size * 0.02, sw * 0.75, color);
        }
        ProviderIcon::Generic => {
            if let Some(c) = PathBuilder::from_circle(cx, cy, size * 0.32) {
                pixmap.stroke_path(&c, &paint, &stroke, Transform::identity(), None);
            }
        }
    }
}

pub fn format_reset_time(reset_at: Option<DateTime<Utc>>) -> String {
    let Some(dt) = reset_at else {
        return "—".to_string();
    };
    let now = Utc::now();
    if dt <= now {
        return "очікує підтвердження".to_string();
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
        format!("через {}хв · {}", mins.max(1), local_dt.format("%H:%M"))
    }
}

pub fn format_absolute_reset(reset_at: Option<DateTime<Utc>>) -> String {
    let Some(dt) = reset_at else {
        return "—".to_string();
    };
    let local_dt: DateTime<Local> = dt.with_timezone(&Local);
    local_dt.format("%d.%m.%Y о %H:%M").to_string()
}

#[cfg(windows)]
pub fn update_layered_window_from_pixmap(
    hwnd: windows::Win32::Foundation::HWND,
    pixmap: &Pixmap,
    x: i32,
    y: i32,
) {
    update_layered_window_from_pixmap_alpha(hwnd, pixmap, x, y, 255);
}

#[cfg(windows)]
pub fn update_layered_window_from_pixmap_alpha(
    hwnd: windows::Win32::Foundation::HWND,
    pixmap: &Pixmap,
    x: i32,
    y: i32,
    alpha: u8,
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
                biHeight: -h,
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
            SourceConstantAlpha: alpha,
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

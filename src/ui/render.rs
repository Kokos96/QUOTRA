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
    Signature,
    Graphite,
    Pro,
    Orbit,
    Dot,
    Terminal,
    Pure,
}

impl IconStyle {
    pub fn from_preset(preset: crate::ui::theme::StylePreset) -> Self {
        use crate::ui::theme::StylePreset;
        match preset {
            StylePreset::Fluent
            | StylePreset::QuotraOne
            | StylePreset::Island
            | StylePreset::Capsule => Self::Fluent,
            StylePreset::Signature | StylePreset::Paper | StylePreset::Ambient => Self::Signature,
            StylePreset::Graphite | StylePreset::Bento | StylePreset::Modular => Self::Graphite,
            StylePreset::QuotraPro | StylePreset::Signal | StylePreset::Instrument => Self::Pro,
            StylePreset::Orbit
            | StylePreset::Liquid
            | StylePreset::Horizon
            | StylePreset::QuotraX => Self::Orbit,
            StylePreset::Dot => Self::Dot,
            StylePreset::Terminal
            | StylePreset::Hud
            | StylePreset::Swiss
            | StylePreset::Monolith => Self::Terminal,
            StylePreset::Pure => Self::Pure,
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
    pub font_mono: Option<FontArc>,
    pub font_mono_bold: Option<FontArc>,
    pub font_serif: Option<FontArc>,
    pub font_serif_bold: Option<FontArc>,
    pub font_fluent_icons: Option<FontArc>,
    logo_white: DecodedImage,
    logo_dark: DecodedImage,
    icon_codex: DecodedImage,
    icon_antigravity: DecodedImage,
    icon_claude: DecodedImage,
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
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
            "C:\\Windows\\Fonts\\segoeuib.ttf",
            "C:\\Windows\\Fonts\\seguisb.ttf",
            "C:\\Windows\\Fonts\\segoeui.ttf",
            "/mnt/c/Windows/Fonts/segoeuib.ttf",
            "/mnt/c/Windows/Fonts/seguisb.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        ])
        .or_else(|| regular.clone());

        let mono = load_system_font(&[
            "C:\\Windows\\Fonts\\consola.ttf",
            "C:\\Windows\\Fonts\\CascadiaMono.ttf",
            "C:\\Windows\\Fonts\\lucon.ttf",
            "/mnt/c/Windows/Fonts/consola.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        ])
        .or_else(|| regular.clone());

        let mono_bold = load_system_font(&[
            "C:\\Windows\\Fonts\\consolab.ttf",
            "C:\\Windows\\Fonts\\consola.ttf",
            "/mnt/c/Windows/Fonts/consolab.ttf",
            "/mnt/c/Windows/Fonts/consola.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf",
        ])
        .or_else(|| mono.clone());

        let serif = load_system_font(&[
            "C:\\Windows\\Fonts\\georgia.ttf",
            "C:\\Windows\\Fonts\\times.ttf",
            "/mnt/c/Windows/Fonts/georgia.ttf",
            "/mnt/c/Windows/Fonts/times.ttf",
        ])
        .or_else(|| regular.clone());

        let serif_bold = load_system_font(&[
            "C:\\Windows\\Fonts\\georgiab.ttf",
            "C:\\Windows\\Fonts\\timesbd.ttf",
            "/mnt/c/Windows/Fonts/georgiab.ttf",
            "/mnt/c/Windows/Fonts/timesbd.ttf",
        ])
        .or_else(|| serif.clone());

        let fluent_icons = load_system_font(&[
            "C:\\Windows\\Fonts\\SegoeIcons.ttf",
            "C:\\Windows\\Fonts\\segmdl2.ttf",
            "/mnt/c/Windows/Fonts/SegoeIcons.ttf",
            "/mnt/c/Windows/Fonts/segmdl2.ttf",
        ]);

        Self {
            font_regular: regular,
            font_semibold: semibold,
            font_mono: mono,
            font_mono_bold: mono_bold,
            font_serif: serif,
            font_serif_bold: serif_bold,
            font_fluent_icons: fluent_icons,
            logo_white: DecodedImage::from_png(LOGO_WHITE_PNG),
            logo_dark: DecodedImage::from_png(LOGO_DARK_PNG),
            icon_codex: DecodedImage::from_png(ICON_CODEX_PNG),
            icon_antigravity: DecodedImage::from_png(ICON_ANTIGRAVITY_PNG),
            icon_claude: DecodedImage::from_png(ICON_CLAUDE_PNG),
        }
    }

    pub fn draw_mono(
        &self,
        pixmap: &mut Pixmap,
        text: &str,
        x: f32,
        y: f32,
        size: f32,
        color: Color,
    ) {
        let Some(font) = self.font_mono.as_ref() else {
            self.draw_text(pixmap, text, x, y, size, color, false);
            return;
        };
        let scaled = font.as_scaled(PxScale::from(size));
        let ascent = scaled.ascent();
        let mut caret_x = x;
        let baseline_y = y + ascent;
        let pw = pixmap.width() as i32;
        let ph = pixmap.height() as i32;
        let data = pixmap.data_mut();
        let cr = color.red() * 255.0;
        let cg = color.green() * 255.0;
        let cb = color.blue() * 255.0;
        let ca = color.alpha();

        for ch in text.chars() {
            let id = scaled.glyph_id(ch);
            let glyph = id
                .with_scale_and_position(PxScale::from(size), ab_glyph::point(caret_x, baseline_y));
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
                    data[idx] = (cr * cov + data[idx] as f32 * inv).min(255.0) as u8;
                    data[idx + 1] = (cg * cov + data[idx + 1] as f32 * inv).min(255.0) as u8;
                    data[idx + 2] = (cb * cov + data[idx + 2] as f32 * inv).min(255.0) as u8;
                    data[idx + 3] = (255.0 * cov + data[idx + 3] as f32 * inv).min(255.0) as u8;
                });
            }
            caret_x += scaled.h_advance(id);
        }
    }

    pub fn measure_mono(&self, text: &str, size: f32) -> f32 {
        let Some(font) = self.font_mono.as_ref() else {
            return self.measure_text(text, size, false);
        };
        let scaled = font.as_scaled(PxScale::from(size));
        text.chars()
            .map(|ch| scaled.h_advance(scaled.glyph_id(ch)))
            .sum()
    }

    pub fn draw_mono_bold(
        &self,
        pixmap: &mut Pixmap,
        text: &str,
        x: f32,
        y: f32,
        size: f32,
        color: Color,
    ) {
        let Some(font) = self.font_mono_bold.as_ref().or(self.font_mono.as_ref()) else {
            self.draw_text(pixmap, text, x, y, size, color, true);
            return;
        };
        let scaled = font.as_scaled(PxScale::from(size));
        let ascent = scaled.ascent();
        let mut caret_x = x;
        let baseline_y = y + ascent;
        let pw = pixmap.width() as i32;
        let ph = pixmap.height() as i32;
        let data = pixmap.data_mut();
        let cr = color.red() * 255.0;
        let cg = color.green() * 255.0;
        let cb = color.blue() * 255.0;
        let ca = color.alpha();

        for ch in text.chars() {
            let id = scaled.glyph_id(ch);
            for pass in 0..2 {
                let dx = if pass == 0 { 0.0 } else { 0.45 };
                let glyph = id.with_scale_and_position(
                    PxScale::from(size),
                    ab_glyph::point(caret_x + dx, baseline_y),
                );
                if let Some(outlined) = font.outline_glyph(glyph) {
                    let bounds = outlined.px_bounds();
                    outlined.draw(|gx, gy, v| {
                        let cov = (v.powf(0.66) * ca * if pass == 0 { 1.0 } else { 0.58 })
                            .clamp(0.0, 1.0);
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
                        data[idx] = (cr * cov + data[idx] as f32 * inv).min(255.0) as u8;
                        data[idx + 1] = (cg * cov + data[idx + 1] as f32 * inv).min(255.0) as u8;
                        data[idx + 2] = (cb * cov + data[idx + 2] as f32 * inv).min(255.0) as u8;
                        data[idx + 3] = (255.0 * cov + data[idx + 3] as f32 * inv).min(255.0) as u8;
                    });
                }
            }
            caret_x += scaled.h_advance(id);
        }
    }

    pub fn measure_mono_bold(&self, text: &str, size: f32) -> f32 {
        let Some(font) = self.font_mono_bold.as_ref().or(self.font_mono.as_ref()) else {
            return self.measure_text(text, size, true);
        };
        let scaled = font.as_scaled(PxScale::from(size));
        text.chars()
            .map(|ch| scaled.h_advance(scaled.glyph_id(ch)))
            .sum()
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
    )]
    pub fn draw_serif(
        &self,
        pixmap: &mut Pixmap,
        text: &str,
        x: f32,
        y: f32,
        size: f32,
        color: Color,
        bold: bool,
    ) {
        let font_opt = if bold {
            self.font_serif_bold.as_ref().or(self.font_serif.as_ref())
        } else {
            self.font_serif.as_ref()
        };
        let Some(font) = font_opt else {
            self.draw_text(pixmap, text, x, y, size, color, bold);
            return;
        };
        let scaled = font.as_scaled(PxScale::from(size));
        let ascent = scaled.ascent();
        let mut caret_x = x;
        let baseline_y = y + ascent;
        let pw = pixmap.width() as i32;
        let ph = pixmap.height() as i32;
        let data = pixmap.data_mut();
        let cr = color.red() * 255.0;
        let cg = color.green() * 255.0;
        let cb = color.blue() * 255.0;
        let ca = color.alpha();

        let passes = if bold { 2 } else { 1 };
        for ch in text.chars() {
            let id = scaled.glyph_id(ch);
            for pass in 0..passes {
                let dx = if pass == 0 { 0.0 } else { 0.45 };
                let glyph = id.with_scale_and_position(
                    PxScale::from(size),
                    ab_glyph::point(caret_x + dx, baseline_y),
                );
                if let Some(outlined) = font.outline_glyph(glyph) {
                    let bounds = outlined.px_bounds();
                    outlined.draw(|gx, gy, v| {
                        let gamma = if bold { 0.66 } else { 0.84 };
                        let weight = if pass == 0 { 1.0 } else { 0.58 };
                        let cov = (v.powf(gamma) * ca * weight).clamp(0.0, 1.0);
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
                        data[idx] = (cr * cov + data[idx] as f32 * inv).min(255.0) as u8;
                        data[idx + 1] = (cg * cov + data[idx + 1] as f32 * inv).min(255.0) as u8;
                        data[idx + 2] = (cb * cov + data[idx + 2] as f32 * inv).min(255.0) as u8;
                        data[idx + 3] = (255.0 * cov + data[idx + 3] as f32 * inv).min(255.0) as u8;
                    });
                }
            }
            caret_x += scaled.h_advance(id);
        }
    }

    pub fn measure_serif(&self, text: &str, size: f32, bold: bool) -> f32 {
        let font_opt = if bold {
            self.font_serif_bold.as_ref().or(self.font_serif.as_ref())
        } else {
            self.font_serif.as_ref()
        };
        let Some(font) = font_opt else {
            return self.measure_text(text, size, bold);
        };
        let scaled = font.as_scaled(PxScale::from(size));
        text.chars()
            .map(|ch| scaled.h_advance(scaled.glyph_id(ch)))
            .sum()
    }

    pub fn draw_fluent_glyph(
        &self,
        pixmap: &mut Pixmap,
        ch: char,
        cx: f32,
        cy: f32,
        size: f32,
        color: Color,
    ) -> bool {
        let Some(font) = self.font_fluent_icons.as_ref() else {
            return false;
        };
        let scale = PxScale::from(size);
        let scaled = font.as_scaled(scale);
        let id = scaled.glyph_id(ch);
        let glyph = id.with_scale_and_position(scale, ab_glyph::point(0.0, 0.0));
        let Some(outlined) = font.outline_glyph(glyph) else {
            return false;
        };
        let bounds = outlined.px_bounds();
        let ox = cx - (bounds.min.x + bounds.max.x) * 0.5;
        let oy = cy - (bounds.min.y + bounds.max.y) * 0.5;

        let pw = pixmap.width() as i32;
        let ph = pixmap.height() as i32;
        let data = pixmap.data_mut();
        let cr = color.red() * 255.0;
        let cg = color.green() * 255.0;
        let cb = color.blue() * 255.0;
        let ca = color.alpha();

        outlined.draw(|gx, gy, v| {
            let cov = (v * ca).clamp(0.0, 1.0);
            if cov <= 0.004 {
                return;
            }
            let px = (ox + bounds.min.x).round() as i32 + gx as i32;
            let py = (oy + bounds.min.y).round() as i32 + gy as i32;
            if px < 0 || py < 0 || px >= pw || py >= ph {
                return;
            }
            let idx = ((py * pw + px) * 4) as usize;
            let inv = 1.0 - cov;
            data[idx] = (cr * cov + data[idx] as f32 * inv).min(255.0) as u8;
            data[idx + 1] = (cg * cov + data[idx + 1] as f32 * inv).min(255.0) as u8;
            data[idx + 2] = (cb * cov + data[idx + 2] as f32 * inv).min(255.0) as u8;
            data[idx + 3] = (255.0 * cov + data[idx + 3] as f32 * inv).min(255.0) as u8;
        });
        true
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
    )]
    pub fn draw_ui_icon(
        &self,
        pixmap: &mut Pixmap,
        icon: VectorIcon,
        style: IconStyle,
        cx: f32,
        cy: f32,
        size: f32,
        color: Color,
        rotation: f32,
        active: bool,
    ) {
        // Use official Windows 11 Segoe Fluent Icons with style-specific curated glyph sets!
        if rotation.abs() < 0.001 {
            let ch = match (style, icon) {
                (IconStyle::Signature | IconStyle::Pure, VectorIcon::Pin) => {
                    if active {
                        '\u{E841}'
                    } else {
                        '\u{E840}'
                    }
                }
                (IconStyle::Signature | IconStyle::Pure, VectorIcon::Refresh) => '\u{E895}',
                (IconStyle::Signature | IconStyle::Pure, VectorIcon::Settings) => '\u{E9E9}',
                (IconStyle::Signature | IconStyle::Pure, VectorIcon::Back) => '\u{E76B}',

                (IconStyle::Graphite | IconStyle::Pro, VectorIcon::Pin) => {
                    if active {
                        '\u{E840}'
                    } else {
                        '\u{E718}'
                    }
                }
                (IconStyle::Graphite | IconStyle::Pro, VectorIcon::Refresh) => '\u{E895}',
                (IconStyle::Graphite | IconStyle::Pro, VectorIcon::Settings) => '\u{E9E9}',
                (IconStyle::Graphite | IconStyle::Pro, VectorIcon::Back) => '\u{E72B}',

                (IconStyle::Orbit, VectorIcon::Pin) => {
                    if active {
                        '\u{E841}'
                    } else {
                        '\u{E840}'
                    }
                }
                (IconStyle::Orbit, VectorIcon::Refresh) => '\u{E895}',
                (IconStyle::Orbit, VectorIcon::Settings) => '\u{E713}',
                (IconStyle::Orbit, VectorIcon::Back) => '\u{E76B}',

                (IconStyle::Dot, VectorIcon::Settings) => '\u{F0E2}',
                (IconStyle::Dot, VectorIcon::Refresh) => '\u{E895}',

                (_, VectorIcon::Pin) => {
                    if active {
                        '\u{E840}'
                    } else {
                        '\u{E718}'
                    }
                }
                (_, VectorIcon::Refresh) => '\u{E72C}',
                (_, VectorIcon::Settings) => '\u{E713}',
                (_, VectorIcon::Back) => '\u{E72B}',
                (_, VectorIcon::ChevronRight) => '\u{E76C}',
                (_, VectorIcon::Minus) => '\u{E738}',
                (_, VectorIcon::Plus) => '\u{E710}',
                (_, VectorIcon::Warning) => '\u{E7BA}',
            };
            if self.draw_fluent_glyph(pixmap, ch, cx, cy, size * 0.98, color) {
                return;
            }
        }
        draw_vector_icon_styled(pixmap, icon, style, cx, cy, size, color, rotation);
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

    #[allow(
        clippy::too_many_arguments,
        reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
    )]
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

        let passes = if semibold && size >= 11.5 { 2 } else { 1 };
        for ch in text.chars() {
            let id = scaled.glyph_id(ch);
            if let Some(p) = prev {
                caret_x += scaled.kern(p, id);
            }
            for pass in 0..passes {
                let dx = if pass == 0 { 0.0 } else { 0.48 };
                let glyph = id.with_scale_and_position(
                    PxScale::from(size),
                    ab_glyph::point(caret_x + dx, baseline_y),
                );
                if let Some(outlined) = font.outline_glyph(glyph) {
                    let bounds = outlined.px_bounds();
                    outlined.draw(|gx, gy, v| {
                        let gamma = if semibold { 0.66 } else { 0.84 };
                        let weight = if pass == 0 { 1.0 } else { 0.58 };
                        let cov = (v.powf(gamma) * ca * weight).clamp(0.0, 1.0);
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
            }
            caret_x += scaled.h_advance(id);
            prev = Some(id);
        }
    }

    pub fn draw_mono_clean(
        &self,
        pixmap: &mut Pixmap,
        text: &str,
        x: f32,
        y: f32,
        size: f32,
        color: Color,
    ) {
        let Some(font) = self.font_mono_bold.as_ref().or(self.font_mono.as_ref()) else {
            self.draw_text_clean(pixmap, text, x, y, size, color, true);
            return;
        };
        let scaled = font.as_scaled(PxScale::from(size));
        let ascent = scaled.ascent();
        let mut caret_x = x;
        let baseline_y = y + ascent;
        let pw = pixmap.width() as i32;
        let ph = pixmap.height() as i32;
        let data = pixmap.data_mut();
        let cr = color.red() * 255.0;
        let cg = color.green() * 255.0;
        let cb = color.blue() * 255.0;
        let ca = color.alpha();

        for ch in text.chars() {
            let id = scaled.glyph_id(ch);
            let glyph = id
                .with_scale_and_position(PxScale::from(size), ab_glyph::point(caret_x, baseline_y));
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
                    data[idx] = (cr * cov + data[idx] as f32 * inv).min(255.0) as u8;
                    data[idx + 1] = (cg * cov + data[idx + 1] as f32 * inv).min(255.0) as u8;
                    data[idx + 2] = (cb * cov + data[idx + 2] as f32 * inv).min(255.0) as u8;
                    data[idx + 3] = (255.0 * cov + data[idx + 3] as f32 * inv).min(255.0) as u8;
                });
            }
            caret_x += scaled.h_advance(id);
        }
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
    )]
    pub fn draw_text_clean(
        &self,
        pixmap: &mut Pixmap,
        text: &str,
        x: f32,
        y: f32,
        size: f32,
        color: Color,
        bold: bool,
    ) {
        let font = if bold {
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
            let glyph = id
                .with_scale_and_position(PxScale::from(size), ab_glyph::point(caret_x, baseline_y));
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
                    data[idx] = (cr * cov + data[idx] as f32 * inv).min(255.0) as u8;
                    data[idx + 1] = (cg * cov + data[idx + 1] as f32 * inv).min(255.0) as u8;
                    data[idx + 2] = (cb * cov + data[idx + 2] as f32 * inv).min(255.0) as u8;
                    data[idx + 3] = (255.0 * cov + data[idx + 3] as f32 * inv).min(255.0) as u8;
                });
            }
            caret_x += scaled.h_advance(id);
            prev = Some(id);
        }
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
    )]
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
        let sy = ((y as f32 + 0.5) * img.h as f32 / size as f32).clamp(0.0, (img.h - 1) as f32);
        let sy0 = sy.floor() as u32;
        let sy1 = (sy0 + 1).min(img.h - 1);
        let fy = sy - sy0 as f32;

        for x in 0..size {
            let px = dx + x as i32;
            if px < 0 || px >= pw {
                continue;
            }
            let sx = ((x as f32 + 0.5) * img.w as f32 / size as f32).clamp(0.0, (img.w - 1) as f32);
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
        pixmap.fill_path(
            &path,
            &paint,
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
}

#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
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
        pixmap.fill_path(
            &path,
            &paint,
            FillRule::Winding,
            Transform::identity(),
            None,
        );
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

/// Draws a smooth circular arc (for Orbit dual rings & Instrument semicircular gauges).
#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub fn stroke_arc_ring(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    r: f32,
    thickness: f32,
    start_rad: f32,
    sweep_rad: f32,
    color: Color,
) {
    if sweep_rad.abs() < 0.01 {
        return;
    }
    let steps = ((sweep_rad.abs() / 0.14).ceil() as usize).clamp(8, 48);
    let mut pb = PathBuilder::new();
    for i in 0..=steps {
        let a = start_rad + sweep_rad * (i as f32 / steps as f32);
        let px = cx + r * a.cos();
        let py = cy + r * a.sin();
        if i == 0 {
            pb.move_to(px, py);
        } else {
            pb.line_to(px, py);
        }
    }
    if let Some(path) = pb.finish() {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        let stroke = Stroke {
            width: thickness,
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

/// Draws crisp style-adapted 24x24 designer vector UI icons for every StylePreset.
#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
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
        IconStyle::Pure => (size * 0.085).max(1.0),
        IconStyle::Signature | IconStyle::Graphite => (size * 0.105).max(1.2),
        IconStyle::Terminal => (size * 0.115).max(1.3),
        _ => (size * 0.115).max(1.25),
    };
    let (cap, join) = match style {
        IconStyle::Terminal => (LineCap::Square, LineJoin::Miter),
        _ => (LineCap::Round, LineJoin::Round),
    };
    let stroke = Stroke {
        width: sw,
        line_cap: cap,
        line_join: join,
        ..Stroke::default()
    };

    // Normalized 24x24 icon coordinate space centered at (12, 12)
    let pt = |ux: f32, uy: f32| -> (f32, f32) {
        let dx = (ux - 12.0) * (size / 24.0);
        let dy = (uy - 12.0) * (size / 24.0);
        if rotation.abs() < 0.001 {
            (cx + dx, cy + dy)
        } else {
            let (s, c) = rotation.sin_cos();
            (cx + dx * c - dy * s, cy + dx * s + dy * c)
        }
    };

    let stroke_poly = |pm: &mut Pixmap, pts: &[(f32, f32)], close: bool| {
        if pts.is_empty() {
            return;
        }
        let mut pb = PathBuilder::new();
        let (x0, y0) = pt(pts[0].0, pts[0].1);
        pb.move_to(x0, y0);
        for &(x, y) in &pts[1..] {
            let (px, py) = pt(x, y);
            pb.line_to(px, py);
        }
        if close {
            pb.close();
        }
        if let Some(p) = pb.finish() {
            pm.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
        }
    };

    let stroke_arc = |pm: &mut Pixmap, r_u: f32, a0: f32, a1: f32, steps: usize| {
        let mut pb = PathBuilder::new();
        for i in 0..=steps {
            let a = a0 + (a1 - a0) * (i as f32 / steps as f32);
            let (px, py) = pt(12.0 + r_u * a.cos(), 12.0 + r_u * a.sin());
            if i == 0 {
                pb.move_to(px, py);
            } else {
                pb.line_to(px, py);
            }
        }
        if let Some(p) = pb.finish() {
            pm.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
        }
    };

    match icon {
        VectorIcon::Refresh => match style {
            IconStyle::Signature | IconStyle::Pro => {
                // Sleek Lucide-style dual-arc sync arrows
                stroke_arc(pixmap, 7.5, -2.55, -0.35, 16);
                stroke_poly(pixmap, &[(16.2, 6.2), (19.1, 9.3), (15.4, 9.8)], false);
                stroke_arc(pixmap, 7.5, 0.60, 2.80, 16);
                stroke_poly(pixmap, &[(7.8, 17.8), (4.9, 14.7), (8.6, 14.2)], false);
            }
            IconStyle::Orbit => {
                // Orbital ring with orbiting satellite dot
                stroke_arc(pixmap, 7.5, 0.0, std::f32::consts::TAU, 28);
                let (sx, sy) = pt(
                    12.0 + 7.5 * (rotation - 0.8).cos(),
                    12.0 + 7.5 * (rotation - 0.8).sin(),
                );
                fill_circle(pixmap, sx, sy, sw * 1.45, color);
                fill_circle(pixmap, cx, cy, sw * 0.9, color);
            }
            IconStyle::Dot => {
                // 8-dot circular pulse ring
                for i in 0..8 {
                    let a = (i as f32) * (PI / 4.0) + rotation;
                    let (dx, dy) = (cx + size * 0.33 * a.cos(), cy + size * 0.33 * a.sin());
                    let r = if i == 0 { sw * 1.25 } else { sw * 0.72 };
                    fill_circle(pixmap, dx, dy, r, color);
                }
            }
            IconStyle::Terminal => {
                // Sharp angular box-loop refresh
                stroke_poly(
                    pixmap,
                    &[(18.5, 9.0), (18.5, 5.5), (5.5, 5.5), (5.5, 12.0)],
                    false,
                );
                stroke_poly(pixmap, &[(16.2, 7.2), (18.5, 9.5), (20.8, 7.2)], false);
                stroke_poly(
                    pixmap,
                    &[(5.5, 15.0), (5.5, 18.5), (18.5, 18.5), (18.5, 12.0)],
                    false,
                );
                stroke_poly(pixmap, &[(3.2, 16.8), (5.5, 14.5), (7.8, 16.8)], false);
            }
            _ => {
                // Clean Lucide RotateCw (Fluent fallback, Graphite, Pure)
                stroke_arc(pixmap, 7.5, -0.55, 4.45, 24);
                stroke_poly(pixmap, &[(19.5, 4.5), (19.5, 9.2), (14.8, 9.2)], false);
            }
        },
        VectorIcon::Settings => match style {
            IconStyle::Signature | IconStyle::Pure => {
                // Minimalist 2-line / 3-line Lucide sliders
                let ys = if style == IconStyle::Pure {
                    &[8.5, 15.5][..]
                } else {
                    &[6.5, 12.0, 17.5][..]
                };
                let ks = if style == IconStyle::Pure {
                    &[15.5, 8.5][..]
                } else {
                    &[15.5, 8.5, 14.0][..]
                };
                for (&y, &k) in ys.iter().zip(ks.iter()) {
                    stroke_poly(pixmap, &[(4.5, y), (k - 2.2, y)], false);
                    stroke_poly(pixmap, &[(k + 2.2, y), (19.5, y)], false);
                    let (kx, ky) = pt(k, y);
                    if let Some(c) = PathBuilder::from_circle(kx, ky, size * (2.0 / 24.0)) {
                        pixmap.stroke_path(&c, &paint, &stroke, Transform::identity(), None);
                    }
                }
            }
            IconStyle::Graphite | IconStyle::Terminal => {
                // Crisp architectural hexagon nut with center hole
                let mut hex = [(0.0_f32, 0.0_f32); 6];
                for (i, point) in hex.iter_mut().enumerate() {
                    let a = (i as f32) * (PI / 3.0) - PI / 6.0;
                    *point = (12.0 + 8.0 * a.cos(), 12.0 + 8.0 * a.sin());
                }
                stroke_poly(pixmap, &hex, true);
                if let Some(c) = PathBuilder::from_circle(cx, cy, size * (2.7 / 24.0)) {
                    pixmap.stroke_path(&c, &paint, &stroke, Transform::identity(), None);
                }
            }
            IconStyle::Pro => {
                // Vertical 3-band telemetry equalizer
                for &(x, k) in &[(6.5, 9.0), (12.0, 15.0), (17.5, 10.5)] {
                    stroke_poly(pixmap, &[(x, 4.5), (x, k - 2.2)], false);
                    stroke_poly(pixmap, &[(x, k + 2.2), (x, 19.5)], false);
                    let (kx, ky) = pt(x, k);
                    fill_circle(pixmap, kx, ky, size * (1.8 / 24.0), color);
                }
            }
            IconStyle::Orbit => {
                // Concentric orbital rings
                stroke_arc(pixmap, 8.0, 0.0, std::f32::consts::TAU, 28);
                stroke_arc(pixmap, 4.2, 0.0, std::f32::consts::TAU, 20);
                fill_circle(pixmap, cx, cy, sw * 0.9, color);
            }
            IconStyle::Dot => {
                // Nothing OS 3x3 precision dot matrix
                for r in -1..=1 {
                    for c in -1..=1 {
                        let rad = if r == 0 && c == 0 {
                            sw * 0.55
                        } else {
                            sw * 0.85
                        };
                        fill_circle(
                            pixmap,
                            cx + c as f32 * size * 0.25,
                            cy + r as f32 * size * 0.25,
                            rad,
                            color,
                        );
                    }
                }
            }
            IconStyle::Fluent => {
                // Clean 8-tooth Fluent fallback gear
                stroke_arc(pixmap, 3.0, 0.0, std::f32::consts::TAU, 18);
                stroke_arc(pixmap, 6.6, 0.0, std::f32::consts::TAU, 24);
                for i in 0..8 {
                    let a = (i as f32) * (PI / 4.0);
                    stroke_poly(
                        pixmap,
                        &[
                            (12.0 + 6.6 * a.cos(), 12.0 + 6.6 * a.sin()),
                            (12.0 + 9.0 * a.cos(), 12.0 + 9.0 * a.sin()),
                        ],
                        false,
                    );
                }
            }
        },
        VectorIcon::Pin => match style {
            IconStyle::Signature | IconStyle::Pure => {
                // Sleek Lucide Bookmark-Pin
                stroke_poly(
                    pixmap,
                    &[
                        (7.0, 4.5),
                        (17.0, 4.5),
                        (17.0, 19.5),
                        (12.0, 15.8),
                        (7.0, 19.5),
                    ],
                    true,
                );
            }
            IconStyle::Graphite | IconStyle::Orbit => {
                // Minimalist target-lock pin (circle + center dot)
                stroke_arc(pixmap, 7.2, 0.0, std::f32::consts::TAU, 24);
                fill_circle(pixmap, cx, cy, size * (2.4 / 24.0), color);
            }
            IconStyle::Dot => {
                // Precision vertical dot-pin
                fill_circle(pixmap, cx, cy - size * 0.22, size * 0.14, color);
                fill_circle(pixmap, cx, cy + size * 0.04, size * 0.08, color);
                fill_circle(pixmap, cx, cy + size * 0.26, size * 0.06, color);
            }
            IconStyle::Terminal => {
                // Sharp geometric diamond lock
                stroke_poly(
                    pixmap,
                    &[(12.0, 4.2), (19.2, 12.0), (12.0, 19.8), (4.8, 12.0)],
                    true,
                );
                fill_circle(pixmap, cx, cy, size * (1.7 / 24.0), color);
            }
            IconStyle::Pro | IconStyle::Fluent => {
                // Clean Lucide upright pushpin
                stroke_poly(pixmap, &[(8.5, 4.5), (15.5, 4.5)], false);
                stroke_poly(
                    pixmap,
                    &[
                        (9.5, 4.5),
                        (9.5, 10.0),
                        (6.5, 13.5),
                        (17.5, 13.5),
                        (14.5, 10.0),
                        (14.5, 4.5),
                    ],
                    false,
                );
                stroke_poly(pixmap, &[(12.0, 13.5), (12.0, 20.0)], false);
            }
        },
        VectorIcon::Back => {
            stroke_poly(pixmap, &[(19.0, 12.0), (5.5, 12.0)], false);
            stroke_poly(pixmap, &[(11.5, 6.2), (5.5, 12.0), (11.5, 17.8)], false);
        }
        VectorIcon::ChevronRight => {
            stroke_poly(pixmap, &[(9.2, 6.5), (15.0, 12.0), (9.2, 17.5)], false);
        }
        VectorIcon::Minus => {
            stroke_poly(pixmap, &[(5.5, 12.0), (18.5, 12.0)], false);
        }
        VectorIcon::Plus => {
            stroke_poly(pixmap, &[(5.5, 12.0), (18.5, 12.0)], false);
            stroke_poly(pixmap, &[(12.0, 5.5), (12.0, 18.5)], false);
        }
        VectorIcon::Warning => {
            stroke_poly(pixmap, &[(12.0, 4.0), (20.2, 18.8), (3.8, 18.8)], true);
            stroke_poly(pixmap, &[(12.0, 9.5), (12.0, 13.8)], false);
            let (dx, dy) = pt(12.0, 16.4);
            fill_circle(pixmap, dx, dy, sw * 0.72, color);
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

    // The private DC owns the selection, never the original stock bitmap.
    struct Surface {
        dc: HDC,
        bitmap: Option<windows::Win32::Graphics::Gdi::HBITMAP>,
        previous: Option<windows::Win32::Graphics::Gdi::HGDIOBJ>,
    }
    impl Drop for Surface {
        fn drop(&mut self) {
            // SAFETY: this guard uniquely owns the compatible DC and optional DIB.
            // Destroy the DC before deleting the bitmap even if restoration failed.
            unsafe {
                if let Some(previous) = self.previous {
                    SelectObject(self.dc, previous);
                }
                let _ = DeleteDC(self.dc);
                if let Some(bitmap) = self.bitmap {
                    let _ = DeleteObject(bitmap);
                }
            }
        }
    }

    // SAFETY: the UI thread lends hwnd for this call. A top-down 32-bit DIB
    // has exactly four bytes per pixel and no row padding. Its exclusive CPU
    // slice ends before GDI uses the bitmap. All pointers stay within this call.
    unsafe {
        let hdc_mem = CreateCompatibleDC(HDC::default());
        if hdc_mem.is_invalid() {
            return;
        }

        let mut surface = Surface {
            dc: hdc_mem,
            bitmap: None,
            previous: None,
        };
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
            return;
        };

        surface.bitmap = Some(hbmp);
        if bits.is_null() {
            return;
        }
        {
            let src = pixmap.data();
            let dst = std::slice::from_raw_parts_mut(bits as *mut u8, src.len());
            for (s, d) in src
                .as_chunks::<4>()
                .0
                .iter()
                .zip(dst.as_chunks_mut::<4>().0)
            {
                d[0] = s[2];
                d[1] = s[1];
                d[2] = s[0];
                d[3] = s[3];
            }
        }

        let old = SelectObject(hdc_mem, hbmp);
        if old.is_invalid() {
            return;
        }
        surface.previous = Some(old);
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
    }
}

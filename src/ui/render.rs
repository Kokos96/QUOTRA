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

// The two 1024px logos have long runs of identical RGBA pixels. Keep
// exact colors for arbitrary DPI, without retaining two 4 MiB buffers.
enum Pixels {
    Raw(Vec<u8>),
    Runs(Vec<(u32, [u8; 4])>),
}
impl Pixels {
    fn compact(bytes: Vec<u8>) -> Self {
        let mut runs: Vec<(u32, [u8; 4])> = Vec::new();
        for (index, pixel) in bytes.as_chunks::<4>().0.iter().enumerate() {
            if let Some((end, prev)) = runs.last_mut() {
                if prev == pixel {
                    *end += 1;
                    continue;
                }
            }
            runs.push((index as u32 + 1, *pixel));
            if runs.len() * 8 >= bytes.len() {
                return Self::Raw(bytes);
            }
        }
        Self::Runs(runs)
    }
    fn at(&self, index: usize) -> [f32; 4] {
        let pixel = match self {
            Self::Raw(raw) => raw.as_chunks::<4>().0[index],
            Self::Runs(runs) => runs[runs.partition_point(|(end, _)| *end <= index as u32)].1,
        };
        pixel.map(f32::from)
    }
}

struct DecodedImage {
    w: u32,
    h: u32,
    rgba: Pixels,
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
                    rgba: if w == 1024 && h == 1024 {
                        Pixels::compact(rgba.into_raw())
                    } else {
                        Pixels::Raw(rgba.into_raw())
                    },
                }
            }
            Err(_) => Self {
                w: 0,
                h: 0,
                rgba: Pixels::Raw(Vec::new()),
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

            let sample = |ux: u32, uy: u32| -> [f32; 4] { img.rgba.at((uy * img.w + ux) as usize) };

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

mod icons;
pub use icons::{draw_provider_icon, draw_vector_icon, draw_vector_icon_styled};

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
mod layered;
#[cfg(windows)]
pub use layered::{update_layered_window_from_pixmap, update_layered_window_from_pixmap_alpha};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compact_pixels_preserve_alpha_and_run_boundaries() {
        let raw: Vec<u8> = [
            [1, 2, 3, 0],
            [1, 2, 3, 0],
            [1, 2, 3, 0],
            [3, 4, 5, 127],
            [3, 4, 5, 127],
            [3, 4, 5, 127],
        ]
        .concat();
        let packed = Pixels::compact(raw.clone());
        assert!(matches!(packed, Pixels::Runs(_)));
        for (i, pixel) in raw.as_chunks::<4>().0.iter().enumerate() {
            assert_eq!(packed.at(i), pixel.map(f32::from));
        }
    }
}

use serde::{Deserialize, Serialize};
use tiny_skia::Color;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    System,
    Dark,
    Light,
}

impl Default for ThemeMode {
    fn default() -> Self {
        Self::System
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StylePreset {
    Pure,
    Fluent,
    Liquid,
    Graphite,
    Island,
    Dot,
    Instrument,
    Orbit,
    Swiss,
    Terminal,
    Hud,
    Paper,
    Bento,
    Signal,
    Monolith,
    Capsule,
    Ambient,
    Modular,
    Horizon,
    Signature,
    QuotraOne,
    #[serde(alias = "Pro")]
    QuotraPro,
    QuotraX,
}

impl Default for StylePreset {
    fn default() -> Self {
        Self::Fluent
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutKind {
    Fluent,
    Pure,
    DualTrack,
    Orbit,
    Instrument,
    Swiss,
    Monolith,
    Terminal,
    Hud,
    Bento,
    Signal,
    Modular,
    Dot,
    Horizon,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarKind {
    Standard,
    Hairline,
    DualTrack,
    DotMatrix,
    Segmented,
    SharpBlock,
}

impl StylePreset {
    pub const ALL: [StylePreset; 23] = [
        Self::Pure,
        Self::Fluent,
        Self::Liquid,
        Self::Graphite,
        Self::Island,
        Self::Dot,
        Self::Instrument,
        Self::Orbit,
        Self::Swiss,
        Self::Terminal,
        Self::Hud,
        Self::Paper,
        Self::Bento,
        Self::Signal,
        Self::Monolith,
        Self::Capsule,
        Self::Ambient,
        Self::Modular,
        Self::Horizon,
        Self::Signature,
        Self::QuotraOne,
        Self::QuotraPro,
        Self::QuotraX,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Self::Pure => "01 Pure",
            Self::Fluent => "02 Fluent",
            Self::Liquid => "03 Liquid",
            Self::Graphite => "04 Graphite",
            Self::Island => "05 Island",
            Self::Dot => "06 Dot",
            Self::Instrument => "07 Instrument",
            Self::Orbit => "08 Orbit",
            Self::Swiss => "09 Swiss",
            Self::Terminal => "10 Terminal",
            Self::Hud => "11 HUD",
            Self::Paper => "12 Paper",
            Self::Bento => "13 Bento",
            Self::Signal => "14 Signal",
            Self::Monolith => "15 Monolith",
            Self::Capsule => "16 Capsule",
            Self::Ambient => "17 Ambient",
            Self::Modular => "18 Modular",
            Self::Horizon => "19 Horizon",
            Self::Signature => "20 Signature",
            Self::QuotraOne => "21 QUOTRA ONE",
            Self::QuotraPro => "22 QUOTRA PRO",
            Self::QuotraX => "23 QUOTRA X",
        }
    }

    pub fn panel_radius(&self) -> f32 {
        match self {
            Self::Swiss => 2.0,
            Self::Terminal | Self::Hud | Self::Monolith => 4.0,
            Self::Instrument | Self::Paper => 8.0,
            Self::Pure | Self::Graphite | Self::Modular | Self::Signature | Self::QuotraPro => 10.0,
            Self::Fluent | Self::Signal | Self::QuotraOne => 12.0,
            Self::Dot | Self::Bento | Self::Horizon => 14.0,
            Self::Orbit | Self::Ambient => 16.0,
            Self::Liquid | Self::Island | Self::Capsule | Self::QuotraX => 18.0,
        }
    }

    pub fn layout_kind(&self) -> LayoutKind {
        match self {
            Self::Pure => LayoutKind::Pure,
            Self::Signature | Self::QuotraOne => LayoutKind::DualTrack,
            Self::Orbit | Self::QuotraX => LayoutKind::Orbit,
            Self::Instrument => LayoutKind::Instrument,
            Self::Swiss => LayoutKind::Swiss,
            Self::Monolith => LayoutKind::Monolith,
            Self::Terminal => LayoutKind::Terminal,
            Self::Hud => LayoutKind::Hud,
            Self::Bento | Self::QuotraPro => LayoutKind::Bento,
            Self::Signal => LayoutKind::Signal,
            Self::Modular => LayoutKind::Modular,
            Self::Dot => LayoutKind::Dot,
            Self::Horizon => LayoutKind::Horizon,
            Self::Fluent
            | Self::Liquid
            | Self::Graphite
            | Self::Island
            | Self::Paper
            | Self::Capsule
            | Self::Ambient => LayoutKind::Fluent,
        }
    }

    pub fn bar_kind(&self) -> BarKind {
        match self {
            Self::Pure => BarKind::Hairline,
            Self::Dot => BarKind::DotMatrix,
            Self::Terminal | Self::Hud | Self::Instrument => BarKind::Segmented,
            Self::Swiss | Self::Monolith => BarKind::SharpBlock,
            Self::Signature | Self::QuotraOne | Self::QuotraPro => BarKind::DualTrack,
            _ => BarKind::Standard,
        }
    }

    pub fn next(&self) -> Self {
        let idx = Self::ALL.iter().position(|x| x == self).unwrap_or(1);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuotaLevel {
    Normal,   // 26..=100%
    Warning,  // 11..=25%
    Critical, // 0..=10%
    Unknown,  // None
}

impl QuotaLevel {
    pub fn from_remaining(pct: Option<f32>) -> Self {
        match pct {
            None => Self::Unknown,
            Some(v) if v <= 10.0 => Self::Critical,
            Some(v) if v <= 25.0 => Self::Warning,
            Some(_) => Self::Normal,
        }
    }

    pub fn label_uk(&self) -> &'static str {
        match self {
            Self::Normal => "Норма",
            Self::Warning => "Низький",
            Self::Critical => "Критично",
            Self::Unknown => "Невідомо",
        }
    }
}

/// Centralized spacing tokens (logical px)
#[allow(dead_code)]
pub mod space {
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 16.0;
    pub const XL: f32 = 20.0;
    pub const XXL: f32 = 24.0;
}

/// Centralized corner radius tokens (logical px)
#[allow(dead_code)]
pub mod radius {
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 6.0;
    pub const MD: f32 = 8.0;
    pub const LG: f32 = 12.0;
    pub const XL: f32 = 16.0;
}

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub is_dark: bool,
    pub bg: Color,
    pub surface: Color,
    pub hover: Color,
    pub pressed: Color,
    pub border: Color,
    pub border_subtle: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub success: Color,
    pub warning: Color,
    pub critical: Color,
    pub critical_bg: Color,
    pub critical_border: Color,
    pub track_bg: Color,
    pub badge_bg: Color,
    pub accent_bg: Color,
}

impl ThemePalette {
    pub fn dark() -> Self {
        Self {
            is_dark: true,
            bg: Color::from_rgba8(0x18, 0x1A, 0x1D, 250),
            surface: Color::from_rgba8(0x22, 0x25, 0x29, 255),
            hover: Color::from_rgba8(0x2B, 0x2E, 0x33, 255),
            pressed: Color::from_rgba8(0x32, 0x36, 0x3C, 255),
            border: Color::from_rgba8(0x36, 0x3A, 0x40, 255),
            border_subtle: Color::from_rgba8(0x2C, 0x30, 0x36, 255),
            text_primary: Color::from_rgba8(0xF4, 0xF3, 0xF0, 255),
            text_secondary: Color::from_rgba8(0xB6, 0xBA, 0xC2, 255),
            text_muted: Color::from_rgba8(0x96, 0x9C, 0xA6, 255),
            success: Color::from_rgba8(0x7D, 0xC8, 0xA0, 255),
            warning: Color::from_rgba8(0xE5, 0xB3, 0x6E, 255),
            critical: Color::from_rgba8(0xFF, 0x83, 0x7E, 255),
            critical_bg: Color::from_rgba8(0x38, 0x22, 0x24, 255),
            critical_border: Color::from_rgba8(0x6E, 0x38, 0x3A, 255),
            track_bg: Color::from_rgba8(0x30, 0x34, 0x3B, 255),
            badge_bg: Color::from_rgba8(0x2E, 0x32, 0x38, 255),
            accent_bg: Color::from_rgba8(0x2A, 0x4A, 0x3C, 255),
        }
    }

    pub fn light() -> Self {
        Self {
            is_dark: false,
            bg: Color::from_rgba8(0xF4, 0xF4, 0xF2, 252),
            surface: Color::from_rgba8(0xFF, 0xFF, 0xFF, 255),
            hover: Color::from_rgba8(0xE8, 0xE9, 0xE7, 255),
            pressed: Color::from_rgba8(0xDC, 0xDE, 0xE0, 255),
            border: Color::from_rgba8(0xD8, 0xDA, 0xDD, 255),
            border_subtle: Color::from_rgba8(0xE5, 0xE7, 0xEA, 255),
            text_primary: Color::from_rgba8(0x25, 0x28, 0x2C, 255),
            text_secondary: Color::from_rgba8(0x55, 0x5C, 0x65, 255),
            text_muted: Color::from_rgba8(0x6B, 0x72, 0x80, 255),
            success: Color::from_rgba8(0x28, 0x7A, 0x51, 255),
            warning: Color::from_rgba8(0x9A, 0x61, 0x0C, 255),
            critical: Color::from_rgba8(0xB9, 0x38, 0x38, 255),
            critical_bg: Color::from_rgba8(0xFD, 0xED, 0xED, 255),
            critical_border: Color::from_rgba8(0xEB, 0xB8, 0xB8, 255),
            track_bg: Color::from_rgba8(0xE6, 0xE8, 0xEB, 255),
            badge_bg: Color::from_rgba8(0xEE, 0xF0, 0xF2, 255),
            accent_bg: Color::from_rgba8(0xDC, 0xF0, 0xE4, 255),
        }
    }

    pub fn resolve(mode: ThemeMode) -> Self {
        Self::resolve_preset(mode, StylePreset::Fluent)
    }

    pub fn resolve_preset(mode: ThemeMode, preset: StylePreset) -> Self {
        let is_light = match mode {
            ThemeMode::Dark => false,
            ThemeMode::Light => true,
            ThemeMode::System => system_apps_use_light_theme(),
        };
        let mut p = if is_light {
            Self::light()
        } else {
            Self::dark()
        };
        match preset {
            StylePreset::Fluent | StylePreset::QuotraOne => {
                if !is_light {
                    p.bg = Color::from_rgba8(0x20, 0x20, 0x22, 246);
                    p.surface = Color::from_rgba8(0x2B, 0x2B, 0x2E, 255);
                    p.hover = Color::from_rgba8(0x34, 0x34, 0x38, 255);
                    p.border = Color::from_rgba8(0x42, 0x42, 0x47, 230);
                    p.border_subtle = Color::from_rgba8(0x36, 0x36, 0x3B, 220);
                    p.success = Color::from_rgba8(0x6C, 0xCB, 0x5F, 255);
                    p.warning = Color::from_rgba8(0xFC, 0xE1, 0x00, 255);
                    p.critical = Color::from_rgba8(0xFF, 0x99, 0xA4, 255);
                    p.accent_bg = Color::from_rgba8(0x24, 0x3D, 0x4D, 255);
                } else {
                    p.bg = Color::from_rgba8(0xF3, 0xF3, 0xF3, 250);
                    p.surface = Color::from_rgba8(0xFF, 0xFF, 0xFF, 255);
                    p.border = Color::from_rgba8(0xD6, 0xD6, 0xD6, 255);
                    p.success = Color::from_rgba8(0x0F, 0x7B, 0x0F, 255);
                    p.warning = Color::from_rgba8(0x9D, 0x5D, 0x00, 255);
                    p.critical = Color::from_rgba8(0xC4, 0x2B, 0x1C, 255);
                }
            }
            StylePreset::Liquid | StylePreset::QuotraX => {
                if !is_light {
                    p.bg = Color::from_rgba8(0x14, 0x18, 0x1F, 228);
                    p.surface = Color::from_rgba8(0x22, 0x29, 0x35, 240);
                    p.border = Color::from_rgba8(0x52, 0x62, 0x7A, 220);
                    p.success = Color::from_rgba8(0x5E, 0xEA, 0xD4, 255);
                    p.warning = Color::from_rgba8(0xFC, 0xD3, 0x4D, 255);
                    p.critical = Color::from_rgba8(0xFD, 0xA4, 0xAF, 255);
                } else {
                    p.bg = Color::from_rgba8(0xF6, 0xFA, 0xFF, 240);
                    p.success = Color::from_rgba8(0x0D, 0x94, 0x88, 255);
                }
            }
            StylePreset::Graphite | StylePreset::Bento | StylePreset::Modular => {
                if !is_light {
                    p.bg = Color::from_rgba8(0x15, 0x16, 0x19, 252);
                    p.surface = Color::from_rgba8(0x1C, 0x1E, 0x22, 255);
                    p.border = Color::from_rgba8(0x2A, 0x2D, 0x34, 255);
                    p.border_subtle = Color::from_rgba8(0x24, 0x27, 0x2D, 255);
                }
            }
            StylePreset::Island => {
                if !is_light {
                    p.bg = Color::from_rgba8(0x0B, 0x0C, 0x0E, 254);
                    p.surface = Color::from_rgba8(0x17, 0x19, 0x1D, 255);
                    p.border = Color::from_rgba8(0x2E, 0x32, 0x3A, 255);
                    p.success = Color::from_rgba8(0x4A, 0xDE, 0x80, 255);
                } else {
                    p.bg = Color::from_rgba8(0xEE, 0xF0, 0xF4, 254);
                    p.surface = Color::from_rgba8(0xFF, 0xFF, 0xFF, 255);
                    p.border = Color::from_rgba8(0xCF, 0xD5, 0xE0, 255);
                    p.success = Color::from_rgba8(0x16, 0x80, 0x43, 255);
                }
            }
            StylePreset::Dot => {
                if !is_light {
                    p.bg = Color::from_rgba8(0x0E, 0x0E, 0x10, 254);
                    p.surface = Color::from_rgba8(0x17, 0x17, 0x1A, 255);
                    p.border = Color::from_rgba8(0x2A, 0x2A, 0x2F, 255);
                    p.success = Color::from_rgba8(0xF4, 0xF4, 0xF5, 255);
                    p.critical = Color::from_rgba8(0xFF, 0x3B, 0x30, 255);
                } else {
                    p.success = Color::from_rgba8(0x11, 0x11, 0x13, 255);
                    p.critical = Color::from_rgba8(0xD7, 0x19, 0x21, 255);
                }
            }
            StylePreset::Instrument => {
                if !is_light {
                    p.bg = Color::from_rgba8(0x1D, 0x1E, 0x20, 254);
                    p.surface = Color::from_rgba8(0x26, 0x28, 0x2B, 255);
                    p.border = Color::from_rgba8(0x3A, 0x3D, 0x42, 255);
                    p.success = Color::from_rgba8(0xFF, 0x6B, 0x2B, 255);
                    p.warning = Color::from_rgba8(0xF2, 0xB8, 0x4B, 255);
                } else {
                    p.bg = Color::from_rgba8(0xE8, 0xE6, 0xE1, 254);
                    p.surface = Color::from_rgba8(0xF4, 0xF2, 0xED, 255);
                    p.success = Color::from_rgba8(0xE8, 0x53, 0x14, 255);
                }
            }
            StylePreset::Orbit | StylePreset::Horizon => {
                if !is_light {
                    p.bg = Color::from_rgba8(0x12, 0x15, 0x1C, 252);
                    p.surface = Color::from_rgba8(0x1B, 0x1F, 0x29, 255);
                    p.border = Color::from_rgba8(0x2B, 0x31, 0x42, 255);
                    p.success = Color::from_rgba8(0x7C, 0xA7, 0xFF, 255);
                } else {
                    p.bg = Color::from_rgba8(0xF3, 0xF5, 0xFA, 252);
                    p.border = Color::from_rgba8(0xD0, 0xD7, 0xE8, 255);
                    p.success = Color::from_rgba8(0x3B, 0x5B, 0xDB, 255);
                }
            }
            StylePreset::Swiss | StylePreset::Monolith => {
                if !is_light {
                    p.bg = Color::from_rgba8(0x0B, 0x0B, 0x0B, 255);
                    p.surface = Color::from_rgba8(0x14, 0x14, 0x14, 255);
                    p.border = Color::from_rgba8(0x33, 0x33, 0x33, 255);
                    p.success = Color::from_rgba8(0xFA, 0xFA, 0xFA, 255);
                    p.critical = Color::from_rgba8(0xE5, 0x39, 0x35, 255);
                } else {
                    p.bg = Color::from_rgba8(0xF7, 0xF7, 0xF5, 255);
                    p.border = Color::from_rgba8(0x1A, 0x1A, 0x1A, 255);
                    p.success = Color::from_rgba8(0x11, 0x11, 0x11, 255);
                    p.critical = Color::from_rgba8(0xD3, 0x2F, 0x2F, 255);
                }
            }
            StylePreset::Terminal => {
                if !is_light {
                    p.bg = Color::from_rgba8(0x0C, 0x0F, 0x12, 254);
                    p.surface = Color::from_rgba8(0x12, 0x16, 0x1B, 255);
                    p.border = Color::from_rgba8(0x26, 0x30, 0x3A, 255);
                    p.success = Color::from_rgba8(0x3F, 0xB9, 0x50, 255);
                    p.warning = Color::from_rgba8(0xD2, 0x99, 0x22, 255);
                    p.critical = Color::from_rgba8(0xF8, 0x51, 0x49, 255);
                } else {
                    p.bg = Color::from_rgba8(0xF6, 0xF8, 0xFA, 254);
                    p.surface = Color::from_rgba8(0xFF, 0xFF, 0xFF, 255);
                    p.border = Color::from_rgba8(0xD0, 0xD7, 0xDE, 255);
                    p.success = Color::from_rgba8(0x1A, 0x7F, 0x37, 255);
                    p.warning = Color::from_rgba8(0x9A, 0x67, 0x00, 255);
                    p.critical = Color::from_rgba8(0xCF, 0x22, 0x2E, 255);
                }
            }
            StylePreset::Hud => {
                if !is_light {
                    p.bg = Color::from_rgba8(0x0D, 0x12, 0x17, 252);
                    p.surface = Color::from_rgba8(0x13, 0x1B, 0x23, 255);
                    p.border = Color::from_rgba8(0x22, 0x36, 0x45, 255);
                    p.success = Color::from_rgba8(0x29, 0xD3, 0xE6, 255);
                    p.warning = Color::from_rgba8(0xF2, 0xB8, 0x4B, 255);
                    p.critical = Color::from_rgba8(0xFF, 0x5E, 0x6C, 255);
                } else {
                    p.bg = Color::from_rgba8(0xF1, 0xF6, 0xF9, 252);
                    p.border = Color::from_rgba8(0xC2, 0xD6, 0xE2, 255);
                    p.success = Color::from_rgba8(0x0B, 0x72, 0x85, 255);
                }
            }
            StylePreset::Paper => {
                if !is_light {
                    p.bg = Color::from_rgba8(0x1D, 0x1B, 0x18, 254);
                    p.surface = Color::from_rgba8(0x26, 0x23, 0x1F, 255);
                    p.hover = Color::from_rgba8(0x31, 0x2D, 0x28, 255);
                    p.border = Color::from_rgba8(0x3F, 0x3A, 0x33, 255);
                    p.border_subtle = Color::from_rgba8(0x34, 0x30, 0x2A, 255);
                    p.text_primary = Color::from_rgba8(0xF4, 0xEF, 0xE6, 255);
                    p.text_secondary = Color::from_rgba8(0xBF, 0xB6, 0xA8, 255);
                    p.text_muted = Color::from_rgba8(0x96, 0x8D, 0x80, 255);
                    p.success = Color::from_rgba8(0x7F, 0xB3, 0x88, 255);
                    p.warning = Color::from_rgba8(0xDB, 0xA8, 0x58, 255);
                    p.critical = Color::from_rgba8(0xD9, 0x6B, 0x62, 255);
                } else {
                    p.bg = Color::from_rgba8(0xF6, 0xF2, 0xEA, 254);
                    p.surface = Color::from_rgba8(0xFF, 0xFD, 0xF9, 255);
                    p.hover = Color::from_rgba8(0xEC, 0xE5, 0xD8, 255);
                    p.border = Color::from_rgba8(0xDF, 0xD7, 0xC8, 255);
                    p.border_subtle = Color::from_rgba8(0xE8, 0xE0, 0xD2, 255);
                    p.text_primary = Color::from_rgba8(0x23, 0x1F, 0x1B, 255);
                    p.text_secondary = Color::from_rgba8(0x5E, 0x56, 0x4C, 255);
                    p.text_muted = Color::from_rgba8(0x78, 0x70, 0x64, 255);
                    p.success = Color::from_rgba8(0x2F, 0x6F, 0x4E, 255);
                    p.warning = Color::from_rgba8(0xB8, 0x56, 0x2C, 255);
                    p.critical = Color::from_rgba8(0xB3, 0x3A, 0x32, 255);
                    p.track_bg = Color::from_rgba8(0xE6, 0xDF, 0xD2, 255);
                    p.badge_bg = Color::from_rgba8(0xEE, 0xE8, 0xDC, 255);
                }
            }
            StylePreset::Signal | StylePreset::QuotraPro => {
                if !is_light {
                    p.bg = Color::from_rgba8(0x10, 0x14, 0x18, 252);
                    p.surface = Color::from_rgba8(0x16, 0x1C, 0x22, 255);
                    p.border = Color::from_rgba8(0x24, 0x2F, 0x3A, 255);
                    p.success = Color::from_rgba8(0x4C, 0xD4, 0xB0, 255);
                } else {
                    p.bg = Color::from_rgba8(0xF2, 0xF7, 0xF6, 252);
                    p.border = Color::from_rgba8(0xCB, 0xDC, 0xD9, 255);
                    p.success = Color::from_rgba8(0x0F, 0x76, 0x6E, 255);
                }
            }
            StylePreset::Pure => {
                if !is_light {
                    p.bg = Color::from_rgba8(0x11, 0x12, 0x14, 252);
                    p.surface = Color::from_rgba8(0x11, 0x12, 0x14, 252);
                    p.border = Color::from_rgba8(0x2A, 0x2D, 0x32, 255);
                    p.border_subtle = Color::from_rgba8(0x22, 0x24, 0x29, 255);
                } else {
                    p.bg = Color::from_rgba8(0xFA, 0xFA, 0xF9, 254);
                    p.surface = Color::from_rgba8(0xFA, 0xFA, 0xF9, 254);
                }
            }
            StylePreset::Signature | StylePreset::Capsule | StylePreset::Ambient => {}
        }
        p
    }

    pub fn with_accent(mut self, accent: crate::config::AccentOverride) -> Self {
        use crate::config::AccentOverride;
        match accent {
            AccentOverride::Auto => {}
            AccentOverride::Emerald => {
                self.success = if self.is_dark {
                    Color::from_rgba8(0x4A, 0xDE, 0x80, 255)
                } else {
                    Color::from_rgba8(0x16, 0x80, 0x43, 255)
                };
            }
            AccentOverride::Cyan => {
                self.success = if self.is_dark {
                    Color::from_rgba8(0x29, 0xD3, 0xE6, 255)
                } else {
                    Color::from_rgba8(0x0B, 0x72, 0x85, 255)
                };
            }
            AccentOverride::Indigo => {
                self.success = if self.is_dark {
                    Color::from_rgba8(0x7C, 0xA7, 0xFF, 255)
                } else {
                    Color::from_rgba8(0x3B, 0x5B, 0xDB, 255)
                };
            }
            AccentOverride::Amber => {
                self.success = if self.is_dark {
                    Color::from_rgba8(0xFF, 0x8C, 0x3A, 255)
                } else {
                    Color::from_rgba8(0xC8, 0x56, 0x0A, 255)
                };
            }
            AccentOverride::Mono => {
                self.success = if self.is_dark {
                    Color::from_rgba8(0xF4, 0xF4, 0xF5, 255)
                } else {
                    Color::from_rgba8(0x18, 0x18, 0x1B, 255)
                };
            }
        }
        self
    }

    pub fn effective_panel_radius(preset: StylePreset, r_ov: crate::config::RadiusOverride) -> f32 {
        use crate::config::RadiusOverride;
        match r_ov {
            RadiusOverride::Auto => preset.panel_radius(),
            RadiusOverride::Sharp => 2.0,
            RadiusOverride::Medium => 10.0,
            RadiusOverride::Round => 18.0,
        }
    }

    pub fn level_color(&self, level: QuotaLevel) -> Color {
        match level {
            QuotaLevel::Normal => self.success,
            QuotaLevel::Warning => self.warning,
            QuotaLevel::Critical => self.critical,
            QuotaLevel::Unknown => self.text_muted,
        }
    }
}

#[cfg(windows)]
fn read_personalize_dword(value_name: &str) -> Option<u32> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE,
    };

    let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
        .encode_utf16()
        .collect();
    let val: Vec<u16> = format!("{}\0", value_name).encode_utf16().collect();

    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            0,
            KEY_QUERY_VALUE,
            &mut hkey,
        )
        .is_err()
        {
            return None;
        }
        let mut data: u32 = 0;
        let mut len: u32 = std::mem::size_of::<u32>() as u32;
        let res = RegQueryValueExW(
            hkey,
            PCWSTR(val.as_ptr()),
            None,
            None,
            Some(&mut data as *mut u32 as *mut u8),
            Some(&mut len),
        );
        let _ = RegCloseKey(hkey);
        if res.is_ok() {
            Some(data)
        } else {
            None
        }
    }
}

#[cfg(windows)]
pub fn system_apps_use_light_theme() -> bool {
    read_personalize_dword("AppsUseLightTheme").unwrap_or(0) != 0
}

#[cfg(windows)]
pub fn system_taskbar_uses_light_theme() -> bool {
    read_personalize_dword("SystemUsesLightTheme").unwrap_or(0) != 0
}

#[cfg(not(windows))]
pub fn system_apps_use_light_theme() -> bool {
    false
}

#[cfg(not(windows))]
pub fn system_taskbar_uses_light_theme() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quota_level_thresholds() {
        assert_eq!(QuotaLevel::from_remaining(None), QuotaLevel::Unknown);
        assert_eq!(QuotaLevel::from_remaining(Some(0.0)), QuotaLevel::Critical);
        assert_eq!(QuotaLevel::from_remaining(Some(10.0)), QuotaLevel::Critical);
        assert_eq!(QuotaLevel::from_remaining(Some(10.5)), QuotaLevel::Warning);
        assert_eq!(QuotaLevel::from_remaining(Some(25.0)), QuotaLevel::Warning);
        assert_eq!(QuotaLevel::from_remaining(Some(26.0)), QuotaLevel::Normal);
        assert_eq!(QuotaLevel::from_remaining(Some(100.0)), QuotaLevel::Normal);
    }
}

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
        match mode {
            ThemeMode::Dark => Self::dark(),
            ThemeMode::Light => Self::light(),
            ThemeMode::System => {
                if system_apps_use_light_theme() {
                    Self::light()
                } else {
                    Self::dark()
                }
            }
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

    let subkey: Vec<u16> =
        "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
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

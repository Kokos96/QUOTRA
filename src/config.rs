use crate::i18n::Lang;
use crate::providers::QuotaInfo;
use crate::ui::theme::{StylePreset, ThemeMode};
use directories::BaseDirs;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DisplayMode {
    Minimal,
    #[default]
    Compact,
    #[serde(alias = "Multi")]
    Detailed,
}

impl DisplayMode {
    pub fn label_uk(&self) -> &'static str {
        match self {
            Self::Minimal => "Мінімальний",
            Self::Compact => "Компактний",
            Self::Detailed => "Детальний",
        }
    }

    pub fn next(&self) -> Self {
        match self {
            Self::Minimal => Self::Compact,
            Self::Compact => Self::Detailed,
            Self::Detailed => Self::Minimal,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AccentOverride {
    #[default]
    Auto,
    Emerald,
    Cyan,
    Indigo,
    Amber,
    Mono,
}

impl AccentOverride {
    pub fn label_uk(&self) -> &'static str {
        match self {
            Self::Auto => "За стилем",
            Self::Emerald => "Смарагд",
            Self::Cyan => "Ціан",
            Self::Indigo => "Індиго",
            Self::Amber => "Бурштин",
            Self::Mono => "Монохром",
        }
    }

    pub fn next(&self) -> Self {
        match self {
            Self::Auto => Self::Emerald,
            Self::Emerald => Self::Cyan,
            Self::Cyan => Self::Indigo,
            Self::Indigo => Self::Amber,
            Self::Amber => Self::Mono,
            Self::Mono => Self::Auto,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RadiusOverride {
    #[default]
    Auto,
    Sharp,
    Medium,
    Round,
}

impl RadiusOverride {
    pub fn label_uk(&self) -> &'static str {
        match self {
            Self::Auto => "За стилем",
            Self::Sharp => "Гострі",
            Self::Medium => "Середні",
            Self::Round => "Округлі",
        }
    }

    pub fn next(&self) -> Self {
        match self {
            Self::Auto => Self::Sharp,
            Self::Sharp => Self::Medium,
            Self::Medium => Self::Round,
            Self::Round => Self::Auto,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub display_mode: DisplayMode,
    #[serde(default)]
    pub theme_mode: ThemeMode,
    #[serde(default)]
    pub style_preset: StylePreset,
    #[serde(default)]
    pub accent_override: AccentOverride,
    #[serde(default)]
    pub radius_override: RadiusOverride,
    #[serde(default)]
    pub language: Lang,
    #[serde(default = "default_true")]
    pub notifications_enabled: bool,
    #[serde(default)]
    pub quiet_mode: bool,
    #[serde(default = "default_true")]
    pub quickview_enabled: bool,
    #[serde(default = "default_opacity")]
    pub panel_opacity: u8,
    #[serde(default = "default_true")]
    pub bold_numbers: bool,
    #[serde(default)]
    pub onboarding_done: bool,
    #[serde(default = "default_true")]
    pub hotkey_enabled: bool,
    #[serde(default = "default_true")]
    pub show_codex: bool,
    #[serde(default = "default_true")]
    pub show_antigravity: bool,
    #[serde(default)]
    pub swap_providers: bool,
    #[serde(default = "default_refresh_secs")]
    pub refresh_interval_secs: u64,
    #[serde(default)]
    pub x_offset: i32,
    #[serde(default)]
    pub autostart: bool,
    #[serde(default = "default_true")]
    pub history_enabled: bool,
    #[serde(default)]
    pub pinned: bool,
}

fn default_refresh_secs() -> u64 {
    180
}

fn default_true() -> bool {
    true
}

fn default_opacity() -> u8 {
    100
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            display_mode: DisplayMode::Detailed,
            theme_mode: ThemeMode::System,
            style_preset: StylePreset::Fluent,
            accent_override: AccentOverride::Auto,
            radius_override: RadiusOverride::Auto,
            language: Lang::Uk,
            notifications_enabled: true,
            quiet_mode: false,
            quickview_enabled: true,
            panel_opacity: 100,
            bold_numbers: true,
            onboarding_done: false,
            hotkey_enabled: true,
            show_codex: true,
            show_antigravity: true,
            swap_providers: false,
            refresh_interval_secs: default_refresh_secs(),
            x_offset: 0,
            autostart: false,
            history_enabled: true,
            pinned: false,
        }
    }
}

impl AppConfig {
    pub fn is_portable() -> bool {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(parent) = exe.parent() {
                return parent.join("quotra.portable").exists();
            }
        }
        false
    }

    pub fn data_dir() -> Option<PathBuf> {
        // Portable mode: if `quotra.portable` exists next to quotra.exe, store config/cache/history locally!
        if let Ok(exe) = std::env::current_exe() {
            if let Some(parent) = exe.parent() {
                if parent.join("quotra.portable").exists() {
                    let pdir = parent.join("quotra_data");
                    let _ = std::fs::create_dir_all(&pdir);
                    return Some(pdir);
                }
            }
        }
        let base = BaseDirs::new()?;
        let dir = base.data_local_dir().join("QUOTRA");
        let _ = std::fs::create_dir_all(&dir);
        Some(dir)
    }

    pub fn export_backup(&self) -> Option<PathBuf> {
        let dir = directories::UserDirs::new()
            .and_then(|u| u.download_dir().map(|p| p.to_path_buf()))
            .or_else(Self::data_dir)?;
        let path = dir.join("quotra-config-backup.json");
        let json = serde_json::to_string_pretty(self).ok()?;
        crate::storage::replace_bytes(&path, json.as_bytes()).ok()?;
        Some(path)
    }

    pub fn filter_and_order_quotas(&self, raw: &[QuotaInfo]) -> Vec<QuotaInfo> {
        let mut out: Vec<QuotaInfo> = raw
            .iter()
            .filter(|q| match q.id.as_str() {
                "codex" => self.show_codex,
                "antigravity" => self.show_antigravity,
                _ => true,
            })
            .cloned()
            .collect();
        if self.swap_providers && out.len() >= 2 {
            out.reverse();
        }
        out
    }

    pub fn cycle_panel_opacity(&mut self) {
        self.panel_opacity = match self.panel_opacity {
            100 => 95,
            95 => 88,
            _ => 100,
        };
    }

    pub fn reset_to_defaults(&mut self) {
        let auto = self.autostart;
        *self = Self::default();
        self.autostart = auto;
        self.onboarding_done = true;
    }

    pub fn load() -> Self {
        let Some(dir) = Self::data_dir() else {
            return Self::default();
        };
        let path = dir.join("config.json");
        Self::load_from(&path, is_autostart_enabled())
    }

    // v1 is the unversioned 1.0.1 wire format. Keep aliases and absent-field
    // defaults in serde. Introduce a versioned reader here before adding v2.
    // Recovery and startup normalization never write back the loaded file.
    fn load_from(path: &std::path::Path, autostart: bool) -> Self {
        let existed = path.exists();
        let outcome = crate::storage::load_json_with_recovery::<AppConfig>(path);
        let mut cfg = outcome.value;
        if existed || outcome.status == crate::storage::LoadStatus::RecoveredFromBackup {
            // Existing users upgrading shouldn't be forced through first-run onboarding
            cfg.onboarding_done = true;
        }
        cfg.autostart = autostart;
        cfg
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let dir = Self::data_dir().ok_or_else(|| anyhow::anyhow!("Data directory unavailable"))?;
        crate::storage::atomic_write_json(&dir.join("config.json"), self, true)
    }

    pub fn load_cache() -> Vec<QuotaInfo> {
        let Some(dir) = Self::data_dir() else {
            return Vec::new();
        };
        let path = dir.join("cache.json");
        let mut cached = crate::storage::load_json_with_recovery::<Vec<QuotaInfo>>(&path).value;
        // Cached data loaded on startup must be marked Stale until freshly confirmed
        for q in &mut cached {
            q.windows
                .retain(|w| (0.0..=100.0).contains(&w.remaining_percent));
            if q.status.has_fresh_data() {
                q.status = crate::providers::AvailabilityStatus::Stale;
            }
        }
        cached
    }

    pub fn save_cache(quotas: &Vec<QuotaInfo>) -> anyhow::Result<()> {
        let dir = Self::data_dir().ok_or_else(|| anyhow::anyhow!("Data directory unavailable"))?;
        crate::storage::atomic_write_json(&dir.join("cache.json"), quotas, false)
    }

    pub fn cycle_refresh_interval(&mut self) {
        self.refresh_interval_secs = match self.refresh_interval_secs {
            60 => 180,
            180 => 300,
            300 => 600,
            _ => 60,
        };
    }

    pub fn cycle_display_mode(&mut self) {
        self.display_mode = self.display_mode.next();
    }

    pub fn cycle_theme_mode(&mut self) {
        self.theme_mode = match self.theme_mode {
            ThemeMode::System => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::System,
        };
    }
}

#[cfg(windows)]
pub fn set_autostart(enable: bool) -> bool {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
        KEY_SET_VALUE, REG_SZ,
    };

    let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Run\0"
        .encode_utf16()
        .collect();
    let value_name: Vec<u16> = "QUOTRA\0".encode_utf16().collect();

    // SAFETY: UTF-16 buffers outlive the calls. HKCU is borrowed, only
    // the successfully opened subkey is closed, once, after its last use.
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
        .is_err()
        {
            return false;
        }

        let ok = if enable {
            if let Ok(exe_path) = std::env::current_exe() {
                let cmd = format!("\"{}\"\0", exe_path.display());
                let wide: Vec<u16> = cmd.encode_utf16().collect();
                let bytes = std::slice::from_raw_parts(
                    wide.as_ptr() as *const u8,
                    wide.len() * std::mem::size_of::<u16>(),
                );
                RegSetValueExW(hkey, PCWSTR(value_name.as_ptr()), 0, REG_SZ, Some(bytes)).is_ok()
            } else {
                false
            }
        } else {
            RegDeleteValueW(hkey, PCWSTR(value_name.as_ptr())).is_ok()
        };

        let _ = RegCloseKey(hkey);
        ok
    }
}

#[cfg(windows)]
pub fn is_autostart_enabled() -> bool {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE,
    };

    let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Run\0"
        .encode_utf16()
        .collect();
    let value_name: Vec<u16> = "QUOTRA\0".encode_utf16().collect();

    // SAFETY: UTF-16 buffers outlive the calls. HKCU is borrowed, only
    // the successfully opened subkey is closed, once, after its last use.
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
            return false;
        }
        let exists =
            RegQueryValueExW(hkey, PCWSTR(value_name.as_ptr()), None, None, None, None).is_ok();
        let _ = RegCloseKey(hkey);
        exists
    }
}

#[cfg(not(windows))]
pub fn set_autostart(_enable: bool) -> bool {
    false
}

#[cfg(not(windows))]
pub fn is_autostart_enabled() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v101_recovery_and_reset_preserve_machine_preferences() {
        let dir = std::env::temp_dir().join(format!(
            "quotra-v101-{}-{}",
            std::process::id(),
            chrono::Utc::now().timestamp_micros()
        ));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("config.json");
        let fixture = r#"{"display_mode":"Detailed","style_preset":"Fluent","theme_mode":"Dark","panel_opacity":88,"history_enabled":false,"autostart":false,"x_offset":-8,"refresh_interval_secs":300,"unknown_future_flag":true}"#;
        std::fs::write(&path, fixture).unwrap();
        let loaded = AppConfig::load_from(&path, true);
        assert_eq!(loaded.display_mode, DisplayMode::Detailed);
        assert_eq!(loaded.theme_mode, ThemeMode::Dark);
        assert_eq!(loaded.panel_opacity, 88);
        assert!(!loaded.history_enabled);
        assert!(loaded.autostart && loaded.onboarding_done && loaded.hotkey_enabled);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), fixture);
        std::fs::rename(&path, dir.join("config.json.bak")).unwrap();
        let mut recovered = AppConfig::load_from(&path, true);
        assert_eq!(recovered.x_offset, -8);
        assert!(recovered.onboarding_done);
        assert!(!path.exists());
        recovered.reset_to_defaults();
        assert!(recovered.autostart && recovered.onboarding_done && recovered.history_enabled);
        assert_eq!(recovered.refresh_interval_secs, default_refresh_secs());
        assert_eq!(recovered.x_offset, 0);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn test_config_backward_compat_multi_alias() {
        let legacy_json = r#"{"display_mode":"Multi","refresh_interval_secs":300,"x_offset":-8,"autostart":true}"#;
        let cfg: AppConfig = serde_json::from_str(legacy_json).unwrap();
        assert_eq!(cfg.display_mode, DisplayMode::Detailed);
        assert_eq!(cfg.theme_mode, ThemeMode::System);
        assert_eq!(cfg.refresh_interval_secs, 300);
        assert_eq!(cfg.x_offset, -8);
        assert!(cfg.history_enabled);
    }
}

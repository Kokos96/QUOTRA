use crate::providers::QuotaInfo;
use directories::BaseDirs;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisplayMode {
    Compact,
    Multi,
}

impl Default for DisplayMode {
    fn default() -> Self {
        Self::Compact
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub display_mode: DisplayMode,
    #[serde(default = "default_refresh_secs")]
    pub refresh_interval_secs: u64,
    #[serde(default)]
    pub x_offset: i32,
    #[serde(default)]
    pub autostart: bool,
}

fn default_refresh_secs() -> u64 {
    180
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            display_mode: DisplayMode::Compact,
            refresh_interval_secs: default_refresh_secs(),
            x_offset: 0,
            autostart: false,
        }
    }
}

impl AppConfig {
    pub fn data_dir() -> Option<PathBuf> {
        let base = BaseDirs::new()?;
        let dir = base.data_local_dir().join("QUOTRA");
        let _ = std::fs::create_dir_all(&dir);
        Some(dir)
    }

    pub fn load() -> Self {
        let Some(dir) = Self::data_dir() else {
            return Self::default();
        };
        let path = dir.join("config.json");
        let mut cfg = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<AppConfig>(&s).ok())
            .unwrap_or_default();
        cfg.autostart = is_autostart_enabled();
        cfg
    }

    pub fn save(&self) {
        if let Some(dir) = Self::data_dir() {
            let path = dir.join("config.json");
            if let Ok(json) = serde_json::to_string_pretty(self) {
                let _ = std::fs::write(path, json);
            }
        }
    }

    pub fn load_cache() -> Vec<QuotaInfo> {
        let Some(dir) = Self::data_dir() else {
            return Vec::new();
        };
        let path = dir.join("cache.json");
        std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<Vec<QuotaInfo>>(&s).ok())
            .unwrap_or_default()
    }

    pub fn save_cache(quotas: &[QuotaInfo]) {
        if let Some(dir) = Self::data_dir() {
            let path = dir.join("cache.json");
            if let Ok(json) = serde_json::to_string(quotas) {
                let _ = std::fs::write(path, json);
            }
        }
    }

    pub fn cycle_refresh_interval(&mut self) {
        self.refresh_interval_secs = match self.refresh_interval_secs {
            60 => 180,
            180 => 300,
            300 => 600,
            _ => 60,
        };
    }

    pub fn toggle_display_mode(&mut self) {
        self.display_mode = match self.display_mode {
            DisplayMode::Compact => DisplayMode::Multi,
            DisplayMode::Multi => DisplayMode::Compact,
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
                RegSetValueExW(
                    hkey,
                    PCWSTR(value_name.as_ptr()),
                    0,
                    REG_SZ,
                    Some(bytes),
                )
                .is_ok()
            } else {
                false
            }
        } else {
            let _ = RegDeleteValueW(hkey, PCWSTR(value_name.as_ptr()));
            true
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
        let exists = RegQueryValueExW(
            hkey,
            PCWSTR(value_name.as_ptr()),
            None,
            None,
            None,
            None,
        )
        .is_ok();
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

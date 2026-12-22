use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Lang {
    #[default]
    Uk,
    En,
}

impl Lang {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Uk => "Українська",
            Self::En => "English",
        }
    }

    pub fn next(&self) -> Self {
        match self {
            Self::Uk => Self::En,
            Self::En => Self::Uk,
        }
    }
}

pub struct Strings {
    pub active: &'static str,
    pub updating: &'static str,
    pub attention: &'static str,
    pub settings: &'static str,
    pub style_gallery: &'static str,
    pub providers_sec: &'static str,
    pub autostart: &'static str,
    pub style_row: &'static str,
    pub theme_row: &'static str,
    pub accent_row: &'static str,
    pub radius_row: &'static str,
    pub taskbar_mode: &'static str,
    pub offset_row: &'static str,
    pub refresh_interval: &'static str,
    pub history_collect: &'static str,
    pub backup_btn: &'static str,
    pub quit_btn: &'static str,
    pub loading_quotas: &'static str,
    pub quick_view: &'static str,
    pub eta_not_enough: &'static str,
    pub theme_system: &'static str,
    pub theme_dark: &'static str,
    pub theme_light: &'static str,
}

pub fn tr(lang: Lang) -> Strings {
    match lang {
        Lang::Uk => Strings {
            active: "Активно",
            updating: "Оновлення",
            attention: "Увага",
            settings: "Налаштування",
            style_gallery: "Галерея стилів (23)",
            providers_sec: "ПРОВАЙДЕРИ",
            autostart: "Автозапуск з Windows",
            style_row: "Стиль інтерфейсу (23)",
            theme_row: "Тема оформлення",
            accent_row: "Акцент",
            radius_row: "Кути",
            taskbar_mode: "Режим у таскбарі",
            offset_row: "Зміщення в панелі",
            refresh_interval: "Інтервал оновлення",
            history_collect: "Історія квот",
            backup_btn: "Бекап",
            quit_btn: "Вийти",
            loading_quotas: "Завантаження даних про квоти...",
            quick_view: "Швидкий огляд",
            eta_not_enough: "Недостатньо даних для прогнозу",
            theme_system: "Системна",
            theme_dark: "Темна",
            theme_light: "Світла",
        },
        Lang::En => Strings {
            active: "Active",
            updating: "Updating",
            attention: "Warning",
            settings: "Settings",
            style_gallery: "Style Gallery (23)",
            providers_sec: "PROVIDERS",
            autostart: "Start with Windows",
            style_row: "Interface Style (23)",
            theme_row: "Theme Mode",
            accent_row: "Accent",
            radius_row: "Corners",
            taskbar_mode: "Taskbar Mode",
            offset_row: "Taskbar Offset",
            refresh_interval: "Refresh Interval",
            history_collect: "Usage History",
            backup_btn: "Backup",
            quit_btn: "Quit",
            loading_quotas: "Loading quota data...",
            quick_view: "Quick View",
            eta_not_enough: "Not enough samples for forecast",
            theme_system: "System",
            theme_dark: "Dark",
            theme_light: "Light",
        },
    }
}

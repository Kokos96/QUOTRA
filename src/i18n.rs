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
    pub general: &'static str,
    pub appearance: &'static str,
    pub providers_sec: &'static str,
    pub data_sec: &'static str,
    pub autostart: &'static str,
    pub language: &'static str,
    pub notifications: &'static str,
    pub hotkey: &'static str,
    pub style_row: &'static str,
    pub theme_row: &'static str,
    pub accent_row: &'static str,
    pub radius_row: &'static str,
    pub taskbar_mode: &'static str,
    pub offset_row: &'static str,
    pub swap_order: &'static str,
    pub refresh_interval: &'static str,
    pub history_collect: &'static str,
    pub clear_btn: &'static str,
    pub check_updates: &'static str,
    pub backup_btn: &'static str,
    pub quit_btn: &'static str,
    pub updated_at: &'static str,
    pub auto_min: &'static str,
    pub loading_quotas: &'static str,
    pub quick_view: &'static str,
    pub reset_prefix: &'static str,
    pub eta_prefix: &'static str,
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
            general: "ЗАГАЛЬНІ",
            appearance: "ВИГЛЯД ТА КАСТОМІЗАЦІЯ",
            providers_sec: "ПРОВАЙДЕРИ",
            data_sec: "ДАНІ ТА ОНОВЛЕННЯ",
            autostart: "Автозапуск з Windows",
            language: "Мова інтерфейсу",
            notifications: "Сповіщення (20/10/5%)",
            hotkey: "Клавіша (Ctrl+Shift+Q)",
            style_row: "Стиль інтерфейсу (23)",
            theme_row: "Тема оформлення",
            accent_row: "Акцент",
            radius_row: "Кути",
            taskbar_mode: "Режим у таскбарі",
            offset_row: "Зміщення в панелі",
            swap_order: "Порядок провайдерів",
            refresh_interval: "Інтервал оновлення",
            history_collect: "Історія квот",
            clear_btn: "Очистити",
            check_updates: "Оновлення",
            backup_btn: "Бекап",
            quit_btn: "Вийти",
            updated_at: "Оновлено о",
            auto_min: "авто",
            loading_quotas: "Завантаження даних про квоти...",
            quick_view: "Швидкий огляд",
            reset_prefix: "Скидання",
            eta_prefix: "Прогноз вичерпання",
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
            general: "GENERAL",
            appearance: "APPEARANCE & CUSTOM",
            providers_sec: "PROVIDERS",
            data_sec: "DATA & UPDATES",
            autostart: "Start with Windows",
            language: "Language",
            notifications: "Toasts (20/10/5%)",
            hotkey: "Hotkey (Ctrl+Shift+Q)",
            style_row: "Interface Style (23)",
            theme_row: "Theme Mode",
            accent_row: "Accent",
            radius_row: "Corners",
            taskbar_mode: "Taskbar Mode",
            offset_row: "Taskbar Offset",
            swap_order: "Provider Order",
            refresh_interval: "Refresh Interval",
            history_collect: "Usage History",
            clear_btn: "Clear",
            check_updates: "Updates",
            backup_btn: "Backup",
            quit_btn: "Quit",
            updated_at: "Updated",
            auto_min: "auto",
            loading_quotas: "Loading quota data...",
            quick_view: "Quick View",
            reset_prefix: "Reset",
            eta_prefix: "Est. exhaustion",
            eta_not_enough: "Not enough samples for forecast",
            theme_system: "System",
            theme_dark: "Dark",
            theme_light: "Light",
        },
    }
}

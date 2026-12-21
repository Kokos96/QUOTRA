pub mod antigravity;
pub mod codex;

use crate::ui::theme::QuotaLevel;
use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::future::Future;
use std::pin::Pin;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AvailabilityStatus {
    Loading,
    Connected,
    Disconnected,
    AuthRequired,
    QuotaUnavailable,
    Stale,
    Offline,
    RateLimited,
    Error,
    Exhausted,
}

impl Default for AvailabilityStatus {
    fn default() -> Self {
        Self::Loading
    }
}

impl AvailabilityStatus {
    pub fn label_uk(&self) -> &'static str {
        match self {
            Self::Loading => "Оновлення",
            Self::Connected => "Підключено",
            Self::Disconnected => "Відключено",
            Self::AuthRequired => "Потрібен вхід",
            Self::QuotaUnavailable => "Квота недоступна",
            Self::Stale => "Застарілі дані",
            Self::Offline => "Офлайн",
            Self::RateLimited => "Ліміт запитів",
            Self::Error => "Помилка",
            Self::Exhausted => "Вичерпано",
        }
    }

    pub fn has_fresh_data(&self) -> bool {
        matches!(self, Self::Connected | Self::Exhausted)
    }

    pub fn is_problem(&self) -> bool {
        matches!(
            self,
            Self::AuthRequired | Self::Offline | Self::RateLimited | Self::Error | Self::Exhausted
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotaWindow {
    #[serde(default = "default_win_id")]
    pub id: String,
    pub label: String,
    pub remaining_percent: f32,
    #[serde(default)]
    pub used_percent: f32,
    pub reset_at: Option<DateTime<Utc>>,
}

fn default_win_id() -> String {
    "primary".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotaInfo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_scope: Option<String>,
    pub id: String,
    pub short_name: String,
    pub provider_name: String,
    pub plan: Option<String>,
    pub windows: Vec<QuotaWindow>,
    pub last_updated: DateTime<Utc>,
    #[serde(default)]
    pub data_source: String,
    #[serde(default)]
    pub status: AvailabilityStatus,
    pub status_note: Option<String>,
}

impl QuotaInfo {
    pub fn matches_scope(&self, scope: Option<&str>) -> bool {
        self.id != "codex" || (scope.is_some() && self.account_scope.as_deref() == scope)
    }

    pub fn primary_remaining(&self) -> Option<f32> {
        self.primary_5h_window().map(|w| w.remaining_percent)
    }

    /// Returns the 5-hour primary window only. Never silently substitutes a weekly window
    /// when the 5-hour window is missing.
    pub fn primary_5h_window(&self) -> Option<&QuotaWindow> {
        self.windows.iter().find(|w| {
            matches!(
                w.id.as_str(),
                "primary" | "5h" | "gemini_5h" | "third_party_5h"
            )
        })
    }

    /// Returns the weekly window only. Never silently substitutes a 5-hour window.
    pub fn weekly_window(&self) -> Option<&QuotaWindow> {
        self.windows.iter().find(|w| {
            matches!(
                w.id.as_str(),
                "secondary" | "wk" | "weekly" | "gemini_weekly" | "third_party_weekly"
            )
        })
    }

    /// Returns the window with the lowest remaining percentage for this provider.
    pub fn most_critical_window(&self) -> Option<&QuotaWindow> {
        self.windows.iter().min_by(|a, b| {
            a.remaining_percent
                .partial_cmp(&b.remaining_percent)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    }

    pub fn level(&self) -> QuotaLevel {
        if self.windows.is_empty() {
            return QuotaLevel::Unknown;
        }
        QuotaLevel::from_remaining(self.most_critical_window().map(|w| w.remaining_percent))
    }
}

pub trait QuotaProvider: Send + Sync {
    fn id(&self) -> &str;
    fn short_name(&self) -> &str;
    fn name(&self) -> &str;
    fn data_source(&self) -> &str;
    fn fetch_quota(&self) -> Pin<Box<dyn Future<Output = Result<QuotaInfo>> + Send + '_>>;
}

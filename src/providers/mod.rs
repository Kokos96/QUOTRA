pub mod antigravity;
pub mod codex;

use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::future::Future;
use std::pin::Pin;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AvailabilityStatus {
    #[default]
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
    pub fn fresh_primary(&self) -> Option<f32> {
        self.primary_remaining()
            .filter(|_| self.status.has_fresh_data())
    }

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
}

pub fn find_critical_alert(quotas: &[QuotaInfo]) -> Option<(&QuotaInfo, &QuotaWindow)> {
    quotas
        .iter()
        .filter_map(|q| {
            q.most_critical_window().and_then(|w| {
                if QuotaLevel::from_remaining(Some(w.remaining_percent)) == QuotaLevel::Critical {
                    Some((q, w))
                } else {
                    None
                }
            })
        })
        .min_by(|(_, a), (_, b)| {
            a.remaining_percent
                .partial_cmp(&b.remaining_percent)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
}

/// Taskbar uses five-hour windows exclusively. A stale tie still needs a marker.
pub fn lowest_primary(quotas: &[QuotaInfo]) -> Option<(f32, bool)> {
    let min = quotas
        .iter()
        .filter_map(QuotaInfo::primary_remaining)
        .reduce(f32::min)?;
    let stale = quotas
        .iter()
        .any(|q| !q.status.has_fresh_data() && q.primary_remaining() == Some(min));
    Some((min, stale))
}

#[cfg(test)]
mod presentation_tests {
    use super::*;

    #[test]
    fn weekly_alert_never_substitutes_for_taskbar_and_stale_ties_stay_visible() {
        let mut q = QuotaInfo {
            account_scope: None,
            id: "example".into(),
            short_name: String::new(),
            provider_name: String::new(),
            plan: None,
            last_updated: Utc::now(),
            data_source: String::new(),
            status: AvailabilityStatus::Connected,
            status_note: None,
            windows: vec![QuotaWindow {
                id: "weekly".into(),
                label: String::new(),
                remaining_percent: 0.0,
                used_percent: 100.0,
                reset_at: None,
            }],
        };
        assert_eq!(lowest_primary(std::slice::from_ref(&q)), None);
        assert!(find_critical_alert(std::slice::from_ref(&q)).is_some());
        q.windows.push(QuotaWindow {
            id: "primary".into(),
            label: String::new(),
            remaining_percent: 52.0,
            used_percent: 48.0,
            reset_at: None,
        });
        assert_eq!(q.fresh_primary(), Some(52.0));
        let mut stale = q.clone();
        stale.status = AvailabilityStatus::Stale;
        assert_eq!(stale.fresh_primary(), None);
        assert_eq!(lowest_primary(&[q, stale]), Some((52.0, true)));
    }
}

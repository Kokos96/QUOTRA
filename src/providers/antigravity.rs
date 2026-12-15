use super::{AvailabilityStatus, QuotaInfo, QuotaProvider};
use anyhow::Result;
use chrono::Utc;
use directories::BaseDirs;

pub struct AntigravityProvider;

impl AntigravityProvider {
    pub fn new() -> Self {
        Self
    }
}

impl QuotaProvider for AntigravityProvider {
    fn id(&self) -> &str {
        "antigravity"
    }

    fn short_name(&self) -> &str {
        "AGY"
    }

    fn name(&self) -> &str {
        "Antigravity"
    }

    fn data_source(&self) -> &str {
        "Локальна директорія ~/.gemini/antigravity"
    }

    fn fetch_quota(
        &self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<QuotaInfo>> + Send + '_>> {
        Box::pin(async move {
            let has_dir = BaseDirs::new()
                .map(|b| b.home_dir().join(".gemini").join("antigravity").exists())
                .unwrap_or(false);

            let (status, note) = if has_dir {
                (
                    AvailabilityStatus::QuotaUnavailable,
                    "Локальна сесія знайдена · публічний API квот відсутній",
                )
            } else {
                (
                    AvailabilityStatus::Disconnected,
                    "Antigravity не встановлено на цьому ПК",
                )
            };

            Ok(QuotaInfo {
                id: self.id().to_string(),
                short_name: self.short_name().to_string(),
                provider_name: self.name().to_string(),
                plan: None,
                windows: Vec::new(),
                last_updated: Utc::now(),
                data_source: self.data_source().to_string(),
                status,
                status_note: Some(note.to_string()),
            })
        })
    }
}

use super::{QuotaInfo, QuotaProvider};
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

    fn fetch_quota(
        &self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<QuotaInfo>> + Send + '_>> {
        Box::pin(async move {
            let has_dir = BaseDirs::new()
                .map(|b| b.home_dir().join(".gemini").join("antigravity").exists())
                .unwrap_or(false);

            let note = if has_dir {
                "Локальна сесія активна · публічний API квот очікується"
            } else {
                "Antigravity не знайдено на цьому ПК"
            };

            Ok(QuotaInfo {
                id: self.id().to_string(),
                short_name: self.short_name().to_string(),
                provider_name: self.name().to_string(),
                plan: None,
                windows: Vec::new(),
                last_updated: Utc::now(),
                status_note: Some(note.to_string()),
                is_error: false,
            })
        })
    }
}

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
                "Local session detected (API sync pending)"
            } else {
                "Antigravity config not found"
            };

            Ok(QuotaInfo {
                provider_name: self.name().to_string(),
                remaining_percent: 100.0,
                reset_at: None,
                last_updated: Utc::now(),
                status_note: Some(note.to_string()),
            })
        })
    }
}

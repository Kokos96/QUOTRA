use super::{QuotaInfo, QuotaProvider};
use anyhow::Result;
use chrono::Utc;

pub struct AntigravityProvider;

impl QuotaProvider for AntigravityProvider {
    fn name(&self) -> &str {
        "Antigravity"
    }

    fn fetch_quota(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<QuotaInfo>> + Send + '_>> {
        Box::pin(async move {
            // TODO: Read local Antigravity session/credentials and query quota
            Ok(QuotaInfo {
                provider_name: self.name().to_string(),
                remaining_percent: 100.0,
                reset_at: None,
                last_updated: Utc::now(),
                status_note: Some("Pending implementation".to_string()),
            })
        })
    }
}

use super::{QuotaInfo, QuotaProvider};
use anyhow::Result;
use chrono::Utc;

pub struct CodexProvider;

impl QuotaProvider for CodexProvider {
    fn name(&self) -> &str {
        "Codex"
    }

    fn fetch_quota(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<QuotaInfo>> + Send + '_>> {
        Box::pin(async move {
            // TODO: Read %USERPROFILE%\.codex\auth.json and query usage endpoint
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

pub mod antigravity;
pub mod codex;

use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotaInfo {
    pub provider_name: String,
    pub remaining_percent: f32,
    pub reset_at: Option<DateTime<Utc>>,
    pub last_updated: DateTime<Utc>,
    pub status_note: Option<String>,
}

pub trait QuotaProvider: Send + Sync {
    fn name(&self) -> &str;
    fn fetch_quota(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<QuotaInfo>> + Send + '_>>;
}

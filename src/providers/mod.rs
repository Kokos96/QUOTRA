pub mod antigravity;
pub mod codex;

use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::future::Future;
use std::pin::Pin;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotaWindow {
    pub label: String,
    pub remaining_percent: f32,
    pub reset_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotaInfo {
    pub id: String,
    pub short_name: String,
    pub provider_name: String,
    pub plan: Option<String>,
    pub windows: Vec<QuotaWindow>,
    pub last_updated: DateTime<Utc>,
    pub status_note: Option<String>,
    pub is_error: bool,
}

impl QuotaInfo {
    pub fn primary_remaining(&self) -> Option<f32> {
        self.windows.first().map(|w| w.remaining_percent)
    }
}

pub trait QuotaProvider: Send + Sync {
    fn id(&self) -> &str;
    fn short_name(&self) -> &str;
    fn name(&self) -> &str;
    fn fetch_quota(&self) -> Pin<Box<dyn Future<Output = Result<QuotaInfo>> + Send + '_>>;
}

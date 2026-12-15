use super::{QuotaInfo, QuotaProvider};
use anyhow::{anyhow, Context, Result};
use chrono::{DateTime, TimeZone, Utc};
use directories::BaseDirs;
use serde::Deserialize;
use std::path::PathBuf;

pub struct CodexProvider {
    client: reqwest::Client,
}

impl CodexProvider {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .unwrap_or_default(),
        }
    }

    fn auth_path() -> Result<PathBuf> {
        let base = BaseDirs::new().ok_or_else(|| anyhow!("Could not determine home directory"))?;
        Ok(base.home_dir().join(".codex").join("auth.json"))
    }

    fn read_access_token() -> Result<String> {
        let path = Self::auth_path()?;
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read {}", path.display()))?;
        let auth: CodexAuthFile = serde_json::from_str(&content)?;
        auth.tokens
            .and_then(|t| t.access_token)
            .ok_or_else(|| anyhow!("No access_token found in .codex/auth.json"))
    }
}

#[derive(Deserialize)]
struct CodexAuthFile {
    tokens: Option<CodexTokens>,
}

#[derive(Deserialize)]
struct CodexTokens {
    access_token: Option<String>,
}

#[derive(Deserialize)]
struct WhamUsageResponse {
    rate_limit: Option<RateLimitInfo>,
}

#[derive(Deserialize)]
struct RateLimitInfo {
    primary_window: Option<RateWindow>,
}

#[derive(Deserialize)]
struct RateWindow {
    used_percent: Option<f32>,
    reset_at: Option<i64>,
    reset_after_seconds: Option<i64>,
}

pub fn parse_wham_usage(json: &str) -> Result<QuotaInfo> {
    let resp: WhamUsageResponse = serde_json::from_str(json)?;
    let window = resp
        .rate_limit
        .and_then(|r| r.primary_window)
        .ok_or_else(|| anyhow!("Missing rate_limit.primary_window in response"))?;

    let used = window.used_percent.unwrap_or(0.0).clamp(0.0, 100.0);
    let remaining = (100.0 - used).clamp(0.0, 100.0);

    let reset_at: Option<DateTime<Utc>> = if let Some(ts) = window.reset_at {
        Utc.timestamp_opt(ts, 0).single()
    } else if let Some(secs) = window.reset_after_seconds {
        Some(Utc::now() + chrono::Duration::seconds(secs))
    } else {
        None
    };

    Ok(QuotaInfo {
        provider_name: "Codex".to_string(),
        remaining_percent: remaining,
        reset_at,
        last_updated: Utc::now(),
        status_note: None,
    })
}

impl QuotaProvider for CodexProvider {
    fn name(&self) -> &str {
        "Codex"
    }

    fn fetch_quota(
        &self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<QuotaInfo>> + Send + '_>> {
        Box::pin(async move {
            let token = Self::read_access_token()?;
            let resp = self
                .client
                .get("https://chatgpt.com/backend-api/wham/usage")
                .bearer_auth(token)
                .header("User-Agent", "codex-cli")
                .send()
                .await?;

            if !resp.status().is_success() {
                return Err(anyhow!("Codex API returned HTTP {}", resp.status()));
            }

            let body = resp.text().await?;
            parse_wham_usage(&body)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_wham_usage() {
        let sample = r#"{
            "rate_limit": {
                "primary_window": {
                    "used_percent": 18.5,
                    "reset_after_seconds": 3600
                }
            }
        }"#;
        let info = parse_wham_usage(sample).unwrap();
        assert_eq!(info.provider_name, "Codex");
        assert!((info.remaining_percent - 81.5).abs() < 0.01);
        assert!(info.reset_at.is_some());
    }
}

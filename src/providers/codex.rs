use super::{QuotaInfo, QuotaProvider, QuotaWindow};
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
        let base = BaseDirs::new().ok_or_else(|| anyhow!("Не вдалося знайти домашню теку"))?;
        Ok(base.home_dir().join(".codex").join("auth.json"))
    }

    fn read_credentials() -> Result<(String, Option<String>)> {
        let path = Self::auth_path()?;
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Не знайдено {}", path.display()))?;
        let auth: CodexAuthFile = serde_json::from_str(&content)?;
        let tokens = auth
            .tokens
            .ok_or_else(|| anyhow!("Відсутні токени в .codex/auth.json"))?;
        let access_token = tokens
            .access_token
            .ok_or_else(|| anyhow!("Відсутній access_token в .codex/auth.json"))?;
        Ok((access_token, tokens.account_id))
    }
}

#[derive(Deserialize)]
struct CodexAuthFile {
    tokens: Option<CodexTokens>,
}

#[derive(Deserialize)]
struct CodexTokens {
    access_token: Option<String>,
    account_id: Option<String>,
}

#[derive(Deserialize)]
struct WhamUsageResponse {
    plan_type: Option<String>,
    rate_limit: Option<RateLimitInfo>,
}

#[derive(Deserialize)]
struct RateLimitInfo {
    primary_window: Option<RateWindow>,
    secondary_window: Option<RateWindow>,
}

#[derive(Deserialize)]
struct RateWindow {
    used_percent: Option<f32>,
    limit_window_seconds: Option<i64>,
    reset_at: Option<i64>,
    reset_after_seconds: Option<i64>,
}

fn parse_window(w: &RateWindow, default_label: &str) -> QuotaWindow {
    let used = w.used_percent.unwrap_or(0.0).clamp(0.0, 100.0);
    let remaining = (100.0 - used).clamp(0.0, 100.0);

    let reset_at: Option<DateTime<Utc>> = if let Some(ts) = w.reset_at {
        Utc.timestamp_opt(ts, 0).single()
    } else if let Some(secs) = w.reset_after_seconds {
        Some(Utc::now() + chrono::Duration::seconds(secs))
    } else {
        None
    };

    let label = match w.limit_window_seconds {
        Some(s) if s >= 5 * 86400 => "Тижневий ліміт".to_string(),
        Some(s) if s >= 3600 => format!("Ліміт {}г", s / 3600),
        _ => default_label.to_string(),
    };

    QuotaWindow {
        label,
        remaining_percent: remaining,
        reset_at,
    }
}

pub fn parse_wham_usage(json: &str) -> Result<QuotaInfo> {
    let resp: WhamUsageResponse = serde_json::from_str(json)?;
    let rl = resp
        .rate_limit
        .ok_or_else(|| anyhow!("Відсутній блок rate_limit у відповіді"))?;

    let mut windows = Vec::new();
    if let Some(ref primary) = rl.primary_window {
        windows.push(parse_window(primary, "Ліміт 5г"));
    }
    if let Some(ref secondary) = rl.secondary_window {
        windows.push(parse_window(secondary, "Тижневий ліміт"));
    }

    if windows.is_empty() {
        return Err(anyhow!("Порожні вікна лімітів у відповіді"));
    }

    let plan = resp.plan_type.map(|p| {
        let mut c = p.chars();
        match c.next() {
            None => String::new(),
            Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        }
    });

    Ok(QuotaInfo {
        id: "codex".to_string(),
        short_name: "CDX".to_string(),
        provider_name: "Codex".to_string(),
        plan,
        windows,
        last_updated: Utc::now(),
        status_note: None,
        is_error: false,
    })
}

impl QuotaProvider for CodexProvider {
    fn id(&self) -> &str {
        "codex"
    }

    fn short_name(&self) -> &str {
        "CDX"
    }

    fn name(&self) -> &str {
        "Codex"
    }

    fn fetch_quota(
        &self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<QuotaInfo>> + Send + '_>> {
        Box::pin(async move {
            let (token, account_id) = Self::read_credentials()?;
            let mut req = self
                .client
                .get("https://chatgpt.com/backend-api/wham/usage")
                .bearer_auth(token)
                .header("User-Agent", "codex-cli")
                .header("Accept", "application/json");

            if let Some(acc) = account_id {
                req = req.header("chatgpt-account-id", acc);
            }

            let resp = req.send().await?;
            let status = resp.status();
            if status.as_u16() == 401 || status.as_u16() == 403 {
                return Err(anyhow!("Токен застарів — оновіть вхід у Codex"));
            }
            if !status.is_success() {
                return Err(anyhow!("API повернув HTTP {}", status.as_u16()));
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
    fn test_parse_wham_usage_dual_windows() {
        let sample = r#"{
            "plan_type": "plus",
            "rate_limit": {
                "primary_window": {
                    "used_percent": 18.5,
                    "limit_window_seconds": 18000,
                    "reset_after_seconds": 3600
                },
                "secondary_window": {
                    "used_percent": 42.0,
                    "limit_window_seconds": 604800,
                    "reset_after_seconds": 172800
                }
            }
        }"#;
        let info = parse_wham_usage(sample).unwrap();
        assert_eq!(info.provider_name, "Codex");
        assert_eq!(info.plan.as_deref(), Some("Plus"));
        assert_eq!(info.windows.len(), 2);
        assert_eq!(info.windows[0].label, "Ліміт 5г");
        assert!((info.windows[0].remaining_percent - 81.5).abs() < 0.01);
        assert_eq!(info.windows[1].label, "Тижневий ліміт");
        assert!((info.windows[1].remaining_percent - 58.0).abs() < 0.01);
    }
}

use super::{AvailabilityStatus, QuotaInfo, QuotaProvider, QuotaWindow};
use anyhow::{anyhow, Context, Result};
use chrono::{DateTime, TimeZone, Utc};
use directories::BaseDirs;
use serde::Deserialize;
use std::path::PathBuf;

pub struct CodexProvider {
    client: reqwest::Client,
}

// Keep account IDs and bearer tokens out of cache, history and diagnostics.
fn account_scope(id: &str) -> Option<String> {
    if id.trim().is_empty() {
        return None;
    }
    let hash = ring::digest::digest(&ring::digest::SHA256, id.as_bytes());
    Some(hash.as_ref().iter().map(|b| format!("{b:02x}")).collect())
}

impl Default for CodexProvider {
    fn default() -> Self {
        Self::new()
    }
}
impl CodexProvider {
    pub fn current_scope() -> Option<String> {
        let (_, id) = Self::read_credentials().ok()?;
        account_scope(&id?)
    }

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
        let content =
            std::fs::read_to_string(&path).context("Не вдалося прочитати .codex/auth.json")?;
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

fn parse_window(w: &RateWindow, id: &str, default_label: &str) -> Option<QuotaWindow> {
    // Unknown/missing/out-of-range used_percent MUST NOT silently become 0% or 100%!
    let used = w.used_percent?;
    if !used.is_finite() || !(0.0..=100.0).contains(&used) {
        return None;
    }
    let remaining = (100.0 - used).clamp(0.0, 100.0);

    let reset_at: Option<DateTime<Utc>> = if let Some(ts) = w.reset_at.filter(|&t| t > 0) {
        Utc.timestamp_opt(ts, 0).single()
    } else if let Some(secs) = w.reset_after_seconds.filter(|&s| s >= 0) {
        chrono::Duration::try_seconds(secs).and_then(|d| Utc::now().checked_add_signed(d))
    } else {
        None
    };

    // Explicit durations take precedence over API slot order.
    let id = match w.limit_window_seconds {
        Some(18_000) => "primary",
        Some(604_800) => "secondary",
        Some(s) if s > 0 => "other",
        Some(_) => return None,
        None => id,
    };
    let label = match w.limit_window_seconds {
        Some(604_800) => "Тижневий ліміт".to_string(),
        Some(s) if s >= 3600 => format!("Ліміт {}г", s / 3600),
        Some(s) => format!("Ліміт {s}с"),
        None => default_label.to_string(),
    };

    Some(QuotaWindow {
        id: id.to_string(),
        label,
        remaining_percent: remaining,
        used_percent: used,
        reset_at,
    })
}

pub fn parse_wham_usage(json: &str) -> Result<QuotaInfo> {
    let resp: WhamUsageResponse =
        serde_json::from_str(json).map_err(|e| anyhow!("Некоректний JSON від Codex API: {}", e))?;
    let Some(rl) = resp.rate_limit else {
        return Ok(QuotaInfo {
            account_scope: None,
            id: "codex".to_string(),
            short_name: "CDX".to_string(),
            provider_name: "Codex".to_string(),
            plan: format_plan(resp.plan_type),
            windows: Vec::new(),
            last_updated: Utc::now(),
            data_source: "chatgpt.com/backend-api/wham/usage".to_string(),
            status: AvailabilityStatus::QuotaUnavailable,
            status_note: Some("Відсутній блок rate_limit у відповіді".to_string()),
        });
    };

    let mut windows = Vec::new();
    let mut dropped_invalid = false;

    if let Some(ref primary) = rl.primary_window {
        if let Some(w) = parse_window(primary, "primary", "Ліміт 5г") {
            windows.push(w);
        } else {
            dropped_invalid = true;
        }
    }
    if let Some(ref secondary) = rl.secondary_window {
        if let Some(w) = parse_window(secondary, "secondary", "Тижневий ліміт") {
            windows.push(w);
        } else {
            dropped_invalid = true;
        }
    }

    let plan = format_plan(resp.plan_type);

    if windows.is_empty() {
        return Ok(QuotaInfo {
            account_scope: None,
            id: "codex".to_string(),
            short_name: "CDX".to_string(),
            provider_name: "Codex".to_string(),
            plan,
            windows,
            last_updated: Utc::now(),
            data_source: "chatgpt.com/backend-api/wham/usage".to_string(),
            status: AvailabilityStatus::QuotaUnavailable,
            status_note: Some(if dropped_invalid {
                "Невідомі або некоректні значення квот у відповіді".to_string()
            } else {
                "Порожні вікна лімітів у відповіді".to_string()
            }),
        });
    }

    let exhausted = windows.iter().any(|w| w.remaining_percent <= 0.01);

    Ok(QuotaInfo {
        account_scope: None,
        id: "codex".to_string(),
        short_name: "CDX".to_string(),
        provider_name: "Codex".to_string(),
        plan,
        windows,
        last_updated: Utc::now(),
        data_source: "chatgpt.com/backend-api/wham/usage".to_string(),
        status: if exhausted {
            AvailabilityStatus::Exhausted
        } else {
            AvailabilityStatus::Connected
        },
        status_note: if dropped_invalid {
            Some("Часткові дані квот".to_string())
        } else {
            None
        },
    })
}

fn format_plan(plan_type: Option<String>) -> Option<String> {
    plan_type.map(|p| {
        let mut c = p.chars();
        match c.next() {
            None => String::new(),
            Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        }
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

    fn data_source(&self) -> &str {
        "chatgpt.com/backend-api/wham/usage"
    }

    fn fetch_quota(
        &self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<QuotaInfo>> + Send + '_>> {
        Box::pin(async move {
            let (token, account_id) = match Self::read_credentials() {
                Ok(c) => c,
                Err(_) => {
                    return Ok(QuotaInfo {
                        account_scope: None,
                        id: self.id().to_string(),
                        short_name: self.short_name().to_string(),
                        provider_name: self.name().to_string(),
                        plan: None,
                        windows: Vec::new(),
                        last_updated: Utc::now(),
                        data_source: self.data_source().to_string(),
                        status: AvailabilityStatus::AuthRequired,
                        status_note: Some("Потрібен вхід у Codex".into()),
                    });
                }
            };

            let mut req = self
                .client
                .get("https://chatgpt.com/backend-api/wham/usage")
                .bearer_auth(token)
                .header("User-Agent", "codex-cli")
                .header("Accept", "application/json");

            let scope = account_id.as_deref().and_then(account_scope);
            if let Some(acc) = account_id {
                req = req.header("chatgpt-account-id", acc);
            }

            let resp = match req.send().await {
                Ok(r) => r,
                Err(e) => {
                    return Err(anyhow!(
                        "Офлайн або таймаут мережі: {}",
                        crate::privacy::sanitize_sensitive(&e.to_string())
                    ));
                }
            };

            let status = resp.status();
            if status.as_u16() == 401 || status.as_u16() == 403 {
                return Ok(QuotaInfo {
                    account_scope: None,
                    id: self.id().to_string(),
                    short_name: self.short_name().to_string(),
                    provider_name: self.name().to_string(),
                    plan: None,
                    windows: Vec::new(),
                    last_updated: Utc::now(),
                    data_source: self.data_source().to_string(),
                    status: AvailabilityStatus::AuthRequired,
                    status_note: Some("Токен застарів — оновіть вхід у Codex".to_string()),
                });
            }
            if !status.is_success() {
                if let Some(retry) = resp
                    .headers()
                    .get(reqwest::header::RETRY_AFTER)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| crate::runtime::RetryAfter::parse(v, Utc::now()))
                {
                    return Err(retry.into());
                }
            }
            if status.as_u16() == 429 {
                return Err(anyhow!("Перевищено частоту запитів (HTTP 429)"));
            }
            if !status.is_success() {
                return Err(anyhow!("API повернув HTTP {}", status.as_u16()));
            }

            let body = resp.text().await?;
            let mut info =
                parse_wham_usage(&body).map_err(|_| anyhow!("Некоректна відповідь Codex"))?;
            info.account_scope = scope;
            Ok(info)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_weekly_primary_and_extreme_reset() {
        let q = parse_wham_usage(
            r#"{"rate_limit":{"primary_window":{"used_percent":7,
            "limit_window_seconds":604800,"reset_after_seconds":9223372036854775807}}}"#,
        )
        .unwrap();
        assert!(q.primary_5h_window().is_none());
        assert!(q.weekly_window().unwrap().reset_at.is_none());
    }

    #[test]
    fn cached_codex_requires_matching_account() {
        let mut q =
            parse_wham_usage(r#"{"rate_limit":{"primary_window":{"used_percent":7}}}"#).unwrap();
        assert!(!q.matches_scope(None));
        assert!(account_scope(" ").is_none());
        q.account_scope = account_scope("synthetic-one");
        assert!(q.matches_scope(account_scope("synthetic-one").as_deref()));
        assert!(!q.matches_scope(account_scope("synthetic-two").as_deref()));
        assert!(!serde_json::to_string(&q).unwrap().contains("synthetic-one"));
    }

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
        assert_eq!(info.status, AvailabilityStatus::Connected);
        assert_eq!(info.windows.len(), 2);
        assert_eq!(info.windows[0].label, "Ліміт 5г");
        assert!((info.windows[0].remaining_percent - 81.5).abs() < 0.01);
        assert_eq!(info.windows[1].label, "Тижневий ліміт");
        assert!((info.windows[1].remaining_percent - 58.0).abs() < 0.01);
    }

    #[test]
    fn test_parse_wham_usage_exhausted() {
        let sample = r#"{
            "plan_type": "pro",
            "rate_limit": {
                "primary_window": {
                    "used_percent": 100.0,
                    "limit_window_seconds": 18000,
                    "reset_after_seconds": 1200
                }
            }
        }"#;
        let info = parse_wham_usage(sample).unwrap();
        assert_eq!(info.status, AvailabilityStatus::Exhausted);
        assert_eq!(info.windows[0].remaining_percent, 0.0);
    }

    #[test]
    fn test_parse_wham_usage_valid_zero_usage_is_100_remaining() {
        let sample = r#"{
            "plan_type": "plus",
            "rate_limit": {
                "primary_window": { "used_percent": 0.0, "limit_window_seconds": 18000 }
            }
        }"#;
        let info = parse_wham_usage(sample).unwrap();
        assert_eq!(info.status, AvailabilityStatus::Connected);
        assert_eq!(info.windows.len(), 1);
        assert_eq!(info.windows[0].remaining_percent, 100.0);
        assert!(info.windows[0].reset_at.is_none());
    }

    #[test]
    fn test_parse_wham_usage_missing_or_null_used_percent_is_not_100() {
        let missing = r#"{"plan_type":"plus","rate_limit":{"primary_window":{"limit_window_seconds":18000}}}"#;
        let info_m = parse_wham_usage(missing).unwrap();
        assert_eq!(info_m.status, AvailabilityStatus::QuotaUnavailable);
        assert!(info_m.windows.is_empty());

        let null_val =
            r#"{"plan_type":"plus","rate_limit":{"primary_window":{"used_percent":null}}}"#;
        let info_n = parse_wham_usage(null_val).unwrap();
        assert_eq!(info_n.status, AvailabilityStatus::QuotaUnavailable);
        assert!(info_n.windows.is_empty());
    }

    #[test]
    fn test_parse_wham_usage_out_of_range_rejected_and_partial_preserved() {
        let partial = r#"{
            "plan_type": "plus",
            "rate_limit": {
                "primary_window": { "used_percent": -5.0 },
                "secondary_window": { "used_percent": 30.0, "limit_window_seconds": 604800 }
            }
        }"#;
        let info = parse_wham_usage(partial).unwrap();
        assert_eq!(info.status, AvailabilityStatus::Connected);
        assert_eq!(info.windows.len(), 1);
        assert_eq!(info.windows[0].id, "secondary");
        assert!((info.windows[0].remaining_percent - 70.0).abs() < 0.01);
        assert!(info.primary_5h_window().is_none()); // Never substitute weekly for 5h!
        assert!(info.status_note.is_some());

        let over = r#"{"rate_limit":{"primary_window":{"used_percent":140.0}}}"#;
        let info_o = parse_wham_usage(over).unwrap();
        assert_eq!(info_o.status, AvailabilityStatus::QuotaUnavailable);
        assert!(info_o.windows.is_empty());
    }

    #[test]
    fn test_parse_wham_usage_missing_rate_limit_and_malformed_json() {
        let no_rl = r#"{"plan_type":"plus"}"#;
        let info = parse_wham_usage(no_rl).unwrap();
        assert_eq!(info.status, AvailabilityStatus::QuotaUnavailable);
        assert!(info.windows.is_empty());

        assert!(parse_wham_usage("{not valid json").is_err());
        assert!(parse_wham_usage("").is_err());
    }
}

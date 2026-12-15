use super::{AvailabilityStatus, QuotaInfo, QuotaProvider, QuotaWindow};
use anyhow::{anyhow, Result};
use chrono::{DateTime, Datelike, Utc};
use directories::BaseDirs;
use std::path::PathBuf;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

pub struct AntigravityProvider;

impl AntigravityProvider {
    pub fn new() -> Self {
        Self
    }

    fn resolve_agy_binary() -> PathBuf {
        if let Some(base) = BaseDirs::new() {
            let local_bin = base.data_local_dir().join("agy").join("bin").join("agy.exe");
            if local_bin.exists() {
                return local_bin;
            }
        }
        PathBuf::from("agy")
    }
}

pub fn parse_agy_usage(output: &str) -> Result<QuotaInfo> {
    let mut gemini_5h: Option<QuotaWindow> = None;
    let mut gemini_weekly: Option<QuotaWindow> = None;
    let mut third_party_5h: Option<QuotaWindow> = None;
    let mut third_party_weekly: Option<QuotaWindow> = None;

    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let cols: Vec<&str> = trimmed.split('\t').collect();
        if cols.len() < 3 {
            continue;
        }
        let group = cols[0].trim();
        let bucket = cols[1].trim();
        let pct_raw = cols[2].trim().trim_end_matches('%');
        let Ok(remaining) = pct_raw.parse::<f32>() else {
            continue;
        };
        let remaining = remaining.clamp(0.0, 100.0);

        let reset_at = cols
            .get(3)
            .and_then(|s| s.trim().parse::<DateTime<Utc>>().ok())
            .filter(|dt| dt.year() > 1971);

        let is_gemini = group.to_lowercase().contains("gemini");
        let is_5h = bucket.to_lowercase().contains("five hour");
        let is_weekly = bucket.to_lowercase().contains("weekly");

        if is_gemini && is_5h {
            gemini_5h = Some(QuotaWindow {
                id: "gemini_5h".to_string(),
                label: "Gemini · 5г".to_string(),
                remaining_percent: remaining,
                used_percent: (100.0 - remaining).clamp(0.0, 100.0),
                reset_at,
            });
        } else if is_gemini && is_weekly {
            gemini_weekly = Some(QuotaWindow {
                id: "gemini_weekly".to_string(),
                label: "Gemini · Тиждень".to_string(),
                remaining_percent: remaining,
                used_percent: (100.0 - remaining).clamp(0.0, 100.0),
                reset_at,
            });
        } else if !is_gemini && is_5h {
            third_party_5h = Some(QuotaWindow {
                id: "third_party_5h".to_string(),
                label: "Claude/GPT · 5г".to_string(),
                remaining_percent: remaining,
                used_percent: (100.0 - remaining).clamp(0.0, 100.0),
                reset_at,
            });
        } else if !is_gemini && is_weekly {
            third_party_weekly = Some(QuotaWindow {
                id: "third_party_weekly".to_string(),
                label: "Claude/GPT · Тиждень".to_string(),
                remaining_percent: remaining,
                used_percent: (100.0 - remaining).clamp(0.0, 100.0),
                reset_at,
            });
        }
    }

    let mut windows = Vec::new();
    if let Some(w) = gemini_5h {
        windows.push(w);
    }
    if let Some(w) = gemini_weekly {
        windows.push(w);
    }
    // Include third-party buckets when actively used (< 100%) or when Gemini buckets are absent
    if let Some(w) = third_party_5h {
        if w.remaining_percent < 99.9 || w.reset_at.is_some() || windows.is_empty() {
            windows.push(w);
        }
    }
    if let Some(w) = third_party_weekly {
        if w.remaining_percent < 99.9 || w.reset_at.is_some() || windows.is_empty() {
            windows.push(w);
        }
    }

    if windows.is_empty() {
        return Err(anyhow!("Не вдалося розпарсити квоти з agy /usage"));
    }

    let exhausted = windows.iter().any(|w| w.remaining_percent <= 0.01);

    Ok(QuotaInfo {
        id: "antigravity".to_string(),
        short_name: "AGY".to_string(),
        provider_name: "Antigravity".to_string(),
        plan: None,
        windows,
        last_updated: Utc::now(),
        data_source: "agy -p \"/usage\"".to_string(),
        status: if exhausted {
            AvailabilityStatus::Exhausted
        } else {
            AvailabilityStatus::Connected
        },
        status_note: None,
    })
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
        "agy -p \"/usage\""
    }

    fn fetch_quota(
        &self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<QuotaInfo>> + Send + '_>> {
        Box::pin(async move {
            let bin = Self::resolve_agy_binary();
            let output = tokio::task::spawn_blocking(move || {
                let mut cmd = Command::new(&bin);
                cmd.args(["-p", "/usage", "--print-timeout", "15s"]);
                #[cfg(windows)]
                cmd.creation_flags(CREATE_NO_WINDOW);
                cmd.output()
            })
            .await
            .map_err(|e| anyhow!("Помилка запуску agy: {}", e))?;

            match output {
                Ok(out) if out.status.success() => {
                    let stdout = String::from_utf8_lossy(&out.stdout);
                    parse_agy_usage(&stdout)
                }
                Ok(out) => {
                    let stderr = String::from_utf8_lossy(&out.stderr);
                    let msg = stderr.lines().next().unwrap_or("agy повернув помилку");
                    Err(anyhow!("{}", msg))
                }
                Err(_) => Ok(QuotaInfo {
                    id: self.id().to_string(),
                    short_name: self.short_name().to_string(),
                    provider_name: self.name().to_string(),
                    plan: None,
                    windows: Vec::new(),
                    last_updated: Utc::now(),
                    data_source: self.data_source().to_string(),
                    status: AvailabilityStatus::Disconnected,
                    status_note: Some("Antigravity CLI (agy) не знайдено".to_string()),
                }),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_agy_usage() {
        let sample = "\
Gemini Models\tWeekly Limit Remaining\t49%\t2026-12-21T22:22:10Z
Gemini Models\tFive Hour Limit Remaining\t33%\t2026-12-16T01:29:16Z
Claude and GPT models\tWeekly Limit Remaining\t100%\t1970-01-01T00:00:00Z
Claude and GPT models\tFive Hour Limit Remaining\t100%\t1970-01-01T00:00:00Z
";
        let info = parse_agy_usage(sample).unwrap();
        assert_eq!(info.provider_name, "Antigravity");
        assert_eq!(info.status, AvailabilityStatus::Connected);
        assert_eq!(info.windows.len(), 2);
        assert_eq!(info.windows[0].label, "Gemini · 5г");
        assert_eq!(info.windows[0].remaining_percent, 33.0);
        assert!(info.windows[0].reset_at.is_some());
        assert_eq!(info.windows[1].label, "Gemini · Тиждень");
        assert_eq!(info.windows[1].remaining_percent, 49.0);
    }
}

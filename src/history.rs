use crate::config::AppConfig;
use crate::providers::QuotaInfo;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistorySample {
    pub recorded_at: DateTime<Utc>,
    pub provider_id: String,
    pub window_id: String,
    pub remaining_percent: f32,
    pub reset_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct UsageHistory {
    pub samples: Vec<HistorySample>,
}

impl UsageHistory {
    pub fn load() -> Self {
        let Some(dir) = AppConfig::data_dir() else {
            return Self::default();
        };
        let path = dir.join("history.json");
        std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<UsageHistory>(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if let Some(dir) = AppConfig::data_dir() {
            let path = dir.join("history.json");
            if let Ok(json) = serde_json::to_string(self) {
                let _ = std::fs::write(path, json);
            }
        }
    }

    pub fn record_snapshot(&mut self, quotas: &[QuotaInfo]) {
        let now = Utc::now();
        for q in quotas {
            if !q.status.has_fresh_data() {
                continue;
            }
            for w in &q.windows {
                // Avoid duplicate consecutive samples within 2 minutes with identical values
                let is_dup = self
                    .samples
                    .iter()
                    .rev()
                    .find(|s| s.provider_id == q.id && s.window_id == w.id)
                    .map(|last| {
                        (now - last.recorded_at) < Duration::minutes(2)
                            && (last.remaining_percent - w.remaining_percent).abs() < 0.05
                    })
                    .unwrap_or(false);

                if !is_dup {
                    self.samples.push(HistorySample {
                        recorded_at: now,
                        provider_id: q.id.clone(),
                        window_id: w.id.clone(),
                        remaining_percent: w.remaining_percent,
                        reset_at: w.reset_at,
                    });
                }
            }
        }
        self.prune_older_than(Duration::days(30));
    }

    pub fn prune_older_than(&mut self, max_age: Duration) {
        let cutoff = Utc::now() - max_age;
        self.samples.retain(|s| s.recorded_at >= cutoff);
    }

    pub fn clear(&mut self) {
        self.samples.clear();
        self.save();
    }

    pub fn recent_for_window(
        &self,
        provider_id: &str,
        window_id: &str,
        hours: i64,
    ) -> Vec<&HistorySample> {
        let cutoff = Utc::now() - Duration::hours(hours);
        self.samples
            .iter()
            .filter(|s| {
                s.provider_id == provider_id
                    && s.window_id == window_id
                    && s.recorded_at >= cutoff
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::{AvailabilityStatus, QuotaWindow};

    #[test]
    fn test_history_records_and_prunes() {
        let mut h = UsageHistory::default();
        let q = QuotaInfo {
            id: "codex".into(),
            short_name: "CDX".into(),
            provider_name: "Codex".into(),
            plan: Some("Plus".into()),
            windows: vec![QuotaWindow {
                id: "primary".into(),
                label: "Ліміт 5г".into(),
                remaining_percent: 72.0,
                used_percent: 28.0,
                reset_at: None,
            }],
            last_updated: Utc::now(),
            data_source: "chatgpt.com/backend-api/wham/usage".into(),
            status: AvailabilityStatus::Connected,
            status_note: None,
        };
        h.record_snapshot(&[q]);
        assert_eq!(h.samples.len(), 1);
        assert_eq!(h.recent_for_window("codex", "primary", 24).len(), 1);
    }
}

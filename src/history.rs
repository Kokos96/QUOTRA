use crate::config::AppConfig;
use crate::providers::QuotaInfo;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistorySample {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_scope: Option<String>,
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

/// Concurrent edits are coalesced by the current writer. Neither snapshot readers
/// nor a user clearing history have to wait for a disk operation.
pub struct HistoryStore {
    data: std::sync::RwLock<Arc<UsageHistory>>,
    // Guarded by data's write lock. Cell would prevent sharing between threads.
    writing: std::sync::atomic::AtomicBool,
    dirty: std::sync::atomic::AtomicBool,
}

impl HistoryStore {
    pub fn new(history: UsageHistory) -> Self {
        Self {
            data: std::sync::RwLock::new(Arc::new(history)),
            writing: false.into(),
            dirty: false.into(),
        }
    }

    pub fn read(&self) -> std::sync::LockResult<std::sync::RwLockReadGuard<'_, Arc<UsageHistory>>> {
        self.data.read()
    }

    fn update_with(
        &self,
        change: impl FnOnce(&mut UsageHistory),
        mut persist: impl FnMut(&UsageHistory) -> anyhow::Result<()>,
    ) -> anyhow::Result<()> {
        use std::sync::atomic::Ordering::Relaxed;
        let lock = || {
            self.data
                .write()
                .map_err(|_| anyhow::anyhow!("History lock poisoned"))
        };
        let mut snapshot = {
            let mut data = lock()?;
            change(Arc::make_mut(&mut data));
            if self.writing.swap(true, Relaxed) {
                self.dirty.store(true, Relaxed);
                return Ok(());
            }
            data.clone()
        };
        loop {
            let result = persist(&snapshot);
            let data = lock()?;
            if !self.dirty.swap(false, Relaxed) {
                self.writing.store(false, Relaxed);
                return result;
            }
            snapshot.clone_from(&data);
        }
    }
}

impl UsageHistory {
    pub fn load() -> Self {
        let Some(dir) = AppConfig::data_dir() else {
            return Self::default();
        };
        let path = dir.join("history.json");
        crate::storage::load_json_with_recovery::<UsageHistory>(&path).value
    }

    pub fn update(store: &HistoryStore, change: impl FnOnce(&mut Self)) -> anyhow::Result<()> {
        store.update_with(change, |snapshot| {
            let dir = AppConfig::data_dir()
                .ok_or_else(|| anyhow::anyhow!("History directory unavailable"))?;
            crate::storage::atomic_write_json(&dir.join("history.json"), snapshot, false)
        })
    }

    pub fn record_snapshot(&mut self, quotas: &[QuotaInfo]) {
        let now = Utc::now();
        for q in quotas {
            if !q.status.has_fresh_data() || !q.matches_scope(q.account_scope.as_deref()) {
                continue;
            }
            for w in &q.windows {
                // Reject non-finite or out-of-range measurements so invalid data never enters history
                if !w.remaining_percent.is_finite() || !(0.0..=100.0).contains(&w.remaining_percent)
                {
                    continue;
                }
                // Avoid duplicate consecutive samples within 2 minutes with identical values
                let is_dup = self
                    .samples
                    .iter()
                    .rev()
                    .find(|s| {
                        s.provider_id == q.id
                            && s.window_id == w.id
                            && s.account_scope == q.account_scope
                    })
                    .map(|last| {
                        (now - last.recorded_at) < Duration::minutes(2)
                            && (last.remaining_percent - w.remaining_percent).abs() < 0.05
                    })
                    .unwrap_or(false);

                if !is_dup {
                    self.samples.push(HistorySample {
                        account_scope: q.account_scope.clone(),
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
    }

    pub fn export_csv(&self, scope: Option<&str>) -> Option<std::path::PathBuf> {
        let dir = directories::UserDirs::new()
            .and_then(|u| u.download_dir().map(|p| p.to_path_buf()))
            .or_else(AppConfig::data_dir)?;
        let path = dir.join("quotra-history.csv");
        let mut out =
            String::from("recorded_at,provider_id,window_id,remaining_percent,reset_at\n");
        for s in &self.samples {
            if s.provider_id == "codex" && (scope.is_none() || s.account_scope.as_deref() != scope)
            {
                continue;
            }
            let rst = s.reset_at.map(|r| r.to_rfc3339()).unwrap_or_default();
            out.push_str(&format!(
                "{},{},{},{:.2},{}\n",
                s.recorded_at.to_rfc3339(),
                s.provider_id,
                s.window_id,
                s.remaining_percent,
                rst
            ));
        }
        crate::storage::replace_bytes(&path, out.as_bytes()).ok()?;
        Some(path)
    }

    pub fn recent_for_window(
        &self,
        quota: &QuotaInfo,
        window_id: &str,
        hours: i64,
    ) -> Vec<&HistorySample> {
        let cutoff = Utc::now() - Duration::hours(hours);
        self.samples
            .iter()
            .filter(|s| {
                s.provider_id == quota.id
                    && quota.matches_scope(s.account_scope.as_deref())
                    && s.window_id == window_id
                    && s.recorded_at >= cutoff
            })
            .collect()
    }

    /// Estimates burn rate (%/hr) and approximate minutes until 0% remaining.
    /// Uses only post-reset monotonic usage samples (at least 3 samples over >= 5 minutes).
    pub fn estimate_exhaustion(
        &self,
        quota: &QuotaInfo,
        window_id: &str,
        current_pct: f32,
    ) -> Option<(f32, i64)> {
        if current_pct <= 0.5 {
            return None;
        }
        let recent = self.recent_for_window(quota, window_id, 5);
        if recent.len() < 3 {
            return None;
        }
        // Find the start of the current post-reset segment (ignore earlier resets where pct jumped up > 15%)
        let mut start_idx = 0usize;
        for i in 1..recent.len() {
            if recent[i].remaining_percent - recent[i - 1].remaining_percent > 15.0 {
                start_idx = i;
            }
        }
        let seg = &recent[start_idx..];
        if seg.len() < 3 {
            return None;
        }
        let first = seg.first()?;
        let last = seg.last()?;
        let dt_mins = (last.recorded_at - first.recorded_at).num_seconds() as f32 / 60.0;
        if dt_mins < 5.0 {
            return None;
        }
        let drop_pct = first.remaining_percent - last.remaining_percent;
        if drop_pct < 1.5 {
            return None;
        }
        let rate_per_hr = (drop_pct / dt_mins) * 60.0;
        if rate_per_hr <= 0.2 {
            return None;
        }
        let eta_mins = ((current_pct / rate_per_hr) * 60.0).round() as i64;
        Some((rate_per_hr, eta_mins.clamp(1, 720)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::{AvailabilityStatus, QuotaWindow};

    #[test]
    fn clear_during_save_persists_the_latest_snapshot_without_reentering_disk_io() {
        let store = HistoryStore::new(UsageHistory::default());
        let mut saved = Vec::new();
        store
            .update_with(
                |h| {
                    h.samples.push(HistorySample {
                        provider_id: "fake".into(),
                        window_id: "primary".into(),
                        account_scope: None,
                        recorded_at: Utc::now(),
                        remaining_percent: 30.0,
                        reset_at: None,
                    })
                },
                |snapshot| {
                    assert!(store.data.try_write().is_ok());
                    saved.push(snapshot.samples.len());
                    if saved.len() == 1 {
                        store.update_with(UsageHistory::clear, |_| panic!("overlapping write"))?;
                    }
                    Ok(())
                },
            )
            .unwrap();
        assert_eq!(saved, [1, 0]);
        assert!(store
            .update_with(UsageHistory::clear, |_| anyhow::bail!("disk unavailable"))
            .is_err());
        store.update_with(UsageHistory::clear, |_| Ok(())).unwrap();
    }

    #[test]
    fn test_history_records_and_prunes() {
        let mut h = UsageHistory::default();
        let mut q = QuotaInfo {
            account_scope: Some("synthetic-a".into()),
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
        h.record_snapshot(std::slice::from_ref(&q));
        assert_eq!(h.samples.len(), 1);
        assert_eq!(h.recent_for_window(&q, "primary", 24).len(), 1);
        q.account_scope = Some("synthetic-b".into());
        assert!(h.recent_for_window(&q, "primary", 24).is_empty());
        h.record_snapshot(std::slice::from_ref(&q));
        assert_eq!(h.samples.len(), 2);
        assert_eq!(h.recent_for_window(&q, "primary", 24).len(), 1);
    }
}

//! Polling policy independent of window handles and provider transport.
use crate::providers::{AvailabilityStatus, QuotaInfo, QuotaProvider};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use tokio::sync::Notify;

pub struct Refresh {
    pub interval: AtomicU64,
    pub history_enabled: AtomicBool,
    pub active: AtomicBool,
    pub wake: Notify,
    stopped: AtomicBool,
}
impl Refresh {
    pub fn new(seconds: u64, history: bool) -> Self {
        Self {
            interval: seconds.into(),
            history_enabled: history.into(),
            active: false.into(),
            wake: Notify::new(),
            stopped: false.into(),
        }
    }
    pub fn delay(&self) -> std::time::Duration {
        std::time::Duration::from_secs(self.interval.load(Ordering::Relaxed).max(30))
    }
    pub fn running(&self) -> bool {
        !self.stopped.load(Ordering::Acquire)
    }
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::Release);
        self.wake.notify_one();
    }
}

pub fn failed_reading(
    provider: &dyn QuotaProvider,
    previous: &[QuotaInfo],
    scope: Option<&str>,
    error: &str,
) -> QuotaInfo {
    let note = Some(crate::privacy::sanitize_sensitive(error));
    if let Some(q) = previous
        .iter()
        .find(|q| q.id == provider.id() && !q.windows.is_empty() && q.matches_scope(scope))
    {
        return QuotaInfo {
            status: AvailabilityStatus::Stale,
            status_note: note,
            ..q.clone()
        };
    }
    QuotaInfo {
        account_scope: None,
        id: provider.id().into(),
        short_name: provider.short_name().into(),
        provider_name: provider.name().into(),
        plan: None,
        windows: Vec::new(),
        last_updated: chrono::Utc::now(),
        data_source: provider.data_source().into(),
        status: AvailabilityStatus::Offline,
        status_note: note,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refresh_coalesces_and_shutdown_wakes_poller() {
        let r = Refresh::new(1, true);
        assert_eq!(r.delay().as_secs(), 30);
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        rt.block_on(async {
            r.wake.notify_one();
            r.wake.notify_one();
            r.wake.notified().await;
            assert!(
                tokio::time::timeout(std::time::Duration::from_millis(5), r.wake.notified())
                    .await
                    .is_err()
            );
            r.stop();
            r.wake.notified().await;
            assert!(!r.running());
        });
    }
    #[test]
    fn failed_refresh_requires_matching_scope_and_redacts_error() {
        let p = crate::providers::codex::CodexProvider::new();
        let mut q = failed_reading(&p, &[], None, "offline");
        assert_eq!(q.primary_remaining(), None);
        q.account_scope = Some("sample".into());
        q.windows.push(crate::providers::QuotaWindow {
            id: "primary".into(),
            label: "5h".into(),
            remaining_percent: 32.0,
            used_percent: 68.0,
            reset_at: None,
        });
        let previous = [q];
        let stale = failed_reading(
            &p,
            &previous,
            Some("sample"),
            "Bearer synthetic_token_12345",
        );
        assert_eq!(stale.status, AvailabilityStatus::Stale);
        assert_eq!(stale.fresh_primary(), None);
        assert!(!stale.status_note.unwrap().contains("synthetic_token"));
        for scope in [None, Some("other")] {
            let unknown = failed_reading(&p, &previous, scope, "offline");
            assert_eq!(unknown.status, AvailabilityStatus::Offline);
            assert!(unknown.windows.is_empty());
        }
    }
}

//! One serial request stream per provider. A watch version coalesces refresh
//! bursts independently for each subscriber, including while a request runs.
use crate::providers::{AvailabilityStatus, QuotaInfo, QuotaProvider};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;
use tokio::sync::watch;

pub struct Refresh {
    pub interval: AtomicU64,
    pub history_enabled: AtomicBool,
    active: AtomicUsize,
    requests: watch::Sender<()>,
    shutdown: watch::Sender<bool>,
}
impl Refresh {
    pub fn new(seconds: u64, history: bool) -> Self {
        Self {
            interval: seconds.into(),
            history_enabled: history.into(),
            active: 0.into(),
            requests: watch::channel(()).0,
            shutdown: watch::channel(false).0,
        }
    }
    pub fn delay(&self) -> Duration {
        Duration::from_secs(self.interval.load(Ordering::Relaxed).clamp(30, 86400 * 365))
    }
    pub fn active(&self) -> bool {
        self.active.load(Ordering::Acquire) != 0
    }
    pub fn request(&self) {
        self.requests.send_replace(());
    }
    pub fn running(&self) -> bool {
        !*self.shutdown.borrow()
    }
    pub fn stop(&self) {
        self.shutdown.send_replace(true);
    }
    pub async fn cancelled(&self) {
        let mut rx = self.shutdown.subscribe();
        let _ = rx.wait_for(|v| *v).await;
    }
}

#[derive(Debug)]
pub struct RetryAfter(pub Duration);
impl std::fmt::Display for RetryAfter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Provider temporarily unavailable")
    }
}
impl std::error::Error for RetryAfter {}
impl RetryAfter {
    pub fn parse(raw: &str, now: chrono::DateTime<chrono::Utc>) -> Option<Self> {
        let value = raw.trim();
        let delay = if let Ok(seconds) = value.parse::<u64>() {
            Duration::from_secs(seconds)
        } else {
            let then = chrono::DateTime::parse_from_rfc2822(value).ok()?;
            (then.with_timezone(&chrono::Utc) - now).to_std().ok()?
        };
        Some(Self(delay))
    }
}

#[derive(Default)]
struct Backoff(u32);
impl Backoff {
    fn next(&mut self, failed: bool, server: Option<Duration>) -> Option<Duration> {
        if !failed {
            self.0 = 0;
            return None;
        }
        let seconds = (5u64 << self.0).min(300);
        self.0 = (self.0 + 1).min(6);
        Some(Duration::from_secs(seconds).max(server.unwrap_or_default()))
    }
}

// An individual provider never has two live requests. Compare the account
// before and after transport as well as the scope attached by the adapter.
pub async fn poll(
    refresh: &Refresh,
    provider: &dyn QuotaProvider,
    timeout: Duration,
    scope: impl Fn() -> Option<String>,
    mut publish: impl FnMut(anyhow::Result<QuotaInfo>, Option<String>),
    notify: impl Fn(bool),
) {
    let mut events = refresh.requests.subscribe();
    let mut retry = Backoff::default();
    while refresh.running() {
        let before = scope();
        if refresh.active.fetch_add(1, Ordering::AcqRel) == 0 {
            notify(false);
        }
        let request = tokio::time::timeout(timeout, provider.fetch_quota());
        let outcome = tokio::select! {biased;
        _=refresh.cancelled()=>None,
        r=request=>Some(r.unwrap_or_else(|_|Err(anyhow::anyhow!("Provider timeout"))))
        };
        events.borrow_and_update();
        refresh.active.fetch_sub(1, Ordering::AcqRel);
        let Some(mut result) = outcome else { break };
        if !refresh.running() {
            break;
        }
        let current = scope();
        let changed = before != current
            || result
                .as_ref()
                .is_ok_and(|q| q.status.has_fresh_data() && q.account_scope != current);
        let server = result
            .as_ref()
            .err()
            .and_then(|e| e.downcast_ref::<RetryAfter>())
            .map(|r| r.0);
        if changed {
            result = Err(anyhow::anyhow!("Account changed during refresh"));
        }
        let failed = result.as_ref().map_or(true, |q| {
            matches!(
                q.status,
                AvailabilityStatus::Disconnected
                    | AvailabilityStatus::RateLimited
                    | AvailabilityStatus::Error
                    | AvailabilityStatus::Offline
            )
        });
        let cooldown = retry.next(failed, server);
        publish(result, current);
        notify(true);
        if let Some(wait) = cooldown {
            // Manual requests cannot bypass a provider's cooldown. Split very
            // large server delays into safe chunks instead of overflowing Instant.
            let mut remaining = wait;
            while !remaining.is_zero() {
                let slice = remaining.min(Duration::from_secs(86400));
                tokio::select! {_=refresh.cancelled()=>return,_=tokio::time::sleep(slice)=>{}}
                remaining -= slice;
            }
            events.borrow_and_update();
        } else {
            tokio::select! {_=refresh.cancelled()=>return,_=events.changed()=>{},_=tokio::time::sleep(refresh.delay())=>{}}
        }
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

#[cfg(test)]
mod concurrency {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    struct Mock(&'static str, Duration, AtomicUsize);
    impl QuotaProvider for Mock {
        fn id(&self) -> &str {
            self.0
        }
        fn name(&self) -> &str {
            self.id()
        }
        fn data_source(&self) -> &str {
            "mock"
        }
        fn short_name(&self) -> &str {
            self.id()
        }
        fn fetch_quota(
            &self,
        ) -> std::pin::Pin<
            Box<dyn std::future::Future<Output = anyhow::Result<QuotaInfo>> + Send + '_>,
        > {
            Box::pin(async move {
                self.2.fetch_add(1, Ordering::Relaxed);
                tokio::time::sleep(self.1).await;
                Ok(QuotaInfo {
                    status: AvailabilityStatus::Connected,
                    ..failed_reading(self, &[], None, "test")
                })
            })
        }
    }
    fn mock(id: &'static str, ms: u64) -> Mock {
        Mock(id, Duration::from_millis(ms), 0.into())
    }
    fn run(f: impl std::future::Future<Output = ()>) {
        tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap()
            .block_on(async {
                tokio::time::timeout(Duration::from_secs(3), f)
                    .await
                    .expect("scheduler stalled");
            });
    }
    #[test]
    fn fast_provider_publishes_before_slow_and_stop_cancels_both() {
        run(async {
            let r = Refresh::new(1, true);
            assert_eq!(r.delay().as_secs(), 30);
            let slow = mock("slow", 60000);
            let fast = mock("fast", 10);
            let limit = Duration::from_secs(60);
            let delivered = std::cell::Cell::new(false);
            tokio::join!(
                poll(
                    &r,
                    &slow,
                    limit,
                    || None,
                    |_, _| panic!("late result"),
                    |_| {}
                ),
                poll(
                    &r,
                    &fast,
                    limit,
                    || None,
                    |v, _| {
                        assert_eq!(v.unwrap().id, "fast");
                        delivered.set(true);
                        r.stop();
                    },
                    |_| {}
                )
            );
            assert!(delivered.get() && !r.active());
            assert_eq!(slow.2.load(Ordering::Relaxed), 1);
        });
    }
    #[test]
    fn burst_during_fetch_is_coalesced_but_next_idle_refresh_runs() {
        run(async {
            let r = Refresh::new(60, true);
            let p = mock("a", 15);
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            tokio::join!(
                poll(
                    &r,
                    &p,
                    Duration::from_secs(1),
                    || None,
                    |_, _| tx.send(()).unwrap(),
                    |_| {}
                ),
                async {
                    while !r.active() {
                        tokio::task::yield_now().await;
                    }
                    for _ in 0..50 {
                        r.request();
                    }
                    rx.recv().await.unwrap();
                    tokio::time::sleep(Duration::from_millis(25)).await;
                    assert_eq!(p.2.load(Ordering::Relaxed), 1);
                    r.request();
                    rx.recv().await.unwrap();
                    r.stop();
                }
            );
            assert_eq!(p.2.load(Ordering::Relaxed), 2);
        });
    }
    #[test]
    fn timeout_does_not_stop_peer_or_allow_retry_storm() {
        run(async {
            let r = Refresh::new(60, true);
            let p = mock("slow", 60000);
            let peer = mock("other", 60);
            let timed_out = std::cell::Cell::new(false);
            tokio::join!(
                poll(
                    &r,
                    &p,
                    Duration::from_millis(5),
                    || None,
                    |v, _| {
                        assert!(v.is_err());
                        timed_out.set(true);
                        r.request();
                    },
                    |_| {}
                ),
                poll(
                    &r,
                    &peer,
                    Duration::from_secs(1),
                    || None,
                    |v, _| {
                        assert!(v.is_ok());
                        r.stop();
                    },
                    |_| {}
                )
            );
            assert!(timed_out.get());
            assert_eq!(p.2.load(Ordering::Relaxed), 1);
        });
    }
    #[test]
    fn changed_scope_rejects_old_completion() {
        run(async {
            let r = Refresh::new(60, true);
            let scope = std::cell::Cell::new(Some("previous"));
            poll(
                &r,
                &mock("codex", 1),
                Duration::from_secs(1),
                || scope.replace(None).map(String::from),
                |reply, current| {
                    assert!(reply.is_err());
                    assert!(current.is_none());
                    r.stop();
                },
                |_| {},
            )
            .await;
        });
    }
    #[test]
    fn retry_floor_and_backoff_reset() {
        let mut b = Backoff::default();
        let now = chrono::DateTime::parse_from_rfc2822("Wed, 21 Oct 2015 07:27:00 GMT")
            .unwrap()
            .with_timezone(&chrono::Utc);
        for v in ["60", "Wed, 21 Oct 2015 07:28:00 GMT"] {
            assert_eq!(RetryAfter::parse(v, now).unwrap().0.as_secs(), 60);
        }
        assert!(RetryAfter::parse("-5", now).is_none());
        assert_eq!(
            b.next(true, Some(Duration::from_secs(420)))
                .unwrap()
                .as_secs(),
            420
        );
        assert_eq!(b.next(true, None).unwrap().as_secs(), 10);
        for _ in 0..12 {
            b.next(true, None);
        }
        assert_eq!(b.next(true, None).unwrap().as_secs(), 300);
        assert_eq!(b.next(false, None), None);
        assert_eq!(b.next(true, None).unwrap().as_secs(), 5);
    }
}

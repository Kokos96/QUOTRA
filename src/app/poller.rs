use super::*;
use std::time::Duration;

pub(super) fn spawn_poller(
    endpoint: Endpoint,
    quotas: Arc<RwLock<Vec<QuotaInfo>>>,
    writer: Writer,
    refresh: Arc<Refresh>,
) -> std::io::Result<std::thread::JoinHandle<()>> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    std::thread::Builder::new()
        .name("quota-poll".into())
        .spawn(move || {
            rt.block_on(async {
                let codex = CodexProvider::new();
                let agy = AntigravityProvider::new();
                let notify = |complete| {
                    endpoint.post(if complete {
                        WM_APP_DATA_UPDATED
                    } else {
                        WM_APP_REFRESHING
                    })
                };
                let publish = |provider: &dyn QuotaProvider,
                               result: anyhow::Result<QuotaInfo>,
                               scope: Option<String>| {
                    let mut current = quotas.write().unwrap_or_else(|p| p.into_inner());
                    let next = result.unwrap_or_else(|e| {
                        crate::runtime::failed_reading(
                            provider,
                            &current,
                            scope.as_deref(),
                            &e.to_string(),
                        )
                    });
                    // Completion order never changes the configured provider order.
                    current.retain(|q| q.id != provider.id());
                    let index = if provider.id() == "codex" {
                        0
                    } else {
                        current.len()
                    };
                    let record = (refresh.history_enabled.load(Ordering::Relaxed)
                        && next.status.has_fresh_data())
                    .then_some(index);
                    current.insert(index, next);
                    let cache = current.clone();
                    drop(current);
                    writer.submit(Job::Reading { cache, record });
                };
                tokio::join!(
                    crate::runtime::poll(
                        &refresh,
                        &codex,
                        Duration::from_secs(11),
                        CodexProvider::current_scope,
                        |r, s| publish(&codex, r, s),
                        notify
                    ),
                    crate::runtime::poll(
                        &refresh,
                        &agy,
                        Duration::from_secs(21),
                        || None,
                        |r, s| publish(&agy, r, s),
                        notify
                    )
                );
            });
        })
}

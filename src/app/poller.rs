use super::*;

pub(super) fn spawn_poller(
    endpoint: Endpoint,
    quotas: Arc<RwLock<Vec<QuotaInfo>>>,
    history: Arc<crate::history::HistoryStore>,
    refresh: Arc<Refresh>,
) {
    if std::thread::Builder::new()
        .name("quota-poll".into())
        .spawn(move || {
            let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                eprintln!("Poll runtime unavailable");
                return;
            };

            rt.block_on(async move {
                let providers: Vec<Box<dyn QuotaProvider>> = vec![
                    Box::new(CodexProvider::new()),
                    Box::new(AntigravityProvider::new()),
                ];

                while refresh.running() {
                    refresh.active.store(true, Ordering::Relaxed);
                    endpoint.post(WM_APP_DATA_UPDATED);

                    let previous = quotas.read().map(|g| g.clone()).unwrap_or_default();
                    let mut results = Vec::with_capacity(providers.len());

                    for p in &providers {
                        if !refresh.running() {
                            return;
                        }
                        match p.fetch_quota().await {
                            Ok(info) => results.push(info),
                            Err(e) => {
                                // Preserve last known valid windows as Stale instead of wiping them out
                                let scope = if p.id() == "codex" {
                                    CodexProvider::current_scope()
                                } else {
                                    None
                                };
                                results.push(crate::runtime::failed_reading(
                                    p.as_ref(),
                                    &previous,
                                    scope.as_deref(),
                                    &e.to_string(),
                                ));
                            }
                        }
                    }

                    if !refresh.running() {
                        return;
                    }
                    if AppConfig::save_cache(&results).is_err() {
                        eprintln!("Cache persistence failed");
                    }
                    if refresh.history_enabled.load(Ordering::Relaxed)
                        && UsageHistory::update(&history, |h| h.record_snapshot(&results)).is_err()
                    {
                        eprintln!("History persistence failed");
                    }
                    if let Ok(mut guard) = quotas.write() {
                        *guard = results;
                    }
                    refresh.active.store(false, Ordering::Relaxed);
                    endpoint.post(WM_APP_DATA_UPDATED);

                    tokio::select! {
                        _ = tokio::time::sleep(refresh.delay()) => {}
                        _ = refresh.wake.notified() => {}
                    }
                }
            });
        })
        .is_err()
    {
        eprintln!("Poll worker unavailable");
    }
}

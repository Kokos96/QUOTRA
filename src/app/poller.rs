use super::*;

pub(super) fn spawn_poller(
    pill_hwnd_raw: isize,
    quotas: Arc<RwLock<Vec<QuotaInfo>>>,
    history: Arc<crate::history::HistoryStore>,
    refresh_notify: Arc<Notify>,
    refresh_interval: Arc<AtomicU64>,
    history_enabled: Arc<AtomicBool>,
    refreshing: Arc<AtomicBool>,
) {
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");

        rt.block_on(async move {
            let providers: Vec<Box<dyn QuotaProvider>> = vec![
                Box::new(CodexProvider::new()),
                Box::new(AntigravityProvider::new()),
            ];

            loop {
                refreshing.store(true, Ordering::Relaxed);
                notify_ui(pill_hwnd_raw);

                let previous = quotas.read().map(|g| g.clone()).unwrap_or_default();
                let mut results = Vec::with_capacity(providers.len());

                for p in &providers {
                    match p.fetch_quota().await {
                        Ok(info) => results.push(info),
                        Err(e) => {
                            // Preserve last known valid windows as Stale instead of wiping them out
                            let scope = if p.id() == "codex" {
                                CodexProvider::current_scope()
                            } else {
                                None
                            };
                            if let Some(prev) = previous.iter().find(|q| {
                                q.id == p.id()
                                    && !q.windows.is_empty()
                                    && q.matches_scope(scope.as_deref())
                            }) {
                                let mut stale = prev.clone();
                                stale.status = AvailabilityStatus::Stale;
                                stale.status_note =
                                    Some(crate::privacy::sanitize_sensitive(&format!("{}", e)));
                                results.push(stale);
                            } else {
                                results.push(QuotaInfo {
                                    account_scope: None,
                                    id: p.id().to_string(),
                                    short_name: p.short_name().to_string(),
                                    provider_name: p.name().to_string(),
                                    plan: None,
                                    windows: Vec::new(),
                                    last_updated: chrono::Utc::now(),
                                    data_source: p.data_source().to_string(),
                                    status: AvailabilityStatus::Offline,
                                    status_note: Some(crate::privacy::sanitize_sensitive(
                                        &format!("{}", e),
                                    )),
                                });
                            }
                        }
                    }
                }

                AppConfig::save_cache(&results);
                if history_enabled.load(Ordering::Relaxed)
                    && UsageHistory::update(&history, |h| h.record_snapshot(&results)).is_err()
                {
                    eprintln!("History persistence failed");
                }
                if let Ok(mut guard) = quotas.write() {
                    *guard = results;
                }
                refreshing.store(false, Ordering::Relaxed);
                notify_ui(pill_hwnd_raw);

                let secs = refresh_interval.load(Ordering::Relaxed).max(30);
                tokio::select! {
                    _ = tokio::time::sleep(std::time::Duration::from_secs(secs)) => {}
                    _ = refresh_notify.notified() => {}
                }
            }
        });
    });
}

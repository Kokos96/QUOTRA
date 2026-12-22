//! One FIFO writer. Finish all accepted writes before releasing the instance mutex.
use super::*;
use crate::history::HistoryStore;
use std::sync::mpsc::{self, Sender};
pub(super) enum Job {
    Save(AppConfig),
    Reading {
        cache: Vec<QuotaInfo>,
        record: Option<usize>,
    },
    Clear,
    Csv,
    Backup(AppConfig),
}
#[derive(Clone)]
pub(super) struct Writer(Sender<Job>);
impl Writer {
    pub(super) fn submit(&self, job: Job) {
        if self.0.send(job).is_err() {
            eprintln!("Storage worker unavailable");
        }
    }
    pub(super) fn start(
        history: Arc<HistoryStore>,
        endpoint: Endpoint,
    ) -> std::io::Result<(Self, std::thread::JoinHandle<()>)> {
        let (tx, rx) = mpsc::channel();
        let worker = std::thread::Builder::new()
            .name("storage".into())
            .spawn(move || {
                for job in rx {
                    match job {
                        Job::Save(config) => {
                            if config.save().is_err() {
                                eprintln!("Configuration persistence failed");
                            }
                        }
                        Job::Reading { cache, record } => {
                            if AppConfig::save_cache(&cache).is_err() {
                                eprintln!("Cache persistence failed");
                            }
                            if let Some(i) = record {
                                if UsageHistory::update(&history, |h| {
                                    h.record_snapshot(&cache[i..=i])
                                })
                                .is_err()
                                {
                                    eprintln!("History persistence failed");
                                }
                            }
                        }
                        Job::Clear => {
                            if UsageHistory::update(&history, UsageHistory::clear).is_err() {
                                eprintln!("History clear failed");
                            }
                            endpoint.post(WM_APP_HISTORY);
                        }
                        Job::Csv => {
                            let copy = history.read().ok().map(|h| h.clone());
                            if copy
                                .and_then(|h| {
                                    h.export_csv(CodexProvider::current_scope().as_deref())
                                })
                                .is_some()
                            {
                                endpoint.post(WM_APP_CSV);
                            } else {
                                eprintln!("CSV export failed");
                            }
                        }
                        Job::Backup(config) => {
                            if config.export_backup().is_some() {
                                endpoint.post(WM_APP_BACKUP);
                            } else {
                                eprintln!("Backup export failed");
                            }
                        }
                    }
                }
            })?;
        Ok((Self(tx), worker))
    }
}

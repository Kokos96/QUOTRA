#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod providers;
mod ui;

use anyhow::Result;
use eframe::egui;
use providers::{antigravity::AntigravityProvider, codex::CodexProvider, QuotaInfo, QuotaProvider};
use std::sync::{Arc, RwLock};
use tokio::sync::Notify;
use tray_icon::{menu::MenuEvent, MouseButton, TrayIconEvent};
use ui::{popover::render_popover, tray::create_tray};

struct QuotraApp {
    quotas: Arc<RwLock<Vec<QuotaInfo>>>,
    refresh_notify: Arc<Notify>,
    tray_state: Option<ui::tray::TrayState>,
    visible: bool,
}

impl eframe::App for QuotraApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(tray) = &self.tray_state {
            while let Ok(event) = TrayIconEvent::receiver().try_recv() {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    ..
                } = event
                {
                    self.visible = !self.visible;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(self.visible));
                    if self.visible {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    }
                }
            }

            while let Ok(event) = MenuEvent::receiver().try_recv() {
                if event.id == tray.toggle_id {
                    self.visible = !self.visible;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(self.visible));
                } else if event.id == tray.refresh_id {
                    self.refresh_notify.notify_one();
                } else if event.id == tray.quit_id {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }

        if !self.visible {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
            return;
        }

        let mut on_refresh = false;
        let mut on_hide = false;
        let snapshot = self.quotas.read().map(|g| g.clone()).unwrap_or_default();

        render_popover(ctx, &snapshot, &mut on_refresh, &mut on_hide);

        if on_refresh {
            self.refresh_notify.notify_one();
        }
        if on_hide {
            self.visible = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }

        ctx.request_repaint_after(std::time::Duration::from_secs(1));
    }
}

fn spawn_poller(quotas: Arc<RwLock<Vec<QuotaInfo>>>, refresh_notify: Arc<Notify>) {
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("Failed to create tokio runtime");

        rt.block_on(async move {
            let providers: Vec<Box<dyn QuotaProvider>> = vec![
                Box::new(CodexProvider::new()),
                Box::new(AntigravityProvider::new()),
            ];

            loop {
                let mut results = Vec::with_capacity(providers.len());
                for p in &providers {
                    match p.fetch_quota().await {
                        Ok(info) => results.push(info),
                        Err(e) => results.push(QuotaInfo {
                            provider_name: p.name().to_string(),
                            remaining_percent: 0.0,
                            reset_at: None,
                            last_updated: chrono::Utc::now(),
                            status_note: Some(format!("Помилка: {}", e)),
                        }),
                    }
                }
                if let Ok(mut guard) = quotas.write() {
                    *guard = results;
                }

                tokio::select! {
                    _ = tokio::time::sleep(std::time::Duration::from_secs(180)) => {}
                    _ = refresh_notify.notified() => {}
                }
            }
        });
    });
}

fn main() -> Result<()> {
    let quotas = Arc::new(RwLock::new(Vec::new()));
    let refresh_notify = Arc::new(Notify::new());
    spawn_poller(quotas.clone(), refresh_notify.clone());

    let tray_state = create_tray().ok();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([300.0, 200.0])
            .with_decorations(false)
            .with_always_on_top()
            .with_transparent(true),
        ..Default::default()
    };

    eframe::run_native(
        "QUOTRA",
        options,
        Box::new(move |_cc| {
            Ok(Box::new(QuotraApp {
                quotas,
                refresh_notify,
                tray_state,
                visible: true,
            }))
        }),
    )
    .map_err(|e| anyhow::anyhow!("eframe error: {}", e))?;

    Ok(())
}

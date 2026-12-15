use crate::providers::QuotaInfo;
use chrono::{DateTime, Local, Utc};
use egui::{Color32, ProgressBar, RichText, Rounding, Stroke, Vec2};

pub fn format_reset_time(reset_at: Option<DateTime<Utc>>) -> String {
    let Some(dt) = reset_at else {
        return "—".to_string();
    };
    let now = Utc::now();
    if dt <= now {
        return "скидання зараз".to_string();
    }
    let diff = dt - now;
    let total_mins = diff.num_minutes();
    let hours = total_mins / 60;
    let mins = total_mins % 60;
    let local_dt: DateTime<Local> = dt.with_timezone(&Local);

    if hours > 0 {
        format!("через {}г {}хв ({})", hours, mins, local_dt.format("%H:%M"))
    } else {
        format!("через {}хв ({})", mins, local_dt.format("%H:%M"))
    }
}

pub fn render_popover(
    ctx: &egui::Context,
    quotas: &[QuotaInfo],
    on_refresh: &mut bool,
    on_hide: &mut bool,
) {
    let bg = Color32::from_rgb(24, 24, 28);
    let card_bg = Color32::from_rgb(34, 34, 40);
    let border = Color32::from_rgb(52, 52, 60);

    egui::CentralPanel::default()
        .frame(
            egui::Frame::none()
                .fill(bg)
                .stroke(Stroke::new(1.0, border))
                .rounding(Rounding::same(10.0))
                .inner_margin(egui::Margin::same(12.0)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("QUOTRA")
                        .size(14.0)
                        .strong()
                        .color(Color32::WHITE),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("✕").clicked() {
                        *on_hide = true;
                    }
                    if ui.small_button("↻").clicked() {
                        *on_refresh = true;
                    }
                });
            });

            ui.add_space(6.0);

            for q in quotas {
                egui::Frame::none()
                    .fill(card_bg)
                    .rounding(Rounding::same(8.0))
                    .inner_margin(egui::Margin::same(8.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(&q.provider_name)
                                    .size(13.0)
                                    .strong()
                                    .color(Color32::from_rgb(230, 230, 235)),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(format!("{:.0}%", q.remaining_percent))
                                            .size(13.0)
                                            .strong()
                                            .color(Color32::WHITE),
                                    );
                                },
                            );
                        });

                        let frac = (q.remaining_percent / 100.0).clamp(0.0, 1.0);
                        let bar_color = if frac > 0.5 {
                            Color32::from_rgb(72, 199, 142)
                        } else if frac > 0.2 {
                            Color32::from_rgb(245, 180, 65)
                        } else {
                            Color32::from_rgb(235, 87, 87)
                        };

                        ui.add_space(4.0);
                        ui.add_sized(
                            Vec2::new(ui.available_width(), 5.0),
                            ProgressBar::new(frac).fill(bar_color),
                        );
                        ui.add_space(4.0);

                        let sub_text = if let Some(note) = &q.status_note {
                            note.clone()
                        } else {
                            format!("Скидання: {}", format_reset_time(q.reset_at))
                        };
                        ui.label(
                            RichText::new(sub_text)
                                .size(11.0)
                                .color(Color32::from_rgb(155, 155, 165)),
                        );
                    });
                ui.add_space(6.0);
            }
        });
}

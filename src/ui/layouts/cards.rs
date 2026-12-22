use super::*;

// 10. PURE / PAPER (Frameless ultra-clean hairline rows, zero card boxes!)
#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn render_pure(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    palette: &ThemePalette,
    hover_action: Option<&FlyoutAction>,
    layout: &mut FlyoutLayout,
    pad: f32,
    mut y: f32,
    content_w: f32,
    s: f32,
) {
    for q in quotas {
        let ch = if q.windows.is_empty() {
            54.0 * s
        } else {
            (34.0 + 48.0 + (q.windows.len().saturating_sub(1) as f32) * 44.0) * s
        };
        let action = FlyoutAction::OpenProvider(q.id.clone());
        if hover_action == Some(&action) {
            fill_rounded_rect(
                pixmap,
                pad - 4.0 * s,
                y,
                content_w + 8.0 * s,
                ch,
                6.0 * s,
                palette.hover,
            );
        }

        let mut cy = y + 6.0 * s;
        renderer.draw_provider_brand(
            pixmap,
            ProviderIcon::from_id(&q.id),
            pad + 7.5 * s,
            cy + 8.0 * s,
            15.0 * s,
            palette.text_primary,
        );
        renderer.draw_text(
            pixmap,
            &q.provider_name,
            pad + 22.0 * s,
            cy,
            14.0 * s,
            palette.text_primary,
            true,
        );
        cy += 24.0 * s;

        for (idx, win) in q.windows.iter().enumerate() {
            let col = palette.level_color(QuotaLevel::from_remaining(Some(win.remaining_percent)));
            renderer.draw_text(
                pixmap,
                &win.label,
                pad,
                cy,
                11.5 * s,
                palette.text_secondary,
                false,
            );
            let ptxt = format!("{:.0}%", win.remaining_percent);
            let sz = if idx == 0 { 18.0 * s } else { 13.0 * s };
            let pw = renderer.measure_text(&ptxt, sz, true);
            renderer.draw_text(
                pixmap,
                &ptxt,
                pad + content_w - pw,
                cy - 2.0 * s,
                sz,
                palette.text_primary,
                true,
            );
            cy += if idx == 0 { 20.0 * s } else { 16.0 * s };
            render_styled_bar(
                pixmap,
                BarKind::Hairline,
                pad,
                cy,
                content_w,
                win.remaining_percent / 100.0,
                col,
                palette.track_bg,
                s,
            );
            cy += 8.0 * s;
            renderer.draw_text(
                pixmap,
                &format!("Скидання: {}", format_reset_time(win.reset_at)),
                pad,
                cy,
                10.5 * s,
                palette.text_muted,
                false,
            );
            cy += 18.0 * s;
        }

        stroke_line(
            pixmap,
            pad,
            y + ch,
            pad + content_w,
            y + ch,
            1.0,
            palette.border_subtle,
        );
        layout.buttons.push((
            RectF {
                x: pad,
                y,
                w: content_w,
                h: ch,
            },
            action,
        ));
        y += ch + 8.0 * s;
    }
}

// 11. FLUENT / LIQUID / GRAPHITE / ISLAND / CAPSULE / AMBIENT (Standard cards)
#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn render_fluent_cards(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    preset: StylePreset,
    palette: &ThemePalette,
    hover_action: Option<&FlyoutAction>,
    layout: &mut FlyoutLayout,
    pad: f32,
    mut y: f32,
    content_w: f32,
    s: f32,
) {
    if preset == StylePreset::Capsule {
        for q in quotas {
            let ch = 60.0 * s;
            let action = FlyoutAction::OpenProvider(q.id.clone());
            let hovered = hover_action == Some(&action);
            let cap_r = ch * 0.48;
            fill_rounded_rect(
                pixmap,
                pad,
                y,
                content_w,
                ch,
                cap_r,
                if hovered {
                    palette.hover
                } else {
                    palette.surface
                },
            );
            stroke_rounded_rect(
                pixmap,
                pad,
                y,
                content_w,
                ch,
                cap_r,
                1.1,
                if hovered {
                    palette.border
                } else {
                    palette.border_subtle
                },
            );

            let w0 = q.primary_5h_window();
            let p5 = w0.map(|w| w.remaining_percent);
            let pwk = q.weekly_window().map(|w| w.remaining_percent);
            let col = palette.level_color(QuotaLevel::from_remaining(p5));

            // Left circular icon badge
            fill_circle(
                pixmap,
                pad + 26.0 * s,
                y + ch * 0.5,
                15.0 * s,
                palette.badge_bg,
            );
            renderer.draw_provider_brand(
                pixmap,
                ProviderIcon::from_id(&q.id),
                pad + 26.0 * s,
                y + ch * 0.5,
                17.0 * s,
                palette.text_primary,
            );

            let tx = pad + 48.0 * s;
            renderer.draw_text(
                pixmap,
                &q.provider_name,
                tx,
                y + 11.0 * s,
                13.5 * s,
                palette.text_primary,
                true,
            );
            let rst = w0
                .map(|w| short_reset(w.reset_at))
                .unwrap_or_else(|| "—".into());
            let sub = match pwk {
                Some(w) => format!("5г · {}  ·  Тиж {:.0}%", rst, w),
                None => format!("5г · {}", rst),
            };
            renderer.draw_text(
                pixmap,
                &sub,
                tx,
                y + 30.0 * s,
                10.5 * s,
                palette.text_muted,
                false,
            );

            // Right pill badge with %
            let ptxt = p5
                .map(|v| format!("{:.0}%", v))
                .unwrap_or_else(|| "—".into());
            let pw = renderer.measure_text(&ptxt, 16.0 * s, true);
            let pill_w = (pw + 20.0 * s).max(56.0 * s);
            let pill_h = 30.0 * s;
            let px = pad + content_w - pill_w - 14.0 * s;
            let py = y + (ch - pill_h) * 0.5;
            fill_rounded_rect(
                pixmap,
                px,
                py,
                pill_w,
                pill_h,
                pill_h * 0.5,
                palette.badge_bg,
            );
            stroke_rounded_rect(pixmap, px, py, pill_w, pill_h, pill_h * 0.5, 1.2, col);
            renderer.draw_text(
                pixmap,
                &ptxt,
                px + (pill_w - pw) * 0.5,
                py + 5.5 * s,
                16.0 * s,
                col,
                true,
            );

            layout.buttons.push((
                RectF {
                    x: pad,
                    y,
                    w: content_w,
                    h: ch,
                },
                action,
            ));
            y += ch + 8.0 * s;
        }
        return;
    }

    let card_r = (preset.panel_radius() - 2.0).max(4.0) * s;
    let is_serif = preset == StylePreset::Paper;
    let is_liquid = preset == StylePreset::Liquid;
    let is_ambient = preset == StylePreset::Ambient;
    for q in quotas {
        let card_h = if q.windows.is_empty() {
            62.0 * s
        } else {
            (38.0 + 50.0 + ((q.windows.len().saturating_sub(1)) as f32) * 46.0 + 4.0) * s
        };
        let card_rect = RectF {
            x: pad,
            y,
            w: content_w,
            h: card_h,
        };
        let action = FlyoutAction::OpenProvider(q.id.clone());
        let hovered = hover_action == Some(&action);

        fill_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            card_h,
            card_r,
            if hovered {
                palette.hover
            } else {
                palette.surface
            },
        );
        stroke_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            card_h,
            card_r,
            1.0,
            if hovered {
                palette.border
            } else {
                palette.border_subtle
            },
        );

        if is_liquid {
            // Specular glass top edge highlight
            let hi = if palette.is_dark {
                Color::from_rgba8(255, 255, 255, 48)
            } else {
                Color::from_rgba8(255, 255, 255, 180)
            };
            stroke_line(
                pixmap,
                pad + card_r,
                y + 1.2,
                pad + content_w - card_r,
                y + 1.2,
                1.2 * s,
                hi,
            );
        } else if is_ambient {
            // Soft ambient vertical glow bar along left edge
            let aura = palette.level_color(q.level());
            fill_rounded_rect(
                pixmap,
                pad + 3.0 * s,
                y + 10.0 * s,
                3.2 * s,
                card_h - 20.0 * s,
                1.6 * s,
                aura,
            );
        }

        let cx = pad + 12.0 * s;
        let cw = content_w - 24.0 * s;
        let mut cy = y + 11.0 * s;

        renderer.draw_provider_brand(
            pixmap,
            ProviderIcon::from_id(&q.id),
            cx + 8.0 * s,
            cy + 9.0 * s,
            16.0 * s,
            palette.text_primary,
        );
        let name_x = cx + 23.0 * s;
        let name_w = if is_serif {
            renderer.draw_serif(
                pixmap,
                &q.provider_name,
                name_x,
                cy,
                14.5 * s,
                palette.text_primary,
                true,
            );
            renderer.measure_serif(&q.provider_name, 14.5 * s, true)
        } else {
            renderer.draw_text(
                pixmap,
                &q.provider_name,
                name_x,
                cy,
                14.5 * s,
                palette.text_primary,
                true,
            );
            renderer.measure_text(&q.provider_name, 14.5 * s, true)
        };
        if let Some(plan) = &q.plan {
            let bx = name_x + name_w + 7.0 * s;
            let pw = renderer.measure_text(plan, 10.5 * s, true) + 10.0 * s;
            fill_rounded_rect(
                pixmap,
                bx,
                cy + 2.0 * s,
                pw,
                16.0 * s,
                radius::XS * s,
                palette.badge_bg,
            );
            renderer.draw_text(
                pixmap,
                plan,
                bx + 5.0 * s,
                cy + 3.0 * s,
                10.5 * s,
                palette.text_secondary,
                true,
            );
        }

        let chev_cx = cx + cw - 5.0 * s;
        draw_vector_icon(
            pixmap,
            VectorIcon::ChevronRight,
            chev_cx,
            cy + 9.0 * s,
            11.0 * s,
            palette.text_muted,
        );
        let status_str = q.status.label_uk();
        let sw = renderer.measure_text(status_str, 11.0 * s, false);
        let status_x = chev_cx - 12.0 * s - sw;
        let status_color = if q.status.is_problem() {
            palette.critical
        } else if q.status == crate::providers::AvailabilityStatus::Stale {
            palette.warning
        } else if q.status.has_fresh_data() {
            palette.success
        } else {
            palette.text_muted
        };
        fill_circle(
            pixmap,
            status_x - 6.5 * s,
            cy + 9.0 * s,
            2.5 * s,
            status_color,
        );
        renderer.draw_text(
            pixmap,
            status_str,
            status_x,
            cy + 2.5 * s,
            11.0 * s,
            palette.text_muted,
            false,
        );

        cy += 27.0 * s;

        if q.windows.is_empty() {
            let note = q
                .status_note
                .as_deref()
                .unwrap_or("Дані про квоти недоступні");
            renderer.draw_text_ellipsis(
                pixmap,
                note,
                cx,
                cy,
                cw,
                11.5 * s,
                if q.status.is_problem() {
                    palette.critical
                } else {
                    palette.text_muted
                },
                false,
            );
        } else {
            for (idx, win) in q.windows.iter().enumerate() {
                let bar_col =
                    palette.level_color(QuotaLevel::from_remaining(Some(win.remaining_percent)));
                if idx == 0 {
                    if is_serif {
                        renderer.draw_serif(
                            pixmap,
                            &win.label,
                            cx,
                            cy + 3.0 * s,
                            12.0 * s,
                            palette.text_secondary,
                            false,
                        );
                    } else {
                        renderer.draw_text(
                            pixmap,
                            &win.label,
                            cx,
                            cy + 3.0 * s,
                            12.0 * s,
                            palette.text_secondary,
                            false,
                        );
                    }
                    let pct_str = format!("{:.0}%", win.remaining_percent);
                    if is_serif {
                        let pct_w = renderer.measure_serif(&pct_str, 20.0 * s, true);
                        renderer.draw_serif(
                            pixmap,
                            &pct_str,
                            cx + cw - pct_w,
                            cy - 3.5 * s,
                            20.0 * s,
                            palette.text_primary,
                            true,
                        );
                    } else {
                        let pct_w = renderer.measure_text(&pct_str, 20.0 * s, true);
                        renderer.draw_text(
                            pixmap,
                            &pct_str,
                            cx + cw - pct_w,
                            cy - 3.5 * s,
                            20.0 * s,
                            palette.text_primary,
                            true,
                        );
                    }
                    cy += 21.0 * s;
                } else {
                    if is_serif {
                        renderer.draw_serif(
                            pixmap,
                            &win.label,
                            cx,
                            cy,
                            11.5 * s,
                            palette.text_secondary,
                            false,
                        );
                    } else {
                        renderer.draw_text(
                            pixmap,
                            &win.label,
                            cx,
                            cy,
                            11.5 * s,
                            palette.text_secondary,
                            false,
                        );
                    }
                    let pct_str = format!("{:.0}%", win.remaining_percent);
                    if is_serif {
                        let pct_w = renderer.measure_serif(&pct_str, 13.0 * s, true);
                        renderer.draw_serif(
                            pixmap,
                            &pct_str,
                            cx + cw - pct_w,
                            cy - 1.0 * s,
                            13.0 * s,
                            palette.text_primary,
                            true,
                        );
                    } else {
                        let pct_w = renderer.measure_text(&pct_str, 13.0 * s, true);
                        renderer.draw_text(
                            pixmap,
                            &pct_str,
                            cx + cw - pct_w,
                            cy - 1.0 * s,
                            13.0 * s,
                            palette.text_primary,
                            true,
                        );
                    }
                    cy += 17.0 * s;
                }

                render_styled_bar(
                    pixmap,
                    preset.bar_kind(),
                    cx,
                    cy,
                    cw,
                    win.remaining_percent / 100.0,
                    bar_col,
                    palette.track_bg,
                    s,
                );
                cy += 9.0 * s;
                if is_serif {
                    renderer.draw_serif(
                        pixmap,
                        &format!("Скидання: {}", format_reset_time(win.reset_at)),
                        cx,
                        cy,
                        10.8 * s,
                        palette.text_muted,
                        false,
                    );
                } else {
                    renderer.draw_text(
                        pixmap,
                        &format!("Скидання: {}", format_reset_time(win.reset_at)),
                        cx,
                        cy,
                        11.0 * s,
                        palette.text_muted,
                        false,
                    );
                }
                cy += 20.0 * s;
            }
        }

        layout.buttons.push((card_rect, action));
        y += card_h + space::SM * s;
    }
}

use super::*;

#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn render_settings(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    config: &AppConfig,
    tab: SettingsTab,
    palette: &ThemePalette,
    hover_action: Option<&FlyoutAction>,
    pressed_action: Option<&FlyoutAction>,
    update_state: &UpdateState,
    backup_note: Option<&str>,
    layout: &mut FlyoutLayout,
    pad: f32,
    mut y: f32,
    content_w: f32,
    hf: f32,
    s: f32,
) {
    let _ = pressed_action;
    let t = tr(config.language);
    let uk = config.language == crate::i18n::Lang::Uk;
    let row_h = 34.0 * s;
    let gap = 6.0 * s;
    let half_w = (content_w - gap) * 0.5;
    let third_w = (content_w - gap * 2.0) / 3.0;

    // 4-Tab Segmented Navigation Bar (Appearance | Taskbar | Data | System)
    let tab_h = 28.0 * s;
    fill_rounded_rect(
        pixmap,
        pad,
        y,
        content_w,
        tab_h,
        radius::SM * s,
        palette.surface,
    );
    stroke_rounded_rect(
        pixmap,
        pad,
        y,
        content_w,
        tab_h,
        radius::SM * s,
        1.0,
        palette.border_subtle,
    );
    let tabs = [
        (SettingsTab::Appearance, if uk { "Вигляд" } else { "Style" }),
        (SettingsTab::Taskbar, if uk { "Таскбар" } else { "Taskbar" }),
        (SettingsTab::Data, if uk { "Дані" } else { "Data" }),
        (SettingsTab::System, if uk { "Система" } else { "System" }),
    ];
    let tab_w = (content_w - 6.0 * s) / 4.0;
    for (i, (tb, label)) in tabs.iter().enumerate() {
        let tx = pad + 3.0 * s + i as f32 * tab_w;
        let tr_rect = RectF {
            x: tx,
            y: y + 3.0 * s,
            w: tab_w,
            h: tab_h - 6.0 * s,
        };
        let act = FlyoutAction::SettingsTab(*tb);
        let active = tab == *tb;
        let hov = hover_action == Some(&act);
        if active || hov {
            fill_rounded_rect(
                pixmap,
                tr_rect.x,
                tr_rect.y,
                tr_rect.w,
                tr_rect.h,
                radius::XS * s,
                if active {
                    palette.accent_bg
                } else {
                    palette.hover
                },
            );
        }
        let lw = renderer.measure_text(label, 11.0 * s, active);
        renderer.draw_text(
            pixmap,
            label,
            tr_rect.x + (tr_rect.w - lw) * 0.5,
            tr_rect.y + 4.0 * s,
            11.0 * s,
            if active {
                palette.text_primary
            } else {
                palette.text_secondary
            },
            active,
        );
        layout.buttons.push((tr_rect, act));
    }
    y += tab_h + 12.0 * s;

    match tab {
        SettingsTab::Appearance => {
            let r_style = RectF {
                x: pad,
                y,
                w: content_w,
                h: row_h,
            };
            draw_value_row(
                pixmap,
                renderer,
                r_style,
                t.style_row,
                &format!("{}  ›", config.style_preset.label()),
                palette,
                s,
                hover_action == Some(&FlyoutAction::OpenStylePicker),
            );
            layout
                .buttons
                .push((r_style, FlyoutAction::OpenStylePicker));
            y += row_h + 6.0 * s;

            let r_theme = RectF {
                x: pad,
                y,
                w: content_w,
                h: row_h,
            };
            let theme_lbl = match config.theme_mode {
                ThemeMode::System => t.theme_system,
                ThemeMode::Dark => t.theme_dark,
                ThemeMode::Light => t.theme_light,
            };
            draw_value_row(
                pixmap,
                renderer,
                r_theme,
                t.theme_row,
                theme_lbl,
                palette,
                s,
                hover_action == Some(&FlyoutAction::CycleTheme),
            );
            layout.buttons.push((r_theme, FlyoutAction::CycleTheme));
            y += row_h + 6.0 * s;

            let r_acc = RectF {
                x: pad,
                y,
                w: half_w,
                h: row_h,
            };
            draw_value_row(
                pixmap,
                renderer,
                r_acc,
                t.accent_row,
                config.accent_override.label_uk(),
                palette,
                s,
                hover_action == Some(&FlyoutAction::CycleAccent),
            );
            layout.buttons.push((r_acc, FlyoutAction::CycleAccent));

            let r_rad = RectF {
                x: pad + half_w + gap,
                y,
                w: half_w,
                h: row_h,
            };
            draw_value_row(
                pixmap,
                renderer,
                r_rad,
                t.radius_row,
                config.radius_override.label_uk(),
                palette,
                s,
                hover_action == Some(&FlyoutAction::CycleRadius),
            );
            layout.buttons.push((r_rad, FlyoutAction::CycleRadius));
            y += row_h + 6.0 * s;

            let r_op = RectF {
                x: pad,
                y,
                w: half_w,
                h: row_h,
            };
            draw_value_row(
                pixmap,
                renderer,
                r_op,
                if uk {
                    "Прозорість"
                } else {
                    "Opacity"
                },
                &format!("{}%", config.panel_opacity),
                palette,
                s,
                hover_action == Some(&FlyoutAction::CyclePanelOpacity),
            );
            layout.buttons.push((r_op, FlyoutAction::CyclePanelOpacity));

            let r_bold = RectF {
                x: pad + half_w + gap,
                y,
                w: half_w,
                h: row_h,
            };
            draw_toggle_row(
                pixmap,
                renderer,
                r_bold,
                if uk {
                    "Жирні цифри"
                } else {
                    "Bold %"
                },
                config.bold_numbers,
                palette,
                s,
                hover_action == Some(&FlyoutAction::ToggleBoldNumbers),
            );
            layout
                .buttons
                .push((r_bold, FlyoutAction::ToggleBoldNumbers));
        }
        SettingsTab::Taskbar => {
            let r_mode = RectF {
                x: pad,
                y,
                w: content_w,
                h: row_h,
            };
            draw_value_row(
                pixmap,
                renderer,
                r_mode,
                t.taskbar_mode,
                config.display_mode.label_uk(),
                palette,
                s,
                hover_action == Some(&FlyoutAction::CycleDisplayMode),
            );
            layout
                .buttons
                .push((r_mode, FlyoutAction::CycleDisplayMode));
            y += row_h + 6.0 * s;

            // Offset row with - / value (click to reset 0) / +
            fill_rounded_rect(
                pixmap,
                pad,
                y,
                content_w,
                row_h,
                radius::SM * s,
                palette.surface,
            );
            stroke_rounded_rect(
                pixmap,
                pad,
                y,
                content_w,
                row_h,
                radius::SM * s,
                1.0,
                palette.border_subtle,
            );
            renderer.draw_text(
                pixmap,
                t.offset_row,
                pad + 12.0 * s,
                y + 9.5 * s,
                12.2 * s,
                palette.text_primary,
                false,
            );
            let bsz = 22.0 * s;
            let plus_r = RectF {
                x: pad + content_w - 8.0 * s - bsz,
                y: y + (row_h - bsz) * 0.5,
                w: bsz,
                h: bsz,
            };
            let minus_r = RectF {
                x: plus_r.x - 46.0 * s - bsz,
                y: plus_r.y,
                w: bsz,
                h: bsz,
            };
            let reset_r = RectF {
                x: minus_r.x + bsz,
                y: plus_r.y,
                w: 46.0 * s,
                h: bsz,
            };
            draw_vec_button(
                pixmap,
                renderer,
                minus_r,
                VectorIcon::Minus,
                palette,
                s,
                hover_action == Some(&FlyoutAction::OffsetMinus),
                false,
            );
            draw_vec_button(
                pixmap,
                renderer,
                plus_r,
                VectorIcon::Plus,
                palette,
                s,
                hover_action == Some(&FlyoutAction::OffsetPlus),
                false,
            );
            let off_txt = format!("{}px", config.x_offset);
            let ow = renderer.measure_text(&off_txt, 11.5 * s, true);
            renderer.draw_text(
                pixmap,
                &off_txt,
                reset_r.x + (reset_r.w - ow) * 0.5,
                y + 10.0 * s,
                11.5 * s,
                palette.text_secondary,
                true,
            );
            layout.buttons.push((minus_r, FlyoutAction::OffsetMinus));
            layout.buttons.push((reset_r, FlyoutAction::OffsetReset));
            layout.buttons.push((plus_r, FlyoutAction::OffsetPlus));
            y += row_h + 6.0 * s;

            let r_qv = RectF {
                x: pad,
                y,
                w: content_w,
                h: row_h,
            };
            draw_toggle_row(
                pixmap,
                renderer,
                r_qv,
                if uk {
                    "Quick View при наведенні"
                } else {
                    "Quick View on Hover"
                },
                config.quickview_enabled,
                palette,
                s,
                hover_action == Some(&FlyoutAction::ToggleQuickView),
            );
            layout.buttons.push((r_qv, FlyoutAction::ToggleQuickView));
            y += row_h + 10.0 * s;

            renderer.draw_text(
                pixmap,
                t.providers_sec,
                pad + 2.0 * s,
                y,
                9.8 * s,
                palette.text_muted,
                true,
            );
            y += 15.0 * s;

            let r_cdx = RectF {
                x: pad,
                y,
                w: third_w,
                h: row_h,
            };
            let act_cdx = FlyoutAction::ToggleProvider("codex".into());
            draw_compact_chip(
                pixmap,
                renderer,
                r_cdx,
                if config.show_codex {
                    "Codex · On"
                } else {
                    "Codex · Off"
                },
                config.show_codex,
                palette,
                s,
                hover_action == Some(&act_cdx),
            );
            layout.buttons.push((r_cdx, act_cdx));

            let r_agy = RectF {
                x: pad + third_w + gap,
                y,
                w: third_w,
                h: row_h,
            };
            let act_agy = FlyoutAction::ToggleProvider("antigravity".into());
            draw_compact_chip(
                pixmap,
                renderer,
                r_agy,
                if config.show_antigravity {
                    "AGY · On"
                } else {
                    "AGY · Off"
                },
                config.show_antigravity,
                palette,
                s,
                hover_action == Some(&act_agy),
            );
            layout.buttons.push((r_agy, act_agy));

            let r_swap = RectF {
                x: pad + (third_w + gap) * 2.0,
                y,
                w: third_w,
                h: row_h,
            };
            draw_compact_chip(
                pixmap,
                renderer,
                r_swap,
                if config.swap_providers {
                    "AGY → CDX"
                } else {
                    "CDX → AGY"
                },
                false,
                palette,
                s,
                hover_action == Some(&FlyoutAction::SwapProviders),
            );
            layout.buttons.push((r_swap, FlyoutAction::SwapProviders));
        }
        SettingsTab::Data => {
            let r_int = RectF {
                x: pad,
                y,
                w: content_w,
                h: row_h,
            };
            draw_value_row(
                pixmap,
                renderer,
                r_int,
                t.refresh_interval,
                &format!(
                    "{} {}",
                    config.refresh_interval_secs / 60,
                    if uk { "хв" } else { "min" }
                ),
                palette,
                s,
                hover_action == Some(&FlyoutAction::CycleInterval),
            );
            layout.buttons.push((r_int, FlyoutAction::CycleInterval));
            y += row_h + 6.0 * s;

            let r_notif = RectF {
                x: pad,
                y,
                w: half_w,
                h: row_h,
            };
            draw_toggle_row(
                pixmap,
                renderer,
                r_notif,
                if uk { "Тости 20/10%" } else { "Toasts" },
                config.notifications_enabled,
                palette,
                s,
                hover_action == Some(&FlyoutAction::ToggleNotifications),
            );
            layout
                .buttons
                .push((r_notif, FlyoutAction::ToggleNotifications));

            let r_dnd = RectF {
                x: pad + half_w + gap,
                y,
                w: half_w,
                h: row_h,
            };
            draw_toggle_row(
                pixmap,
                renderer,
                r_dnd,
                if uk {
                    "Тихий режим"
                } else {
                    "Quiet DND"
                },
                config.quiet_mode,
                palette,
                s,
                hover_action == Some(&FlyoutAction::ToggleQuietMode),
            );
            layout.buttons.push((r_dnd, FlyoutAction::ToggleQuietMode));
            y += row_h + 6.0 * s;

            let r_hist = RectF {
                x: pad,
                y,
                w: content_w,
                h: row_h,
            };
            draw_toggle_row(
                pixmap,
                renderer,
                r_hist,
                t.history_collect,
                config.history_enabled,
                palette,
                s,
                hover_action == Some(&FlyoutAction::ToggleHistory),
            );
            layout.buttons.push((r_hist, FlyoutAction::ToggleHistory));
            y += row_h + 6.0 * s;

            let r_csv = RectF {
                x: pad,
                y,
                w: half_w,
                h: row_h,
            };
            draw_compact_chip(
                pixmap,
                renderer,
                r_csv,
                if uk {
                    "Експорт CSV"
                } else {
                    "Export CSV"
                },
                false,
                palette,
                s,
                hover_action == Some(&FlyoutAction::ExportHistoryCsv),
            );
            layout.buttons.push((r_csv, FlyoutAction::ExportHistoryCsv));

            let r_clear = RectF {
                x: pad + half_w + gap,
                y,
                w: half_w,
                h: row_h,
            };
            draw_compact_chip(
                pixmap,
                renderer,
                r_clear,
                if uk {
                    "Очистити історію"
                } else {
                    "Clear History"
                },
                false,
                palette,
                s,
                hover_action == Some(&FlyoutAction::ClearHistory),
            );
            layout.buttons.push((r_clear, FlyoutAction::ClearHistory));
        }
        SettingsTab::System => {
            let r_auto = RectF {
                x: pad,
                y,
                w: content_w,
                h: row_h,
            };
            draw_toggle_row(
                pixmap,
                renderer,
                r_auto,
                t.autostart,
                config.autostart,
                palette,
                s,
                hover_action == Some(&FlyoutAction::ToggleAutostart),
            );
            layout.buttons.push((r_auto, FlyoutAction::ToggleAutostart));
            y += row_h + 6.0 * s;

            let r_lang = RectF {
                x: pad,
                y,
                w: half_w,
                h: row_h,
            };
            draw_value_row(
                pixmap,
                renderer,
                r_lang,
                if uk { "Мова" } else { "Lang" },
                config.language.label(),
                palette,
                s,
                hover_action == Some(&FlyoutAction::CycleLanguage),
            );
            layout.buttons.push((r_lang, FlyoutAction::CycleLanguage));

            let r_hk = RectF {
                x: pad + half_w + gap,
                y,
                w: half_w,
                h: row_h,
            };
            draw_toggle_row(
                pixmap,
                renderer,
                r_hk,
                "Ctrl+Shift+Q",
                config.hotkey_enabled,
                palette,
                s,
                hover_action == Some(&FlyoutAction::ToggleHotkey),
            );
            layout.buttons.push((r_hk, FlyoutAction::ToggleHotkey));
            y += row_h + 6.0 * s;

            let upd_lbl = match update_state {
                UpdateState::Idle => if uk { "Оновлення" } else { "Updates" }.to_string(),
                UpdateState::Checking => "...".to_string(),
                UpdateState::UpToDate => if uk { "Актуально" } else { "Latest" }.to_string(),
                UpdateState::NoReleases => if uk {
                    "Немає релізів"
                } else {
                    "No releases"
                }
                .to_string(),
                UpdateState::RateLimited => if uk { "Ліміт API" } else { "Rate limit" }.to_string(),
                UpdateState::Available(v) => format!("v{} ›", v),
                UpdateState::Failed => if uk { "Помилка" } else { "Retry" }.to_string(),
            };
            let r_upd = RectF {
                x: pad,
                y,
                w: third_w,
                h: row_h,
            };
            draw_compact_chip(
                pixmap,
                renderer,
                r_upd,
                &upd_lbl,
                matches!(update_state, UpdateState::Available(_)),
                palette,
                s,
                hover_action == Some(&FlyoutAction::CheckUpdates),
            );
            layout.buttons.push((r_upd, FlyoutAction::CheckUpdates));

            let r_bak = RectF {
                x: pad + third_w + gap,
                y,
                w: third_w,
                h: row_h,
            };
            draw_compact_chip(
                pixmap,
                renderer,
                r_bak,
                t.backup_btn,
                false,
                palette,
                s,
                hover_action == Some(&FlyoutAction::ExportBackup),
            );
            layout.buttons.push((r_bak, FlyoutAction::ExportBackup));

            let r_rst = RectF {
                x: pad + (third_w + gap) * 2.0,
                y,
                w: third_w,
                h: row_h,
            };
            draw_compact_chip(
                pixmap,
                renderer,
                r_rst,
                if uk { "Скинути" } else { "Reset" },
                false,
                palette,
                s,
                hover_action == Some(&FlyoutAction::ResetSettings),
            );
            layout.buttons.push((r_rst, FlyoutAction::ResetSettings));
            y += row_h + 6.0 * s;

            let r_repo = RectF {
                x: pad,
                y,
                w: content_w,
                h: row_h,
            };
            draw_value_row(
                pixmap,
                renderer,
                r_repo,
                "GitHub",
                "Kokos96/QUOTRA ›",
                palette,
                s,
                hover_action == Some(&FlyoutAction::OpenRepo),
            );
            layout.buttons.push((r_repo, FlyoutAction::OpenRepo));
        }
    }

    // Compact footer: version / status note left + subtle secondary Quit action right
    stroke_line(
        pixmap,
        pad,
        hf - 34.0 * s,
        pad + content_w,
        hf - 34.0 * s,
        1.0,
        palette.border_subtle,
    );
    let default_ver = format!("QUOTRA v{} · MIT", crate::updater::CURRENT_VERSION);
    let foot_left = backup_note.unwrap_or(&default_ver);
    renderer.draw_text(
        pixmap,
        foot_left,
        pad,
        hf - 24.0 * s,
        10.8 * s,
        if backup_note.is_some() {
            palette.success
        } else {
            palette.text_muted
        },
        false,
    );

    let quit_txt = t.quit_btn;
    let qw = renderer.measure_text(quit_txt, 11.5 * s, true);
    let quit_rect = RectF {
        x: pad + content_w - qw - 14.0 * s,
        y: hf - 29.0 * s,
        w: qw + 14.0 * s,
        h: 22.0 * s,
    };
    let q_hov = hover_action == Some(&FlyoutAction::Quit);
    if q_hov {
        fill_rounded_rect(
            pixmap,
            quit_rect.x,
            quit_rect.y,
            quit_rect.w,
            quit_rect.h,
            radius::XS * s,
            palette.critical_bg,
        );
    }
    renderer.draw_text(
        pixmap,
        quit_txt,
        quit_rect.x + 7.0 * s,
        quit_rect.y + 4.5 * s,
        11.5 * s,
        if q_hov {
            palette.critical
        } else {
            palette.text_muted
        },
        true,
    );
    layout.buttons.push((quit_rect, FlyoutAction::Quit));
}

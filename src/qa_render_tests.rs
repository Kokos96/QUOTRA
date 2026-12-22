use crate::config::{AppConfig, DisplayMode};
use crate::history::{HistorySample, UsageHistory};
use crate::providers::{AvailabilityStatus, QuotaInfo, QuotaWindow};
use crate::ui::flyout::{render_flyout_pixmap, FlyoutView};
use crate::ui::render::Renderer;
use crate::ui::taskbar::{measure_pill_width_dip, render_taskbar_pixmap, PillInteraction};
use crate::ui::theme::ThemePalette;
use chrono::{Duration, Utc};

fn sample_quotas(codex_primary_pct: f32) -> Vec<QuotaInfo> {
    vec![
        QuotaInfo {
            account_scope: Some("sample".into()),
            id: "codex".into(),
            short_name: "CDX".into(),
            provider_name: "Codex".into(),
            plan: Some("Plus".into()),
            windows: vec![
                QuotaWindow {
                    id: "primary".into(),
                    label: "Ліміт 5г".into(),
                    remaining_percent: codex_primary_pct,
                    used_percent: 100.0 - codex_primary_pct,
                    reset_at: Some(Utc::now() + Duration::minutes(134)),
                },
                QuotaWindow {
                    id: "secondary".into(),
                    label: "Тижневий ліміт".into(),
                    remaining_percent: 64.0,
                    used_percent: 36.0,
                    reset_at: Some(Utc::now() + Duration::hours(58)),
                },
            ],
            last_updated: Utc::now(),
            data_source: "chatgpt.com/backend-api/wham/usage".into(),
            status: AvailabilityStatus::Connected,
            status_note: None,
        },
        QuotaInfo {
            account_scope: None,
            id: "antigravity".into(),
            short_name: "AGY".into(),
            provider_name: "Antigravity".into(),
            plan: None,
            windows: Vec::new(),
            last_updated: Utc::now(),
            data_source: "Локальна директорія ~/.gemini/antigravity".into(),
            status: AvailabilityStatus::QuotaUnavailable,
            status_note: Some("Локальна сесія знайдена · публічний API квот відсутній".into()),
        },
    ]
}

#[test]
fn test_render_visual_qa_snapshots() {
    let out_dir = std::path::PathBuf::from("target/qa");
    let _ = std::fs::create_dir_all(&out_dir);

    let renderer = Renderer::new();
    let cfg = AppConfig::default();
    let quotas_ok = sample_quotas(82.0);
    let quotas_crit = sample_quotas(6.0);

    let mut hist = UsageHistory::default();
    for i in 0..8 {
        hist.samples.push(HistorySample {
            account_scope: Some("sample".into()),
            recorded_at: Utc::now() - Duration::minutes((8 - i) * 15),
            provider_id: "codex".into(),
            window_id: "primary".into(),
            remaining_percent: (96.0 - i as f32 * 4.5).max(10.0),
            reset_at: None,
        });
    }

    let cases = vec![
        (
            "overview_dark.png",
            &quotas_ok,
            ThemePalette::dark(),
            FlyoutView::Overview,
        ),
        (
            "overview_light.png",
            &quotas_ok,
            ThemePalette::light(),
            FlyoutView::Overview,
        ),
        (
            "overview_critical_dark.png",
            &quotas_crit,
            ThemePalette::dark(),
            FlyoutView::Overview,
        ),
        (
            "welcome_dark.png",
            &quotas_ok,
            ThemePalette::dark(),
            FlyoutView::Welcome,
        ),
        (
            "detail_codex_dark.png",
            &quotas_ok,
            ThemePalette::dark(),
            FlyoutView::ProviderDetail("codex".into(), 24),
        ),
        (
            "settings_dark.png",
            &quotas_ok,
            ThemePalette::dark(),
            FlyoutView::Settings(crate::ui::flyout::SettingsTab::Appearance),
        ),
        (
            "settings_taskbar_dark.png",
            &quotas_ok,
            ThemePalette::dark(),
            FlyoutView::Settings(crate::ui::flyout::SettingsTab::Taskbar),
        ),
        (
            "settings_data_dark.png",
            &quotas_ok,
            ThemePalette::dark(),
            FlyoutView::Settings(crate::ui::flyout::SettingsTab::Data),
        ),
        (
            "settings_system_dark.png",
            &quotas_ok,
            ThemePalette::dark(),
            FlyoutView::Settings(crate::ui::flyout::SettingsTab::System),
        ),
        (
            "settings_light.png",
            &quotas_ok,
            ThemePalette::light(),
            FlyoutView::Settings(crate::ui::flyout::SettingsTab::Appearance),
        ),
        (
            "style_picker_dark.png",
            &quotas_ok,
            ThemePalette::resolve_preset(
                crate::ui::theme::ThemeMode::Dark,
                crate::ui::theme::StylePreset::Fluent,
            ),
            FlyoutView::StylePicker(0),
        ),
    ];

    for (file, q, pal, view) in cases {
        let (pm, layout) =
            render_flyout_pixmap(&renderer, q, &hist, &cfg, &pal, &view, false, None, 1.5);
        let pm = pm.expect("flyout pixmap");
        assert!(layout.width > 300 && layout.height > 150);
        pm.save_png(out_dir.join(file)).expect("save png");
    }

    // Render distinct Design Lab layout styles (Terminal, Orbit, Instrument Light, Swiss, Monolith, Bento)
    let mut quotas_dual = sample_quotas(73.0);
    quotas_dual[1].status = AvailabilityStatus::Connected;
    quotas_dual[1].plan = Some("Pro".into());
    quotas_dual[1].windows = vec![
        QuotaWindow {
            id: "5h".into(),
            label: "Gemini · 5г".into(),
            remaining_percent: 81.0,
            used_percent: 19.0,
            reset_at: Some(Utc::now() + Duration::minutes(222)),
        },
        QuotaWindow {
            id: "wk".into(),
            label: "Gemini · Тиждень".into(),
            remaining_percent: 26.0,
            used_percent: 74.0,
            reset_at: Some(Utc::now() + Duration::hours(59)),
        },
    ];

    for (file, preset, mode) in [
        (
            "overview_terminal_dark.png",
            crate::ui::theme::StylePreset::Terminal,
            crate::ui::theme::ThemeMode::Dark,
        ),
        (
            "overview_orbit_dark.png",
            crate::ui::theme::StylePreset::Orbit,
            crate::ui::theme::ThemeMode::Dark,
        ),
        (
            "overview_instrument_light.png",
            crate::ui::theme::StylePreset::Instrument,
            crate::ui::theme::ThemeMode::Light,
        ),
        (
            "overview_swiss_dark.png",
            crate::ui::theme::StylePreset::Swiss,
            crate::ui::theme::ThemeMode::Dark,
        ),
        (
            "overview_bento_dark.png",
            crate::ui::theme::StylePreset::Bento,
            crate::ui::theme::ThemeMode::Dark,
        ),
        (
            "overview_dot_dark.png",
            crate::ui::theme::StylePreset::Dot,
            crate::ui::theme::ThemeMode::Dark,
        ),
        (
            "overview_paper_dark.png",
            crate::ui::theme::StylePreset::Paper,
            crate::ui::theme::ThemeMode::Dark,
        ),
        (
            "overview_capsule_dark.png",
            crate::ui::theme::StylePreset::Capsule,
            crate::ui::theme::ThemeMode::Dark,
        ),
        (
            "overview_hud_dark.png",
            crate::ui::theme::StylePreset::Hud,
            crate::ui::theme::ThemeMode::Dark,
        ),
        (
            "overview_signal_dark.png",
            crate::ui::theme::StylePreset::Signal,
            crate::ui::theme::ThemeMode::Dark,
        ),
        (
            "overview_modular_dark.png",
            crate::ui::theme::StylePreset::Modular,
            crate::ui::theme::ThemeMode::Dark,
        ),
    ] {
        let mut c = cfg.clone();
        c.style_preset = preset;
        c.theme_mode = mode;
        let pal = ThemePalette::resolve_preset(mode, preset);
        let (pm, layout) = render_flyout_pixmap(
            &renderer,
            &quotas_dual,
            &hist,
            &c,
            &pal,
            &FlyoutView::Overview,
            false,
            None,
            1.5,
        );
        let pm = pm.expect("styled overview pixmap");
        assert!(layout.width > 300 && layout.height > 150);
        pm.save_png(out_dir.join(file)).expect("save styled png");
    }

    // Quick View hover card QA snapshot
    {
        let pal = ThemePalette::resolve_preset(
            crate::ui::theme::ThemeMode::Dark,
            crate::ui::theme::StylePreset::Fluent,
        );
        let qv =
            crate::ui::quickview::render_quickview_pixmap(&renderer, &quotas_dual, &cfg, &pal, 1.5)
                .expect("quickview pixmap");
        qv.save_png(out_dir.join("quickview_dark.png"))
            .expect("save quickview png");
    }

    // Style Picker hovering Terminal (verifies live real-layout preview!)
    {
        let mut c = cfg.clone();
        c.theme_mode = crate::ui::theme::ThemeMode::Dark;
        let pal = ThemePalette::resolve_preset(c.theme_mode, c.style_preset);
        let hov = crate::ui::flyout::FlyoutAction::SelectStylePreset(
            crate::ui::theme::StylePreset::Terminal,
        );
        let (pm, _) = render_flyout_pixmap(
            &renderer,
            &quotas_dual,
            &hist,
            &c,
            &pal,
            &FlyoutView::StylePicker(1),
            false,
            Some(&hov),
            1.5,
        );
        pm.expect("style picker hover pixmap")
            .save_png(out_dir.join("style_picker_terminal_preview.png"))
            .expect("save picker hover png");
    }

    // Render all 3 taskbar modes on dark taskbar + style-specific taskbar pills
    for (name, mode, preset) in [
        (
            "taskbar_minimal.png",
            DisplayMode::Minimal,
            crate::ui::theme::StylePreset::Fluent,
        ),
        (
            "taskbar_compact.png",
            DisplayMode::Compact,
            crate::ui::theme::StylePreset::Fluent,
        ),
        (
            "taskbar_detailed.png",
            DisplayMode::Detailed,
            crate::ui::theme::StylePreset::Fluent,
        ),
        (
            "taskbar_terminal.png",
            DisplayMode::Detailed,
            crate::ui::theme::StylePreset::Terminal,
        ),
        (
            "taskbar_orbit.png",
            DisplayMode::Detailed,
            crate::ui::theme::StylePreset::Orbit,
        ),
        (
            "taskbar_signal.png",
            DisplayMode::Detailed,
            crate::ui::theme::StylePreset::Signal,
        ),
        (
            "taskbar_dot.png",
            DisplayMode::Detailed,
            crate::ui::theme::StylePreset::Dot,
        ),
        (
            "taskbar_paper.png",
            DisplayMode::Detailed,
            crate::ui::theme::StylePreset::Paper,
        ),
        (
            "taskbar_capsule.png",
            DisplayMode::Detailed,
            crate::ui::theme::StylePreset::Capsule,
        ),
    ] {
        let w_dip = measure_pill_width_dip(&renderer, &quotas_dual, mode, preset);
        let pm = render_taskbar_pixmap(
            &renderer,
            &quotas_dual,
            mode,
            preset,
            false,
            PillInteraction::Hovered,
            (w_dip * 1.5).round() as u32,
            (38.0_f32 * 1.5).round() as u32,
            1.5,
        )
        .expect("taskbar pixmap");
        pm.save_png(out_dir.join(name)).expect("save taskbar png");
    }

    // Render provider icons sheet (Codex, Antigravity, Claude, DeepSeek)
    {
        use crate::ui::render::{fill_rounded_rect, ProviderIcon};
        let mut sheet = tiny_skia::Pixmap::new(320, 72).unwrap();
        let pal = ThemePalette::dark();
        fill_rounded_rect(&mut sheet, 0.0, 0.0, 320.0, 72.0, 10.0, pal.bg);
        for (i, icon) in [
            ProviderIcon::Codex,
            ProviderIcon::Antigravity,
            ProviderIcon::Claude,
            ProviderIcon::DeepSeek,
        ]
        .iter()
        .enumerate()
        {
            let cx = 44.0 + i as f32 * 76.0;
            renderer.draw_provider_brand(&mut sheet, *icon, cx, 36.0, 32.0, pal.text_primary);
        }
        sheet
            .save_png(out_dir.join("provider_icons_qa.png"))
            .expect("save icons sheet");
    }

    // Render all 8 style-specific UI icon sets (Pin, Refresh, Settings, Back)
    {
        use crate::ui::render::{fill_rounded_rect, IconStyle, VectorIcon};
        let styles = [
            ("Fluent", IconStyle::Fluent),
            ("Signature", IconStyle::Signature),
            ("Graphite", IconStyle::Graphite),
            ("Pro", IconStyle::Pro),
            ("Orbit", IconStyle::Orbit),
            ("Dot", IconStyle::Dot),
            ("Terminal", IconStyle::Terminal),
            ("Pure", IconStyle::Pure),
        ];
        let mut sheet = tiny_skia::Pixmap::new(340, 320).unwrap();
        let pal = ThemePalette::dark();
        fill_rounded_rect(&mut sheet, 0.0, 0.0, 340.0, 320.0, 12.0, pal.bg);
        for (row, (name, st)) in styles.iter().enumerate() {
            let cy = 24.0 + row as f32 * 38.0;
            renderer.draw_text(
                &mut sheet,
                name,
                16.0,
                cy - 8.0,
                14.0,
                pal.text_secondary,
                true,
            );
            for (col, ic) in [
                VectorIcon::Pin,
                VectorIcon::Refresh,
                VectorIcon::Settings,
                VectorIcon::Back,
            ]
            .iter()
            .enumerate()
            {
                let cx = 140.0 + col as f32 * 48.0;
                renderer.draw_ui_icon(
                    &mut sheet,
                    *ic,
                    *st,
                    cx,
                    cy,
                    22.0,
                    pal.text_primary,
                    0.0,
                    false,
                );
            }
        }
        sheet
            .save_png(out_dir.join("icon_sets_qa.png"))
            .expect("save icon sets sheet");
    }
}

#[test]
fn test_all_23_styles_and_13_quota_edge_cases() {
    use crate::notifications::NotificationEngine;
    use crate::ui::quickview::render_quickview_pixmap;
    use crate::ui::theme::{StylePreset, ThemeMode};

    let renderer = Renderer::new();
    let hist = UsageHistory::default();

    // Build all 13 required quota edge-case scenarios
    let make_scenario = |pct_5h: Option<f32>,
                         pct_wk: Option<f32>,
                         status: AvailabilityStatus,
                         with_reset: bool|
     -> Vec<QuotaInfo> {
        let mut wins = Vec::new();
        if let Some(p5) = pct_5h {
            wins.push(QuotaWindow {
                id: "primary".into(),
                label: "Ліміт 5г".into(),
                remaining_percent: p5,
                used_percent: 100.0 - p5,
                reset_at: if with_reset {
                    Some(Utc::now() + Duration::minutes(45))
                } else {
                    None
                },
            });
        }
        if let Some(pw) = pct_wk {
            wins.push(QuotaWindow {
                id: "secondary".into(),
                label: "Тижневий ліміт".into(),
                remaining_percent: pw,
                used_percent: 100.0 - pw,
                reset_at: if with_reset {
                    Some(Utc::now() + Duration::hours(48))
                } else {
                    None
                },
            });
        }
        vec![
            QuotaInfo {
                account_scope: None,
                id: "codex".into(),
                short_name: "CDX".into(),
                provider_name: "Codex".into(),
                plan: Some("Plus".into()),
                windows: wins,
                last_updated: Utc::now(),
                data_source: "mock".into(),
                status,
                status_note: None,
            },
            QuotaInfo {
                account_scope: None,
                id: "antigravity".into(),
                short_name: "AGY".into(),
                provider_name: "Antigravity".into(),
                plan: None,
                windows: Vec::new(),
                last_updated: Utc::now(),
                data_source: "mock".into(),
                status: AvailabilityStatus::QuotaUnavailable,
                status_note: Some("Unknown".into()),
            },
        ]
    };

    let scenarios: Vec<(&str, Vec<QuotaInfo>)> = vec![
        (
            "0%",
            make_scenario(Some(0.0), Some(40.0), AvailabilityStatus::Exhausted, true),
        ),
        (
            "1%",
            make_scenario(Some(1.0), Some(40.0), AvailabilityStatus::Connected, true),
        ),
        (
            "5%",
            make_scenario(Some(5.0), Some(40.0), AvailabilityStatus::Connected, true),
        ),
        (
            "10%",
            make_scenario(Some(10.0), Some(40.0), AvailabilityStatus::Connected, true),
        ),
        (
            "50%",
            make_scenario(Some(50.0), Some(50.0), AvailabilityStatus::Connected, true),
        ),
        (
            "99%",
            make_scenario(Some(99.0), Some(99.0), AvailabilityStatus::Connected, true),
        ),
        (
            "100%",
            make_scenario(
                Some(100.0),
                Some(100.0),
                AvailabilityStatus::Connected,
                true,
            ),
        ),
        (
            "unknown",
            make_scenario(None, None, AvailabilityStatus::QuotaUnavailable, false),
        ),
        (
            "offline",
            make_scenario(None, None, AvailabilityStatus::Offline, false),
        ),
        (
            "stale",
            make_scenario(Some(25.0), Some(60.0), AvailabilityStatus::Stale, true),
        ),
        (
            "missing_5h",
            make_scenario(None, Some(72.0), AvailabilityStatus::Connected, true),
        ),
        (
            "missing_wk",
            make_scenario(Some(64.0), None, AvailabilityStatus::Connected, true),
        ),
        (
            "missing_reset",
            make_scenario(Some(42.0), Some(80.0), AvailabilityStatus::Connected, false),
        ),
    ];

    // Verify strict invariants on missing_5h: never substitute weekly for 5h!
    let missing_5h = &scenarios
        .iter()
        .find(|(n, _)| *n == "missing_5h")
        .unwrap()
        .1[0];
    assert!(missing_5h.primary_5h_window().is_none());
    assert!(missing_5h.primary_remaining().is_none());
    assert_eq!(missing_5h.weekly_window().unwrap().remaining_percent, 72.0);

    // Verify NotificationEngine never emits false critical alerts for Unknown / Offline / Stale
    let mut engine = NotificationEngine::default();
    for name in ["unknown", "offline", "stale"] {
        let q = &scenarios.iter().find(|(n, _)| *n == name).unwrap().1;
        let toasts = engine.evaluate(q, true, crate::i18n::Lang::Uk);
        assert!(
            toasts.is_empty(),
            "False toast emitted for scenario {}",
            name
        );
    }

    // Render ALL 23 StylePresets × key edge cases (Dark + Light) across Flyout, QuickView, Taskbar
    assert_eq!(StylePreset::ALL.len(), 23);
    for preset in StylePreset::ALL {
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            let cfg = AppConfig {
                style_preset: preset,
                theme_mode: mode,
                ..Default::default()
            };
            let pal = ThemePalette::resolve_preset(mode, preset);

            for (name, quotas) in &scenarios {
                let (pm, layout) = render_flyout_pixmap(
                    &renderer,
                    quotas,
                    &hist,
                    &cfg,
                    &pal,
                    &FlyoutView::Overview,
                    false,
                    None,
                    1.0,
                );
                assert!(
                    pm.is_some() && layout.width > 200 && layout.height > 100,
                    "Flyout failed for {:?} {:?} {}",
                    preset,
                    mode,
                    name
                );
            }

            // Also verify QuickView & all 3 Taskbar modes for missing_5h & unknown
            for name in ["0%", "50%", "unknown", "missing_5h"] {
                let quotas = &scenarios.iter().find(|(n, _)| *n == name).unwrap().1;
                assert!(
                    render_quickview_pixmap(&renderer, quotas, &cfg, &pal, 1.0).is_some(),
                    "QuickView failed for {:?} {}",
                    preset,
                    name
                );
                for dm in [
                    DisplayMode::Minimal,
                    DisplayMode::Compact,
                    DisplayMode::Detailed,
                ] {
                    let w_dip = measure_pill_width_dip(&renderer, quotas, dm, preset);
                    let pm = render_taskbar_pixmap(
                        &renderer,
                        quotas,
                        dm,
                        preset,
                        false,
                        PillInteraction::Idle,
                        w_dip.round().max(32.0) as u32,
                        38,
                        1.0,
                    );
                    assert!(
                        pm.is_some(),
                        "Taskbar failed for {:?} {:?} {}",
                        preset,
                        dm,
                        name
                    );
                }
            }
        }
    }
}

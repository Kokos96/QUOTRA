use crate::config::AppConfig;
use crate::history::UsageHistory;
use crate::i18n::tr;
use crate::providers::{AvailabilityStatus, QuotaInfo, QuotaWindow};
use crate::ui::layouts;
use crate::ui::render::{
    draw_vector_icon, fill_circle, fill_rounded_rect, format_absolute_reset, format_reset_time,
    stroke_line, stroke_rounded_rect, IconStyle, RectF, Renderer, VectorIcon,
};
use crate::ui::theme::{
    radius, space, LayoutKind, QuotaLevel, StylePreset, ThemeMode, ThemePalette,
};
use crate::updater::UpdateState;
use chrono::{Duration, Local, Utc};
use tiny_skia::{Color, Pixmap};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    Appearance,
    Taskbar,
    Data,
    System,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlyoutView {
    Overview,
    Welcome,
    ProviderDetail(String, i64),
    Settings(SettingsTab),
    StylePicker(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlyoutAction {
    Refresh,
    TogglePin,
    ToggleSettings,
    SettingsTab(SettingsTab),
    BackToOverview,
    FinishOnboarding,
    OpenProvider(String),
    DetailRange(String, i64),
    OpenProviderService(String),
    OpenStylePicker,
    SelectStylePreset(StylePreset),
    StylePickerPage(usize),
    ToggleAutostart,
    CycleLanguage,
    ToggleNotifications,
    ToggleQuietMode,
    ToggleQuickView,
    ToggleHotkey,
    CycleTheme,
    CycleAccent,
    CycleRadius,
    CyclePanelOpacity,
    ToggleBoldNumbers,
    CycleDisplayMode,
    SwapProviders,
    ToggleProvider(String),
    CycleInterval,
    ToggleHistory,
    ClearHistory,
    ExportHistoryCsv,
    CheckUpdates,
    ExportBackup,
    ResetSettings,
    OpenRepo,
    OffsetMinus,
    OffsetPlus,
    OffsetReset,
    Quit,
}

#[derive(Default)]
pub struct FlyoutLayout {
    pub buttons: Vec<(RectF, FlyoutAction)>,
    pub width: u32,
    pub height: u32,
}

impl FlyoutLayout {
    pub fn hit_test(&self, px: f32, py: f32) -> Option<FlyoutAction> {
        // Reverse order so inner/top buttons win over card background
        self.buttons
            .iter()
            .rev()
            .find(|(r, _)| r.contains(px, py))
            .map(|(_, a)| a.clone())
    }
}

#[allow(clippy::too_many_arguments)]
pub fn render_flyout_pixmap(
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    history: &UsageHistory,
    config: &AppConfig,
    palette: &ThemePalette,
    view: &FlyoutView,
    refreshing: bool,
    hover_action: Option<&FlyoutAction>,
    s: f32,
) -> (Option<Pixmap>, FlyoutLayout) {
    render_flyout_pixmap_animated(
        renderer,
        quotas,
        history,
        config,
        palette,
        view,
        refreshing,
        hover_action,
        None,
        &UpdateState::Idle,
        None,
        s,
        0.0,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn render_flyout_pixmap_animated(
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    history: &UsageHistory,
    config: &AppConfig,
    palette: &ThemePalette,
    view: &FlyoutView,
    refreshing: bool,
    hover_action: Option<&FlyoutAction>,
    pressed_action: Option<&FlyoutAction>,
    update_state: &UpdateState,
    backup_note: Option<&str>,
    s: f32,
    refresh_angle: f32,
) -> (Option<Pixmap>, FlyoutLayout) {
    let width_dip = 376.0_f32;
    let critical_alert = find_critical_alert(quotas);

    let height_dip = match view {
        FlyoutView::Overview => {
            let mut h = 58.0_f32; // header
            if critical_alert.is_some() {
                h += 54.0 + space::SM;
            }
            h += layouts::measure_overview_body_dip(quotas, config.style_preset);
            h += 42.0; // footer
            h.clamp(180.0, 580.0)
        }
        FlyoutView::Welcome => 390.0_f32,
        FlyoutView::ProviderDetail(pid, _) => {
            let mut h = 58.0_f32;
            if let Some(q) = quotas.iter().find(|p| p.id == *pid) {
                h += 66.0 + space::SM; // status/source card
                if q.windows.is_empty() {
                    h += 54.0 + space::SM;
                } else {
                    h += (q.windows.len() as f32) * 76.0 + space::SM;
                }
                h += 104.0 + space::MD; // history sparkline card
            } else {
                h += 80.0;
            }
            h.clamp(240.0, 580.0)
        }
        FlyoutView::Settings(_) => 372.0_f32,
        FlyoutView::StylePicker(_) => 528.0_f32,
    };

    let w = (width_dip * s).round() as u32;
    let h = (height_dip * s).round() as u32;
    let mut layout = FlyoutLayout {
        buttons: Vec::new(),
        width: w,
        height: h,
    };

    let Some(mut pixmap) = Pixmap::new(w, h) else {
        return (None, layout);
    };

    let wf = w as f32;
    let hf = h as f32;
    let pad = space::LG * s;
    let content_w = wf - pad * 2.0;

    // Outer Windows 11 panel container (respects user panel_opacity!)
    let panel_r =
        ThemePalette::effective_panel_radius(config.style_preset, config.radius_override) * s;
    let op_mul = (config.panel_opacity.clamp(80, 100) as f32) / 100.0;
    let panel_bg = Color::from_rgba(
        palette.bg.red(),
        palette.bg.green(),
        palette.bg.blue(),
        (palette.bg.alpha() * op_mul).clamp(0.75, 1.0),
    )
    .unwrap_or(palette.bg);
    fill_rounded_rect(&mut pixmap, 1.0, 1.0, wf - 2.0, hf - 2.0, panel_r, panel_bg);
    stroke_rounded_rect(
        &mut pixmap,
        1.0,
        1.0,
        wf - 2.0,
        hf - 2.0,
        panel_r,
        1.0,
        palette.border,
    );
    if matches!(
        config.style_preset,
        StylePreset::Fluent | StylePreset::QuotraOne | StylePreset::Liquid | StylePreset::QuotraX
    ) && palette.is_dark
    {
        let alpha = if matches!(
            config.style_preset,
            StylePreset::Liquid | StylePreset::QuotraX
        ) {
            68
        } else {
            36
        };
        stroke_line(
            &mut pixmap,
            panel_r,
            1.5,
            wf - panel_r,
            1.5,
            1.0,
            Color::from_rgba8(255, 255, 255, alpha),
        );
    } else if config.style_preset == StylePreset::Signature {
        stroke_line(
            &mut pixmap,
            panel_r,
            1.5,
            wf - panel_r,
            1.5,
            2.0 * s,
            palette.success,
        );
    } else if config.style_preset == StylePreset::Island {
        let nw = 44.0 * s;
        fill_rounded_rect(
            &mut pixmap,
            (wf - nw) * 0.5,
            5.0 * s,
            nw,
            3.2 * s,
            1.6 * s,
            palette.border,
        );
    } else if config.style_preset == StylePreset::Hud {
        let bl = 12.0 * s;
        let c = palette.success;
        // 4 tactical HUD corner brackets
        stroke_line(&mut pixmap, 1.5, 1.5, 1.5 + bl, 1.5, 1.6 * s, c);
        stroke_line(&mut pixmap, 1.5, 1.5, 1.5, 1.5 + bl, 1.6 * s, c);
        stroke_line(&mut pixmap, wf - 1.5 - bl, 1.5, wf - 1.5, 1.5, 1.6 * s, c);
        stroke_line(&mut pixmap, wf - 1.5, 1.5, wf - 1.5, 1.5 + bl, 1.6 * s, c);
        stroke_line(&mut pixmap, 1.5, hf - 1.5, 1.5 + bl, hf - 1.5, 1.6 * s, c);
        stroke_line(&mut pixmap, 1.5, hf - 1.5 - bl, 1.5, hf - 1.5, 1.6 * s, c);
        stroke_line(
            &mut pixmap,
            wf - 1.5 - bl,
            hf - 1.5,
            wf - 1.5,
            hf - 1.5,
            1.6 * s,
            c,
        );
        stroke_line(
            &mut pixmap,
            wf - 1.5,
            hf - 1.5 - bl,
            wf - 1.5,
            hf - 1.5,
            1.6 * s,
            c,
        );
    }

    let icon_style = IconStyle::from_preset(config.style_preset);

    // Header
    render_header(
        &mut pixmap,
        renderer,
        palette,
        config,
        icon_style,
        view,
        quotas,
        config.pinned,
        refreshing,
        refresh_angle,
        hover_action,
        pressed_action,
        &mut layout,
        pad,
        wf,
        s,
    );

    // Subtle header divider
    stroke_line(
        &mut pixmap,
        pad,
        50.0 * s,
        wf - pad,
        50.0 * s,
        1.0,
        palette.border_subtle,
    );

    let y_start = 58.0 * s;

    match view {
        FlyoutView::Overview => {
            render_overview(
                &mut pixmap,
                renderer,
                quotas,
                config,
                palette,
                critical_alert,
                hover_action,
                &mut layout,
                pad,
                y_start,
                content_w,
                hf,
                s,
            );
        }
        FlyoutView::Welcome => {
            render_welcome(
                &mut pixmap,
                renderer,
                quotas,
                config,
                palette,
                hover_action,
                &mut layout,
                pad,
                y_start,
                content_w,
                hf,
                s,
            );
        }
        FlyoutView::ProviderDetail(pid, hours) => {
            render_provider_detail(
                &mut pixmap,
                renderer,
                quotas,
                history,
                config,
                pid,
                *hours,
                palette,
                hover_action,
                &mut layout,
                pad,
                y_start,
                content_w,
                s,
            );
        }
        FlyoutView::Settings(tab) => {
            render_settings(
                &mut pixmap,
                renderer,
                config,
                *tab,
                palette,
                hover_action,
                pressed_action,
                update_state,
                backup_note,
                &mut layout,
                pad,
                y_start,
                content_w,
                hf,
                s,
            );
        }
        FlyoutView::StylePicker(page) => {
            render_style_picker(
                &mut pixmap,
                renderer,
                config,
                palette,
                *page,
                hover_action,
                &mut layout,
                pad,
                y_start,
                content_w,
                hf,
                s,
            );
        }
    }

    (Some(pixmap), layout)
}

#[allow(clippy::too_many_arguments)]
fn render_header(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    palette: &ThemePalette,
    config: &AppConfig,
    icon_style: IconStyle,
    view: &FlyoutView,
    quotas: &[QuotaInfo],
    pinned: bool,
    refreshing: bool,
    refresh_angle: f32,
    hover_action: Option<&FlyoutAction>,
    pressed_action: Option<&FlyoutAction>,
    layout: &mut FlyoutLayout,
    pad: f32,
    wf: f32,
    s: f32,
) {
    let preset = config.style_preset;
    let t = tr(config.language);
    let btn_sz = 28.0 * s;
    let btn_y = 11.0 * s;

    match view {
        FlyoutView::Overview | FlyoutView::Welcome => {
            let logo_sz = (18.0 * s).round() as u32;
            renderer.draw_logo(
                pixmap,
                pad.round() as i32,
                (16.0 * s).round() as i32,
                logo_sz,
                palette.is_dark,
            );
            let title_x = pad + logo_sz as f32 + 8.0 * s;
            let title_w = if preset == StylePreset::Paper {
                renderer.draw_serif(
                    pixmap,
                    "QUOTRA",
                    title_x,
                    14.5 * s,
                    16.0 * s,
                    palette.text_primary,
                    true,
                );
                renderer.measure_serif("QUOTRA", 16.0 * s, true)
            } else if matches!(
                preset,
                StylePreset::Terminal
                    | StylePreset::Hud
                    | StylePreset::Dot
                    | StylePreset::Instrument
            ) {
                renderer.draw_mono_bold(
                    pixmap,
                    "QUOTRA",
                    title_x,
                    15.0 * s,
                    16.0 * s,
                    palette.text_primary,
                );
                renderer.measure_mono_bold("QUOTRA", 16.0 * s)
            } else {
                renderer.draw_text(
                    pixmap,
                    "QUOTRA",
                    title_x,
                    14.5 * s,
                    16.0 * s,
                    palette.text_primary,
                    true,
                );
                renderer.measure_text("QUOTRA", 16.0 * s, true)
            };

            // Subtle monitoring status pill
            let status_x = title_x + title_w + 9.0 * s;
            let (dot_col, status_txt) = if refreshing {
                (palette.warning, t.updating)
            } else if quotas.iter().any(|q| q.status.is_problem()) {
                (palette.critical, t.attention)
            } else {
                (palette.success, t.active)
            };
            fill_circle(pixmap, status_x + 3.0 * s, 25.0 * s, 3.0 * s, dot_col);
            renderer.draw_text(
                pixmap,
                status_txt,
                status_x + 9.0 * s,
                18.5 * s,
                11.0 * s,
                palette.text_muted,
                false,
            );
        }
        FlyoutView::ProviderDetail(pid, _) => {
            let back_rect = RectF {
                x: pad - 2.0 * s,
                y: btn_y,
                w: btn_sz,
                h: btn_sz,
            };
            draw_vec_button_styled(
                pixmap,
                renderer,
                back_rect,
                VectorIcon::Back,
                icon_style,
                palette,
                s,
                hover_action == Some(&FlyoutAction::BackToOverview),
                false,
                0.0,
            );
            layout
                .buttons
                .push((back_rect, FlyoutAction::BackToOverview));

            let name = quotas
                .iter()
                .find(|q| q.id == *pid)
                .map(|q| q.provider_name.as_str())
                .unwrap_or("Деталі");
            renderer.draw_text(
                pixmap,
                name,
                pad + btn_sz + 6.0 * s,
                15.0 * s,
                15.5 * s,
                palette.text_primary,
                true,
            );
        }
        FlyoutView::Settings(_) | FlyoutView::StylePicker(_) => {
            let back_action = if matches!(view, FlyoutView::StylePicker(_)) {
                FlyoutAction::ToggleSettings
            } else {
                FlyoutAction::BackToOverview
            };
            let back_rect = RectF {
                x: pad - 2.0 * s,
                y: btn_y,
                w: btn_sz,
                h: btn_sz,
            };
            draw_vec_button_styled(
                pixmap,
                renderer,
                back_rect,
                VectorIcon::Back,
                icon_style,
                palette,
                s,
                hover_action == Some(&back_action),
                false,
                0.0,
            );
            layout.buttons.push((back_rect, back_action));

            let title = if matches!(view, FlyoutView::StylePicker(_)) {
                t.style_gallery
            } else {
                t.settings
            };
            renderer.draw_text(
                pixmap,
                title,
                pad + btn_sz + 6.0 * s,
                15.0 * s,
                15.5 * s,
                palette.text_primary,
                true,
            );
        }
    }

    // Right header actions: Pin, Refresh, Settings
    let settings_rect = RectF {
        x: wf - pad - btn_sz,
        y: btn_y,
        w: btn_sz,
        h: btn_sz,
    };
    let refresh_rect = RectF {
        x: settings_rect.x - 4.0 * s - btn_sz,
        y: btn_y,
        w: btn_sz,
        h: btn_sz,
    };
    let pin_rect = RectF {
        x: refresh_rect.x - 4.0 * s - btn_sz,
        y: btn_y,
        w: btn_sz,
        h: btn_sz,
    };

    let _ = pressed_action;
    draw_vec_button_styled(
        pixmap,
        renderer,
        pin_rect,
        VectorIcon::Pin,
        icon_style,
        palette,
        s,
        hover_action == Some(&FlyoutAction::TogglePin)
            || pressed_action == Some(&FlyoutAction::TogglePin),
        pinned,
        0.0,
    );
    draw_vec_button_styled(
        pixmap,
        renderer,
        refresh_rect,
        VectorIcon::Refresh,
        icon_style,
        palette,
        s,
        hover_action == Some(&FlyoutAction::Refresh),
        refreshing,
        if refreshing { refresh_angle } else { 0.0 },
    );
    draw_vec_button_styled(
        pixmap,
        renderer,
        settings_rect,
        VectorIcon::Settings,
        icon_style,
        palette,
        s,
        hover_action == Some(&FlyoutAction::ToggleSettings),
        matches!(view, FlyoutView::Settings(_)),
        0.0,
    );

    layout.buttons.push((pin_rect, FlyoutAction::TogglePin));
    layout.buttons.push((refresh_rect, FlyoutAction::Refresh));
    layout
        .buttons
        .push((settings_rect, FlyoutAction::ToggleSettings));
}

#[allow(clippy::too_many_arguments)]
fn render_overview(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    config: &AppConfig,
    palette: &ThemePalette,
    critical_alert: Option<(&QuotaInfo, &crate::providers::QuotaWindow)>,
    hover_action: Option<&FlyoutAction>,
    layout: &mut FlyoutLayout,
    pad: f32,
    mut y: f32,
    content_w: f32,
    hf: f32,
    s: f32,
) {
    // Critical Quota Summary (shown only when <= 10%)
    if let Some((q, w)) = critical_alert {
        let ch = 52.0 * s;
        fill_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            ch,
            radius::MD * s,
            palette.critical_bg,
        );
        stroke_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            ch,
            radius::MD * s,
            1.0,
            palette.critical_border,
        );
        draw_vector_icon(
            pixmap,
            VectorIcon::Warning,
            pad + 18.0 * s,
            y + ch * 0.5,
            15.0 * s,
            palette.critical,
        );
        let headline = format!(
            "{} · {} — {:.0}%",
            q.provider_name, w.label, w.remaining_percent
        );
        renderer.draw_text(
            pixmap,
            &headline,
            pad + 34.0 * s,
            y + 10.0 * s,
            12.5 * s,
            palette.critical,
            true,
        );
        let sub = format!("Скидання: {}", format_reset_time(w.reset_at));
        renderer.draw_text(
            pixmap,
            &sub,
            pad + 34.0 * s,
            y + 28.0 * s,
            11.0 * s,
            palette.text_secondary,
            false,
        );
        y += ch + space::SM * s;
    }

    if quotas.is_empty() {
        let ch = 62.0 * s;
        fill_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            ch,
            radius::MD * s,
            palette.surface,
        );
        stroke_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            ch,
            radius::MD * s,
            1.0,
            palette.border_subtle,
        );
        renderer.draw_text(
            pixmap,
            "Завантаження даних про квоти...",
            pad + 14.0 * s,
            y + 22.0 * s,
            13.0 * s,
            palette.text_secondary,
            false,
        );
    } else {
        layouts::render_providers_layout(
            pixmap,
            renderer,
            quotas,
            config.style_preset,
            palette,
            hover_action,
            layout,
            pad,
            y,
            content_w,
            s,
        );
    }

    // Footer
    stroke_line(
        pixmap,
        pad,
        hf - 32.0 * s,
        pad + content_w,
        hf - 32.0 * s,
        1.0,
        palette.border_subtle,
    );
    let updated_str = quotas
        .first()
        .map(|q| {
            let local_dt = q.last_updated.with_timezone(&Local);
            format!("Оновлено о {}", local_dt.format("%H:%M:%S"))
        })
        .unwrap_or_else(|| "Очікування оновлення...".to_string());
    let is_mono_footer = matches!(
        config.style_preset,
        StylePreset::Terminal | StylePreset::Hud | StylePreset::Dot | StylePreset::Instrument
    );
    let is_serif_footer = config.style_preset == StylePreset::Paper;
    if is_mono_footer {
        renderer.draw_mono(
            pixmap,
            &updated_str,
            pad,
            hf - 22.0 * s,
            10.5 * s,
            palette.text_muted,
        );
    } else if is_serif_footer {
        renderer.draw_serif(
            pixmap,
            &updated_str,
            pad,
            hf - 23.0 * s,
            11.0 * s,
            palette.text_muted,
            false,
        );
    } else {
        renderer.draw_text(
            pixmap,
            &updated_str,
            pad,
            hf - 23.0 * s,
            11.0 * s,
            palette.text_muted,
            false,
        );
    }

    let int_str = format!("авто: {} хв", config.refresh_interval_secs / 60);
    if is_mono_footer {
        let iw = renderer.measure_mono(&int_str, 10.5 * s);
        renderer.draw_mono(
            pixmap,
            &int_str,
            pad + content_w - iw,
            hf - 22.0 * s,
            10.5 * s,
            palette.text_muted,
        );
    } else if is_serif_footer {
        let iw = renderer.measure_serif(&int_str, 11.0 * s, false);
        renderer.draw_serif(
            pixmap,
            &int_str,
            pad + content_w - iw,
            hf - 23.0 * s,
            11.0 * s,
            palette.text_muted,
            false,
        );
    } else {
        let iw = renderer.measure_text(&int_str, 11.0 * s, false);
        renderer.draw_text(
            pixmap,
            &int_str,
            pad + content_w - iw,
            hf - 23.0 * s,
            11.0 * s,
            palette.text_muted,
            false,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn render_welcome(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    config: &AppConfig,
    palette: &ThemePalette,
    hover_action: Option<&FlyoutAction>,
    layout: &mut FlyoutLayout,
    pad: f32,
    mut y: f32,
    content_w: f32,
    hf: f32,
    s: f32,
) {
    let uk = config.language == crate::i18n::Lang::Uk;
    renderer.draw_text(
        pixmap,
        if uk {
            "Ласкаво просимо до QUOTRA"
        } else {
            "Welcome to QUOTRA"
        },
        pad,
        y + 2.0 * s,
        15.0 * s,
        palette.text_primary,
        true,
    );
    y += 22.0 * s;
    renderer.draw_text(
        pixmap,
        if uk {
            "Моніторинг квот AI прямо у панелі завдань Windows."
        } else {
            "Native AI quota monitoring right in your Windows taskbar."
        },
        pad,
        y,
        11.2 * s,
        palette.text_secondary,
        false,
    );
    y += 24.0 * s;

    // Detected providers summary
    renderer.draw_text(
        pixmap,
        if uk {
            "ВИЯВЛЕНІ ПРОВАЙДЕРИ"
        } else {
            "DETECTED PROVIDERS"
        },
        pad + 2.0 * s,
        y,
        9.8 * s,
        palette.text_muted,
        true,
    );
    y += 15.0 * s;

    let gap = 6.0 * s;
    let half_w = (content_w - gap) * 0.5;
    let card_h = 44.0 * s;
    for (idx, (id, name)) in [("codex", "Codex"), ("antigravity", "Antigravity")]
        .iter()
        .enumerate()
    {
        let tx = pad + idx as f32 * (half_w + gap);
        let found = quotas.iter().find(|q| q.id == *id);
        let connected = found.map(|q| !q.windows.is_empty()).unwrap_or(false);
        fill_rounded_rect(
            pixmap,
            tx,
            y,
            half_w,
            card_h,
            radius::SM * s,
            palette.surface,
        );
        stroke_rounded_rect(
            pixmap,
            tx,
            y,
            half_w,
            card_h,
            radius::SM * s,
            1.0,
            if connected {
                palette.success
            } else {
                palette.border_subtle
            },
        );
        renderer.draw_provider_brand(
            pixmap,
            crate::ui::render::ProviderIcon::from_id(id),
            tx + 17.0 * s,
            y + card_h * 0.5,
            16.0 * s,
            palette.text_primary,
        );
        renderer.draw_text(
            pixmap,
            name,
            tx + 31.0 * s,
            y + 7.5 * s,
            12.2 * s,
            palette.text_primary,
            true,
        );
        let st = if connected {
            if uk {
                "Підключено"
            } else {
                "Connected"
            }
        } else if uk {
            "Очікування..."
        } else {
            "Waiting..."
        };
        renderer.draw_text(
            pixmap,
            st,
            tx + 31.0 * s,
            y + 23.0 * s,
            10.0 * s,
            if connected {
                palette.success
            } else {
                palette.text_muted
            },
            false,
        );
    }
    y += card_h + 16.0 * s;

    // Choose starting style (4 signature presets)
    renderer.draw_text(
        pixmap,
        if uk {
            "ОБЕРИ СТАРТОВИЙ СТИЛЬ (Всього 23 у налаштуваннях)"
        } else {
            "CHOOSE STARTING STYLE (23 total in Settings)"
        },
        pad + 2.0 * s,
        y,
        9.8 * s,
        palette.text_muted,
        true,
    );
    y += 15.0 * s;

    let starters = [
        (StylePreset::Fluent, "02 Fluent"),
        (StylePreset::Terminal, "10 Terminal"),
        (StylePreset::Orbit, "08 Orbit"),
        (StylePreset::Paper, "12 Paper"),
    ];
    let tile_h = 34.0 * s;
    for (i, (preset, label)) in starters.iter().enumerate() {
        let col = i % 2;
        let row = i / 2;
        let tx = pad + col as f32 * (half_w + gap);
        let ty = y + row as f32 * (tile_h + gap);
        let r = RectF {
            x: tx,
            y: ty,
            w: half_w,
            h: tile_h,
        };
        let act = FlyoutAction::SelectStylePreset(*preset);
        let active = config.style_preset == *preset;
        draw_compact_chip(
            pixmap,
            renderer,
            r,
            label,
            active,
            palette,
            s,
            hover_action == Some(&act),
        );
        layout.buttons.push((r, act));
    }

    // Start CTA button
    let btn_h = 36.0 * s;
    let btn_y = hf - pad - btn_h;
    let btn_r = RectF {
        x: pad,
        y: btn_y,
        w: content_w,
        h: btn_h,
    };
    let hov = hover_action == Some(&FlyoutAction::FinishOnboarding);
    fill_rounded_rect(
        pixmap,
        btn_r.x,
        btn_r.y,
        btn_r.w,
        btn_r.h,
        radius::SM * s,
        if hov {
            palette.hover
        } else {
            palette.accent_bg
        },
    );
    stroke_rounded_rect(
        pixmap,
        btn_r.x,
        btn_r.y,
        btn_r.w,
        btn_r.h,
        radius::SM * s,
        1.2,
        palette.success,
    );
    let cta = if uk {
        "Почати роботу  →"
    } else {
        "Get Started  →"
    };
    let cw = renderer.measure_text(cta, 13.0 * s, true);
    renderer.draw_text(
        pixmap,
        cta,
        btn_r.x + (btn_r.w - cw) * 0.5,
        btn_r.y + 9.5 * s,
        13.0 * s,
        palette.text_primary,
        true,
    );
    layout.buttons.push((btn_r, FlyoutAction::FinishOnboarding));
}

#[allow(clippy::too_many_arguments)]
fn render_provider_detail(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    history: &UsageHistory,
    config: &AppConfig,
    pid: &str,
    hours: i64,
    palette: &ThemePalette,
    hover_action: Option<&FlyoutAction>,
    layout: &mut FlyoutLayout,
    pad: f32,
    mut y: f32,
    content_w: f32,
    s: f32,
) {
    let Some(q) = quotas.iter().find(|p| p.id == pid) else {
        renderer.draw_text(
            pixmap,
            "Провайдера не знайдено",
            pad,
            y + 12.0 * s,
            13.0 * s,
            palette.text_muted,
            false,
        );
        return;
    };

    // Connection & Diagnostics card
    let info_h = 64.0 * s;
    fill_rounded_rect(
        pixmap,
        pad,
        y,
        content_w,
        info_h,
        radius::MD * s,
        palette.surface,
    );
    stroke_rounded_rect(
        pixmap,
        pad,
        y,
        content_w,
        info_h,
        radius::MD * s,
        1.0,
        palette.border_subtle,
    );

    let cx = pad + 12.0 * s;
    let cw = content_w - 24.0 * s;
    let status_line = match &q.plan {
        Some(p) => format!("Статус: {}  ·  Тариф: {}", q.status.label_uk(), p),
        None => format!("Статус: {}", q.status.label_uk()),
    };
    renderer.draw_text(
        pixmap,
        &status_line,
        cx,
        y + 10.0 * s,
        12.0 * s,
        palette.text_primary,
        true,
    );

    // Quick "Open Service" link button in top-right of status card
    let open_act = FlyoutAction::OpenProviderService(q.id.clone());
    let open_lbl = if config.language == crate::i18n::Lang::Uk {
        "Відкрити ›"
    } else {
        "Open ›"
    };
    let ow = renderer.measure_text(open_lbl, 10.0 * s, true) + 12.0 * s;
    let open_r = RectF {
        x: cx + cw - ow,
        y: y + 7.5 * s,
        w: ow,
        h: 18.0 * s,
    };
    let open_hov = hover_action == Some(&open_act);
    fill_rounded_rect(
        pixmap,
        open_r.x,
        open_r.y,
        open_r.w,
        open_r.h,
        radius::XS * s,
        if open_hov {
            palette.hover
        } else {
            palette.badge_bg
        },
    );
    renderer.draw_text(
        pixmap,
        open_lbl,
        open_r.x + 6.0 * s,
        open_r.y + 3.0 * s,
        10.0 * s,
        palette.text_secondary,
        true,
    );
    layout.buttons.push((open_r, open_act));
    let src_line = format!("Джерело: {}", q.data_source);
    renderer.draw_text_ellipsis(
        pixmap,
        &src_line,
        cx,
        y + 29.0 * s,
        cw,
        11.0 * s,
        palette.text_muted,
        false,
    );
    let upd = q
        .last_updated
        .with_timezone(&Local)
        .format("%d.%m.%Y о %H:%M:%S");
    renderer.draw_text(
        pixmap,
        &format!("Останній запит: {}", upd),
        cx,
        y + 44.0 * s,
        10.5 * s,
        palette.text_muted,
        false,
    );
    y += info_h + space::SM * s;

    // Quota windows detail
    if q.windows.is_empty() {
        let nh = 52.0 * s;
        fill_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            nh,
            radius::MD * s,
            palette.surface,
        );
        stroke_rounded_rect(
            pixmap,
            pad,
            y,
            content_w,
            nh,
            radius::MD * s,
            1.0,
            palette.border_subtle,
        );
        let note = q
            .status_note
            .as_deref()
            .unwrap_or("Дані про квоти недоступні");
        renderer.draw_text_ellipsis(
            pixmap,
            note,
            cx,
            y + 18.0 * s,
            cw,
            11.5 * s,
            palette.text_muted,
            false,
        );
        y += nh + space::SM * s;
    } else {
        for win in &q.windows {
            let wh = 70.0 * s;
            fill_rounded_rect(
                pixmap,
                pad,
                y,
                content_w,
                wh,
                radius::MD * s,
                palette.surface,
            );
            stroke_rounded_rect(
                pixmap,
                pad,
                y,
                content_w,
                wh,
                radius::MD * s,
                1.0,
                palette.border_subtle,
            );

            let level = QuotaLevel::from_remaining(Some(win.remaining_percent));
            renderer.draw_text(
                pixmap,
                &win.label,
                cx,
                y + 10.0 * s,
                12.5 * s,
                palette.text_primary,
                true,
            );

            let pct = format!("{:.0}%", win.remaining_percent);
            let pw = renderer.measure_text(&pct, 18.0 * s, true);
            renderer.draw_text(
                pixmap,
                &pct,
                cx + cw - pw,
                y + 5.0 * s,
                18.0 * s,
                palette.text_primary,
                true,
            );

            let bar_y = y + 31.0 * s;
            let bar_h = 5.0 * s;
            fill_rounded_rect(pixmap, cx, bar_y, cw, bar_h, bar_h * 0.5, palette.track_bg);
            let frac = (win.remaining_percent / 100.0).clamp(0.0, 1.0);
            if frac > 0.005 {
                fill_rounded_rect(
                    pixmap,
                    cx,
                    bar_y,
                    (cw * frac).max(bar_h),
                    bar_h,
                    bar_h * 0.5,
                    palette.level_color(level),
                );
            }

            let abs_str = format!(
                "Скидання: {} ({})",
                format_reset_time(win.reset_at),
                format_absolute_reset(win.reset_at)
            );
            renderer.draw_text_ellipsis(
                pixmap,
                &abs_str,
                cx,
                bar_y + 10.0 * s,
                cw,
                10.5 * s,
                palette.text_muted,
                false,
            );
            y += wh + 6.0 * s;
        }
        y += 2.0 * s;
    }

    // Usage History Sparkline (24h / 7d toggleable, real samples only)
    let hist_h = 100.0 * s;
    fill_rounded_rect(
        pixmap,
        pad,
        y,
        content_w,
        hist_h,
        radius::MD * s,
        palette.surface,
    );
    stroke_rounded_rect(
        pixmap,
        pad,
        y,
        content_w,
        hist_h,
        radius::MD * s,
        1.0,
        palette.border_subtle,
    );

    let uk = config.language == crate::i18n::Lang::Uk;
    let hist_title = if uk { "Історія" } else { "History" };
    renderer.draw_text(
        pixmap,
        hist_title,
        cx,
        y + 10.0 * s,
        12.0 * s,
        palette.text_secondary,
        true,
    );
    let htw = renderer.measure_text(hist_title, 12.0 * s, true);

    // 24h / 7d toggle pills next to title
    for (idx, (hrs, lbl)) in [
        (24i64, if uk { "24г" } else { "24h" }),
        (168i64, if uk { "7д" } else { "7d" }),
    ]
    .iter()
    .enumerate()
    {
        let bw = 28.0 * s;
        let bx = cx + htw + 8.0 * s + idx as f32 * (bw + 4.0 * s);
        let br = RectF {
            x: bx,
            y: y + 8.0 * s,
            w: bw,
            h: 16.0 * s,
        };
        let act = FlyoutAction::DetailRange(q.id.clone(), *hrs);
        let active = hours == *hrs;
        let hov = hover_action == Some(&act);
        fill_rounded_rect(
            pixmap,
            br.x,
            br.y,
            br.w,
            br.h,
            radius::XS * s,
            if active {
                palette.accent_bg
            } else if hov {
                palette.hover
            } else {
                palette.badge_bg
            },
        );
        let lw = renderer.measure_text(lbl, 9.5 * s, active);
        renderer.draw_text(
            pixmap,
            lbl,
            br.x + (br.w - lw) * 0.5,
            br.y + 2.5 * s,
            9.5 * s,
            if active {
                palette.success
            } else {
                palette.text_muted
            },
            active,
        );
        layout.buttons.push((br, act));
    }

    let t = tr(config.language);
    let primary_id = q
        .primary_5h_window()
        .map(|w| w.id.as_str())
        .unwrap_or("primary");
    let samples = history.recent_for_window(q, primary_id, hours);

    // ETA forecast badge in top-right of history card (real history only!)
    if let Some((rate_hr, eta_mins)) = q
        .primary_remaining()
        .filter(|_| q.status.has_fresh_data())
        .and_then(|pct| history.estimate_exhaustion(q, primary_id, pct))
    {
        let eta_str = if eta_mins >= 60 {
            format!(
                "~{:.1}%/h · ~{}h {}m",
                rate_hr,
                eta_mins / 60,
                eta_mins % 60
            )
        } else {
            format!("~{:.1}%/h · ~{}m", rate_hr, eta_mins)
        };
        let ew = renderer.measure_text(&eta_str, 10.5 * s, true);
        renderer.draw_text(
            pixmap,
            &eta_str,
            cx + cw - ew,
            y + 10.5 * s,
            10.5 * s,
            palette.warning,
            true,
        );
    } else {
        let ew = renderer.measure_text(t.eta_not_enough, 9.5 * s, false);
        renderer.draw_text(
            pixmap,
            t.eta_not_enough,
            cx + cw - ew,
            y + 11.5 * s,
            9.5 * s,
            palette.text_muted,
            false,
        );
    }

    if samples.len() < 2 {
        renderer.draw_text_ellipsis(
            pixmap,
            "Історія ще накопичується — графік з'явиться після 2+ вимірів",
            cx,
            y + 42.0 * s,
            cw,
            11.0 * s,
            palette.text_muted,
            false,
        );
    } else {
        let gx = cx;
        let gy = y + 32.0 * s;
        let gw = cw;
        let gh = 48.0 * s;

        // Subtle baseline grid (0% and 100%)
        stroke_line(pixmap, gx, gy, gx + gw, gy, 1.0, palette.border_subtle);
        stroke_line(
            pixmap,
            gx,
            gy + gh,
            gx + gw,
            gy + gh,
            1.0,
            palette.border_subtle,
        );

        let t0 = samples.first().unwrap().recorded_at.timestamp() as f64;
        let t1 = samples.last().unwrap().recorded_at.timestamp() as f64;
        let span = (t1 - t0).max(1.0);

        let mut prev_pt: Option<(f32, f32, i64)> = None;
        for smp in &samples {
            let ts = smp.recorded_at.timestamp();
            let nx = ((ts as f64 - t0) / span) as f32;
            let ny = 1.0 - (smp.remaining_percent.clamp(0.0, 100.0) / 100.0);
            let px = gx + nx * gw;
            let py = gy + ny * gh;

            // Do not connect across gaps > 30 minutes
            if let Some((lx, ly, lts)) = prev_pt {
                if ts - lts <= 1800 {
                    stroke_line(pixmap, lx, ly, px, py, 1.8 * s, palette.success);
                }
            }
            fill_circle(pixmap, px, py, 2.2 * s, palette.success);
            prev_pt = Some((px, py, ts));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_compact_chip(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    rect: RectF,
    label: &str,
    active: bool,
    palette: &ThemePalette,
    s: f32,
    hovered: bool,
) {
    let bg = if active {
        palette.accent_bg
    } else if hovered {
        palette.hover
    } else {
        palette.surface
    };
    let border = if active {
        palette.success
    } else {
        palette.border_subtle
    };
    fill_rounded_rect(pixmap, rect.x, rect.y, rect.w, rect.h, radius::SM * s, bg);
    stroke_rounded_rect(
        pixmap,
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::SM * s,
        1.0,
        border,
    );
    let tw = renderer.measure_text(label, 11.2 * s, active);
    renderer.draw_text(
        pixmap,
        label,
        rect.x + (rect.w - tw) * 0.5,
        rect.y + (rect.h - 13.0 * s) * 0.5,
        11.2 * s,
        if active {
            palette.text_primary
        } else {
            palette.text_secondary
        },
        active,
    );
}

#[allow(clippy::too_many_arguments)]
fn render_settings(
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

fn make_preview_quotas(two_providers: bool) -> Vec<QuotaInfo> {
    let now = Utc::now();
    let mut v = vec![QuotaInfo {
        account_scope: None,
        id: "codex".to_string(),
        provider_name: "Codex".to_string(),
        short_name: "CDX".to_string(),
        plan: Some("Plus".to_string()),
        status: AvailabilityStatus::Connected,
        status_note: None,
        data_source: "preview".to_string(),
        windows: vec![
            QuotaWindow {
                id: "5h".to_string(),
                label: "Ліміт 5г".to_string(),
                remaining_percent: 73.0,
                used_percent: 27.0,
                reset_at: Some(now + Duration::minutes(134)),
            },
            QuotaWindow {
                id: "wk".to_string(),
                label: "Тижневий ліміт".to_string(),
                remaining_percent: 42.0,
                used_percent: 58.0,
                reset_at: Some(now + Duration::hours(78)),
            },
        ],
        last_updated: now,
    }];
    if two_providers {
        v.push(QuotaInfo {
            account_scope: None,
            id: "antigravity".to_string(),
            provider_name: "Antigravity".to_string(),
            short_name: "AGY".to_string(),
            plan: Some("Pro".to_string()),
            status: AvailabilityStatus::Connected,
            status_note: None,
            data_source: "preview".to_string(),
            windows: vec![
                QuotaWindow {
                    id: "5h".to_string(),
                    label: "Gemini · 5г".to_string(),
                    remaining_percent: 81.0,
                    used_percent: 19.0,
                    reset_at: Some(now + Duration::minutes(222)),
                },
                QuotaWindow {
                    id: "wk".to_string(),
                    label: "Gemini · Тиждень".to_string(),
                    remaining_percent: 26.0,
                    used_percent: 74.0,
                    reset_at: Some(now + Duration::hours(59)),
                },
            ],
            last_updated: now,
        });
    }
    v
}

#[allow(clippy::too_many_arguments)]
fn render_style_picker(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    config: &AppConfig,
    palette: &ThemePalette,
    page: usize,
    hover_action: Option<&FlyoutAction>,
    layout: &mut FlyoutLayout,
    pad: f32,
    mut y: f32,
    content_w: f32,
    hf: f32,
    s: f32,
) {
    // Live preview shows the hovered preset in real time, or the currently active preset!
    let preview_preset = match hover_action {
        Some(FlyoutAction::SelectStylePreset(p)) => *p,
        _ => config.style_preset,
    };
    let prev_pal = ThemePalette::resolve_preset(config.theme_mode, preview_preset)
        .with_accent(config.accent_override);
    let prev_icons = IconStyle::from_preset(preview_preset);
    let prev_r = (ThemePalette::effective_panel_radius(preview_preset, config.radius_override)
        * 0.85)
        .max(2.0)
        * s;

    // 1. REAL LIVE PREVIEW CARD (Taskbar Pill + Actual Flyout Layout + Quick Dark/Light toggle!)
    let prev_h = 234.0 * s;
    fill_rounded_rect(pixmap, pad, y, content_w, prev_h, prev_r, prev_pal.bg);
    stroke_rounded_rect(
        pixmap,
        pad,
        y,
        content_w,
        prev_h,
        prev_r,
        1.2 * s,
        prev_pal.border,
    );
    if matches!(preview_preset, StylePreset::Signature) {
        stroke_line(
            pixmap,
            pad + prev_r,
            y + 1.5,
            pad + content_w - prev_r,
            y + 1.5,
            2.0 * s,
            prev_pal.success,
        );
    }

    let px = pad + 10.0 * s;
    let pw = content_w - 20.0 * s;

    // Mini preview header: logo + preset label + Theme toggle chip + 3 style-matched icons
    renderer.draw_logo(
        pixmap,
        px.round() as i32,
        (y + 8.0 * s).round() as i32,
        (14.0 * s).round() as u32,
        prev_pal.is_dark,
    );
    let prev_title = preview_preset.label();
    if preview_preset == StylePreset::Paper {
        renderer.draw_serif(
            pixmap,
            prev_title,
            px + 20.0 * s,
            y + 8.0 * s,
            12.2 * s,
            prev_pal.text_primary,
            true,
        );
    } else if matches!(
        preview_preset,
        StylePreset::Terminal | StylePreset::Hud | StylePreset::Dot | StylePreset::Instrument
    ) {
        renderer.draw_mono_bold(
            pixmap,
            prev_title,
            px + 20.0 * s,
            y + 8.5 * s,
            11.8 * s,
            prev_pal.text_primary,
        );
    } else {
        renderer.draw_text(
            pixmap,
            prev_title,
            px + 20.0 * s,
            y + 8.0 * s,
            12.2 * s,
            prev_pal.text_primary,
            true,
        );
    }

    // Quick Dark/Light toggle button inside preview header
    let theme_chip_txt = if prev_pal.is_dark {
        "Темна"
    } else {
        "Світла"
    };
    let tcw = renderer.measure_text(theme_chip_txt, 10.0 * s, true) + 12.0 * s;
    let tc_rect = RectF {
        x: px + pw - 68.0 * s - tcw,
        y: y + 6.5 * s,
        w: tcw,
        h: 17.0 * s,
    };
    let tc_hov = hover_action == Some(&FlyoutAction::CycleTheme);
    fill_rounded_rect(
        pixmap,
        tc_rect.x,
        tc_rect.y,
        tc_rect.w,
        tc_rect.h,
        radius::XS * s,
        if tc_hov {
            prev_pal.hover
        } else {
            prev_pal.badge_bg
        },
    );
    renderer.draw_text(
        pixmap,
        theme_chip_txt,
        tc_rect.x + 6.0 * s,
        tc_rect.y + 2.5 * s,
        10.0 * s,
        prev_pal.text_secondary,
        true,
    );
    layout.buttons.push((tc_rect, FlyoutAction::CycleTheme));

    for (idx, ic) in [VectorIcon::Pin, VectorIcon::Refresh, VectorIcon::Settings]
        .iter()
        .enumerate()
    {
        let icx = px + pw - (2 - idx) as f32 * 20.0 * s - 8.0 * s;
        renderer.draw_ui_icon(
            pixmap,
            *ic,
            prev_icons,
            icx,
            y + 15.0 * s,
            13.0 * s,
            prev_pal.text_secondary,
            0.0,
            false,
        );
    }
    stroke_line(
        pixmap,
        px,
        y + 28.0 * s,
        px + pw,
        y + 28.0 * s,
        1.0,
        prev_pal.border_subtle,
    );

    // 1A. Real Taskbar Pill preview strip (like Design Lab!)
    let tb_strip_y = y + 32.0 * s;
    let tb_strip_h = 34.0 * s;
    let tb_bg = if prev_pal.is_dark {
        Color::from_rgba8(0x0D, 0x0F, 0x12, 230)
    } else {
        Color::from_rgba8(0xE6, 0xE9, 0xEE, 230)
    };
    fill_rounded_rect(pixmap, px, tb_strip_y, pw, tb_strip_h, 6.0 * s, tb_bg);
    let tb_demo = make_preview_quotas(true);
    let tb_s = s * 0.82;
    let tb_w_dip = crate::ui::taskbar::measure_pill_width_dip(
        renderer,
        &tb_demo,
        config.display_mode,
        preview_preset,
    );
    let tb_w_px = (tb_w_dip * tb_s).round().min(pw - 8.0 * s).max(40.0) as u32;
    let tb_h_px = (32.0 * tb_s).round().max(20.0) as u32;
    if let Some(tb_pm) = crate::ui::taskbar::render_taskbar_pixmap(
        renderer,
        &tb_demo,
        config.display_mode,
        preview_preset,
        !prev_pal.is_dark,
        crate::ui::taskbar::PillInteraction::Idle,
        tb_w_px,
        tb_h_px,
        tb_s,
    ) {
        let ox = px + (pw - tb_w_px as f32) * 0.5;
        let oy = tb_strip_y + (tb_strip_h - tb_h_px as f32) * 0.5;
        pixmap.draw_pixmap(
            ox.round() as i32,
            oy.round() as i32,
            tb_pm.as_ref(),
            &tiny_skia::PixmapPaint::default(),
            tiny_skia::Transform::identity(),
            None,
        );
    }

    // 1B. Real Flyout Layout preview below taskbar strip
    let two_prov = matches!(
        preview_preset.layout_kind(),
        LayoutKind::Terminal
            | LayoutKind::Orbit
            | LayoutKind::Instrument
            | LayoutKind::Swiss
            | LayoutKind::Modular
    );
    let demo_quotas = make_preview_quotas(two_prov);
    let body_dip = layouts::measure_overview_body_dip(&demo_quotas, preview_preset);
    let avail_dip = 160.0_f32;
    let body_y = tb_strip_y + tb_strip_h + 6.0 * s + ((avail_dip - body_dip).max(0.0) * 0.35) * s;
    let mut dummy_layout = FlyoutLayout::default();
    layouts::render_providers_layout(
        pixmap,
        renderer,
        &demo_quotas,
        preview_preset,
        &prev_pal,
        None,
        &mut dummy_layout,
        px,
        body_y,
        pw,
        s * 0.94,
    );

    y += prev_h + 10.0 * s;

    // 2. 2-Column Style Grid (8 per page x 3 pages = all 23 styles)
    let per_page = 8usize;
    let total_pages = (StylePreset::ALL.len() + per_page - 1) / per_page;
    let cur_page = page.min(total_pages.saturating_sub(1));
    let start = cur_page * per_page;
    let end = (start + per_page).min(StylePreset::ALL.len());

    let col_gap = 8.0 * s;
    let row_gap = 7.0 * s;
    let tile_w = (content_w - col_gap) * 0.5;
    let tile_h = 34.0 * s;

    for (i, &preset) in StylePreset::ALL[start..end].iter().enumerate() {
        let col = i % 2;
        let row = i / 2;
        let tx = pad + col as f32 * (tile_w + col_gap);
        let ty = y + row as f32 * (tile_h + row_gap);
        let rect = RectF {
            x: tx,
            y: ty,
            w: tile_w,
            h: tile_h,
        };
        let action = FlyoutAction::SelectStylePreset(preset);
        let is_selected = config.style_preset == preset;
        let is_hovered = hover_action == Some(&action);
        let p_pal = ThemePalette::resolve_preset(config.theme_mode, preset);

        fill_rounded_rect(
            pixmap,
            tx,
            ty,
            tile_w,
            tile_h,
            radius::SM * s,
            if is_selected {
                palette.accent_bg
            } else if is_hovered {
                palette.hover
            } else {
                palette.surface
            },
        );
        stroke_rounded_rect(
            pixmap,
            tx,
            ty,
            tile_w,
            tile_h,
            radius::SM * s,
            if is_selected { 1.4 } else { 1.0 },
            if is_selected {
                palette.success
            } else {
                palette.border_subtle
            },
        );

        // Color swatch dot representing the preset's accent/bg
        fill_circle(
            pixmap,
            tx + 13.0 * s,
            ty + tile_h * 0.5,
            4.5 * s,
            p_pal.success,
        );
        renderer.draw_text_ellipsis(
            pixmap,
            preset.label(),
            tx + 24.0 * s,
            ty + 9.5 * s,
            tile_w - 30.0 * s,
            12.0 * s,
            if is_selected {
                palette.text_primary
            } else {
                palette.text_secondary
            },
            is_selected,
        );
        layout.buttons.push((rect, action));
    }

    // 3. Pagination Footer (<  1 / 3  >)
    stroke_line(
        pixmap,
        pad,
        hf - 38.0 * s,
        pad + content_w,
        hf - 38.0 * s,
        1.0,
        palette.border_subtle,
    );
    let pbtn_w = 64.0 * s;
    let pbtn_h = 24.0 * s;
    let pbtn_y = hf - 31.0 * s;

    let prev_p = if cur_page == 0 {
        total_pages - 1
    } else {
        cur_page - 1
    };
    let next_p = (cur_page + 1) % total_pages;

    let r_prev = RectF {
        x: pad,
        y: pbtn_y,
        w: pbtn_w,
        h: pbtn_h,
    };
    let r_next = RectF {
        x: pad + content_w - pbtn_w,
        y: pbtn_y,
        w: pbtn_w,
        h: pbtn_h,
    };

    for (rect, txt, target_p) in [(r_prev, "‹ Назад", prev_p), (r_next, "Далі ›", next_p)]
    {
        let act = FlyoutAction::StylePickerPage(target_p);
        let hov = hover_action == Some(&act);
        fill_rounded_rect(
            pixmap,
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            radius::XS * s,
            if hov { palette.hover } else { palette.surface },
        );
        stroke_rounded_rect(
            pixmap,
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            radius::XS * s,
            1.0,
            palette.border_subtle,
        );
        let tw = renderer.measure_text(txt, 11.0 * s, true);
        renderer.draw_text(
            pixmap,
            txt,
            rect.x + (rect.w - tw) * 0.5,
            rect.y + 5.5 * s,
            11.0 * s,
            palette.text_primary,
            true,
        );
        layout.buttons.push((rect, act));
    }

    let page_txt = format!("Сторінка {} / {}  (23 стилі)", cur_page + 1, total_pages);
    let ptw = renderer.measure_text(&page_txt, 11.0 * s, false);
    renderer.draw_text(
        pixmap,
        &page_txt,
        pad + (content_w - ptw) * 0.5,
        pbtn_y + 5.5 * s,
        11.0 * s,
        palette.text_muted,
        false,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_vec_button(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    rect: RectF,
    icon: VectorIcon,
    palette: &ThemePalette,
    s: f32,
    hovered: bool,
    active: bool,
) {
    draw_vec_button_styled(
        pixmap,
        renderer,
        rect,
        icon,
        IconStyle::Fluent,
        palette,
        s,
        hovered,
        active,
        0.0,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_vec_button_styled(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    rect: RectF,
    icon: VectorIcon,
    style: IconStyle,
    palette: &ThemePalette,
    s: f32,
    hovered: bool,
    active: bool,
    rotation: f32,
) {
    let bg = if active {
        palette.accent_bg
    } else if hovered {
        palette.hover
    } else {
        Color::from_rgba8(0, 0, 0, 0)
    };
    if bg.alpha() > 0.0 {
        fill_rounded_rect(pixmap, rect.x, rect.y, rect.w, rect.h, radius::SM * s, bg);
    }
    let icon_col = if active {
        palette.success
    } else if hovered {
        palette.text_primary
    } else {
        palette.text_secondary
    };
    renderer.draw_ui_icon(
        pixmap,
        icon,
        style,
        rect.x + rect.w * 0.5,
        rect.y + rect.h * 0.5,
        15.0 * s,
        icon_col,
        rotation,
        active,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_value_row(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    rect: RectF,
    title: &str,
    value: &str,
    palette: &ThemePalette,
    s: f32,
    hovered: bool,
) {
    fill_rounded_rect(
        pixmap,
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::SM * s,
        if hovered {
            palette.hover
        } else {
            palette.surface
        },
    );
    stroke_rounded_rect(
        pixmap,
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::SM * s,
        1.0,
        palette.border_subtle,
    );
    renderer.draw_text(
        pixmap,
        title,
        rect.x + 12.0 * s,
        rect.y + 9.5 * s,
        12.5 * s,
        palette.text_primary,
        false,
    );
    let vw = renderer.measure_text(value, 11.5 * s, true);
    let pill_w = vw + 14.0 * s;
    let pill_h = 20.0 * s;
    let px = rect.x + rect.w - 8.0 * s - pill_w;
    let py = rect.y + (rect.h - pill_h) * 0.5;
    fill_rounded_rect(
        pixmap,
        px,
        py,
        pill_w,
        pill_h,
        radius::XS * s,
        palette.badge_bg,
    );
    renderer.draw_text(
        pixmap,
        value,
        px + 7.0 * s,
        py + 3.5 * s,
        11.5 * s,
        palette.text_secondary,
        true,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_toggle_row(
    pixmap: &mut Pixmap,
    renderer: &Renderer,
    rect: RectF,
    title: &str,
    enabled: bool,
    palette: &ThemePalette,
    s: f32,
    hovered: bool,
) {
    fill_rounded_rect(
        pixmap,
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::SM * s,
        if hovered {
            palette.hover
        } else {
            palette.surface
        },
    );
    stroke_rounded_rect(
        pixmap,
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::SM * s,
        1.0,
        palette.border_subtle,
    );
    renderer.draw_text(
        pixmap,
        title,
        rect.x + 12.0 * s,
        rect.y + 9.5 * s,
        12.5 * s,
        palette.text_primary,
        false,
    );

    // Compact Fluent-style toggle switch
    let tw = 34.0 * s;
    let th = 18.0 * s;
    let tx = rect.x + rect.w - 10.0 * s - tw;
    let ty = rect.y + (rect.h - th) * 0.5;
    fill_rounded_rect(
        pixmap,
        tx,
        ty,
        tw,
        th,
        th * 0.5,
        if enabled {
            palette.success
        } else {
            palette.track_bg
        },
    );
    let knob_r = 6.0 * s;
    let kx = if enabled {
        tx + tw - 9.0 * s
    } else {
        tx + 9.0 * s
    };
    fill_circle(
        pixmap,
        kx,
        ty + th * 0.5,
        knob_r,
        if enabled {
            palette.bg
        } else {
            palette.text_muted
        },
    );
}

fn find_critical_alert<'a>(
    quotas: &'a [QuotaInfo],
) -> Option<(&'a QuotaInfo, &'a crate::providers::QuotaWindow)> {
    quotas
        .iter()
        .filter_map(|q| {
            q.most_critical_window().and_then(|w| {
                if QuotaLevel::from_remaining(Some(w.remaining_percent)) == QuotaLevel::Critical {
                    Some((q, w))
                } else {
                    None
                }
            })
        })
        .min_by(|(_, a), (_, b)| {
            a.remaining_percent
                .partial_cmp(&b.remaining_percent)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
}

#[cfg(windows)]
pub mod win {
    use super::{render_flyout_pixmap_animated, FlyoutAction, FlyoutLayout, FlyoutView};
    use crate::config::AppConfig;
    use crate::history::UsageHistory;
    use crate::providers::QuotaInfo;
    use crate::ui::render::{update_layered_window_from_pixmap_alpha, Renderer};
    use crate::ui::taskbar::TaskbarAnchor;
    use crate::ui::theme::ThemePalette;
    use crate::updater::UpdateState;
    use windows::Win32::Foundation::HWND;

    #[allow(clippy::too_many_arguments)]
    pub fn prepare_flyout(
        renderer: &Renderer,
        quotas: &[QuotaInfo],
        history: &UsageHistory,
        config: &AppConfig,
        anchor: &TaskbarAnchor,
        view: &FlyoutView,
        refreshing: bool,
        hover_action: Option<&FlyoutAction>,
        pressed_action: Option<&FlyoutAction>,
        update_state: &UpdateState,
        backup_note: Option<&str>,
        refresh_angle: f32,
        slide_offset_x: i32,
        slide_offset_y: i32,
    ) -> (Option<(tiny_skia::Pixmap, i32, i32)>, FlyoutLayout) {
        let palette = ThemePalette::resolve_preset(config.theme_mode, config.style_preset)
            .with_accent(config.accent_override);
        let (pixmap_opt, layout) = render_flyout_pixmap_animated(
            renderer,
            quotas,
            history,
            config,
            &palette,
            view,
            refreshing,
            hover_action,
            pressed_action,
            update_state,
            backup_note,
            anchor.dpi_scale,
            refresh_angle,
        );

        let prepared = pixmap_opt.map(|pixmap| {
            let x = (anchor.x + anchor.width - layout.width as i32 + slide_offset_x).max(8);
            let y_pos = (anchor.taskbar_top
                - layout.height as i32
                - (10.0 * anchor.dpi_scale).round() as i32
                + slide_offset_y)
                .max(8);
            (pixmap, x, y_pos)
        });

        (prepared, layout)
    }

    pub fn apply_flyout(hwnd: HWND, pixmap: &tiny_skia::Pixmap, x: i32, y: i32, alpha: u8) {
        update_layered_window_from_pixmap_alpha(hwnd, pixmap, x, y, alpha);
    }
}

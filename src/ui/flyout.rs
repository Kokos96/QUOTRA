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

#[cfg(test)]
#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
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

#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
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
    let critical_alert = crate::providers::find_critical_alert(quotas);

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

mod overview;
use overview::*;
mod detail;
use detail::*;
mod settings;
use settings::*;
mod gallery;
use gallery::*;
mod controls;
use controls::*;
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

    #[allow(
        clippy::too_many_arguments,
        reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
    )]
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

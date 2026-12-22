use crate::config::AppConfig;
use crate::i18n::tr;
use crate::providers::QuotaInfo;
use crate::ui::render::{
    fill_circle, fill_rounded_rect, format_reset_time, stroke_line, stroke_rounded_rect,
    ProviderIcon, Renderer,
};
use crate::ui::theme::{QuotaLevel, ThemePalette};
use tiny_skia::Pixmap;

pub fn render_quickview_pixmap(
    renderer: &Renderer,
    quotas: &[QuotaInfo],
    config: &AppConfig,
    palette: &ThemePalette,
    s: f32,
) -> Option<Pixmap> {
    let t = tr(config.language);
    let w_dip = 258.0_f32;
    let rows = quotas.len().max(1);
    let h_dip = 34.0 + (rows as f32) * 34.0 + 10.0;
    let w = (w_dip * s).round() as u32;
    let h = (h_dip * s).round() as u32;
    let mut pixmap = Pixmap::new(w, h)?;
    let wf = w as f32;
    let hf = h as f32;
    let r = (ThemePalette::effective_panel_radius(config.style_preset, config.radius_override)
        * 0.85)
        .max(4.0)
        * s;

    fill_rounded_rect(&mut pixmap, 1.0, 1.0, wf - 2.0, hf - 2.0, r, palette.bg);
    stroke_rounded_rect(
        &mut pixmap,
        1.0,
        1.0,
        wf - 2.0,
        hf - 2.0,
        r,
        1.0,
        palette.border,
    );

    let pad = 11.0 * s;
    renderer.draw_logo(
        &mut pixmap,
        pad.round() as i32,
        (9.0 * s).round() as i32,
        (13.0 * s).round() as u32,
        palette.is_dark,
    );
    renderer.draw_text(
        &mut pixmap,
        &format!("QUOTRA · {}", t.quick_view),
        pad + 18.0 * s,
        8.5 * s,
        11.0 * s,
        palette.text_secondary,
        true,
    );
    stroke_line(
        &mut pixmap,
        pad,
        29.0 * s,
        wf - pad,
        29.0 * s,
        1.0,
        palette.border_subtle,
    );

    let mut y = 34.0 * s;
    if quotas.is_empty() {
        renderer.draw_text(
            &mut pixmap,
            t.loading_quotas,
            pad,
            y + 7.0 * s,
            11.0 * s,
            palette.text_muted,
            false,
        );
    } else {
        for q in quotas {
            let w0 = q.primary_5h_window();
            let p5 = w0.map(|w| w.remaining_percent);
            let pwk = q.weekly_window().map(|w| w.remaining_percent);
            let col = palette.level_color(QuotaLevel::from_remaining(p5));

            renderer.draw_provider_brand(
                &mut pixmap,
                ProviderIcon::from_id(&q.id),
                pad + 7.5 * s,
                y + 15.0 * s,
                14.0 * s,
                palette.text_primary,
            );
            renderer.draw_text(
                &mut pixmap,
                &q.provider_name,
                pad + 20.0 * s,
                y + 4.0 * s,
                12.0 * s,
                palette.text_primary,
                true,
            );

            let rst = w0
                .map(|w| {
                    let full = format_reset_time(w.reset_at);
                    full.strip_prefix("через ")
                        .unwrap_or(&full)
                        .split(" · ")
                        .next()
                        .unwrap_or("—")
                        .to_string()
                })
                .unwrap_or_else(|| "—".to_string());
            let sub = match pwk {
                Some(wk) => format!("5h {} · wk {:.0}%", rst, wk),
                None => format!("5h {}", rst),
            };
            renderer.draw_text(
                &mut pixmap,
                &sub,
                pad + 20.0 * s,
                y + 18.0 * s,
                9.8 * s,
                palette.text_muted,
                false,
            );

            let ptxt = match p5 {
                Some(v) if q.status.has_fresh_data() => format!("{v:.0}%"),
                Some(v) => format!("~{v:.0}%"),
                None => "—".into(),
            };
            let pw = renderer.measure_text(&ptxt, 15.0 * s, true);
            fill_circle(
                &mut pixmap,
                wf - pad - pw - 9.0 * s,
                y + 15.0 * s,
                2.8 * s,
                col,
            );
            renderer.draw_text(
                &mut pixmap,
                &ptxt,
                wf - pad - pw,
                y + 6.5 * s,
                15.0 * s,
                col,
                true,
            );

            y += 34.0 * s;
        }
    }

    Some(pixmap)
}

#[cfg(windows)]
pub mod win {
    use super::render_quickview_pixmap;
    use crate::config::AppConfig;
    use crate::providers::QuotaInfo;
    use crate::ui::render::{update_layered_window_from_pixmap_alpha, Renderer};
    use crate::ui::taskbar::TaskbarAnchor;
    use crate::ui::theme::ThemePalette;
    use windows::Win32::Foundation::HWND;

    pub fn prepare_quickview(
        renderer: &Renderer,
        quotas: &[QuotaInfo],
        config: &AppConfig,
        anchor: &TaskbarAnchor,
    ) -> Option<(tiny_skia::Pixmap, i32, i32)> {
        let palette = ThemePalette::resolve_preset(config.theme_mode, config.style_preset)
            .with_accent(config.accent_override);
        let pm = render_quickview_pixmap(renderer, quotas, config, &palette, anchor.dpi_scale)?;
        let x = (anchor.x + (anchor.width - pm.width() as i32) / 2).max(8);
        let y = (anchor.taskbar_top - pm.height() as i32 - (8.0 * anchor.dpi_scale).round() as i32)
            .max(8);
        Some((pm, x, y))
    }

    pub fn apply_quickview(hwnd: HWND, pixmap: &tiny_skia::Pixmap, x: i32, y: i32, alpha: u8) {
        update_layered_window_from_pixmap_alpha(hwnd, pixmap, x, y, alpha);
    }
}

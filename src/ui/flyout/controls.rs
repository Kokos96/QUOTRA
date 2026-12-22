use super::*;

#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn draw_vec_button(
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

#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn draw_vec_button_styled(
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

#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn draw_value_row(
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

#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn draw_toggle_row(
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
#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub(super) fn draw_compact_chip(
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

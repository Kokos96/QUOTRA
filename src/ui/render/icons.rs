use super::*;

pub fn draw_vector_icon(
    pixmap: &mut Pixmap,
    icon: VectorIcon,
    cx: f32,
    cy: f32,
    size: f32,
    color: Color,
) {
    draw_vector_icon_styled(pixmap, icon, IconStyle::Fluent, cx, cy, size, color, 0.0);
}

/// Draws crisp style-adapted 24x24 designer vector UI icons for every StylePreset.
#[allow(
    clippy::too_many_arguments,
    reason = "Immediate-mode painting keeps geometry, appearance and interaction inputs explicit"
)]
pub fn draw_vector_icon_styled(
    pixmap: &mut Pixmap,
    icon: VectorIcon,
    style: IconStyle,
    cx: f32,
    cy: f32,
    size: f32,
    color: Color,
    rotation: f32,
) {
    let mut paint = Paint::default();
    paint.set_color(color);
    paint.anti_alias = true;

    let sw = match style {
        IconStyle::Pure => (size * 0.085).max(1.0),
        IconStyle::Signature | IconStyle::Graphite => (size * 0.105).max(1.2),
        IconStyle::Terminal => (size * 0.115).max(1.3),
        _ => (size * 0.115).max(1.25),
    };
    let (cap, join) = match style {
        IconStyle::Terminal => (LineCap::Square, LineJoin::Miter),
        _ => (LineCap::Round, LineJoin::Round),
    };
    let stroke = Stroke {
        width: sw,
        line_cap: cap,
        line_join: join,
        ..Stroke::default()
    };

    // Normalized 24x24 icon coordinate space centered at (12, 12)
    let pt = |ux: f32, uy: f32| -> (f32, f32) {
        let dx = (ux - 12.0) * (size / 24.0);
        let dy = (uy - 12.0) * (size / 24.0);
        if rotation.abs() < 0.001 {
            (cx + dx, cy + dy)
        } else {
            let (s, c) = rotation.sin_cos();
            (cx + dx * c - dy * s, cy + dx * s + dy * c)
        }
    };

    let stroke_poly = |pm: &mut Pixmap, pts: &[(f32, f32)], close: bool| {
        if pts.is_empty() {
            return;
        }
        let mut pb = PathBuilder::new();
        let (x0, y0) = pt(pts[0].0, pts[0].1);
        pb.move_to(x0, y0);
        for &(x, y) in &pts[1..] {
            let (px, py) = pt(x, y);
            pb.line_to(px, py);
        }
        if close {
            pb.close();
        }
        if let Some(p) = pb.finish() {
            pm.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
        }
    };

    let stroke_arc = |pm: &mut Pixmap, r_u: f32, a0: f32, a1: f32, steps: usize| {
        let mut pb = PathBuilder::new();
        for i in 0..=steps {
            let a = a0 + (a1 - a0) * (i as f32 / steps as f32);
            let (px, py) = pt(12.0 + r_u * a.cos(), 12.0 + r_u * a.sin());
            if i == 0 {
                pb.move_to(px, py);
            } else {
                pb.line_to(px, py);
            }
        }
        if let Some(p) = pb.finish() {
            pm.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
        }
    };

    match icon {
        VectorIcon::Refresh => match style {
            IconStyle::Signature | IconStyle::Pro => {
                // Sleek Lucide-style dual-arc sync arrows
                stroke_arc(pixmap, 7.5, -2.55, -0.35, 16);
                stroke_poly(pixmap, &[(16.2, 6.2), (19.1, 9.3), (15.4, 9.8)], false);
                stroke_arc(pixmap, 7.5, 0.60, 2.80, 16);
                stroke_poly(pixmap, &[(7.8, 17.8), (4.9, 14.7), (8.6, 14.2)], false);
            }
            IconStyle::Orbit => {
                // Orbital ring with orbiting satellite dot
                stroke_arc(pixmap, 7.5, 0.0, std::f32::consts::TAU, 28);
                let (sx, sy) = pt(
                    12.0 + 7.5 * (rotation - 0.8).cos(),
                    12.0 + 7.5 * (rotation - 0.8).sin(),
                );
                fill_circle(pixmap, sx, sy, sw * 1.45, color);
                fill_circle(pixmap, cx, cy, sw * 0.9, color);
            }
            IconStyle::Dot => {
                // 8-dot circular pulse ring
                for i in 0..8 {
                    let a = (i as f32) * (PI / 4.0) + rotation;
                    let (dx, dy) = (cx + size * 0.33 * a.cos(), cy + size * 0.33 * a.sin());
                    let r = if i == 0 { sw * 1.25 } else { sw * 0.72 };
                    fill_circle(pixmap, dx, dy, r, color);
                }
            }
            IconStyle::Terminal => {
                // Sharp angular box-loop refresh
                stroke_poly(
                    pixmap,
                    &[(18.5, 9.0), (18.5, 5.5), (5.5, 5.5), (5.5, 12.0)],
                    false,
                );
                stroke_poly(pixmap, &[(16.2, 7.2), (18.5, 9.5), (20.8, 7.2)], false);
                stroke_poly(
                    pixmap,
                    &[(5.5, 15.0), (5.5, 18.5), (18.5, 18.5), (18.5, 12.0)],
                    false,
                );
                stroke_poly(pixmap, &[(3.2, 16.8), (5.5, 14.5), (7.8, 16.8)], false);
            }
            _ => {
                // Clean Lucide RotateCw (Fluent fallback, Graphite, Pure)
                stroke_arc(pixmap, 7.5, -0.55, 4.45, 24);
                stroke_poly(pixmap, &[(19.5, 4.5), (19.5, 9.2), (14.8, 9.2)], false);
            }
        },
        VectorIcon::Settings => match style {
            IconStyle::Signature | IconStyle::Pure => {
                // Minimalist 2-line / 3-line Lucide sliders
                let ys = if style == IconStyle::Pure {
                    &[8.5, 15.5][..]
                } else {
                    &[6.5, 12.0, 17.5][..]
                };
                let ks = if style == IconStyle::Pure {
                    &[15.5, 8.5][..]
                } else {
                    &[15.5, 8.5, 14.0][..]
                };
                for (&y, &k) in ys.iter().zip(ks.iter()) {
                    stroke_poly(pixmap, &[(4.5, y), (k - 2.2, y)], false);
                    stroke_poly(pixmap, &[(k + 2.2, y), (19.5, y)], false);
                    let (kx, ky) = pt(k, y);
                    if let Some(c) = PathBuilder::from_circle(kx, ky, size * (2.0 / 24.0)) {
                        pixmap.stroke_path(&c, &paint, &stroke, Transform::identity(), None);
                    }
                }
            }
            IconStyle::Graphite | IconStyle::Terminal => {
                // Crisp architectural hexagon nut with center hole
                let mut hex = [(0.0_f32, 0.0_f32); 6];
                for (i, point) in hex.iter_mut().enumerate() {
                    let a = (i as f32) * (PI / 3.0) - PI / 6.0;
                    *point = (12.0 + 8.0 * a.cos(), 12.0 + 8.0 * a.sin());
                }
                stroke_poly(pixmap, &hex, true);
                if let Some(c) = PathBuilder::from_circle(cx, cy, size * (2.7 / 24.0)) {
                    pixmap.stroke_path(&c, &paint, &stroke, Transform::identity(), None);
                }
            }
            IconStyle::Pro => {
                // Vertical 3-band telemetry equalizer
                for &(x, k) in &[(6.5, 9.0), (12.0, 15.0), (17.5, 10.5)] {
                    stroke_poly(pixmap, &[(x, 4.5), (x, k - 2.2)], false);
                    stroke_poly(pixmap, &[(x, k + 2.2), (x, 19.5)], false);
                    let (kx, ky) = pt(x, k);
                    fill_circle(pixmap, kx, ky, size * (1.8 / 24.0), color);
                }
            }
            IconStyle::Orbit => {
                // Concentric orbital rings
                stroke_arc(pixmap, 8.0, 0.0, std::f32::consts::TAU, 28);
                stroke_arc(pixmap, 4.2, 0.0, std::f32::consts::TAU, 20);
                fill_circle(pixmap, cx, cy, sw * 0.9, color);
            }
            IconStyle::Dot => {
                // Nothing OS 3x3 precision dot matrix
                for r in -1..=1 {
                    for c in -1..=1 {
                        let rad = if r == 0 && c == 0 {
                            sw * 0.55
                        } else {
                            sw * 0.85
                        };
                        fill_circle(
                            pixmap,
                            cx + c as f32 * size * 0.25,
                            cy + r as f32 * size * 0.25,
                            rad,
                            color,
                        );
                    }
                }
            }
            IconStyle::Fluent => {
                // Clean 8-tooth Fluent fallback gear
                stroke_arc(pixmap, 3.0, 0.0, std::f32::consts::TAU, 18);
                stroke_arc(pixmap, 6.6, 0.0, std::f32::consts::TAU, 24);
                for i in 0..8 {
                    let a = (i as f32) * (PI / 4.0);
                    stroke_poly(
                        pixmap,
                        &[
                            (12.0 + 6.6 * a.cos(), 12.0 + 6.6 * a.sin()),
                            (12.0 + 9.0 * a.cos(), 12.0 + 9.0 * a.sin()),
                        ],
                        false,
                    );
                }
            }
        },
        VectorIcon::Pin => match style {
            IconStyle::Signature | IconStyle::Pure => {
                // Sleek Lucide Bookmark-Pin
                stroke_poly(
                    pixmap,
                    &[
                        (7.0, 4.5),
                        (17.0, 4.5),
                        (17.0, 19.5),
                        (12.0, 15.8),
                        (7.0, 19.5),
                    ],
                    true,
                );
            }
            IconStyle::Graphite | IconStyle::Orbit => {
                // Minimalist target-lock pin (circle + center dot)
                stroke_arc(pixmap, 7.2, 0.0, std::f32::consts::TAU, 24);
                fill_circle(pixmap, cx, cy, size * (2.4 / 24.0), color);
            }
            IconStyle::Dot => {
                // Precision vertical dot-pin
                fill_circle(pixmap, cx, cy - size * 0.22, size * 0.14, color);
                fill_circle(pixmap, cx, cy + size * 0.04, size * 0.08, color);
                fill_circle(pixmap, cx, cy + size * 0.26, size * 0.06, color);
            }
            IconStyle::Terminal => {
                // Sharp geometric diamond lock
                stroke_poly(
                    pixmap,
                    &[(12.0, 4.2), (19.2, 12.0), (12.0, 19.8), (4.8, 12.0)],
                    true,
                );
                fill_circle(pixmap, cx, cy, size * (1.7 / 24.0), color);
            }
            IconStyle::Pro | IconStyle::Fluent => {
                // Clean Lucide upright pushpin
                stroke_poly(pixmap, &[(8.5, 4.5), (15.5, 4.5)], false);
                stroke_poly(
                    pixmap,
                    &[
                        (9.5, 4.5),
                        (9.5, 10.0),
                        (6.5, 13.5),
                        (17.5, 13.5),
                        (14.5, 10.0),
                        (14.5, 4.5),
                    ],
                    false,
                );
                stroke_poly(pixmap, &[(12.0, 13.5), (12.0, 20.0)], false);
            }
        },
        VectorIcon::Back => {
            stroke_poly(pixmap, &[(19.0, 12.0), (5.5, 12.0)], false);
            stroke_poly(pixmap, &[(11.5, 6.2), (5.5, 12.0), (11.5, 17.8)], false);
        }
        VectorIcon::ChevronRight => {
            stroke_poly(pixmap, &[(9.2, 6.5), (15.0, 12.0), (9.2, 17.5)], false);
        }
        VectorIcon::Minus => {
            stroke_poly(pixmap, &[(5.5, 12.0), (18.5, 12.0)], false);
        }
        VectorIcon::Plus => {
            stroke_poly(pixmap, &[(5.5, 12.0), (18.5, 12.0)], false);
            stroke_poly(pixmap, &[(12.0, 5.5), (12.0, 18.5)], false);
        }
        VectorIcon::Warning => {
            stroke_poly(pixmap, &[(12.0, 4.0), (20.2, 18.8), (3.8, 18.8)], true);
            stroke_poly(pixmap, &[(12.0, 9.5), (12.0, 13.8)], false);
            let (dx, dy) = pt(12.0, 16.4);
            fill_circle(pixmap, dx, dy, sw * 0.72, color);
        }
    }
}

/// Draws crisp minimalist monochrome vector brand icons for AI providers.
pub fn draw_provider_icon(
    pixmap: &mut Pixmap,
    icon: ProviderIcon,
    cx: f32,
    cy: f32,
    size: f32,
    color: Color,
) {
    let mut paint = Paint::default();
    paint.set_color(color);
    paint.anti_alias = true;
    let sw = (size * 0.105).max(1.15);
    let stroke = Stroke {
        width: sw,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };

    match icon {
        ProviderIcon::Codex => {
            // OpenAI / ChatGPT-style 6-petal geometric rosette
            let r_orbit = size * 0.21;
            let r_petal = size * 0.17;
            for i in 0..6 {
                let ang = (i as f32) * (PI / 3.0) - PI / 6.0;
                let px = cx + r_orbit * ang.cos();
                let py = cy + r_orbit * ang.sin();
                if let Some(c) = PathBuilder::from_circle(px, py, r_petal) {
                    pixmap.stroke_path(&c, &paint, &stroke, Transform::identity(), None);
                }
            }
        }
        ProviderIcon::Antigravity => {
            // Stylized geometric Antigravity 'A' chevron with inner levitating bar
            let mut pb = PathBuilder::new();
            pb.move_to(cx - size * 0.34, cy + size * 0.34);
            pb.line_to(cx, cy - size * 0.36);
            pb.line_to(cx + size * 0.34, cy + size * 0.34);
            // Floating curved/angled crossbar
            pb.move_to(cx - size * 0.18, cy + size * 0.10);
            pb.quad_to(cx, cy - size * 0.02, cx + size * 0.18, cy + size * 0.10);
            if let Some(p) = pb.finish() {
                pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
            }
        }
        ProviderIcon::Claude => {
            // Anthropic / Claude 8-ray spark starburst
            let r_long = size * 0.40;
            let r_short = size * 0.28;
            let r_inner = size * 0.09;
            for i in 0..8 {
                let ang = (i as f32) * (PI / 4.0);
                let r_out = if i % 2 == 0 { r_long } else { r_short };
                stroke_line(
                    pixmap,
                    cx + r_inner * ang.cos(),
                    cy + r_inner * ang.sin(),
                    cx + r_out * ang.cos(),
                    cy + r_out * ang.sin(),
                    sw * 1.05,
                    color,
                );
            }
        }
        ProviderIcon::DeepSeek => {
            // Minimalist geometric whale silhouette (body + tail fin + eye dot)
            let mut pb = PathBuilder::new();
            // Rounded whale body
            pb.move_to(cx - size * 0.36, cy + size * 0.06);
            pb.cubic_to(
                cx - size * 0.36,
                cy - size * 0.30,
                cx + size * 0.14,
                cy - size * 0.30,
                cx + size * 0.18,
                cy + size * 0.04,
            );
            // Tail sweep up-right
            pb.cubic_to(
                cx + size * 0.24,
                cy - size * 0.12,
                cx + size * 0.38,
                cy - size * 0.16,
                cx + size * 0.40,
                cy - size * 0.24,
            );
            pb.cubic_to(
                cx + size * 0.36,
                cy + size * 0.02,
                cx + size * 0.26,
                cy + size * 0.24,
                cx + size * 0.02,
                cy + size * 0.26,
            );
            // Flat belly back to nose
            pb.cubic_to(
                cx - size * 0.24,
                cy + size * 0.28,
                cx - size * 0.36,
                cy + size * 0.20,
                cx - size * 0.36,
                cy + size * 0.06,
            );
            pb.close();
            if let Some(p) = pb.finish() {
                pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
            }
            fill_circle(pixmap, cx - size * 0.18, cy - size * 0.02, sw * 0.75, color);
        }
        ProviderIcon::Generic => {
            if let Some(c) = PathBuilder::from_circle(cx, cy, size * 0.32) {
                pixmap.stroke_path(&c, &paint, &stroke, Transform::identity(), None);
            }
        }
    }
}

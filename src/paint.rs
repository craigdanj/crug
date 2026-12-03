//! Low-level painting helpers used by skins.
//!
//! egui only paints flat colours, so everything that needs a gradient
//! (machined knob caps, glowing screens, the coloured analyser bands) is built
//! from vertex-coloured meshes here. A triangle fan with per-vertex colours
//! reproduces a *linear* gradient exactly, which is all we need.

use egui::epaint::{Mesh, RectShape};
use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};
use std::f32::consts::TAU;

/// Return `c` with its alpha scaled by `a` (0..=1).
#[inline]
pub fn alpha(c: Color32, a: f32) -> Color32 {
    c.gamma_multiply(a.clamp(0.0, 1.0))
}

/// Lerp two colours in gamma space.
#[inline]
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t.clamp(0.0, 1.0))
}

/// Lighten (t > 0) towards white or darken (t < 0) towards black.
pub fn shade(c: Color32, t: f32) -> Color32 {
    if t >= 0.0 {
        mix(c, Color32::from_rgba_premultiplied(255, 255, 255, c.a()), t)
    } else {
        mix(c, Color32::from_rgba_premultiplied(0, 0, 0, c.a()), -t)
    }
}

/// Points around a rounded rectangle (clockwise, starting top-left).
pub fn rounded_rect_points(rect: Rect, radius: f32) -> Vec<Pos2> {
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5).max(0.0);
    let segs = ((r * 0.6) as usize).clamp(3, 16);
    let mut pts = Vec::with_capacity(segs * 4 + 4);
    let corners = [
        (Pos2::new(rect.left() + r, rect.top() + r), 0.5 * TAU),     // top-left
        (Pos2::new(rect.right() - r, rect.top() + r), 0.75 * TAU),   // top-right
        (Pos2::new(rect.right() - r, rect.bottom() - r), 0.0),       // bottom-right
        (Pos2::new(rect.left() + r, rect.bottom() - r), 0.25 * TAU), // bottom-left
    ];
    for (c, a0) in corners {
        for i in 0..=segs {
            let a = a0 + (i as f32 / segs as f32) * 0.25 * TAU;
            pts.push(c + r * Vec2::angled(a));
        }
    }
    pts
}

/// Points around a circle.
pub fn circle_points(center: Pos2, radius: f32) -> Vec<Pos2> {
    let n = ((radius * 0.9) as usize).clamp(24, 96);
    (0..n)
        .map(|i| center + radius * Vec2::angled(i as f32 / n as f32 * TAU))
        .collect()
}

/// Fill a convex polygon with a colour computed per vertex.
pub fn fill_convex(painter: &Painter, pts: &[Pos2], color_at: impl Fn(Pos2) -> Color32) {
    if pts.len() < 3 {
        return;
    }
    let centroid = pts.iter().fold(Vec2::ZERO, |acc, p| acc + p.to_vec2()) / pts.len() as f32;
    let centroid = centroid.to_pos2();
    let mut mesh = Mesh::default();
    mesh.colored_vertex(centroid, color_at(centroid));
    for p in pts {
        mesh.colored_vertex(*p, color_at(*p));
    }
    let n = pts.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    painter.add(Shape::mesh(mesh));
}

/// Vertical linear gradient across `[y0, y1]`.
pub fn v_gradient(top: Color32, bottom: Color32, y0: f32, y1: f32) -> impl Fn(Pos2) -> Color32 {
    move |p: Pos2| mix(top, bottom, (p.y - y0) / (y1 - y0).max(1.0))
}

/// Rounded rectangle with a vertical gradient fill.
pub fn rrect_gradient(painter: &Painter, rect: Rect, radius: f32, top: Color32, bottom: Color32) {
    let pts = rounded_rect_points(rect, radius);
    fill_convex(painter, &pts, v_gradient(top, bottom, rect.top(), rect.bottom()));
}

/// Disc with a vertical gradient fill.
pub fn disc_gradient(painter: &Painter, center: Pos2, radius: f32, top: Color32, bottom: Color32) {
    let pts = circle_points(center, radius);
    fill_convex(painter, &pts, v_gradient(top, bottom, center.y - radius, center.y + radius));
}

/// Disc with a radial gradient (centre colour fading to rim colour).
pub fn disc_radial(painter: &Painter, center: Pos2, radius: f32, inner: Color32, outer: Color32) {
    let pts = circle_points(center, radius);
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, inner);
    for p in &pts {
        mesh.colored_vertex(*p, outer);
    }
    let n = pts.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    painter.add(Shape::mesh(mesh));
}

/// Soft, blurred rectangle — used for drop shadows and glows.
pub fn soft_rect(painter: &Painter, rect: Rect, radius: f32, color: Color32, blur: f32) {
    painter.add(
        RectShape::filled(rect, CornerRadius::same(radius.round().clamp(0.0, 255.0) as u8), color)
            .with_blur_width(blur),
    );
}

/// Soft, blurred disc.
pub fn soft_circle(painter: &Painter, center: Pos2, radius: f32, color: Color32, blur: f32) {
    soft_rect(painter, Rect::from_center_size(center, Vec2::splat(radius * 2.0)), radius, color, blur);
}

/// Inset effect: darker inner shadow along the top edge of a recessed shape.
pub fn inner_shadow(painter: &Painter, rect: Rect, radius: f32, strength: f32) {
    let steps = 5;
    for i in 0..steps {
        let t = i as f32 / steps as f32;
        let r = rect.shrink(i as f32 * 0.6).translate(Vec2::new(0.0, i as f32 * 0.7));
        let r = r.intersect(rect);
        painter.rect_stroke(
            r,
            CornerRadius::same((radius - i as f32 * 0.6).max(0.0) as u8),
            Stroke::new(1.2, Color32::from_black_alpha(((1.0 - t) * 90.0 * strength) as u8)),
            StrokeKind::Inside,
        );
    }
}

/// Points along an arc. Angles in radians, 0 = +x, increasing clockwise (screen space).
pub fn arc_points(center: Pos2, radius: f32, a0: f32, a1: f32) -> Vec<Pos2> {
    let n = (((a1 - a0).abs() * radius * 0.25) as usize).clamp(6, 128);
    (0..=n)
        .map(|i| center + radius * Vec2::angled(a0 + (a1 - a0) * i as f32 / n as f32))
        .collect()
}

/// Stroke an arc.
pub fn arc(painter: &Painter, center: Pos2, radius: f32, a0: f32, a1: f32, stroke: Stroke) {
    if (a1 - a0).abs() < 1e-3 {
        return;
    }
    painter.add(Shape::line(arc_points(center, radius, a0, a1), stroke));
}

/// A line with a soft coloured glow around it.
pub fn glow_line(painter: &Painter, a: Pos2, b: Pos2, width: f32, color: Color32, glow: f32) {
    if glow > 0.0 {
        for (w, al) in [(width + 7.0, 0.07), (width + 4.0, 0.12), (width + 2.0, 0.22)] {
            painter.line_segment([a, b], Stroke::new(w, alpha(color, al * glow)));
        }
    }
    painter.line_segment([a, b], Stroke::new(width, color));
    // round caps
    painter.circle_filled(a, width * 0.5, color);
    painter.circle_filled(b, width * 0.5, color);
}

/// Filled area under a polyline, with a gradient that varies along x
/// (`color_at_x` gives the colour at the top edge) and fades towards the baseline.
pub fn area_fill(
    painter: &Painter,
    pts: &[Pos2],
    baseline: impl Fn(f32) -> f32,
    color_at_x: impl Fn(f32) -> Color32,
    bottom_alpha: f32,
) {
    if pts.len() < 2 {
        return;
    }
    let mut mesh = Mesh::default();
    for p in pts {
        let c = color_at_x(p.x);
        let b = baseline(p.x);
        mesh.colored_vertex(Pos2::new(p.x, p.y.min(b)), c);
        mesh.colored_vertex(Pos2::new(p.x, b), alpha(c, bottom_alpha));
    }
    for i in 0..(pts.len() as u32 - 1) {
        let a = i * 2;
        mesh.add_triangle(a, a + 1, a + 2);
        mesh.add_triangle(a + 1, a + 3, a + 2);
    }
    painter.add(Shape::mesh(mesh));
}

/// Multi-stop horizontal gradient lookup.
pub fn gradient_stops(stops: &[(f32, Color32)], t: f32) -> Color32 {
    match stops {
        [] => Color32::TRANSPARENT,
        [only] => only.1,
        _ => {
            if t <= stops[0].0 {
                return stops[0].1;
            }
            for w in stops.windows(2) {
                let (t0, c0) = w[0];
                let (t1, c1) = w[1];
                if t <= t1 {
                    return mix(c0, c1, (t - t0) / (t1 - t0).max(1e-6));
                }
            }
            stops[stops.len() - 1].1
        }
    }
}

/// Text drawn with a 1px offset highlight below it, so it looks engraved into the panel.
pub fn engraved_text(
    painter: &Painter,
    pos: Pos2,
    anchor: egui::Align2,
    text: &str,
    font: egui::FontId,
    color: Color32,
    bold: bool,
) -> Rect {
    painter.text(pos + Vec2::new(0.0, 1.0), anchor, text, font.clone(), Color32::from_black_alpha(110));
    if bold {
        // multi-strike: heavier text from a light face; more strikes for larger sizes
        let strikes = (font.size / 9.0).ceil().clamp(1.0, 6.0) as i32;
        for i in 1..=strikes {
            painter.text(pos + Vec2::new(i as f32 * 0.4, 0.0), anchor, text, font.clone(), color);
        }
    }
    painter.text(pos, anchor, text, font, color)
}

/// Fill between a polyline and a horizontal line at `base_y`, above or below it.
/// `color_at_x` gives the colour at the curve; it fades to `edge_alpha` at the base line.
pub fn fill_between(painter: &Painter, pts: &[Pos2], base_y: f32, color_at_x: impl Fn(f32) -> Color32, edge_alpha: f32) {
    if pts.len() < 2 {
        return;
    }
    let mut mesh = Mesh::default();
    for p in pts {
        let c = color_at_x(p.x);
        mesh.colored_vertex(*p, c);
        mesh.colored_vertex(Pos2::new(p.x, base_y), alpha(c, edge_alpha));
    }
    for i in 0..(pts.len() as u32 - 1) {
        let a = i * 2;
        mesh.add_triangle(a, a + 1, a + 2);
        mesh.add_triangle(a + 1, a + 3, a + 2);
    }
    painter.add(Shape::mesh(mesh));
}

/// Curve with an optional glow underlay.
pub fn glow_curve(painter: &Painter, pts: Vec<Pos2>, width: f32, color: Color32, glow: f32) {
    if glow > 0.0 {
        painter.add(Shape::line(pts.clone(), Stroke::new(width + 6.0, alpha(color, 0.08 * glow))));
        painter.add(Shape::line(pts.clone(), Stroke::new(width + 2.5, alpha(color, 0.16 * glow))));
    }
    painter.add(Shape::line(pts, Stroke::new(width, color)));
}

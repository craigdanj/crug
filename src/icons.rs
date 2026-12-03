//! Vector icons drawn with strokes, so they scale and take any colour.

use crate::paint::{arc, arc_points};
use egui::{epaint::PathShape, Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use std::f32::consts::{PI, TAU};

/// Built-in icon set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Power,
    /// Phase invert (Ø).
    Phase,
    /// Solo / monitor.
    Headphones,
    Mute,
    ChevronLeft,
    ChevronRight,
    ChevronUp,
    ChevronDown,
    /// Arrow in a circle (navigation).
    ArrowLeft,
    ArrowRight,
    /// Save / export.
    Upload,
    /// Load / import.
    Download,
    Gear,
    Plus,
    Minus,
    Close,
    Play,
    Stop,
    Record,
    Loop,
    /// Valve saturation.
    Tube,
    Tape,
    Diode,
    Sine,
    Saw,
    Square,
    Link,
    Rewind,
    FastForward,
    Metronome,
}

/// Paint `icon` centred in `rect` with `color`.
pub fn paint_icon(p: &Painter, icon: Icon, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let c = rect.center();
    let w = (s * 0.1).clamp(1.2, 2.4);
    let st = Stroke::new(w, color);
    let r = s * 0.5;
    let pt = |x: f32, y: f32| c + Vec2::new(x * r, y * r);
    let line = |a: Pos2, b: Pos2| {
        p.line_segment([a, b], st);
    };
    let poly = |pts: Vec<Pos2>, closed: bool, fill: Color32| {
        let shape = if closed {
            PathShape::convex_polygon(pts, fill, st)
        } else {
            PathShape::line(pts, st)
        };
        p.add(Shape::Path(shape));
    };

    match icon {
        Icon::Power => {
            let gap = 0.2 * TAU;
            arc(p, c, r * 0.72, -0.25 * TAU + gap * 0.5, 0.75 * TAU - gap * 0.5, st);
            line(pt(0.0, -0.95), pt(0.0, -0.15));
        }
        Icon::Phase => {
            p.circle_stroke(c, r * 0.6, st);
            line(pt(-0.75, 0.75), pt(0.75, -0.75));
        }
        Icon::Headphones => {
            arc(p, c + Vec2::new(0.0, r * 0.1), r * 0.72, 0.5 * TAU, TAU, st);
            for sx in [-1.0, 1.0] {
                let cup = Rect::from_center_size(pt(sx * 0.62, 0.38), Vec2::new(r * 0.36, r * 0.62));
                p.rect_filled(cup, r * 0.14, color);
            }
        }
        Icon::Mute => {
            poly(vec![pt(-0.85, -0.3), pt(-0.45, -0.3), pt(0.0, -0.75), pt(0.0, 0.75), pt(-0.45, 0.3), pt(-0.85, 0.3)], true, Color32::TRANSPARENT);
            line(pt(0.3, -0.3), pt(0.9, 0.3));
            line(pt(0.3, 0.3), pt(0.9, -0.3));
        }
        Icon::ChevronLeft => poly(vec![pt(0.25, -0.55), pt(-0.25, 0.0), pt(0.25, 0.55)], false, color),
        Icon::ChevronRight => poly(vec![pt(-0.25, -0.55), pt(0.25, 0.0), pt(-0.25, 0.55)], false, color),
        Icon::ChevronUp => poly(vec![pt(-0.55, 0.25), pt(0.0, -0.25), pt(0.55, 0.25)], false, color),
        Icon::ChevronDown => poly(vec![pt(-0.55, -0.25), pt(0.0, 0.25), pt(0.55, -0.25)], false, color),
        Icon::ArrowLeft | Icon::ArrowRight => {
            let d = if icon == Icon::ArrowLeft { -1.0 } else { 1.0 };
            p.circle_stroke(c, r * 0.9, Stroke::new(w * 0.85, color));
            line(pt(-0.42 * d, 0.0), pt(0.42 * d, 0.0));
            poly(vec![pt(0.0, -0.38), pt(0.42 * d, 0.0), pt(0.0, 0.38)], false, color);
        }
        Icon::Upload | Icon::Download => {
            let d = if icon == Icon::Upload { -1.0 } else { 1.0 };
            p.circle_stroke(c, r * 0.9, Stroke::new(w * 0.85, color));
            line(pt(0.0, -0.42 * d), pt(0.0, 0.42 * d));
            poly(vec![pt(-0.36, 0.06 * d), pt(0.0, 0.42 * d), pt(0.36, 0.06 * d)], false, color);
            if icon == Icon::Download {
                line(pt(-0.38, 0.58), pt(0.38, 0.58));
            }
        }
        Icon::Gear => {
            p.circle_stroke(c, r * 0.5, st);
            p.circle_stroke(c, r * 0.18, Stroke::new(w * 0.8, color));
            for i in 0..8 {
                let d = Vec2::angled(i as f32 / 8.0 * TAU);
                p.line_segment([c + d * r * 0.55, c + d * r * 0.88], Stroke::new(w * 1.6, color));
            }
        }
        Icon::Plus => {
            line(pt(-0.6, 0.0), pt(0.6, 0.0));
            line(pt(0.0, -0.6), pt(0.0, 0.6));
        }
        Icon::Minus => line(pt(-0.6, 0.0), pt(0.6, 0.0)),
        Icon::Close => {
            line(pt(-0.5, -0.5), pt(0.5, 0.5));
            line(pt(-0.5, 0.5), pt(0.5, -0.5));
        }
        Icon::Play => {
            p.add(Shape::convex_polygon(vec![pt(-0.4, -0.6), pt(0.6, 0.0), pt(-0.4, 0.6)], color, Stroke::NONE));
        }
        Icon::Stop => {
            p.rect_filled(Rect::from_center_size(c, Vec2::splat(r * 1.0)), r * 0.12, color);
        }
        Icon::Record => {
            p.circle_filled(c, r * 0.55, color);
        }
        Icon::Loop => {
            arc(p, c, r * 0.62, 0.55 * TAU, 1.25 * TAU, st);
            let tip = c + r * 0.62 * Vec2::angled(1.25 * TAU);
            poly(vec![tip + Vec2::new(-r * 0.32, -r * 0.18), tip, tip + Vec2::new(-r * 0.05, r * 0.36)], false, color);
        }
        Icon::Tube => {
            // glass envelope: a capsule with a domed top
            let body = Rect::from_center_size(c + Vec2::new(0.0, r * 0.05), Vec2::new(r * 0.78, r * 1.6));
            let mut pts = arc_points(Pos2::new(body.center().x, body.top() + body.width() * 0.5), body.width() * 0.5, PI, TAU);
            pts.push(Pos2::new(body.right(), body.bottom() - r * 0.15));
            pts.push(Pos2::new(body.left(), body.bottom() - r * 0.15));
            p.add(Shape::Path(PathShape::closed_line(pts, st)));
            // base pins
            for x in [-0.22, 0.0, 0.22] {
                line(pt(x, 0.72), pt(x, 0.95));
            }
            // glowing filament
            let f = vec![pt(-0.18, 0.45), pt(-0.18, -0.35), pt(0.0, -0.05), pt(0.18, -0.35), pt(0.18, 0.45)];
            p.add(Shape::line(f.clone(), Stroke::new(w * 2.6, color.gamma_multiply(0.3))));
            p.add(Shape::line(f, Stroke::new(w * 0.9, color)));
        }
        Icon::Tape => {
            p.rect_stroke(Rect::from_center_size(c, Vec2::new(r * 1.8, r * 1.2)), r * 0.15, st, egui::StrokeKind::Middle);
            p.circle_stroke(pt(-0.4, -0.05), r * 0.22, st);
            p.circle_stroke(pt(0.4, -0.05), r * 0.22, st);
            line(pt(-0.4, 0.4), pt(0.4, 0.4));
        }
        Icon::Diode => {
            line(pt(-0.9, 0.0), pt(0.9, 0.0));
            poly(vec![pt(-0.35, -0.45), pt(0.3, 0.0), pt(-0.35, 0.45)], true, color);
            line(pt(0.35, -0.5), pt(0.35, 0.5));
        }
        Icon::Sine => {
            let pts = (0..=32)
                .map(|i| {
                    let t = i as f32 / 32.0;
                    pt(-0.85 + 1.7 * t, -0.55 * (t * TAU).sin())
                })
                .collect();
            p.add(Shape::line(pts, st));
        }
        Icon::Saw => poly(vec![pt(-0.85, 0.5), pt(0.0, -0.5), pt(0.0, 0.5), pt(0.85, -0.5)], false, color),
        Icon::Square => poly(
            vec![pt(-0.85, 0.45), pt(-0.85, -0.45), pt(0.0, -0.45), pt(0.0, 0.45), pt(0.85, 0.45), pt(0.85, -0.45)],
            false,
            color,
        ),
        Icon::Rewind | Icon::FastForward => {
            let d = if icon == Icon::Rewind { -1.0 } else { 1.0 };
            for off in [-0.42, 0.18] {
                let o = off * d;
                p.add(Shape::convex_polygon(vec![pt(o - 0.32 * d, -0.45), pt(o + 0.32 * d, 0.0), pt(o - 0.32 * d, 0.45)], color, Stroke::NONE));
            }
        }
        Icon::Metronome => {
            p.add(Shape::Path(PathShape::closed_line(vec![pt(-0.25, -0.8), pt(0.25, -0.8), pt(0.6, 0.8), pt(-0.6, 0.8)], st)));
            line(pt(0.0, 0.5), pt(0.42, -0.55));
            line(pt(-0.45, 0.5), pt(0.45, 0.5));
        }
        Icon::Link => {
            for sx in [-1.0, 1.0] {
                p.rect_stroke(
                    Rect::from_center_size(pt(sx * 0.3, 0.0), Vec2::new(r * 0.9, r * 0.6)),
                    r * 0.3,
                    st,
                    egui::StrokeKind::Middle,
                );
            }
        }
    }
}

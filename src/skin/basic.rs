//! Neutral default implementations for the optional [`Skin`](super::Skin) methods.
//!
//! They only use the palette and simple shapes, so a custom skin gets a
//! reasonable look for every control without implementing everything.
//! They are public so you can call them from your own skin too.

use super::*;
use crate::paint::*;
use egui::{CornerRadius, Vec2};

fn cr(r: f32) -> CornerRadius {
    CornerRadius::same(r.round().clamp(0.0, 255.0) as u8)
}

pub fn handle(p: &Painter, h: &HandleLook, pal: &Palette) {
    let r = h.radius * if h.state.hovered || h.state.active { 1.15 } else { 1.0 };
    if h.selected || h.state.active {
        p.circle_stroke(h.center, r + 3.0, Stroke::new(1.0, alpha(h.color, 0.6)));
    }
    p.circle_filled(h.center, r, h.color);
    p.circle_stroke(h.center, r, Stroke::new(1.0, pal.screen));
}

pub fn pad(p: &Painter, d: &PadLook, pal: &Palette) {
    let fill = if d.on && d.kind == PadKind::Chip {
        mix(pal.well, d.accent, 0.18)
    } else if d.on {
        mix(pal.well, d.accent, 0.35 + 0.65 * d.level.clamp(0.0, 1.0))
    } else if d.state.hovered {
        shade(pal.well, 0.12)
    } else {
        pal.well
    };
    let border = if d.on { d.accent } else { alpha(pal.highlight, 0.35) };
    p.rect(d.rect, cr(d.radius), fill, Stroke::new(1.0, border), StrokeKind::Inside);
}

pub fn key(p: &Painter, k: &KeyLook, pal: &Palette) {
    let base = if k.black { Color32::from_gray(28) } else { Color32::from_gray(232) };
    let mut fill = match k.highlight {
        Some(c) if !k.pressed => mix(base, c, if k.black { 0.5 } else { 0.35 }),
        _ => base,
    };
    if k.pressed {
        fill = mix(fill, k.highlight.unwrap_or(pal.accent), 0.6);
    } else if k.state.hovered {
        fill = shade(fill, if k.black { 0.1 } else { -0.05 });
    }
    p.rect(k.rect, cr(2.0), fill, Stroke::new(1.0, Color32::from_black_alpha(120)), StrokeKind::Inside);
}

pub fn segmented(p: &Painter, s: &SegmentedLook, pal: &Palette) {
    let r = s.rect.height() * 0.5;
    p.rect_filled(s.rect, cr(r), pal.well);
    p.rect(s.selected.shrink(2.0), cr(r - 2.0), alpha(s.accent, 0.18), Stroke::new(1.0, alpha(s.accent, 0.7)), StrokeKind::Inside);
}

pub fn rail(p: &Painter, r: &RailLook<'_>, pal: &Palette) {
    if r.path.len() >= 2 {
        p.add(egui::Shape::line(r.path.to_vec(), Stroke::new(2.0, pal.well)));
    }
    for (i, s) in r.stops.iter().enumerate() {
        let on = i == r.selected;
        p.circle_filled(*s, if on { 5.0 } else { 3.5 }, if on { r.accent } else { pal.text_dim });
    }
}

pub fn led(p: &Painter, l: &LedLook, pal: &Palette) {
    let c = mix(shade(l.color, -0.7), l.color, l.level.clamp(0.0, 1.0));
    p.circle_filled(l.center, l.radius, c);
    p.circle_stroke(l.center, l.radius, Stroke::new(1.0, pal.well));
}

/// Tick dots and LED ring around a knob (shared by the built-in skins).
pub fn knob_ring(p: &Painter, k: &KnobLook, pal: &Palette, glow: f32) {
    let (c, r) = (k.center, k.radius);
    let accent = if k.state.enabled { k.accent } else { pal.text_dim };
    if k.led_ring {
        let n = ((r * 0.9) as usize).clamp(24, 72);
        let (r0, r1) = (r + 4.0, r + (r * 0.16).clamp(6.0, 12.0));
        let lit_lo = k.origin.min(k.value);
        let lit_hi = k.origin.max(k.value);
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let d = Vec2::angled(k.angle(t));
            let on = t >= lit_lo - 1e-4 && t <= lit_hi + 1e-4;
            let col = if on { mix(shade(accent, -0.15), shade(accent, 0.25), t) } else { alpha(pal.text_dim, 0.28) };
            if on && glow > 0.0 {
                p.line_segment([c + d * r0, c + d * r1], Stroke::new(4.0, alpha(accent, 0.08 * glow)));
            }
            p.line_segment([c + d * r0, c + d * r1], Stroke::new(1.6, col));
        }
    }
    if k.ticks > 1 {
        let arc_push = if k.arc { (r * 0.16).clamp(4.0, 9.0) + 4.0 } else { 0.0 };
        let tr = arc_push + r + if k.led_ring { (r * 0.16).clamp(6.0, 12.0) + 9.0 } else { (r * 0.14).clamp(6.0, 10.0) + 2.0 };
        let dot = (r * 0.035).clamp(1.2, 2.0);
        for i in 0..k.ticks {
            let t = i as f32 / (k.ticks - 1) as f32;
            p.circle_filled(c + tr * Vec2::angled(k.angle(t)), dot, alpha(pal.text, 0.75));
        }
    }
}

/// Outer radius used by [`knob_ring`] (for widget layout).
pub fn knob_ring_extent(r: f32, ticks: u16, led_ring: bool, arc: bool) -> f32 {
    let mut e: f32 = 0.0;
    if led_ring {
        e = (r * 0.16).clamp(6.0, 12.0) + 2.0;
    }
    if ticks > 1 {
        let arc_push = if arc { (r * 0.16).clamp(4.0, 9.0) + 4.0 } else { 0.0 };
        e = arc_push + if led_ring { (r * 0.16).clamp(6.0, 12.0) + 11.0 } else { (r * 0.14).clamp(6.0, 10.0) + 4.0 };
    }
    e
}

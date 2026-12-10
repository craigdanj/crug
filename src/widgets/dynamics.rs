use crate::paint::{alpha, arc, area_fill, mix, shade, soft_rect};
use crate::skin::{HandleLook, Interaction, KnobLook, KnobSize, PadKind, PadLook, SurfaceKind, SurfaceLook};
use egui::{Align2, Color32, CursorIcon, FontId, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, Widget};
use std::f32::consts::TAU;

// ---------------------------------------------------------------------------
// MacroRing
// ---------------------------------------------------------------------------

/// A coloured span on a [`MacroRing`]. `start`/`end` run 0..=1 clockwise from 12 o'clock.
#[derive(Clone, Debug, PartialEq)]
pub struct RingSegment {
    pub start: f32,
    pub end: f32,
    pub color: Color32,
}

impl RingSegment {
    pub fn new(start: f32, end: f32, color: Color32) -> Self {
        Self { start, end, color }
    }
}

/// Large centre control with a ring of independently draggable coloured spans —
/// for macro / modulation ranges, crossfade zones or multi-band amounts.
///
/// Drag a span's end-dot to move that end; drag the centre cap (if a value is
/// attached) like a knob.
pub struct MacroRing<'a> {
    segments: &'a mut [RingSegment],
    value: Option<&'a mut f32>,
    diameter: f32,
    accent: Option<Color32>,
}

impl<'a> MacroRing<'a> {
    pub fn new(segments: &'a mut [RingSegment]) -> Self {
        Self { segments, value: None, diameter: 380.0, accent: None }
    }
    /// Make the centre cap a knob controlling `value` (0..=1).
    pub fn center_value(mut self, v: &'a mut f32) -> Self {
        self.value = Some(v);
        self
    }
    pub fn diameter(mut self, d: f32) -> Self {
        self.diameter = d;
        self
    }
    pub fn accent(mut self, c: Color32) -> Self {
        self.accent = Some(c);
        self
    }
}

fn ring_angle(t: f32) -> f32 {
    -0.25 * TAU + t * TAU
}

impl Widget for MacroRing<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let glow = theme.skin.glow();
        let (rect, mut response) = ui.allocate_exact_size(Vec2::splat(self.diameter), Sense::click_and_drag());
        let c = rect.center();
        let outer = self.diameter * 0.5;
        let track_r = outer - 14.0;
        let cap_r = outer * 0.62;

        // which handle (segment, is_end) is under the pointer
        let pick = |pos: Pos2, segs: &[RingSegment]| -> Option<(usize, bool)> {
            let mut best: Option<((usize, bool), f32)> = None;
            for (i, s) in segs.iter().enumerate() {
                for (is_end, t) in [(false, s.start), (true, s.end)] {
                    let hp = c + track_r * Vec2::angled(ring_angle(t));
                    let d = hp.distance(pos);
                    if d < 16.0 && best.is_none_or(|(_, bd)| d < bd) {
                        best = Some(((i, is_end), d));
                    }
                }
            }
            best.map(|b| b.0)
        };
        let drag_id = response.id.with("ring_drag");
        let hover = response.hover_pos().and_then(|p| pick(p, self.segments));
        if response.drag_started() {
            let target = response.interact_pointer_pos().and_then(|p| pick(p, self.segments));
            ui.data_mut(|d| d.insert_temp(drag_id, target));
        }
        let active: Option<(usize, bool)> = if response.dragged() { ui.data(|d| d.get_temp(drag_id)).flatten() } else { None };
        if let (Some((i, is_end)), Some(pos)) = (active, response.interact_pointer_pos()) {
            let v = pos - c;
            let t = ((v.y.atan2(v.x) + 0.25 * TAU).rem_euclid(TAU)) / TAU;
            let s = &mut self.segments[i];
            if is_end {
                s.end = t;
            } else {
                s.start = t;
            }
            response.mark_changed();
        } else if response.dragged() {
            if let Some(v) = self.value {
                let fine = if ui.input(|i| i.modifiers.shift) { 0.1 } else { 1.0 };
                *v = (*v - response.drag_delta().y / 300.0 * fine).clamp(0.0, 1.0);
                response.mark_changed();
                let val = *v;
                return finish(ui, response, rect, self.segments, Some(val), hover, active, &theme, c, track_r, cap_r, glow, self.accent);
            }
        }
        let val = self.value.map(|v| *v);
        if hover.is_some() || active.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
        }
        finish(ui, response, rect, self.segments, val, hover, active, &theme, c, track_r, cap_r, glow, self.accent)
    }
}

#[allow(clippy::too_many_arguments)]
fn finish(
    ui: &Ui,
    response: Response,
    rect: Rect,
    segs: &[RingSegment],
    value: Option<f32>,
    hover: Option<(usize, bool)>,
    active: Option<(usize, bool)>,
    theme: &crate::Theme,
    c: Pos2,
    track_r: f32,
    cap_r: f32,
    glow: f32,
    accent: Option<Color32>,
) -> Response {
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let p = ui.painter();
    let pal = &theme.palette;
    let outer = rect.width() * 0.5;
    // ring body: a raised torus with a recessed channel
    theme.skin.surface(p, &SurfaceLook { rect: Rect::from_center_size(c, Vec2::splat(outer * 2.0)), radius: outer, kind: SurfaceKind::Module }, pal);
    let ch_w = 16.0;
    arc(p, c, track_r, 0.0, TAU, Stroke::new(ch_w + 2.0, shade(pal.well, -0.35)));
    arc(p, c, track_r + 1.0, 0.0, TAU, Stroke::new(ch_w - 2.0, mix(pal.well, pal.highlight, 0.15)));
    arc(p, c, track_r, 0.0, TAU, Stroke::new(ch_w - 3.0, pal.well));

    for (i, s) in segs.iter().enumerate() {
        let (a0, a1) = (ring_angle(s.start), ring_angle(s.end));
        let a1 = if a1 < a0 { a1 + TAU } else { a1 };
        let n = (((a1 - a0) * track_r / 3.0) as usize).max(2);
        for k in 0..n {
            let t0 = k as f32 / n as f32;
            let t1 = (k + 1) as f32 / n as f32;
            let col = mix(shade(s.color, -0.45), s.color, t1);
            let (b0, b1) = (a0 + (a1 - a0) * t0, a0 + (a1 - a0) * t1 + 0.004);
            if glow > 0.0 {
                arc(p, c, track_r, b0, b1, Stroke::new(ch_w + 4.0, alpha(col, 0.07 * glow)));
            }
            arc(p, c, track_r, b0, b1, Stroke::new(ch_w * 0.55, col));
        }
        // end handle (bright) and start notch (dim)
        for (is_end, t) in [(false, s.start), (true, s.end)] {
            let hp = c + track_r * Vec2::angled(ring_angle(t));
            let hot = hover == Some((i, is_end)) || active == Some((i, is_end));
            let state = Interaction { hovered: hot, active: active == Some((i, is_end)), enabled: true, focused: false };
            let col = if is_end { shade(s.color, 0.2) } else { shade(s.color, -0.35) };
            theme.skin.handle(p, &HandleLook { center: hp, radius: if is_end { 6.5 } else { 4.5 }, color: col, selected: hot, state }, pal);
        }
    }

    // inner bevel ring then the cap
    let bevel = Rect::from_center_size(c, Vec2::splat((cap_r + 18.0) * 2.0));
    theme.skin.surface(p, &SurfaceLook { rect: bevel, radius: cap_r + 18.0, kind: SurfaceKind::Well }, pal);
    let look = KnobLook {
        center: c,
        radius: cap_r,
        value: value.unwrap_or(0.0),
        origin: 0.0,
        start_angle: 0.375 * TAU,
        sweep: 0.75 * TAU,
        accent: if value.is_some() { accent.unwrap_or(pal.accent) } else { Color32::TRANSPARENT },
        size: KnobSize::Large,
        style: crate::skin::KnobStyle::Default,
        arc: false,
        end_dots: false,
        ticks: 0,
        led_ring: false,
        mod_range: None,
        mod_live: None,
        mod_color: Color32::TRANSPARENT,
        state: Interaction::from_response(&response),
    };
    theme.skin.knob(p, &look, pal);
    // faint orbit marks on the cap like the reference's machined arcs
    arc(p, c, cap_r * 0.72, 0.62 * TAU, 0.7 * TAU, Stroke::new(1.0, alpha(pal.text_dim, 0.35)));
    arc(p, c, cap_r * 0.72, 0.8 * TAU, 0.88 * TAU, Stroke::new(1.0, alpha(pal.text_dim, 0.35)));
    response
}

// ---------------------------------------------------------------------------
// Multiband
// ---------------------------------------------------------------------------

/// One band column of a [`Multiband`] display.
#[derive(Clone, Debug, PartialEq)]
pub struct MbBand {
    /// Bar heights 0..=1 (e.g. per-frequency-bin levels inside the band).
    pub levels: Vec<f32>,
    /// Threshold 0..=1. Signal above it is drawn bright.
    pub threshold: f32,
    /// `[body, highlight]` colours.
    pub colors: [Color32; 2],
}

impl MbBand {
    pub fn new(levels: Vec<f32>, threshold: f32, colors: [Color32; 2]) -> Self {
        Self { levels, threshold, colors }
    }
}

/// Multiband dynamics display: per-band bar graphs with draggable thresholds and value badges.
pub struct Multiband<'a> {
    bands: &'a mut [MbBand],
    size: Vec2,
    badge: Option<Box<dyn Fn(usize, f32) -> String + 'a>>,
}

impl<'a> Multiband<'a> {
    pub fn new(bands: &'a mut [MbBand]) -> Self {
        Self { bands, size: Vec2::new(1100.0, 380.0), badge: None }
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = s;
        self
    }
    /// Text for the threshold badge of band `i` with threshold `t` (default: 0..=12 scale).
    pub fn badge(mut self, f: impl Fn(usize, f32) -> String + 'a) -> Self {
        self.badge = Some(Box::new(f));
        self
    }
}

impl Widget for Multiband<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let glow = theme.skin.glow();
        let (rect, mut response) = ui.allocate_exact_size(self.size, Sense::click_and_drag());
        let plot = rect.shrink2(Vec2::new(8.0, 10.0));
        let n = self.bands.len().max(1);
        let bw = plot.width() / n as f32;
        let top = plot.top() + 6.0;
        let y_of = |t: f32| plot.bottom() - (plot.bottom() - top) * t.clamp(0.0, 1.0);

        let band_at = |x: f32| (((x - plot.left()) / bw) as usize).min(n - 1);
        let near_line = |pos: Pos2, bands: &[MbBand]| {
            let i = band_at(pos.x);
            ((pos.y - y_of(bands[i].threshold)).abs() < 14.0).then_some(i)
        };
        let hover = response.hover_pos().and_then(|p| near_line(p, self.bands));
        let drag_id = response.id.with("mb");
        if response.drag_started() {
            let t = response.interact_pointer_pos().map(|p| band_at(p.x));
            ui.data_mut(|d| d.insert_temp(drag_id, t));
        }
        let active: Option<usize> = if response.dragged() { ui.data(|d| d.get_temp(drag_id)).flatten() } else { None };
        if let Some(i) = active {
            let b = &mut self.bands[i];
            b.threshold = (b.threshold - response.drag_delta().y / (plot.bottom() - top)).clamp(0.0, 1.0);
            response.mark_changed();
        }
        if hover.is_some() || active.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
        }

        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            theme.skin.surface(p, &SurfaceLook { rect, radius: 4.0, kind: SurfaceKind::Screen }, pal);
            let p = p.with_clip_rect(rect.shrink(2.0));
            for (bi, b) in self.bands.iter().enumerate() {
                let x0 = plot.left() + bw * bi as f32;
                let m = b.levels.len().max(1);
                let step = bw / m as f32;
                let thr_y = y_of(b.threshold);
                let [body, hot] = b.colors;
                for (k, lv) in b.levels.iter().enumerate() {
                    let bx = x0 + step * k as f32 + 0.75;
                    let br = Rect::from_min_max(Pos2::new(bx, y_of(*lv)), Pos2::new(bx + step - 1.5, plot.bottom()));
                    // body: tinted gradient
                    crate::paint::rrect_gradient(&p, br, 0.0, mix(body, hot, 0.15), shade(body, -0.35));
                    // over-threshold part glows
                    if br.top() < thr_y {
                        let over = Rect::from_min_max(br.min, Pos2::new(br.right(), thr_y.min(br.bottom())));
                        crate::paint::rrect_gradient(&p, over, 0.0, shade(hot, 0.15), mix(hot, body, 0.4));
                    }
                    // bright cap
                    p.line_segment([Pos2::new(br.left(), br.top() + 0.5), Pos2::new(br.right(), br.top() + 0.5)], Stroke::new(1.0, alpha(shade(hot, 0.35), 0.8)));
                }
                if glow > 0.0 {
                    let mx = b.levels.iter().cloned().fold(0.0, f32::max);
                    let g = Rect::from_min_max(Pos2::new(x0 + 6.0, y_of(mx)), Pos2::new(x0 + bw - 6.0, thr_y.max(y_of(mx)) + 20.0));
                    soft_rect(&p, g, 8.0, alpha(hot, 0.08 * glow), 30.0);
                }
                // threshold line with a gap for the badge
                let hot_line = hover == Some(bi) || active == Some(bi);
                let lc = if hot_line { Color32::WHITE } else { alpha(Color32::WHITE, 0.85) };
                let cx = x0 + bw * 0.5;
                let badge = Rect::from_center_size(Pos2::new(cx, thr_y), Vec2::new(44.0, 26.0));
                let lw = if hot_line { 2.0 } else { 1.5 };
                p.line_segment([Pos2::new(x0 + 4.0, thr_y), Pos2::new(badge.left() - 6.0, thr_y)], Stroke::new(lw, lc));
                p.line_segment([Pos2::new(badge.right() + 6.0, thr_y), Pos2::new(x0 + bw - 4.0, thr_y)], Stroke::new(lw, lc));
                let state = Interaction { hovered: hot_line, active: active == Some(bi), enabled: true, focused: false };
                theme.skin.pad(&p, &PadLook { rect: badge, radius: 4.0, on: false, level: 0.0, accent: hot, kind: PadKind::Chip, state }, pal);
                let txt = match &self.badge {
                    Some(f) => f(bi, b.threshold),
                    None => format!("{:.0}", b.threshold * 12.0),
                };
                p.text(badge.center(), Align2::CENTER_CENTER, txt, FontId::proportional(16.0), pal.text);
                if bi > 0 {
                    p.line_segment([Pos2::new(x0, plot.top()), Pos2::new(x0, plot.bottom())], Stroke::new(1.0, alpha(pal.screen, 0.9)));
                }
            }
        }
        response
    }
}

// ---------------------------------------------------------------------------
// Compressor transfer curve
// ---------------------------------------------------------------------------

/// Static compressor transfer curve (input dB → output dB) with draggable threshold.
/// Scroll over the plot to change the ratio.
pub struct CompressorCurve<'a> {
    threshold: &'a mut f32,
    ratio: &'a mut f32,
    knee: f32,
    floor: f32,
    input: Option<f32>,
    size: Vec2,
    accent: Option<Color32>,
}

impl<'a> CompressorCurve<'a> {
    /// `threshold` in dBFS, `ratio` ≥ 1.
    pub fn new(threshold: &'a mut f32, ratio: &'a mut f32) -> Self {
        Self { threshold, ratio, knee: 6.0, floor: -60.0, input: None, size: Vec2::new(220.0, 220.0), accent: None }
    }
    /// Soft-knee width in dB.
    pub fn knee(mut self, db: f32) -> Self {
        self.knee = db.max(0.0);
        self
    }
    /// Lowest dB shown on both axes.
    pub fn floor(mut self, db: f32) -> Self {
        self.floor = db.min(-6.0);
        self
    }
    /// Current input level (dBFS) — shown as a dot riding the curve.
    pub fn input_level(mut self, db: f32) -> Self {
        self.input = Some(db);
        self
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = s;
        self
    }
    pub fn accent(mut self, c: Color32) -> Self {
        self.accent = Some(c);
        self
    }
}

/// Output level of a soft-knee compressor.
pub fn compressor_gain(input: f32, threshold: f32, ratio: f32, knee: f32) -> f32 {
    let over = input - threshold;
    if knee > 0.0 && 2.0 * over.abs() <= knee {
        input + (1.0 / ratio - 1.0) * (over + knee / 2.0).powi(2) / (2.0 * knee)
    } else if over > 0.0 {
        threshold + over / ratio
    } else {
        input
    }
}

impl Widget for CompressorCurve<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let accent = self.accent.unwrap_or(pal.accent);
        let (rect, mut response) = ui.allocate_exact_size(self.size, Sense::click_and_drag());
        let plot = rect.shrink(12.0);
        let fl = self.floor;
        let to_x = |db: f32| plot.left() + plot.width() * ((db - fl) / -fl);
        let to_y = |db: f32| plot.bottom() - plot.height() * ((db - fl) / -fl);
        let from_x = |x: f32| fl + (x - plot.left()) / plot.width() * -fl;

        let hp = Pos2::new(to_x(*self.threshold), to_y(*self.threshold));
        let near = response.hover_pos().is_some_and(|p| p.distance(hp) < 14.0);
        if response.dragged() {
            if let Some(pos) = response.interact_pointer_pos() {
                *self.threshold = from_x(pos.x).clamp(fl, 0.0);
                response.mark_changed();
            }
        }
        if response.hovered() {
            let s = ui.input(|i| i.smooth_scroll_delta.y);
            if s != 0.0 {
                *self.ratio = (*self.ratio * (1.0 + s * 0.005)).clamp(1.0, 30.0);
                response.mark_changed();
            }
        }
        if near || response.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
        }
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            theme.skin.surface(p, &SurfaceLook { rect, radius: 12.0, kind: SurfaceKind::Screen }, pal);
            let mut db = 0.0;
            while db > fl {
                let (x, y) = (to_x(db), to_y(db));
                p.line_segment([Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())], Stroke::new(1.0, pal.grid));
                p.line_segment([Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)], Stroke::new(1.0, pal.grid));
                db -= 12.0;
            }
            p.line_segment([Pos2::new(plot.left(), plot.bottom()), Pos2::new(plot.right(), plot.top())], Stroke::new(1.0, alpha(pal.text_dim, 0.35)));
            let pts: Vec<Pos2> = (0..=120)
                .map(|i| {
                    let x = fl + (-fl) * i as f32 / 120.0;
                    Pos2::new(to_x(x), to_y(compressor_gain(x, *self.threshold, *self.ratio, self.knee)))
                })
                .collect();
            area_fill(p, &pts, |_| plot.bottom(), |_| alpha(accent, 0.22), 0.0);
            let g = theme.skin.glow();
            if g > 0.0 {
                p.add(Shape::line(pts.clone(), Stroke::new(6.0, alpha(accent, 0.12 * g))));
            }
            p.add(Shape::line(pts, Stroke::new(2.0, shade(accent, 0.2))));
            let state = Interaction { hovered: near, active: response.dragged(), enabled: true, focused: false };
            theme.skin.handle(p, &HandleLook { center: hp, radius: 6.0, color: accent, selected: false, state }, pal);
            if let Some(inp) = self.input {
                let inp = inp.clamp(fl, 0.0);
                let out = compressor_gain(inp, *self.threshold, *self.ratio, self.knee);
                p.circle_filled(Pos2::new(to_x(inp), to_y(out)), 4.0, Color32::WHITE);
            }
            let f = FontId::proportional(theme.typography.scale_size);
            p.text(plot.left_top() + Vec2::new(4.0, 2.0), Align2::LEFT_TOP, format!("THR {:.1} dB", *self.threshold), f.clone(), pal.text_dim);
            p.text(plot.left_top() + Vec2::new(4.0, 16.0), Align2::LEFT_TOP, format!("RATIO {:.1}:1", *self.ratio), f, pal.text_dim);
        }
        response
    }
}

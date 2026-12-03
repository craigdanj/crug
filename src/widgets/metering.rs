use crate::paint::{alpha, arc, engraved_text, glow_line, mix, shade, soft_circle};
use crate::skin::{DisplayLook, Interaction, LedLook, MeterLook, Orientation, PadKind, PadLook, SurfaceKind, SurfaceLook};
use crate::Accent;
use egui::{Align2, Color32, CursorIcon, FontId, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2, Widget, WidgetInfo};
use std::f32::consts::TAU;
use std::ops::RangeInclusive;

// ---------------------------------------------------------------------------
// LevelFader — stereo meter + gain fader + dB scale (the "in / out" columns)
// ---------------------------------------------------------------------------

/// Stereo level meter with a gain fader running between the bars, a dB scale and a value tag.
pub struct LevelFader<'a> {
    gain_db: &'a mut f32,
    range: RangeInclusive<f32>,
    levels_db: [f32; 2],
    height: f32,
    scale_side: crate::LabelSide,
    label: Option<String>,
    marks: Vec<f32>,
    stops: Option<[(f32, Color32); 3]>,
    default: Option<f32>,
}

impl<'a> LevelFader<'a> {
    /// `range` is shared by the gain and the meters, e.g. `-56.0..=0.0`.
    pub fn new(gain_db: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        let (lo, hi) = (*range.start(), *range.end());
        let step = if hi - lo > 40.0 { 8.0 } else { 6.0 };
        let marks = (0..).map(|i| hi - step * i as f32).take_while(|m| *m >= lo - 0.01).collect();
        Self { gain_db, range, levels_db: [lo, lo], height: 340.0, scale_side: crate::LabelSide::Right, label: None, marks, stops: None, default: Some(0.0) }
    }
    /// Current left/right levels in dB.
    pub fn levels(mut self, l: f32, r: f32) -> Self {
        self.levels_db = [l, r];
        self
    }
    pub fn height(mut self, h: f32) -> Self {
        self.height = h;
        self
    }
    /// Put the dB scale on the left or right of the bars.
    pub fn scale_side(mut self, side: crate::LabelSide) -> Self {
        self.scale_side = side;
        self
    }
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    /// dB values to print on the scale.
    pub fn marks(mut self, m: &[f32]) -> Self {
        self.marks = m.to_vec();
        self
    }
    /// Meter gradient (bottom → top).
    pub fn colors(mut self, stops: [(f32, Color32); 3]) -> Self {
        self.stops = Some(stops);
        self
    }
    pub fn default_value(mut self, db: f32) -> Self {
        self.default = Some(db);
        self
    }
}

impl Widget for LevelFader<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let ty = &theme.typography;
        let bar_w = 16.0;
        let gap = 14.0;
        let scale_w = 40.0;
        let label_h = if self.label.is_some() { ty.label_size * 1.4 + 14.0 } else { 0.0 };
        let w = bar_w * 2.0 + gap + scale_w + 16.0;
        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(w, self.height + label_h), Sense::click_and_drag());
        let scale_left = self.scale_side == crate::LabelSide::Left;
        let bars_left = if scale_left { rect.left() + scale_w } else { rect.left() + 8.0 };
        let col = Rect::from_min_size(Pos2::new(bars_left, rect.top() + 10.0), Vec2::new(bar_w * 2.0 + gap, self.height - 20.0));
        let (lo, hi) = (*self.range.start(), *self.range.end());
        let norm = |db: f32| ((db - lo) / (hi - lo)).clamp(0.0, 1.0);
        let y_of = |db: f32| col.bottom() - col.height() * norm(db);

        if response.dragged() {
            let fine = if ui.input(|i| i.modifiers.shift) { 0.1 } else { 1.0 };
            *self.gain_db = (*self.gain_db - response.drag_delta().y / col.height() * (hi - lo) * fine).clamp(lo, hi);
            response.mark_changed();
        }
        if response.double_clicked() {
            if let Some(d) = self.default {
                *self.gain_db = d.clamp(lo, hi);
                response.mark_changed();
            }
        }
        if response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
        }
        let g = *self.gain_db;
        response.widget_info(|| WidgetInfo::slider(ui.is_enabled(), g as f64, self.label.as_deref().unwrap_or("gain")));

        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let stops = self.stops.unwrap_or([(0.0, shade(pal.accent, -0.2)), (0.8, pal.accent), (1.0, shade(pal.accent, 0.3))]);
            for (i, db) in self.levels_db.iter().enumerate() {
                let r = Rect::from_min_size(Pos2::new(col.left() + i as f32 * (bar_w + gap), col.top()), Vec2::new(bar_w, col.height()));
                theme.skin.meter(
                    p,
                    &MeterLook {
                        rect: r,
                        orientation: Orientation::Vertical,
                        level: norm(*db),
                        peak: None,
                        stops,
                        segments: Some((col.height() / 3.5) as u16),
                        inverted: false,
                    },
                    pal,
                );
            }
            // fader rod between the bars
            let rod_x = col.left() + bar_w + gap * 0.5;
            p.line_segment([Pos2::new(rod_x, col.top() - 6.0), Pos2::new(rod_x, col.bottom() + 6.0)], Stroke::new(4.0, shade(pal.well, -0.3)));
            p.line_segment([Pos2::new(rod_x + 0.5, col.top() - 6.0), Pos2::new(rod_x + 0.5, col.bottom() + 6.0)], Stroke::new(1.0, alpha(pal.highlight, 0.5)));
            // scale
            let f = FontId::proportional(ty.label_size * 1.1);
            for m in &self.marks {
                let y = y_of(*m);
                let txt = if *m > 0.0 { format!("+{m:.0}") } else { format!("{:.0}", m.abs()) };
                if scale_left {
                    p.text(Pos2::new(col.left() - 8.0, y), Align2::RIGHT_CENTER, format!("{txt} -"), f.clone(), pal.text_dim.lerp_to_gamma(pal.text, 0.5));
                } else {
                    p.text(Pos2::new(col.right() + 10.0, y), Align2::LEFT_CENTER, format!("- {txt}"), f.clone(), pal.text_dim.lerp_to_gamma(pal.text, 0.5));
                }
            }
            // value tag = the fader thumb
            let tag = Rect::from_center_size(Pos2::new(rod_x, y_of(g)), Vec2::new(bar_w * 2.0 + gap + 18.0, 26.0));
            let st = Interaction::from_response(&response);
            theme.skin.pad(p, &PadLook { rect: tag, radius: 4.0, on: false, level: 0.0, accent: pal.accent, kind: PadKind::Chip, state: st }, pal);
            let vt = if g.abs() < 0.05 { "0 dB".to_string() } else { format!("{g:.1} dB") };
            p.text(tag.center(), Align2::CENTER_CENTER, vt, FontId::proportional(ty.label_size * 1.2), pal.text);
            if let Some(l) = &self.label {
                engraved_text(p, Pos2::new(col.center().x, rect.bottom()), Align2::CENTER_BOTTOM, l, FontId::proportional(ty.label_size * 1.6), pal.text, false);
            }
        }
        response
    }
}

// ---------------------------------------------------------------------------
// VU meter
// ---------------------------------------------------------------------------

/// Classic VU ballistics: ~300 ms integration. Feed it the instantaneous peak/RMS
/// level in dB each frame.
#[derive(Clone, Copy, Debug)]
pub struct VuBallistics {
    pub value_db: f32,
}

impl Default for VuBallistics {
    fn default() -> Self {
        Self { value_db: -60.0 }
    }
}

impl VuBallistics {
    pub fn update(&mut self, input_db: f32, dt: f32) -> f32 {
        let a = 1.0 - (-dt / 0.065).exp(); // reaches 99% in ~300 ms
        let cur = 10f32.powf(self.value_db / 20.0);
        let tgt = 10f32.powf(input_db / 20.0);
        self.value_db = 20.0 * (cur + (tgt - cur) * a).max(1e-6).log10();
        self.value_db
    }
}

/// Analogue VU meter with a needle, backlit face and peak LED.
pub struct VuMeter {
    db: f32,
    peak: bool,
    size: Vec2,
    tint: Option<Color32>,
    label: String,
}

impl VuMeter {
    /// `db` in VU (0 VU = reference level). Use [`VuBallistics`] for realistic motion.
    pub fn new(db: f32) -> Self {
        Self { db, peak: false, size: Vec2::new(220.0, 130.0), tint: None, label: "VU".into() }
    }
    pub fn peak(mut self, on: bool) -> Self {
        self.peak = on;
        self
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = s;
        self
    }
    /// Backlight colour (default warm amber).
    pub fn tint(mut self, c: Color32) -> Self {
        self.tint = Some(c);
        self
    }
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = l.into();
        self
    }
}

fn vu_pos(db: f32) -> f32 {
    let lin = |d: f32| 10f32.powf(d / 20.0);
    ((lin(db.clamp(-22.0, 3.5)) - lin(-20.0)) / (lin(3.0) - lin(-20.0))).clamp(-0.03, 1.03)
}

impl Widget for VuMeter {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let (rect, response) = ui.allocate_exact_size(self.size, Sense::hover());
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let tint = self.tint.unwrap_or(Color32::from_rgb(255, 196, 120));
            theme.skin.display(p, &DisplayLook { rect, radius: 10.0, tint, lit: true, state: Interaction::idle() }, pal);
            let pivot = Pos2::new(rect.center().x, rect.bottom() + rect.height() * 0.25);
            let rad = rect.height() * 0.9;
            let half = 0.105 * TAU;
            let ang = |t: f32| -0.25 * TAU - half + 2.0 * half * t;
            let ink = mix(tint, Color32::WHITE, 0.4);
            let red = Color32::from_rgb(255, 90, 70);
            let p2 = p.with_clip_rect(rect.shrink(3.0));
            arc(&p2, pivot, rad, ang(0.0), ang(vu_pos(0.0)), Stroke::new(1.5, alpha(ink, 0.8)));
            arc(&p2, pivot, rad, ang(vu_pos(0.0)), ang(1.0), Stroke::new(4.0, alpha(red, 0.85)));
            let f = FontId::proportional(theme.typography.scale_size);
            for (db, l) in [(-20.0, "20"), (-10.0, "10"), (-7.0, "7"), (-5.0, "5"), (-3.0, "3"), (-2.0, ""), (-1.0, ""), (0.0, "0"), (1.0, ""), (2.0, ""), (3.0, "+3")] {
                let a = ang(vu_pos(db));
                let d = Vec2::angled(a);
                let c = if db > 0.0 { red } else { ink };
                p2.line_segment([pivot + d * rad, pivot + d * (rad + 7.0)], Stroke::new(1.3, c));
                if !l.is_empty() {
                    p2.text(pivot + d * (rad + 15.0), Align2::CENTER_CENTER, l, f.clone(), c);
                }
            }
            p2.text(Pos2::new(rect.center().x, rect.bottom() - rect.height() * 0.3), Align2::CENTER_CENTER, &self.label, theme.typography.heading(0.8), alpha(ink, 0.8));
            // needle
            let a = ang(vu_pos(self.db));
            let tip = pivot + Vec2::angled(a) * (rad + 10.0);
            let base = pivot + Vec2::angled(a) * (rect.height() * 0.4);
            p2.line_segment([base + Vec2::new(1.5, 2.0), tip + Vec2::new(1.5, 2.0)], Stroke::new(2.0, Color32::from_black_alpha(90)));
            p2.line_segment([base, tip], Stroke::new(1.6, Color32::from_rgb(30, 26, 24)));
            // pivot cover
            let cover = Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - rect.height() * 0.14), rect.max).shrink(2.0);
            theme.skin.surface(p, &SurfaceLook { rect: cover, radius: 6.0, kind: SurfaceKind::Module }, pal);
            if self.peak {
                theme.skin.led(p, &LedLook { center: Pos2::new(rect.right() - 16.0, rect.top() + 16.0), radius: 4.0, color: red, level: 1.0 }, pal);
            }
        }
        response
    }
}

// ---------------------------------------------------------------------------
// Correlation meter
// ---------------------------------------------------------------------------

/// Stereo phase-correlation meter, −1 (out of phase) … +1 (mono).
pub struct CorrelationMeter {
    value: f32,
    width: f32,
}

impl CorrelationMeter {
    pub fn new(value: f32) -> Self {
        Self { value, width: 260.0 }
    }
    pub fn width(mut self, w: f32) -> Self {
        self.width = w;
        self
    }
}

impl Widget for CorrelationMeter {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let (rect, response) = ui.allocate_exact_size(Vec2::new(self.width, 40.0), Sense::hover());
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let bar = Rect::from_min_size(rect.min + Vec2::new(0.0, 4.0), Vec2::new(rect.width(), 16.0));
            theme.skin.surface(p, &SurfaceLook { rect: bar, radius: 8.0, kind: SurfaceKind::Well }, pal);
            let x_of = |v: f32| bar.left() + 8.0 + (bar.width() - 16.0) * (v.clamp(-1.0, 1.0) + 1.0) * 0.5;
            let cx = x_of(0.0);
            let v = self.value.clamp(-1.0, 1.0);
            let c = if v >= 0.0 { Accent::GREEN } else { Accent::RED };
            let y = bar.center().y;
            glow_line(p, Pos2::new(cx, y), Pos2::new(x_of(v), y), 4.0, c, theme.skin.glow());
            p.line_segment([Pos2::new(cx, bar.top() + 3.0), Pos2::new(cx, bar.bottom() - 3.0)], Stroke::new(1.0, pal.text_dim));
            let f = FontId::proportional(theme.typography.scale_size);
            for (v, l) in [(-1.0, "-1"), (0.0, "0"), (1.0, "+1")] {
                p.text(Pos2::new(x_of(v), rect.bottom()), Align2::CENTER_BOTTOM, l, f.clone(), pal.text_dim);
            }
        }
        response
    }
}

// ---------------------------------------------------------------------------
// Goniometer
// ---------------------------------------------------------------------------

/// Stereo vectorscope / goniometer. Feed it recent (left, right) sample pairs.
pub struct Goniometer<'a> {
    samples: &'a [(f32, f32)],
    size: f32,
    tint: Option<Color32>,
}

impl<'a> Goniometer<'a> {
    pub fn new(samples: &'a [(f32, f32)]) -> Self {
        Self { samples, size: 200.0, tint: None }
    }
    pub fn size(mut self, s: f32) -> Self {
        self.size = s;
        self
    }
    pub fn tint(mut self, c: Color32) -> Self {
        self.tint = Some(c);
        self
    }
}

impl Widget for Goniometer<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let tint = self.tint.unwrap_or(Accent::GREEN);
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(self.size), Sense::hover());
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            theme.skin.surface(p, &SurfaceLook { rect, radius: 12.0, kind: SurfaceKind::Screen }, pal);
            let c = rect.center();
            let r = self.size * 0.42;
            let grid = Stroke::new(1.0, pal.grid);
            p.line_segment([c - Vec2::new(0.0, r), c + Vec2::new(0.0, r)], grid);
            p.line_segment([c - Vec2::new(r, 0.0), c + Vec2::new(r, 0.0)], grid);
            let d = r * std::f32::consts::FRAC_1_SQRT_2;
            p.line_segment([c + Vec2::new(-d, -d), c + Vec2::new(d, d)], grid);
            p.line_segment([c + Vec2::new(d, -d), c + Vec2::new(-d, d)], grid);
            p.add(egui::Shape::closed_line(vec![c - Vec2::new(0.0, r), c + Vec2::new(r, 0.0), c + Vec2::new(0.0, r), c - Vec2::new(r, 0.0)], Stroke::new(1.0, alpha(pal.text_dim, 0.4))));
            let f = FontId::proportional(theme.typography.scale_size);
            p.text(c + Vec2::new(-d - 4.0, -d - 4.0), Align2::RIGHT_BOTTOM, "L", f.clone(), pal.text_dim);
            p.text(c + Vec2::new(d + 4.0, -d - 4.0), Align2::LEFT_BOTTOM, "R", f.clone(), pal.text_dim);
            p.text(c - Vec2::new(0.0, r + 2.0), Align2::CENTER_BOTTOM, "M", f.clone(), pal.text_dim);
            p.text(c + Vec2::new(r + 4.0, 0.0), Align2::LEFT_CENTER, "S", f, pal.text_dim);
            let pc = p.with_clip_rect(rect.shrink(4.0));
            let g = theme.skin.glow();
            for (l, rr) in self.samples {
                let m = (l + rr) * std::f32::consts::FRAC_1_SQRT_2;
                let s = (rr - l) * std::f32::consts::FRAC_1_SQRT_2;
                let pt = c + Vec2::new(s, -m) * r;
                if g > 0.0 {
                    pc.circle_filled(pt, 2.5, alpha(tint, 0.06 * g));
                }
                pc.circle_filled(pt, 1.0, alpha(shade(tint, 0.3), 0.55));
            }
        }
        response
    }
}

// ---------------------------------------------------------------------------
// Tuner
// ---------------------------------------------------------------------------

const NOTE_NAMES: [&str; 12] = ["C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B"];

/// Note name + octave for a MIDI note number.
pub fn note_name(midi: i32) -> String {
    format!("{}{}", NOTE_NAMES[midi.rem_euclid(12) as usize].replace('♯', "#"), midi.div_euclid(12) - 1)
}

/// Chromatic tuner readout: note name and a ±50 cent strip.
pub struct Tuner {
    freq: Option<f32>,
    a4: f32,
    size: Vec2,
}

impl Tuner {
    /// Detected frequency in Hz (`None` = no signal).
    pub fn new(freq: Option<f32>) -> Self {
        Self { freq, a4: 440.0, size: Vec2::new(300.0, 120.0) }
    }
    pub fn reference(mut self, a4: f32) -> Self {
        self.a4 = a4;
        self
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = s;
        self
    }
}

impl Widget for Tuner {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let (rect, response) = ui.allocate_exact_size(self.size, Sense::hover());
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let (name, cents) = match self.freq {
                Some(f) if f > 10.0 => {
                    let m = 69.0 + 12.0 * (f / self.a4).log2();
                    let n = m.round();
                    (Some(NOTE_NAMES[(n as i32).rem_euclid(12) as usize]), Some((m - n) * 100.0))
                }
                _ => (None, None),
            };
            let in_tune = cents.is_some_and(|c| c.abs() < 3.0);
            let tint = if in_tune { Accent::GREEN } else if cents.is_some() { Accent::ORANGE } else { pal.text_dim };
            theme.skin.display(p, &DisplayLook { rect, radius: 12.0, tint, lit: cents.is_some(), state: Interaction::idle() }, pal);
            let lit = mix(tint, Color32::WHITE, 0.3);
            p.text(Pos2::new(rect.center().x, rect.top() + rect.height() * 0.36), Align2::CENTER_CENTER, name.unwrap_or("–"), theme.typography.value(rect.height() * 0.4), lit);
            // cents strip
            let strip = Rect::from_center_size(Pos2::new(rect.center().x, rect.bottom() - 28.0), Vec2::new(rect.width() - 40.0, 14.0));
            let n = 21;
            for i in 0..n {
                let t = i as f32 / (n - 1) as f32;
                let x = strip.left() + strip.width() * t;
                let c_at = (t - 0.5) * 100.0;
                let on = cents.is_some_and(|c| (c - c_at).abs() <= 2.5 || (c_at.abs() < 0.1 && in_tune));
                let h = if i == n / 2 { strip.height() } else { strip.height() * 0.6 };
                let col = if on { lit } else { alpha(pal.text_dim, 0.35) };
                if on {
                    soft_circle(p, Pos2::new(x, strip.center().y), 6.0, alpha(tint, 0.35), 8.0);
                }
                p.line_segment([Pos2::new(x, strip.center().y - h * 0.5), Pos2::new(x, strip.center().y + h * 0.5)], Stroke::new(if on { 3.0 } else { 1.5 }, col));
            }
            let f = FontId::proportional(theme.typography.scale_size);
            let txt = cents.map(|c| format!("{c:+.0} ct")).unwrap_or_default();
            p.text(Pos2::new(rect.right() - 14.0, rect.top() + 12.0), Align2::RIGHT_TOP, txt, f.clone(), lit);
            if let Some(fr) = self.freq {
                p.text(Pos2::new(rect.left() + 14.0, rect.top() + 12.0), Align2::LEFT_TOP, format!("{fr:.1} Hz"), f, alpha(lit, 0.7));
            }
        }
        response
    }
}

use crate::paint::{alpha, fill_between, glow_curve, mix, shade};
use crate::skin::{HandleLook, Interaction, SurfaceKind, SurfaceLook};
use crate::value::format_hz;
use egui::{Align2, Color32, CursorIcon, FontId, Id, Pos2, Response, Sense, Stroke, Ui, Vec2, Widget};
use std::f32::consts::TAU;

fn hot(response: &Response, handles: &[Pos2], radius: f32) -> Option<usize> {
    let pos = response.hover_pos()?;
    handles
        .iter()
        .enumerate()
        .map(|(i, h)| (i, h.distance(pos)))
        .filter(|(_, d)| *d < radius)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

/// Remember which handle a drag started on.
fn drag_target(ui: &Ui, response: &Response, id: Id, hovered: Option<usize>) -> Option<usize> {
    if response.drag_started() {
        ui.data_mut(|d| d.insert_temp(id, hovered));
    }
    if response.dragged() {
        ui.data(|d| d.get_temp::<Option<usize>>(id)).flatten()
    } else {
        None
    }
}

fn grid_label_font(theme: &crate::Theme) -> FontId {
    FontId::proportional(theme.typography.scale_size)
}

// ---------------------------------------------------------------------------
// Parametric EQ
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterKind {
    Bell,
    LowShelf,
    HighShelf,
    /// High-pass, 12 dB/oct.
    LowCut,
    /// Low-pass, 12 dB/oct.
    HighCut,
    Notch,
}

impl FilterKind {
    pub fn has_gain(self) -> bool {
        matches!(self, FilterKind::Bell | FilterKind::LowShelf | FilterKind::HighShelf)
    }
    pub fn name(self) -> &'static str {
        match self {
            FilterKind::Bell => "Bell",
            FilterKind::LowShelf => "Low shelf",
            FilterKind::HighShelf => "High shelf",
            FilterKind::LowCut => "Low cut",
            FilterKind::HighCut => "High cut",
            FilterKind::Notch => "Notch",
        }
    }
}

/// One band of an [`EqEditor`].
#[derive(Clone, Debug, PartialEq)]
pub struct EqBand {
    pub kind: FilterKind,
    pub freq: f32,
    pub gain_db: f32,
    pub q: f32,
    pub enabled: bool,
    pub color: Color32,
}

impl EqBand {
    pub fn new(kind: FilterKind, freq: f32, gain_db: f32, q: f32, color: Color32) -> Self {
        Self { kind, freq, gain_db, q, enabled: true, color }
    }

    /// RBJ-cookbook biquad coefficients `(b, a)`.
    pub fn coefficients(&self, sample_rate: f32) -> ([f32; 3], [f32; 3]) {
        let f0 = self.freq.clamp(10.0, sample_rate * 0.49);
        let w0 = TAU * f0 / sample_rate;
        let (cw, sw) = (w0.cos(), w0.sin());
        let q = self.q.max(0.05);
        let al = sw / (2.0 * q);
        let a = 10f32.powf(self.gain_db / 40.0);
        let sa = 2.0 * a.sqrt() * al;
        match self.kind {
            FilterKind::Bell => ([1.0 + al * a, -2.0 * cw, 1.0 - al * a], [1.0 + al / a, -2.0 * cw, 1.0 - al / a]),
            FilterKind::LowShelf => (
                [a * ((a + 1.0) - (a - 1.0) * cw + sa), 2.0 * a * ((a - 1.0) - (a + 1.0) * cw), a * ((a + 1.0) - (a - 1.0) * cw - sa)],
                [(a + 1.0) + (a - 1.0) * cw + sa, -2.0 * ((a - 1.0) + (a + 1.0) * cw), (a + 1.0) + (a - 1.0) * cw - sa],
            ),
            FilterKind::HighShelf => (
                [a * ((a + 1.0) + (a - 1.0) * cw + sa), -2.0 * a * ((a - 1.0) + (a + 1.0) * cw), a * ((a + 1.0) + (a - 1.0) * cw - sa)],
                [(a + 1.0) - (a - 1.0) * cw + sa, 2.0 * ((a - 1.0) - (a + 1.0) * cw), (a + 1.0) - (a - 1.0) * cw - sa],
            ),
            FilterKind::LowCut => ([(1.0 + cw) / 2.0, -(1.0 + cw), (1.0 + cw) / 2.0], [1.0 + al, -2.0 * cw, 1.0 - al]),
            FilterKind::HighCut => ([(1.0 - cw) / 2.0, 1.0 - cw, (1.0 - cw) / 2.0], [1.0 + al, -2.0 * cw, 1.0 - al]),
            FilterKind::Notch => ([1.0, -2.0 * cw, 1.0], [1.0 + al, -2.0 * cw, 1.0 - al]),
        }
    }

    /// Magnitude response in dB at `freq`.
    pub fn response_db(&self, freq: f32, sample_rate: f32) -> f32 {
        if !self.enabled {
            return 0.0;
        }
        let (b, a) = self.coefficients(sample_rate);
        let w = TAU * freq / sample_rate;
        let (c1, s1, c2, s2) = (w.cos(), w.sin(), (2.0 * w).cos(), (2.0 * w).sin());
        let nr = b[0] + b[1] * c1 + b[2] * c2;
        let ni = -(b[1] * s1 + b[2] * s2);
        let dr = a[0] + a[1] * c1 + a[2] * c2;
        let di = -(a[1] * s1 + a[2] * s2);
        10.0 * ((nr * nr + ni * ni) / (dr * dr + di * di)).max(1e-12).log10()
    }
}

/// Interactive parametric EQ: drag nodes for frequency/gain, scroll for Q,
/// double-click a node to bypass it.
pub struct EqEditor<'a> {
    bands: &'a mut [EqBand],
    size: Vec2,
    range: (f32, f32),
    db: f32,
    sample_rate: f32,
    spectrum: Option<&'a [f32]>,
    accent: Option<Color32>,
}

impl<'a> EqEditor<'a> {
    pub fn new(bands: &'a mut [EqBand]) -> Self {
        Self { bands, size: Vec2::new(640.0, 260.0), range: (20.0, 20_000.0), db: 18.0, sample_rate: 48_000.0, spectrum: None, accent: None }
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = s;
        self
    }
    /// ± dB shown on the vertical axis.
    pub fn db_range(mut self, db: f32) -> Self {
        self.db = db.max(3.0);
        self
    }
    pub fn sample_rate(mut self, sr: f32) -> Self {
        self.sample_rate = sr;
        self
    }
    /// Background spectrum, magnitudes 0..=1 evenly spaced in log-frequency.
    pub fn spectrum(mut self, s: &'a [f32]) -> Self {
        self.spectrum = Some(s);
        self
    }
    /// Colour of the summed curve.
    pub fn accent(mut self, c: Color32) -> Self {
        self.accent = Some(c);
        self
    }
}

impl Widget for EqEditor<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let (rect, mut response) = ui.allocate_exact_size(self.size, Sense::click_and_drag());
        let plot = rect.shrink2(Vec2::new(14.0, 16.0));
        let (lo, hi) = self.range;
        let span = (hi / lo).ln();
        let x_of = |f: f32| plot.left() + plot.width() * (f / lo).ln() / span;
        let f_of = |x: f32| lo * (span * ((x - plot.left()) / plot.width()).clamp(0.0, 1.0)).exp();
        let y_of = |db: f32| plot.center().y - plot.height() * 0.5 * (db / self.db);
        let db_of = |y: f32| -(y - plot.center().y) / (plot.height() * 0.5) * self.db;

        let node = |b: &EqBand| Pos2::new(x_of(b.freq), y_of(if b.kind.has_gain() { b.gain_db } else { 0.0 }));
        let handles: Vec<Pos2> = self.bands.iter().map(node).collect();
        let hovered = hot(&response, &handles, 14.0);
        let sel_id = response.id.with("sel");
        let mut selected: Option<usize> = ui.data(|d| d.get_temp(sel_id)).flatten();
        if let Some(i) = drag_target(ui, &response, response.id.with("drag"), hovered) {
            selected = Some(i);
            if let Some(pos) = response.interact_pointer_pos() {
                let b = &mut self.bands[i];
                b.freq = f_of(pos.x).clamp(lo, hi);
                if b.kind.has_gain() {
                    b.gain_db = db_of(pos.y).clamp(-self.db, self.db);
                }
                response.mark_changed();
            }
        }
        if response.clicked() {
            selected = hovered;
        }
        if response.double_clicked() {
            if let Some(i) = hovered {
                self.bands[i].enabled = !self.bands[i].enabled;
                response.mark_changed();
            }
        }
        if let Some(i) = hovered.or(selected) {
            let s = ui.input(|i| i.smooth_scroll_delta.y);
            if s != 0.0 && response.hovered() {
                let b = &mut self.bands[i];
                b.q = (b.q * (1.0 + s * 0.004)).clamp(0.1, 18.0);
                response.mark_changed();
            }
        }
        ui.data_mut(|d| d.insert_temp(sel_id, selected));
        if hovered.is_some() {
            ui.ctx().set_cursor_icon(if response.dragged() { CursorIcon::Grabbing } else { CursorIcon::Grab });
        }

        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let glow = theme.skin.glow();
            theme.skin.surface(p, &SurfaceLook { rect, radius: 14.0, kind: SurfaceKind::Screen }, pal);
            let p = p.with_clip_rect(rect.shrink(2.0));
            let f = grid_label_font(&theme);
            for fr in [20.0, 50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10_000.0, 20_000.0] {
                let x = x_of(fr);
                p.line_segment([Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())], Stroke::new(1.0, pal.grid));
                let l = if fr >= 1000.0 { format!("{}k", fr / 1000.0) } else { format!("{fr}") };
                p.text(Pos2::new(x + 3.0, plot.bottom() + 2.0), Align2::LEFT_TOP, l, f.clone(), alpha(pal.text_dim, 0.8));
            }
            let mut d = -self.db;
            while d <= self.db + 0.01 {
                let y = y_of(d);
                let s = if d.abs() < 0.01 { Stroke::new(1.0, alpha(pal.text_dim, 0.35)) } else { Stroke::new(1.0, pal.grid) };
                p.line_segment([Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)], s);
                if d.abs() > 0.01 {
                    p.text(Pos2::new(plot.left() + 2.0, y - 1.0), Align2::LEFT_BOTTOM, format!("{d:+.0}"), f.clone(), alpha(pal.text_dim, 0.7));
                }
                d += if self.db > 12.0 { 6.0 } else { 3.0 };
            }
            if let Some(sp) = self.spectrum {
                let n = sp.len().max(2);
                let pts: Vec<Pos2> = sp.iter().enumerate().map(|(i, m)| Pos2::new(plot.left() + plot.width() * i as f32 / (n - 1) as f32, plot.bottom() - plot.height() * 0.85 * m.clamp(0.0, 1.0))).collect();
                fill_between(&p, &pts, plot.bottom(), |_| alpha(pal.text_dim, 0.18), 0.05);
            }
            let xs: Vec<f32> = (0..=(plot.width() / 2.0) as usize).map(|i| plot.left() + i as f32 * 2.0).collect();
            let zero = y_of(0.0);
            for b in self.bands.iter().filter(|b| b.enabled) {
                let pts: Vec<Pos2> = xs.iter().map(|x| Pos2::new(*x, y_of(b.response_db(f_of(*x), self.sample_rate).clamp(-self.db * 1.2, self.db * 1.2)))).collect();
                fill_between(&p, &pts, zero, |_| alpha(b.color, 0.22), 0.04);
                p.add(egui::Shape::line(pts, Stroke::new(1.0, alpha(b.color, 0.45))));
            }
            let total: Vec<Pos2> = xs
                .iter()
                .map(|x| {
                    let fr = f_of(*x);
                    let db: f32 = self.bands.iter().map(|b| b.response_db(fr, self.sample_rate)).sum();
                    Pos2::new(*x, y_of(db.clamp(-self.db * 1.3, self.db * 1.3)))
                })
                .collect();
            let accent = self.accent.unwrap_or(mix(pal.text, Color32::WHITE, 0.4));
            glow_curve(&p, total, 2.0, accent, glow);

            for (i, (b, h)) in self.bands.iter().zip(&handles).enumerate() {
                let st = Interaction { hovered: hovered == Some(i), active: response.dragged() && selected == Some(i), enabled: b.enabled, focused: false };
                let col = if b.enabled { b.color } else { mix(b.color, pal.text_dim, 0.8) };
                theme.skin.handle(&p, &HandleLook { center: *h, radius: 8.0, color: col, selected: selected == Some(i), state: st }, pal);
                p.text(*h, Align2::CENTER_CENTER, format!("{}", i + 1), FontId::proportional(9.0), if b.enabled { pal.text } else { pal.text_dim });
            }
            if let Some(i) = hovered.or(selected) {
                let b = &self.bands[i];
                let mut s = format!("{}  {}", b.kind.name(), format_hz(b.freq));
                if b.kind.has_gain() {
                    s += &format!("  {:+.1} dB", b.gain_db);
                }
                s += &format!("  Q {:.2}", b.q);
                if !b.enabled {
                    s += "  (off)";
                }
                p.text(plot.right_top() + Vec2::new(-4.0, 2.0), Align2::RIGHT_TOP, s, FontId::proportional(theme.typography.label_size), b.color);
            }
        }
        response
    }
}

// ---------------------------------------------------------------------------
// ADSR envelope
// ---------------------------------------------------------------------------

/// Attack / decay / release in seconds, sustain 0..=1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Adsr {
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
}

impl Default for Adsr {
    fn default() -> Self {
        Self { attack: 0.02, decay: 0.3, sustain: 0.6, release: 0.5 }
    }
}

fn fmt_time(s: f32) -> String {
    if s < 1.0 {
        format!("{:.0} ms", s * 1000.0)
    } else {
        format!("{s:.2} s")
    }
}

/// Draggable ADSR envelope editor.
pub struct EnvelopeEditor<'a> {
    env: &'a mut Adsr,
    max_time: f32,
    size: Vec2,
    accent: Option<Color32>,
}

impl<'a> EnvelopeEditor<'a> {
    pub fn new(env: &'a mut Adsr) -> Self {
        Self { env, max_time: 2.0, size: Vec2::new(360.0, 160.0), accent: None }
    }
    /// Longest time each of A, D and R can take.
    pub fn max_time(mut self, s: f32) -> Self {
        self.max_time = s.max(0.01);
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

impl Widget for EnvelopeEditor<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let accent = self.accent.unwrap_or(pal.accent);
        let (rect, mut response) = ui.allocate_exact_size(self.size, Sense::click_and_drag());
        let plot = rect.shrink2(Vec2::new(14.0, 18.0)).translate(Vec2::new(0.0, 4.0));
        let seg = plot.width() / 3.6;
        let mt = self.max_time;
        // time axis uses a sqrt curve so short times get room
        let tw = |t: f32| seg * (t / mt).clamp(0.0, 1.0).sqrt();
        let wt = |w: f32| mt * (w / seg).clamp(0.0, 1.0).powi(2);
        let e = *self.env;
        let ax = plot.left() + tw(e.attack);
        let dx = ax + tw(e.decay);
        let sx = dx + seg * 0.6;
        let rx = sx + tw(e.release);
        let sy = plot.bottom() - plot.height() * e.sustain;
        let handles = [Pos2::new(ax, plot.top()), Pos2::new(dx, sy), Pos2::new(sx, sy), Pos2::new(rx, plot.bottom())];
        let hovered = hot(&response, &handles, 12.0);
        if let Some(i) = drag_target(ui, &response, response.id.with("adsr"), hovered) {
            if let Some(pos) = response.interact_pointer_pos() {
                let env = &mut *self.env;
                let sus = ((plot.bottom() - pos.y) / plot.height()).clamp(0.0, 1.0);
                match i {
                    0 => env.attack = wt(pos.x - plot.left()).max(0.001),
                    1 => {
                        env.decay = wt(pos.x - ax).max(0.001);
                        env.sustain = sus;
                    }
                    2 => env.sustain = sus,
                    _ => env.release = wt(pos.x - sx).max(0.001),
                }
                response.mark_changed();
            }
        }
        if hovered.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
        }
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            theme.skin.surface(p, &SurfaceLook { rect, radius: 12.0, kind: SurfaceKind::Screen }, pal);
            let e = *self.env;
            let ay = plot.top();
            let mut pts = vec![];
            let n = 24;
            for k in 0..=n {
                let t = k as f32 / n as f32;
                pts.push(Pos2::new(plot.left() + (ax - plot.left()) * t, plot.bottom() - (plot.bottom() - ay) * (1.0 - (1.0 - t).powi(2))));
            }
            for k in 1..=n {
                let t = k as f32 / n as f32;
                let v = e.sustain + (1.0 - e.sustain) * (1.0 - t).powi(3);
                pts.push(Pos2::new(ax + (dx - ax) * t, plot.bottom() - plot.height() * v));
            }
            pts.push(Pos2::new(sx, sy));
            for k in 1..=n {
                let t = k as f32 / n as f32;
                let v = e.sustain * (1.0 - t).powi(3);
                pts.push(Pos2::new(sx + (rx - sx) * t, plot.bottom() - plot.height() * v));
            }
            for x in [ax, dx, sx] {
                p.line_segment([Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())], Stroke::new(1.0, pal.grid));
            }
            p.line_segment([plot.left_bottom(), plot.right_bottom()], Stroke::new(1.0, pal.grid));
            let x0 = plot.left();
            let x1 = rx.max(x0 + 1.0);
            let a2 = mix(accent, Color32::WHITE, 0.2);
            fill_between(p, &pts, plot.bottom(), |x| alpha(mix(accent, a2, (x - x0) / (x1 - x0)), 0.35), 0.02);
            glow_curve(p, pts, 2.0, shade(accent, 0.2), theme.skin.glow());
            for (i, h) in handles.iter().enumerate() {
                let st = Interaction { hovered: hovered == Some(i), active: response.dragged() && hovered == Some(i), enabled: true, focused: false };
                theme.skin.handle(p, &HandleLook { center: *h, radius: 6.0, color: accent, selected: false, state: st }, pal);
            }
            let f = grid_label_font(&theme);
            let y = rect.top() + 4.0;
            let items = [("A", fmt_time(e.attack)), ("D", fmt_time(e.decay)), ("S", format!("{:.0}%", e.sustain * 100.0)), ("R", fmt_time(e.release))];
            let mut x = rect.left() + 14.0;
            for (k, v) in items {
                let r = p.text(Pos2::new(x, y), Align2::LEFT_TOP, k, f.clone(), accent);
                let r2 = p.text(Pos2::new(r.right() + 4.0, y), Align2::LEFT_TOP, v, f.clone(), pal.text_dim);
                x = r2.right() + 14.0;
            }
        }
        response
    }
}

// ---------------------------------------------------------------------------
// XY pad
// ---------------------------------------------------------------------------

/// Two-dimensional controller. Both values are 0..=1. Click or drag anywhere.
pub struct XyPad<'a> {
    x: &'a mut f32,
    y: &'a mut f32,
    size: Vec2,
    labels: Option<(String, String)>,
    accent: Option<Color32>,
}

impl<'a> XyPad<'a> {
    pub fn new(x: &'a mut f32, y: &'a mut f32) -> Self {
        Self { x, y, size: Vec2::splat(200.0), labels: None, accent: None }
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = s;
        self
    }
    /// Axis captions (x, y).
    pub fn labels(mut self, x: impl Into<String>, y: impl Into<String>) -> Self {
        self.labels = Some((x.into(), y.into()));
        self
    }
    pub fn accent(mut self, c: Color32) -> Self {
        self.accent = Some(c);
        self
    }
}

impl Widget for XyPad<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let accent = self.accent.unwrap_or(pal.accent);
        let (rect, mut response) = ui.allocate_exact_size(self.size, Sense::click_and_drag());
        let plot = rect.shrink(14.0);
        if response.dragged() || response.clicked() {
            if let Some(pos) = response.interact_pointer_pos() {
                *self.x = ((pos.x - plot.left()) / plot.width()).clamp(0.0, 1.0);
                *self.y = ((plot.bottom() - pos.y) / plot.height()).clamp(0.0, 1.0);
                response.mark_changed();
            }
        }
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            theme.skin.surface(p, &SurfaceLook { rect, radius: 14.0, kind: SurfaceKind::Screen }, pal);
            for i in 1..4 {
                let t = i as f32 / 4.0;
                let x = plot.left() + plot.width() * t;
                let y = plot.top() + plot.height() * t;
                p.line_segment([Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())], Stroke::new(1.0, pal.grid));
                p.line_segment([Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)], Stroke::new(1.0, pal.grid));
            }
            let c = Pos2::new(plot.left() + plot.width() * *self.x, plot.bottom() - plot.height() * *self.y);
            let s = Stroke::new(1.0, alpha(accent, 0.5));
            p.line_segment([Pos2::new(c.x, plot.top()), Pos2::new(c.x, plot.bottom())], s);
            p.line_segment([Pos2::new(plot.left(), c.y), Pos2::new(plot.right(), c.y)], s);
            if theme.skin.glow() > 0.0 {
                crate::paint::soft_circle(p, c, 30.0, alpha(accent, 0.12 * theme.skin.glow()), 40.0);
            }
            theme.skin.handle(p, &HandleLook { center: c, radius: 9.0, color: accent, selected: response.dragged(), state: Interaction::from_response(&response) }, pal);
            if let Some((lx, ly)) = &self.labels {
                let f = grid_label_font(&theme);
                p.text(Pos2::new(plot.right(), plot.bottom() + 2.0), Align2::RIGHT_TOP, format!("{lx} {:.0}%", *self.x * 100.0), f.clone(), pal.text_dim);
                p.text(Pos2::new(plot.left(), plot.top() - 2.0), Align2::LEFT_BOTTOM, format!("{ly} {:.0}%", *self.y * 100.0), f, pal.text_dim);
            }
        }
        response
    }
}

// ---------------------------------------------------------------------------
// LFO
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LfoShape {
    Sine,
    Triangle,
    Saw,
    Ramp,
    Square,
    SampleHold,
}

impl LfoShape {
    pub const ALL: [LfoShape; 6] = [LfoShape::Sine, LfoShape::Triangle, LfoShape::Saw, LfoShape::Ramp, LfoShape::Square, LfoShape::SampleHold];

    /// Output −1..=1 at `phase` (cycles; the fractional part is used).
    pub fn eval(self, phase: f32) -> f32 {
        let t = phase.rem_euclid(1.0);
        match self {
            LfoShape::Sine => (t * TAU).sin(),
            LfoShape::Triangle => {
                if t < 0.25 {
                    4.0 * t
                } else if t < 0.75 {
                    2.0 - 4.0 * t
                } else {
                    4.0 * t - 4.0
                }
            }
            LfoShape::Saw => 1.0 - 2.0 * t,
            LfoShape::Ramp => 2.0 * t - 1.0,
            LfoShape::Square => {
                if t < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
            LfoShape::SampleHold => {
                let k = (phase * 8.0).floor();
                ((k * 12.9898).sin() * 43758.547).rem_euclid(1.0) * 2.0 - 1.0
            }
        }
    }
}

/// Live LFO display: the waveform with a dot riding at the current phase.
pub struct LfoDisplay {
    shape: LfoShape,
    phase: f32,
    amount: f32,
    cycles: f32,
    size: Vec2,
    accent: Option<Color32>,
}

impl LfoDisplay {
    pub fn new(shape: LfoShape, phase: f32) -> Self {
        Self { shape, phase, amount: 1.0, cycles: 2.0, size: Vec2::new(240.0, 110.0), accent: None }
    }
    /// Depth 0..=1 (scales the drawn amplitude).
    pub fn amount(mut self, a: f32) -> Self {
        self.amount = a;
        self
    }
    pub fn cycles(mut self, c: f32) -> Self {
        self.cycles = c.max(0.25);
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

impl Widget for LfoDisplay {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let accent = self.accent.unwrap_or(pal.accent);
        let (rect, response) = ui.allocate_exact_size(self.size, Sense::hover());
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            theme.skin.surface(p, &SurfaceLook { rect, radius: 12.0, kind: SurfaceKind::Screen }, pal);
            let plot = rect.shrink2(Vec2::new(12.0, 14.0));
            let cy = plot.center().y;
            let amp = plot.height() * 0.5 * self.amount.clamp(0.0, 1.0);
            p.line_segment([Pos2::new(plot.left(), cy), Pos2::new(plot.right(), cy)], Stroke::new(1.0, pal.grid));
            let n = (plot.width() / 1.5) as usize;
            let pts: Vec<Pos2> = (0..=n)
                .map(|i| {
                    let t = i as f32 / n as f32;
                    Pos2::new(plot.left() + plot.width() * t, cy - amp * self.shape.eval(t * self.cycles))
                })
                .collect();
            fill_between(p, &pts, cy, |_| alpha(accent, 0.25), 0.02);
            glow_curve(p, pts, 2.0, shade(accent, 0.2), theme.skin.glow());
            let ph = self.phase.rem_euclid(1.0);
            let x = plot.left() + plot.width() * ph / self.cycles;
            let dot = Pos2::new(x, cy - amp * self.shape.eval(ph));
            p.line_segment([Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())], Stroke::new(1.0, alpha(accent, 0.35)));
            crate::paint::soft_circle(p, dot, 6.0, alpha(accent, 0.5 * theme.skin.glow()), 10.0);
            p.circle_filled(dot, 4.0, Color32::WHITE);
        }
        response
    }
}

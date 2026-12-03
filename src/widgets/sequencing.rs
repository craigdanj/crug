use crate::paint::{alpha, mix};
use crate::skin::{Interaction, PadKind, PadLook, SurfaceKind, SurfaceLook};
use egui::{Align2, Color32, CursorIcon, FontId, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2, Widget};

// ---------------------------------------------------------------------------
// Step sequencer
// ---------------------------------------------------------------------------

/// Grid of steps. Each row is a `Vec<f32>` of velocities (0 = off).
///
/// Click to toggle, drag to paint on/off, scroll over a lit step to change its velocity.
pub struct StepSequencer<'a> {
    rows: &'a mut [Vec<f32>],
    labels: Option<&'a [&'a str]>,
    colors: Option<&'a [Color32]>,
    playhead: Option<usize>,
    cell: Vec2,
    group: usize,
}

impl<'a> StepSequencer<'a> {
    pub fn new(rows: &'a mut [Vec<f32>]) -> Self {
        Self { rows, labels: None, colors: None, playhead: None, cell: Vec2::new(24.0, 26.0), group: 4 }
    }
    pub fn labels(mut self, l: &'a [&'a str]) -> Self {
        self.labels = Some(l);
        self
    }
    /// One accent per row.
    pub fn colors(mut self, c: &'a [Color32]) -> Self {
        self.colors = Some(c);
        self
    }
    pub fn playhead(mut self, step: usize) -> Self {
        self.playhead = Some(step);
        self
    }
    pub fn cell_size(mut self, s: Vec2) -> Self {
        self.cell = s;
        self
    }
    /// Steps per visual group (default 4).
    pub fn group(mut self, g: usize) -> Self {
        self.group = g.max(1);
        self
    }
}

impl Widget for StepSequencer<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let font = FontId::proportional(theme.typography.label_size);
        let steps = self.rows.iter().map(|r| r.len()).max().unwrap_or(0);
        let label_w = self
            .labels
            .map(|ls| ls.iter().map(|l| ui.painter().layout_no_wrap(l.to_string(), font.clone(), Color32::WHITE).size().x).fold(0.0, f32::max) + 12.0)
            .unwrap_or(0.0);
        let gap = 4.0;
        let ggap = 8.0;
        let groups = steps.div_ceil(self.group);
        let grid_w = steps as f32 * (self.cell.x + gap) + groups.saturating_sub(1) as f32 * ggap;
        let grid_h = self.rows.len() as f32 * (self.cell.y + gap);
        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(label_w + grid_w + 12.0, grid_h + 12.0), Sense::click_and_drag());
        let origin = rect.min + Vec2::new(label_w + 6.0, 6.0);
        let cell_rect = |r: usize, s: usize| {
            let x = origin.x + s as f32 * (self.cell.x + gap) + (s / self.group) as f32 * ggap;
            Rect::from_min_size(Pos2::new(x, origin.y + r as f32 * (self.cell.y + gap)), self.cell)
        };
        let rows_n = self.rows.len();
        let hit = |pos: Pos2| -> Option<(usize, usize)> {
            for r in 0..rows_n {
                for s in 0..steps {
                    if cell_rect(r, s).expand(gap * 0.5).contains(pos) {
                        return Some((r, s));
                    }
                }
            }
            None
        };
        let hovered = response.hover_pos().and_then(hit);
        let paint_id = response.id.with("paint");
        if response.drag_started() {
            if let Some((r, s)) = response.interact_pointer_pos().and_then(hit) {
                let v = self.rows[r].get(s).copied().unwrap_or(0.0);
                ui.data_mut(|d| d.insert_temp(paint_id, v <= 0.0));
            }
        }
        if response.dragged() {
            let on: bool = ui.data(|d| d.get_temp(paint_id)).unwrap_or(true);
            if let Some((r, s)) = response.interact_pointer_pos().and_then(hit) {
                if let Some(c) = self.rows[r].get_mut(s) {
                    let nv = if on { if *c > 0.0 { *c } else { 0.8 } } else { 0.0 };
                    if nv != *c {
                        *c = nv;
                        response.mark_changed();
                    }
                }
            }
        } else if response.clicked() {
            if let Some((r, s)) = hovered {
                if let Some(c) = self.rows[r].get_mut(s) {
                    *c = if *c > 0.0 { 0.0 } else { 0.8 };
                    response.mark_changed();
                }
            }
        }
        if let Some((r, s)) = hovered {
            let sc = ui.input(|i| i.smooth_scroll_delta.y);
            if sc != 0.0 {
                if let Some(c) = self.rows[r].get_mut(s) {
                    if *c > 0.0 {
                        *c = (*c + sc * 0.002).clamp(0.05, 1.0);
                        response.mark_changed();
                    }
                }
            }
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            if let Some(ph) = self.playhead.filter(|ph| *ph < steps) {
                let top = cell_rect(0, ph);
                let bot = cell_rect(rows_n.saturating_sub(1), ph);
                let col = top.union(bot).expand(3.0);
                p.rect_filled(col, 5.0, alpha(pal.text, 0.06));
            }
            for (r, row) in self.rows.iter().enumerate() {
                let accent = self.colors.and_then(|c| c.get(r).copied()).unwrap_or(pal.accent);
                if let Some(l) = self.labels.and_then(|ls| ls.get(r)) {
                    let y = cell_rect(r, 0).center().y;
                    p.text(Pos2::new(rect.left() + 4.0, y), Align2::LEFT_CENTER, l, font.clone(), pal.text_dim.lerp_to_gamma(pal.text, 0.4));
                }
                for s in 0..steps {
                    let v = row.get(s).copied().unwrap_or(0.0);
                    let on = v > 0.0;
                    let playing = self.playhead == Some(s);
                    let level = if playing && on { 1.0 } else { v * if playing { 1.0 } else { 0.8 } };
                    let st = Interaction { hovered: hovered == Some((r, s)), active: false, enabled: true, focused: false };
                    theme.skin.pad(p, &PadLook { rect: cell_rect(r, s), radius: 4.0, on, level, accent, kind: PadKind::Cell, state: st }, pal);
                    if playing && !on {
                        p.rect_stroke(cell_rect(r, s), 4.0, Stroke::new(1.0, alpha(accent, 0.6)), egui::StrokeKind::Inside);
                    }
                }
            }
        }
        response
    }
}

// ---------------------------------------------------------------------------
// Drum pads
// ---------------------------------------------------------------------------

/// Grid of performance pads. Returns `(pad index, velocity)` hits from
/// [`DrumPads::show`]; velocity comes from how high on the pad you strike.
pub struct DrumPads<'a> {
    cols: usize,
    rows: usize,
    labels: Option<&'a [&'a str]>,
    lit: Option<&'a [f32]>,
    pad: f32,
    colors: Option<&'a [Color32]>,
}

impl<'a> DrumPads<'a> {
    pub fn new(cols: usize, rows: usize) -> Self {
        Self { cols: cols.max(1), rows: rows.max(1), labels: None, lit: None, pad: 72.0, colors: None }
    }
    pub fn labels(mut self, l: &'a [&'a str]) -> Self {
        self.labels = Some(l);
        self
    }
    /// Light level per pad (e.g. from incoming MIDI or playback), 0..=1.
    pub fn lit(mut self, l: &'a [f32]) -> Self {
        self.lit = Some(l);
        self
    }
    /// One accent per pad (cycled).
    pub fn colors(mut self, c: &'a [Color32]) -> Self {
        self.colors = Some(c);
        self
    }
    pub fn pad_size(mut self, s: f32) -> Self {
        self.pad = s;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Vec<(usize, f32)> {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let gap = 10.0;
        let size = Vec2::new(self.cols as f32 * (self.pad + gap) - gap, self.rows as f32 * (self.pad + gap) - gap);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let mut hits = vec![];
        let pressed_now = ui.input(|i| i.pointer.any_pressed());
        for r in 0..self.rows {
            for c in 0..self.cols {
                // pad 0 is bottom-left, like hardware
                let idx = (self.rows - 1 - r) * self.cols + c;
                let pr = Rect::from_min_size(rect.min + Vec2::new(c as f32 * (self.pad + gap), r as f32 * (self.pad + gap)), Vec2::splat(self.pad));
                let resp = ui.interact(pr, ui.scope_id().with(("pad", idx)), Sense::click());
                let down = resp.is_pointer_button_down_on();
                if down && pressed_now {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let v = (1.0 - (pos.y - pr.top()) / pr.height()).clamp(0.05, 1.0);
                        hits.push((idx, 0.3 + 0.7 * v));
                    }
                }
                if ui.is_rect_visible(pr) {
                    let accent = self.colors.map(|cs| cs[idx % cs.len().max(1)]).unwrap_or(pal.accent);
                    let lit = self.lit.and_then(|l| l.get(idx).copied()).unwrap_or(0.0).max(if down { 1.0 } else { 0.0 });
                    let p = ui.painter();
                    theme.skin.pad(p, &PadLook { rect: pr, radius: 8.0, on: lit > 0.0, level: lit, accent, kind: PadKind::Pad, state: Interaction::from_response(&resp) }, pal);
                    if let Some(l) = self.labels.and_then(|ls| ls.get(idx)) {
                        let col = if lit > 0.0 { mix(pal.text, Color32::WHITE, 0.5) } else { pal.text_dim };
                        p.text(pr.left_bottom() + Vec2::new(10.0, -9.0), Align2::LEFT_BOTTOM, l, FontId::proportional(theme.typography.label_size), col);
                    }
                }
            }
        }
        hits
    }
}

// ---------------------------------------------------------------------------
// Modulation matrix
// ---------------------------------------------------------------------------

/// Sources × destinations grid of bipolar amounts (−1..=1). `amounts[source][dest]`.
/// Drag a cell vertically to set the amount, double-click to clear.
pub struct ModMatrix<'a> {
    amounts: &'a mut [Vec<f32>],
    sources: &'a [&'a str],
    dests: &'a [&'a str],
    cell: Vec2,
    accent: Option<Color32>,
}

impl<'a> ModMatrix<'a> {
    pub fn new(amounts: &'a mut [Vec<f32>], sources: &'a [&'a str], dests: &'a [&'a str]) -> Self {
        Self { amounts, sources, dests, cell: Vec2::new(58.0, 30.0), accent: None }
    }
    pub fn cell_size(mut self, s: Vec2) -> Self {
        self.cell = s;
        self
    }
    pub fn accent(mut self, c: Color32) -> Self {
        self.accent = Some(c);
        self
    }
}

impl Widget for ModMatrix<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let font = FontId::proportional(theme.typography.label_size);
        let src_w = self.sources.iter().map(|l| ui.painter().layout_no_wrap(l.to_string(), font.clone(), Color32::WHITE).size().x).fold(0.0, f32::max) + 14.0;
        let head_h = 22.0;
        let gap = 4.0;
        let (ns, nd) = (self.sources.len(), self.dests.len());
        let size = Vec2::new(src_w + nd as f32 * (self.cell.x + gap), head_h + ns as f32 * (self.cell.y + gap));
        let (rect, mut response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let cell = |s: usize, d: usize| Rect::from_min_size(rect.min + Vec2::new(src_w + d as f32 * (self.cell.x + gap), head_h + s as f32 * (self.cell.y + gap)), self.cell);
        let hit = |pos: Pos2| (0..ns).flat_map(|s| (0..nd).map(move |d| (s, d))).find(|(s, d)| cell(*s, *d).contains(pos));
        let hovered = response.hover_pos().and_then(hit);
        let drag_id = response.id.with("mm");
        if response.drag_started() {
            ui.data_mut(|d| d.insert_temp(drag_id, response.interact_pointer_pos().and_then(hit)));
        }
        if response.dragged() {
            if let Some((s, d)) = ui.data(|dd| dd.get_temp::<Option<(usize, usize)>>(drag_id)).flatten() {
                if let Some(v) = self.amounts.get_mut(s).and_then(|r| r.get_mut(d)) {
                    let fine = if ui.input(|i| i.modifiers.shift) { 0.1 } else { 1.0 };
                    *v = (*v - response.drag_delta().y / 100.0 * fine).clamp(-1.0, 1.0);
                    response.mark_changed();
                }
            }
        }
        if response.double_clicked() {
            if let Some((s, d)) = hovered {
                if let Some(v) = self.amounts.get_mut(s).and_then(|r| r.get_mut(d)) {
                    *v = 0.0;
                    response.mark_changed();
                }
            }
        }
        if hovered.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
        }
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let accent = self.accent.unwrap_or(pal.accent);
            let neg = crate::Accent::ORANGE;
            for (d, name) in self.dests.iter().enumerate() {
                let hl = hovered.is_some_and(|h| h.1 == d);
                p.text(Pos2::new(cell(0, d).center().x, rect.top() + head_h * 0.5), Align2::CENTER_CENTER, name, font.clone(), if hl { pal.text } else { pal.text_dim });
            }
            for (s, name) in self.sources.iter().enumerate() {
                let hl = hovered.is_some_and(|h| h.0 == s);
                p.text(Pos2::new(rect.left() + 2.0, cell(s, 0).center().y), Align2::LEFT_CENTER, name, font.clone(), if hl { pal.text } else { pal.text_dim });
                for d in 0..nd {
                    let r = cell(s, d);
                    let v = self.amounts.get(s).and_then(|row| row.get(d)).copied().unwrap_or(0.0);
                    theme.skin.surface(p, &SurfaceLook { rect: r, radius: 4.0, kind: SurfaceKind::Well }, pal);
                    let bar = r.shrink2(Vec2::new(6.0, (r.height() * 0.5 - 4.0).max(2.0)));
                    let cx = bar.center().x;
                    p.line_segment([Pos2::new(cx, bar.top()), Pos2::new(cx, bar.bottom())], Stroke::new(1.0, alpha(pal.text_dim, 0.3)));
                    if v.abs() > 0.001 {
                        let x = cx + bar.width() * 0.5 * v;
                        let c = if v > 0.0 { accent } else { neg };
                        let br = Rect::from_x_y_ranges(cx.min(x)..=cx.max(x), bar.y_range());
                        if theme.skin.glow() > 0.0 {
                            crate::paint::soft_rect(p, br, 2.0, alpha(c, 0.3 * theme.skin.glow()), 5.0);
                        }
                        p.rect_filled(br, 2.0, c);
                    }
                    if hovered == Some((s, d)) || response.dragged() && hovered == Some((s, d)) {
                        p.text(r.right_top() + Vec2::new(-3.0, 1.0), Align2::RIGHT_TOP, format!("{:+.0}", v * 100.0), FontId::proportional(9.0), pal.text);
                    }
                }
            }
        }
        response
    }
}

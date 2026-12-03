use crate::paint::{alpha, mix, rrect_gradient, shade};
use crate::skin::{Interaction, KeyLook, PadKind, PadLook, SurfaceKind, SurfaceLook};
use egui::{Align2, Color32, CursorIcon, FontId, Key, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2, Widget};
use std::ops::RangeInclusive;

/// Is this MIDI note a black key?
pub fn is_black(note: u8) -> bool {
    matches!(note % 12, 1 | 3 | 6 | 8 | 10)
}

/// Note on/off produced by [`Keyboard`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NoteEvent {
    On { note: u8, velocity: f32 },
    Off { note: u8 },
}

// ---------------------------------------------------------------------------
// Keyboard
// ---------------------------------------------------------------------------

/// Playable piano keyboard. Drag across keys for glissando. Velocity comes from
/// how far down the key you click.
pub struct Keyboard<'a> {
    range: RangeInclusive<u8>,
    held: &'a [u8],
    scale: Option<(u8, &'a [u8])>,
    white_w: f32,
    height: f32,
    labels: bool,
    highlight: Option<Color32>,
}

impl<'a> Keyboard<'a> {
    pub fn new(range: RangeInclusive<u8>) -> Self {
        Self { range, held: &[], scale: None, white_w: 24.0, height: 120.0, labels: true, highlight: None }
    }
    /// Notes held elsewhere (e.g. from MIDI input) — drawn pressed.
    pub fn held(mut self, notes: &'a [u8]) -> Self {
        self.held = notes;
        self
    }
    /// Tint the notes of a scale: `root` pitch class 0..12 and its intervals.
    pub fn scale(mut self, root: u8, intervals: &'a [u8]) -> Self {
        self.scale = Some((root % 12, intervals));
        self
    }
    pub fn key_width(mut self, w: f32) -> Self {
        self.white_w = w;
        self
    }
    pub fn height(mut self, h: f32) -> Self {
        self.height = h;
        self
    }
    /// Show C-octave labels.
    pub fn labels(mut self, on: bool) -> Self {
        self.labels = on;
        self
    }
    pub fn highlight_color(mut self, c: Color32) -> Self {
        self.highlight = Some(c);
        self
    }

    fn layout(&self, rect: Rect) -> Vec<(u8, Rect)> {
        let (lo, hi) = (*self.range.start(), *self.range.end());
        let mut out = vec![];
        let mut x = rect.left();
        let bw = self.white_w * 0.62;
        let bh = rect.height() * 0.62;
        for n in lo..=hi {
            if is_black(n) {
                out.push((n, Rect::from_min_size(Pos2::new(x - bw * 0.5, rect.top()), Vec2::new(bw, bh))));
            } else {
                out.push((n, Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(self.white_w, rect.height()))));
                x += self.white_w;
            }
        }
        out
    }

    pub fn show(self, ui: &mut Ui) -> (Response, Vec<NoteEvent>) {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let whites = self.range.clone().filter(|n| !is_black(*n)).count();
        let (rect, response) = ui.allocate_exact_size(Vec2::new(whites as f32 * self.white_w, self.height), Sense::click_and_drag());
        let keys = self.layout(rect);
        let hit = |pos: Pos2| -> Option<(u8, f32)> {
            keys.iter()
                .filter(|(n, _)| is_black(*n))
                .chain(keys.iter().filter(|(n, _)| !is_black(*n)))
                .find(|(_, r)| r.contains(pos))
                .map(|(n, r)| (*n, ((pos.y - r.top()) / r.height()).clamp(0.0, 1.0)))
        };
        let id = response.id.with("held");
        let mut current: Option<u8> = ui.data(|d| d.get_temp(id)).flatten();
        let mut events = vec![];
        let down = response.is_pointer_button_down_on();
        let target = if down { response.interact_pointer_pos().and_then(hit) } else { None };
        match (current, target) {
            (Some(a), Some((b, _))) if a == b => {}
            (prev, next) => {
                if let Some(a) = prev {
                    events.push(NoteEvent::Off { note: a });
                }
                if let Some((b, v)) = next {
                    events.push(NoteEvent::On { note: b, velocity: 0.25 + 0.75 * v });
                }
                current = next.map(|n| n.0);
            }
        }
        ui.data_mut(|d| d.insert_temp(id, current));
        let hover = response.hover_pos().and_then(hit).map(|h| h.0);

        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            theme.skin.surface(p, &SurfaceLook { rect: rect.expand(4.0), radius: 6.0, kind: SurfaceKind::Well }, pal);
            let hl = self.highlight.unwrap_or(pal.accent);
            let in_scale = |n: u8| self.scale.is_some_and(|(root, iv)| iv.contains(&((n + 12 - root) % 12)));
            for pass_black in [false, true] {
                for (n, r) in keys.iter().filter(|(n, _)| is_black(*n) == pass_black) {
                    let pressed = current == Some(*n) || self.held.contains(n);
                    let look = KeyLook {
                        rect: if pass_black { *r } else { r.shrink2(Vec2::new(0.5, 0.0)) },
                        black: pass_black,
                        pressed,
                        highlight: (pressed || in_scale(*n)).then_some(hl),
                        state: Interaction { hovered: hover == Some(*n), active: pressed, enabled: true, focused: false },
                    };
                    theme.skin.key(p, &look, pal);
                    if self.labels && n % 12 == 0 {
                        p.text(Pos2::new(r.center().x, r.bottom() - 10.0), Align2::CENTER_BOTTOM, format!("C{}", *n as i32 / 12 - 1), FontId::proportional(9.0), Color32::from_gray(110));
                    }
                }
            }
            // felt strip along the top
            let felt = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 4.0));
            p.rect_filled(felt, 0.0, mix(Color32::from_rgb(120, 20, 30), pal.well, 0.4));
        }
        (response, events)
    }
}

// ---------------------------------------------------------------------------
// Pitch / mod wheel
// ---------------------------------------------------------------------------

/// Pitch-bend or modulation wheel.
pub struct Wheel<'a> {
    value: &'a mut f32,
    spring: bool,
    size: Vec2,
    label: Option<String>,
    accent: Option<Color32>,
}

impl<'a> Wheel<'a> {
    /// −1..=1, springs back to 0 on release.
    pub fn pitch(value: &'a mut f32) -> Self {
        Self { value, spring: true, size: Vec2::new(30.0, 120.0), label: Some("PITCH".into()), accent: None }
    }
    /// 0..=1, stays where you leave it.
    pub fn modulation(value: &'a mut f32) -> Self {
        Self { value, spring: false, size: Vec2::new(30.0, 120.0), label: Some("MOD".into()), accent: None }
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = s;
        self
    }
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    pub fn accent(mut self, c: Color32) -> Self {
        self.accent = Some(c);
        self
    }
}

impl Widget for Wheel<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let label_h = if self.label.is_some() { theme.typography.label_size + 8.0 } else { 0.0 };
        let (outer, mut response) = ui.allocate_exact_size(self.size + Vec2::new(0.0, label_h), Sense::click_and_drag());
        let rect = Rect::from_min_size(outer.min, self.size);
        let (lo, hi) = if self.spring { (-1.0, 1.0) } else { (0.0, 1.0) };
        if response.dragged() {
            *self.value = (*self.value - response.drag_delta().y / (rect.height() * 0.8) * (hi - lo)).clamp(lo, hi);
            response.mark_changed();
        } else if self.spring && self.value.abs() > 1e-4 {
            *self.value *= 0.6;
            if self.value.abs() < 0.01 {
                *self.value = 0.0;
            }
            response.mark_changed();
            ui.ctx().request_repaint();
        }
        if response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
        }
        if ui.is_rect_visible(outer) {
            let p = ui.painter();
            theme.skin.surface(p, &SurfaceLook { rect, radius: 6.0, kind: SurfaceKind::Well }, pal);
            let wheel = rect.shrink2(Vec2::new(5.0, 6.0));
            // cylinder shading: bright in the middle, dark at the top/bottom edges
            let mid = Rect::from_min_max(wheel.min, Pos2::new(wheel.right(), wheel.center().y));
            let low = Rect::from_min_max(Pos2::new(wheel.left(), wheel.center().y), wheel.max);
            let base = pal.knob;
            rrect_gradient(p, mid, 3.0, shade(base, -0.55), shade(base, 0.12));
            rrect_gradient(p, low, 3.0, shade(base, 0.12), shade(base, -0.55));
            // ribs move with the value to sell the rotation
            let norm = (*self.value - lo) / (hi - lo);
            let phase = norm * 60.0;
            let ribs = 14;
            for i in 0..ribs {
                let a = ((i as f32 * 10.0 + phase) % (ribs as f32 * 10.0)) / (ribs as f32 * 10.0); // 0..1 around
                let ang = (a - 0.5) * std::f32::consts::PI; // -90..90 degrees visible
                let y = wheel.center().y + ang.sin() * wheel.height() * 0.5;
                let vis = ang.cos();
                p.line_segment([Pos2::new(wheel.left() + 1.0, y), Pos2::new(wheel.right() - 1.0, y)], Stroke::new(1.0, Color32::from_black_alpha((90.0 * vis) as u8)));
                p.line_segment([Pos2::new(wheel.left() + 1.0, y + 1.0), Pos2::new(wheel.right() - 1.0, y + 1.0)], Stroke::new(1.0, Color32::from_white_alpha((14.0 * vis) as u8)));
            }
            // position marker
            let my = wheel.center().y + ((0.5 - norm) * 0.85 * std::f32::consts::PI).sin() * -wheel.height() * 0.5;
            let accent = self.accent.unwrap_or(pal.accent);
            p.line_segment([Pos2::new(wheel.left() + 2.0, my), Pos2::new(wheel.right() - 2.0, my)], Stroke::new(3.0, accent));
            if let Some(l) = &self.label {
                crate::paint::engraved_text(p, Pos2::new(outer.center().x, outer.bottom()), Align2::CENTER_BOTTOM, l, FontId::proportional(theme.typography.label_size * 0.9), pal.text_dim, false);
            }
        }
        response
    }
}

// ---------------------------------------------------------------------------
// Piano roll
// ---------------------------------------------------------------------------

/// A note in a [`PianoRoll`]. Times are in beats.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub key: u8,
    pub start: f32,
    pub len: f32,
    pub velocity: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum RollDrag {
    Move { idx: usize, grab_beat: f32, grab_key: i32, orig: Note },
    Resize { idx: usize },
}

/// MIDI note editor.
///
/// * double-click empty space to add a note, double-click a note to delete it
/// * drag a note to move it; drag its right edge to resize
/// * click to select, Delete/Backspace removes the selection
/// * mouse wheel scrolls pitch
pub struct PianoRoll<'a> {
    notes: &'a mut Vec<Note>,
    size: Vec2,
    beats: f32,
    beats_per_bar: f32,
    snap: f32,
    row_h: f32,
    playhead: Option<f32>,
    accent: Option<Color32>,
}

impl<'a> PianoRoll<'a> {
    pub fn new(notes: &'a mut Vec<Note>) -> Self {
        Self { notes, size: Vec2::new(720.0, 300.0), beats: 16.0, beats_per_bar: 4.0, snap: 0.25, row_h: 12.0, playhead: None, accent: None }
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = s;
        self
    }
    /// Visible length in beats.
    pub fn beats(mut self, b: f32) -> Self {
        self.beats = b.max(1.0);
        self
    }
    pub fn beats_per_bar(mut self, b: f32) -> Self {
        self.beats_per_bar = b.max(1.0);
        self
    }
    /// Grid snap in beats (0 = off).
    pub fn snap(mut self, s: f32) -> Self {
        self.snap = s.max(0.0);
        self
    }
    pub fn row_height(mut self, h: f32) -> Self {
        self.row_h = h.max(6.0);
        self
    }
    pub fn playhead(mut self, beat: f32) -> Self {
        self.playhead = Some(beat);
        self
    }
    pub fn accent(mut self, c: Color32) -> Self {
        self.accent = Some(c);
        self
    }
}

impl Widget for PianoRoll<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let accent = self.accent.unwrap_or(pal.accent);
        let (rect, mut response) = ui.allocate_exact_size(self.size, Sense::click_and_drag());
        let keys_w = 44.0;
        let grid = Rect::from_min_max(Pos2::new(rect.left() + keys_w, rect.top() + 2.0), rect.max - Vec2::splat(2.0));
        let rows = (grid.height() / self.row_h).floor() as i32;
        let top_id = response.id.with("top");
        let default_top = self.notes.iter().map(|n| n.key as i32).max().map_or(72, |k| (k + 4).min(127));
        let mut top_key: i32 = ui.data(|d| d.get_temp(top_id)).unwrap_or(default_top);
        if response.hovered() {
            let s = ui.input(|i| i.smooth_scroll_delta.y);
            if s != 0.0 {
                top_key = (top_key as f32 + s / self.row_h).round() as i32;
            }
        }
        top_key = top_key.clamp(rows - 1, 127);
        ui.data_mut(|d| d.insert_temp(top_id, top_key));

        let bw = grid.width() / self.beats;
        let x_of = |b: f32| grid.left() + b * bw;
        let beat_of = |x: f32| (x - grid.left()) / bw;
        let y_of = |k: i32| grid.top() + (top_key - k) as f32 * self.row_h;
        let key_of = |y: f32| top_key - ((y - grid.top()) / self.row_h).floor() as i32;
        let snap = |b: f32| if self.snap > 0.0 { (b / self.snap).round() * self.snap } else { b };
        let note_rect = |n: &Note| Rect::from_min_max(Pos2::new(x_of(n.start), y_of(n.key as i32) + 1.0), Pos2::new(x_of(n.start + n.len), y_of(n.key as i32) + self.row_h - 1.0));
        let hit = |pos: Pos2, notes: &[Note]| notes.iter().rposition(|n| note_rect(n).contains(pos));

        let sel_id = response.id.with("sel");
        let drag_id = response.id.with("drag");
        let mut selected: Option<usize> = ui.data(|d| d.get_temp(sel_id)).flatten();
        let hover_pos = response.hover_pos().filter(|p| grid.contains(*p));
        let hovered = hover_pos.and_then(|p| hit(p, self.notes));
        let near_edge = |p: Pos2, i: usize, notes: &[Note]| (note_rect(&notes[i]).right() - p.x).abs() < 6.0;

        if response.double_clicked() {
            if let Some(p) = hover_pos {
                match hovered {
                    Some(i) => {
                        self.notes.remove(i);
                        selected = None;
                    }
                    None => {
                        let len = if self.snap > 0.0 { self.snap.max(1.0) } else { 1.0 };
                        let k = key_of(p.y).clamp(0, 127) as u8;
                        self.notes.push(Note { key: k, start: snap(beat_of(p.x) - if self.snap > 0.0 { self.snap * 0.5 } else { 0.0 }).max(0.0), len, velocity: 0.8 });
                        selected = Some(self.notes.len() - 1);
                    }
                }
                response.mark_changed();
            }
        } else if response.clicked() {
            selected = hovered;
        }
        if response.drag_started() {
            let d = response.interact_pointer_pos().and_then(|p| {
                let i = hit(p, self.notes)?;
                Some(if near_edge(p, i, self.notes) {
                    RollDrag::Resize { idx: i }
                } else {
                    RollDrag::Move { idx: i, grab_beat: beat_of(p.x), grab_key: key_of(p.y), orig: self.notes[i] }
                })
            });
            if let Some(RollDrag::Move { idx, .. } | RollDrag::Resize { idx }) = d {
                selected = Some(idx);
            }
            ui.data_mut(|dd| dd.insert_temp(drag_id, d));
        }
        if response.dragged() {
            let d: Option<RollDrag> = ui.data(|dd| dd.get_temp(drag_id)).flatten();
            if let (Some(d), Some(p)) = (d, response.interact_pointer_pos()) {
                match d {
                    RollDrag::Move { idx, grab_beat, grab_key, orig } => {
                        if let Some(n) = self.notes.get_mut(idx) {
                            n.start = snap(orig.start + beat_of(p.x) - grab_beat).clamp(0.0, (self.beats - n.len).max(0.0));
                            n.key = (orig.key as i32 + key_of(p.y) - grab_key).clamp(0, 127) as u8;
                        }
                    }
                    RollDrag::Resize { idx } => {
                        if let Some(n) = self.notes.get_mut(idx) {
                            let min = if self.snap > 0.0 { self.snap } else { 0.05 };
                            n.len = (snap(beat_of(p.x)) - n.start).max(min);
                        }
                    }
                }
                response.mark_changed();
            }
        }
        if let Some(i) = selected {
            if (response.hovered() || response.has_focus())
                && ui.input(|inp| inp.key_pressed(Key::Delete) || inp.key_pressed(Key::Backspace))
                && i < self.notes.len()
            {
                self.notes.remove(i);
                selected = None;
                response.mark_changed();
            }
        }
        if selected.is_some_and(|i| i >= self.notes.len()) {
            selected = None;
        }
        ui.data_mut(|d| d.insert_temp(sel_id, selected));
        if let (Some(p), Some(i)) = (hover_pos, hovered) {
            ui.ctx().set_cursor_icon(if near_edge(p, i, self.notes) { CursorIcon::ResizeHorizontal } else { CursorIcon::Grab });
        }

        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            theme.skin.surface(p, &SurfaceLook { rect, radius: 8.0, kind: SurfaceKind::Screen }, pal);
            let pg = p.with_clip_rect(grid);
            for r in 0..=rows {
                let k = top_key - r;
                let y = y_of(k);
                if is_black(k.clamp(0, 127) as u8) {
                    pg.rect_filled(Rect::from_min_size(Pos2::new(grid.left(), y), Vec2::new(grid.width(), self.row_h)), 0.0, alpha(Color32::BLACK, 0.18));
                }
                let strong = k.rem_euclid(12) == 0;
                pg.line_segment([Pos2::new(grid.left(), y + self.row_h), Pos2::new(grid.right(), y + self.row_h)], Stroke::new(1.0, if strong { mix(pal.grid, pal.text_dim, 0.25) } else { alpha(pal.grid, 0.6) }));
            }
            let mut b = 0.0;
            while b <= self.beats {
                let x = x_of(b);
                let bar = (b / self.beats_per_bar).fract() == 0.0;
                let s = if bar { Stroke::new(1.0, mix(pal.grid, pal.text_dim, 0.35)) } else if b.fract() == 0.0 { Stroke::new(1.0, pal.grid) } else { Stroke::new(1.0, alpha(pal.grid, 0.4)) };
                pg.line_segment([Pos2::new(x, grid.top()), Pos2::new(x, grid.bottom())], s);
                b += if self.snap > 0.0 { self.snap } else { 1.0 };
            }
            for (i, n) in self.notes.iter().enumerate() {
                let r = note_rect(n);
                let st = Interaction { hovered: hovered == Some(i), active: false, enabled: true, focused: false };
                theme.skin.pad(&pg, &PadLook { rect: r, radius: 3.0, on: true, level: n.velocity, accent, kind: PadKind::Cell, state: st }, pal);
                if selected == Some(i) {
                    pg.rect_stroke(r.expand(1.0), 3.0, Stroke::new(1.5, Color32::WHITE), egui::StrokeKind::Outside);
                }
            }
            if let Some(ph) = self.playhead {
                let x = x_of(ph);
                crate::paint::glow_line(&pg, Pos2::new(x, grid.top()), Pos2::new(x, grid.bottom()), 1.5, mix(accent, Color32::WHITE, 0.5), theme.skin.glow());
            }
            // keyboard column
            let kp = p.with_clip_rect(Rect::from_min_max(rect.min + Vec2::splat(2.0), Pos2::new(grid.left(), grid.bottom())));
            for r in 0..=rows {
                let k = top_key - r;
                let y = y_of(k);
                let kr = Rect::from_min_size(Pos2::new(rect.left() + 3.0, y), Vec2::new(keys_w - 4.0, self.row_h));
                let black = is_black(k.clamp(0, 127) as u8);
                let active = hovered.is_some_and(|h| self.notes[h].key as i32 == k);
                theme.skin.key(&kp, &KeyLook { rect: if black { kr.with_max_x(kr.left() + kr.width() * 0.65) } else { kr }, black, pressed: active, highlight: None, state: Interaction::idle() }, pal);
                if k.rem_euclid(12) == 0 {
                    kp.text(Pos2::new(kr.right() - 3.0, kr.center().y), Align2::RIGHT_CENTER, format!("C{}", k / 12 - 1), FontId::proportional(9.0), Color32::from_gray(90));
                }
            }
        }
        response
    }
}

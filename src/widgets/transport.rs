use crate::icons::Icon;
use crate::paint::glow_line;
use crate::skin::{DisplayLook, HandleLook, Interaction, SurfaceKind, SurfaceLook};
use crate::{IconButton, PillButton};
use egui::{Align2, Color32, CursorIcon, FontId, Id, Pos2, Rect, Response, Sense, Ui, Vec2, Widget, WidgetInfo};
use std::ops::RangeInclusive;

// ---------------------------------------------------------------------------
// NumberBox
// ---------------------------------------------------------------------------

/// Compact numeric field: drag to scrub, double-click to type.
pub struct NumberBox<'a> {
    value: &'a mut f32,
    range: RangeInclusive<f32>,
    speed: f32,
    decimals: usize,
    label: Option<String>,
    unit: String,
    width: f32,
}

impl<'a> NumberBox<'a> {
    pub fn new(value: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        let span = range.end() - range.start();
        Self { value, range, speed: span / 300.0, decimals: 1, label: None, unit: String::new(), width: 92.0 }
    }
    /// Change per point dragged.
    pub fn speed(mut self, s: f32) -> Self {
        self.speed = s;
        self
    }
    pub fn decimals(mut self, d: usize) -> Self {
        self.decimals = d;
        self
    }
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    pub fn unit(mut self, u: impl Into<String>) -> Self {
        self.unit = u.into();
        self
    }
    pub fn width(mut self, w: f32) -> Self {
        self.width = w;
        self
    }
}

impl Widget for NumberBox<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let h = 30.0;
        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(self.width, h), Sense::click_and_drag());
        let edit_id = response.id.with("edit");
        let mut editing: Option<String> = ui.data(|d| d.get_temp(edit_id));
        let (lo, hi) = (*self.range.start(), *self.range.end());
        if response.double_clicked() {
            editing = Some(format!("{:.*}", self.decimals, *self.value));
        } else if response.dragged() && editing.is_none() {
            let fine = if ui.input(|i| i.modifiers.shift) { 0.1 } else { 1.0 };
            let d = response.drag_delta();
            *self.value = (*self.value + (d.x - d.y) * self.speed * fine).clamp(lo, hi);
            response.mark_changed();
        }
        if response.hovered() && editing.is_none() {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
        }
        let v = *self.value;
        response.widget_info(|| WidgetInfo::slider(ui.is_enabled(), v as f64, self.label.as_deref().unwrap_or("")));

        let p = ui.painter();
        theme.skin.surface(p, &SurfaceLook { rect, radius: 6.0, kind: SurfaceKind::Well }, pal);
        let font = FontId::proportional(theme.typography.label_size * 1.25);
        if let Some(l) = &self.label {
            p.text(Pos2::new(rect.left() + 8.0, rect.center().y), Align2::LEFT_CENTER, l, FontId::proportional(theme.typography.scale_size), pal.text_dim);
        }
        if let Some(mut text) = editing {
            let inner = rect.shrink2(Vec2::new(8.0, 5.0));
            let te = egui::TextEdit::singleline(&mut text).font(font).frame(egui::Frame::NONE).align(egui::Align2::RIGHT_CENTER).desired_width(inner.width());
            let r = ui.put(inner, te);
            r.request_focus();
            let commit = ui.input(|i| i.key_pressed(egui::Key::Enter)) || r.lost_focus();
            let cancel = ui.input(|i| i.key_pressed(egui::Key::Escape));
            if commit || cancel {
                if commit {
                    if let Ok(nv) = text.trim().trim_end_matches(self.unit.as_str()).trim().parse::<f32>() {
                        *self.value = nv.clamp(lo, hi);
                        response.mark_changed();
                    }
                }
                ui.data_mut(|d| d.remove::<String>(edit_id));
            } else {
                ui.data_mut(|d| d.insert_temp(edit_id, text));
            }
        } else {
            let s = format!("{:.*}{}", self.decimals, *self.value, if self.unit.is_empty() { String::new() } else { format!(" {}", self.unit) });
            let col = if response.dragged() { pal.accent } else { pal.text };
            p.text(Pos2::new(rect.right() - 9.0, rect.center().y), Align2::RIGHT_CENTER, s, font, col);
        }
        response
    }
}

// ---------------------------------------------------------------------------
// RangeSlider
// ---------------------------------------------------------------------------

/// Horizontal slider with low and high thumbs.
pub struct RangeSlider<'a> {
    low: &'a mut f32,
    high: &'a mut f32,
    range: RangeInclusive<f32>,
    length: f32,
    accent: Option<Color32>,
}

impl<'a> RangeSlider<'a> {
    pub fn new(low: &'a mut f32, high: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        Self { low, high, range, length: 220.0, accent: None }
    }
    pub fn length(mut self, l: f32) -> Self {
        self.length = l;
        self
    }
    pub fn accent(mut self, c: Color32) -> Self {
        self.accent = Some(c);
        self
    }
}

impl Widget for RangeSlider<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(self.length, 26.0), Sense::click_and_drag());
        let track = Rect::from_center_size(rect.center(), Vec2::new(rect.width(), 10.0));
        let (lo, hi) = (*self.range.start(), *self.range.end());
        let x0 = track.left() + 9.0;
        let w = track.width() - 18.0;
        let x_of = |v: f32| x0 + w * ((v - lo) / (hi - lo)).clamp(0.0, 1.0);
        let v_of = |x: f32| lo + (hi - lo) * ((x - x0) / w).clamp(0.0, 1.0);
        let which_id: Id = response.id.with("which");
        if response.drag_started() {
            if let Some(p) = response.interact_pointer_pos() {
                let low = (p.x - x_of(*self.low)).abs() <= (p.x - x_of(*self.high)).abs() && p.x <= x_of(*self.high);
                ui.data_mut(|d| d.insert_temp(which_id, low));
            }
        }
        if response.dragged() {
            if let Some(p) = response.interact_pointer_pos() {
                let low: bool = ui.data(|d| d.get_temp(which_id)).unwrap_or(true);
                if low {
                    *self.low = v_of(p.x).min(*self.high);
                } else {
                    *self.high = v_of(p.x).max(*self.low);
                }
                response.mark_changed();
            }
        }
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let accent = self.accent.unwrap_or(pal.accent);
            theme.skin.surface(p, &SurfaceLook { rect: track, radius: 5.0, kind: SurfaceKind::Well }, pal);
            let (a, b) = (x_of(*self.low), x_of(*self.high));
            glow_line(p, Pos2::new(a, track.center().y), Pos2::new(b, track.center().y), 3.0, accent, theme.skin.glow());
            for x in [a, b] {
                theme.skin.handle(p, &HandleLook { center: Pos2::new(x, track.center().y), radius: 8.0, color: accent, selected: false, state: Interaction::from_response(&response) }, pal);
            }
        }
        response
    }
}

// ---------------------------------------------------------------------------
// Transport
// ---------------------------------------------------------------------------

/// Transport state driven by a [`TransportBar`].
#[derive(Clone, Debug, PartialEq)]
pub struct Transport {
    pub playing: bool,
    pub recording: bool,
    pub looping: bool,
    pub metronome: bool,
    pub bpm: f32,
    /// Song position in beats.
    pub position: f32,
    pub beats_per_bar: u32,
}

impl Default for Transport {
    fn default() -> Self {
        Self { playing: false, recording: false, looping: false, metronome: false, bpm: 120.0, position: 0.0, beats_per_bar: 4 }
    }
}

/// Momentary actions from a [`TransportBar`] (the toggles update [`Transport`] directly).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransportAction {
    Rewind,
    Stop,
    Forward,
    Tap,
}

/// Play / stop / record / loop / metronome, position readout, tempo and tap.
pub struct TransportBar<'a> {
    state: &'a mut Transport,
}

impl<'a> TransportBar<'a> {
    pub fn new(state: &'a mut Transport) -> Self {
        Self { state }
    }

    pub fn show(self, ui: &mut Ui) -> Option<TransportAction> {
        let theme = crate::theme(ui.ctx());
        let pal = theme.palette.clone();
        let mut action = None;
        let s = self.state;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if ui.add(IconButton::new(Icon::Rewind).diameter(34.0)).clicked() {
                s.position = 0.0;
                action = Some(TransportAction::Rewind);
            }
            if ui.add(IconButton::new(Icon::Stop).diameter(34.0)).clicked() {
                s.playing = false;
                s.recording = false;
                action = Some(TransportAction::Stop);
            }
            ui.add(IconButton::toggle(&mut s.playing, Icon::Play).diameter(38.0).accent(crate::Accent::GREEN));
            ui.add(IconButton::toggle(&mut s.recording, Icon::Record).diameter(34.0).accent(crate::Accent::RED));
            if ui.add(IconButton::new(Icon::FastForward).diameter(34.0)).clicked() {
                s.position += s.beats_per_bar as f32;
                action = Some(TransportAction::Forward);
            }
            ui.add_space(6.0);
            ui.add(IconButton::toggle(&mut s.looping, Icon::Loop).diameter(34.0).accent(crate::Accent::ORANGE));
            ui.add(IconButton::toggle(&mut s.metronome, Icon::Metronome).diameter(34.0));
            ui.add_space(6.0);
            // position display
            let (r, _) = ui.allocate_exact_size(Vec2::new(150.0, 38.0), Sense::hover());
            let tint = if s.recording { crate::Accent::RED } else { pal.accent };
            theme.skin.display(ui.painter(), &DisplayLook { rect: r, radius: 8.0, tint, lit: true, state: Interaction::idle() }, &pal);
            let bpb = s.beats_per_bar.max(1) as f32;
            let bar = (s.position / bpb).floor() as i32 + 1;
            let beat = (s.position % bpb).floor() as i32 + 1;
            let tick = ((s.position.fract()) * 960.0) as i32;
            let txt = format!("{bar:03}.{beat}.{tick:03}");
            ui.painter().text(r.center(), Align2::CENTER_CENTER, txt, FontId::monospace(18.0), crate::paint::mix(tint, Color32::WHITE, 0.35));
            ui.add(NumberBox::new(&mut s.bpm, 20.0..=300.0).label("BPM").decimals(1).speed(0.25).width(104.0));
            if ui.add(PillButton::new("TAP").size(Vec2::new(54.0, 30.0))).clicked() {
                let now = ui.input(|i| i.time);
                let id = Id::unique("crug_tap");
                let mut taps: Vec<f64> = ui.data(|d| d.get_temp(id)).unwrap_or_default();
                taps.retain(|t| now - t < 2.5);
                taps.push(now);
                if taps.len() >= 2 {
                    let iv: Vec<f64> = taps.windows(2).map(|w| w[1] - w[0]).collect();
                    let avg = iv.iter().sum::<f64>() / iv.len() as f64;
                    s.bpm = (60.0 / avg).clamp(20.0, 300.0) as f32;
                }
                ui.data_mut(|d| d.insert_temp(id, taps));
                action = Some(TransportAction::Tap);
            }
        });
        action
    }
}

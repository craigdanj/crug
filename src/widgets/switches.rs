use crate::paint::alpha;
use crate::skin::{HandleLook, Interaction, LedLook, PadKind, PadLook, RailLook, SegmentedLook, SurfaceKind, SurfaceLook};
use egui::{Align2, Color32, FontId, Key, Pos2, Rect, Response, Role, Sense, Ui, Vec2, Widget, WidgetInfo};
use std::f32::consts::PI;

fn step_keys(ui: &Ui, response: &Response) -> i32 {
    if !response.has_focus() {
        return 0;
    }
    ui.input(|i| {
        if i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::ArrowUp) {
            -1
        } else if i.key_pressed(Key::ArrowRight) || i.key_pressed(Key::ArrowDown) {
            1
        } else {
            0
        }
    })
}

/// Two-or-more way switch with text segments ("thick | punch").
pub struct Segmented<'a> {
    selected: &'a mut usize,
    options: &'a [&'a str],
    accent: Option<Color32>,
    height: f32,
    segment_width: Option<f32>,
}

impl<'a> Segmented<'a> {
    pub fn new(selected: &'a mut usize, options: &'a [&'a str]) -> Self {
        Self { selected, options, accent: None, height: 34.0, segment_width: None }
    }
    pub fn accent(mut self, c: Color32) -> Self {
        self.accent = Some(c);
        self
    }
    pub fn height(mut self, h: f32) -> Self {
        self.height = h;
        self
    }
    /// Fixed width per segment (default: fits the widest label).
    pub fn segment_width(mut self, w: f32) -> Self {
        self.segment_width = Some(w);
        self
    }
}

impl Widget for Segmented<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let font = FontId::proportional(theme.typography.label_size * 1.15);
        let n = self.options.len().max(1);
        let seg_w = self.segment_width.unwrap_or_else(|| {
            self.options
                .iter()
                .map(|o| ui.painter().layout_no_wrap(o.to_string(), font.clone(), Color32::WHITE).size().x)
                .fold(0.0, f32::max)
                + 30.0
        });
        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(seg_w * n as f32 + 6.0, self.height), Sense::click());
        let seg = |i: usize| Rect::from_min_size(Pos2::new(rect.left() + 3.0 + seg_w * i as f32, rect.top()), Vec2::new(seg_w, rect.height()));
        let hovered = response.hover_pos().map(|p| (((p.x - rect.left() - 3.0) / seg_w) as usize).min(n - 1));
        let mut new = *self.selected;
        if response.clicked() {
            if let Some(h) = hovered {
                new = h;
            }
            response.request_focus();
        }
        let k = step_keys(ui, &response);
        if k != 0 {
            new = (*self.selected as i32 + k).clamp(0, n as i32 - 1) as usize;
        }
        if new != *self.selected {
            *self.selected = new;
            response.mark_changed();
        }
        let sel = (*self.selected).min(n - 1);
        let name = self.options.get(sel).copied().unwrap_or_default();
        response.widget_info(|| WidgetInfo::labeled(Role::RadioGroup, ui.is_enabled(), name));
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let accent = self.accent.unwrap_or(pal.accent);
            theme.skin.segmented(p, &SegmentedLook { rect, selected: seg(sel), accent, state: Interaction::from_response(&response) }, pal);
            for (i, o) in self.options.iter().enumerate() {
                let c = theme.skin.label_color(i == sel, hovered == Some(i), accent, pal);
                p.text(seg(i).center(), Align2::CENTER_CENTER, o, font.clone(), c);
            }
            if response.has_focus() {
                theme.skin.focus_ring(p, rect, rect.height() * 0.5, pal);
            }
        }
        response
    }
}

/// Small square latching button with a letter — solo "S", mute "M", arm "R"…
pub struct ToggleChip<'a> {
    on: &'a mut bool,
    text: String,
    accent: Option<Color32>,
    size: Vec2,
}

impl<'a> ToggleChip<'a> {
    pub fn new(on: &'a mut bool, text: impl Into<String>) -> Self {
        Self { on, text: text.into(), accent: None, size: Vec2::new(34.0, 26.0) }
    }
    pub fn accent(mut self, c: Color32) -> Self {
        self.accent = Some(c);
        self
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = s;
        self
    }
}

impl Widget for ToggleChip<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let (rect, mut response) = ui.allocate_exact_size(self.size, Sense::click());
        if response.clicked() {
            *self.on = !*self.on;
            response.mark_changed();
        }
        let on = *self.on;
        let t = self.text.clone();
        response.widget_info(|| WidgetInfo::selected(Role::CheckBox, ui.is_enabled(), on, &t));
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let accent = self.accent.unwrap_or(pal.accent);
            theme.skin.pad(p, &PadLook { rect, radius: 3.0, on, level: 1.0, accent, kind: PadKind::Chip, state: Interaction::from_response(&response) }, pal);
            let c = theme.skin.label_color(on, response.hovered(), accent, pal);
            p.text(rect.center(), Align2::CENTER_CENTER, &self.text, FontId::proportional(theme.typography.label_size * 1.2), c);
        }
        response
    }
}

/// Which side of a [`RailSelector`] the labels go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelSide {
    Left,
    Right,
}

/// A vertical rail with stops (optionally bowed into an arc). Picks one of several
/// modes — "MID / SIDE / STEREO / M+S", "TAPE / TUBE / TRANSFO", "ON / OFF".
pub struct RailSelector<'a> {
    selected: &'a mut usize,
    options: &'a [&'a str],
    spacing: f32,
    bend: f32,
    side: LabelSide,
    accent: Option<Color32>,
}

impl<'a> RailSelector<'a> {
    pub fn new(selected: &'a mut usize, options: &'a [&'a str]) -> Self {
        Self { selected, options, spacing: 34.0, bend: 0.0, side: LabelSide::Left, accent: None }
    }
    /// Distance between stops.
    pub fn spacing(mut self, s: f32) -> Self {
        self.spacing = s;
        self
    }
    /// Bow the rail into an arc towards the labels by this many points.
    pub fn bend(mut self, b: f32) -> Self {
        self.bend = b;
        self
    }
    pub fn labels(mut self, side: LabelSide) -> Self {
        self.side = side;
        self
    }
    pub fn accent(mut self, c: Color32) -> Self {
        self.accent = Some(c);
        self
    }
}

impl Widget for RailSelector<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let font = FontId::proportional(theme.typography.label_size * 1.1);
        let n = self.options.len().max(1);
        let label_w = self
            .options
            .iter()
            .map(|o| ui.painter().layout_no_wrap(o.to_string(), font.clone(), Color32::WHITE).size().x)
            .fold(0.0, f32::max);
        let pad = 10.0;
        let rail_w = self.bend.abs() + 20.0;
        let size = Vec2::new(label_w + 12.0 + rail_w, (n - 1) as f32 * self.spacing + 2.0 * pad);
        let (rect, mut response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let left = self.side == LabelSide::Left;
        let base_x = if left { rect.right() - 10.0 } else { rect.left() + 10.0 };
        let dir = if left { -1.0 } else { 1.0 };
        let at = |t: f32| {
            let y = rect.top() + pad + t * (n - 1) as f32 * self.spacing;
            Pos2::new(base_x + dir * self.bend * (PI * t).sin(), y)
        };
        let stops: Vec<Pos2> = (0..n).map(|i| at(if n > 1 { i as f32 / (n - 1) as f32 } else { 0.0 })).collect();
        let path: Vec<Pos2> = (0..=32).map(|i| at(i as f32 / 32.0)).collect();
        let nearest = |y: f32| ((y - rect.top() - pad) / self.spacing).round().clamp(0.0, (n - 1) as f32) as usize;
        let hovered = response.hover_pos().map(|p| nearest(p.y));
        let mut new = *self.selected;
        if response.clicked() || response.dragged() {
            if let Some(p) = response.interact_pointer_pos() {
                new = nearest(p.y);
            }
            response.request_focus();
        }
        let k = step_keys(ui, &response);
        if k != 0 {
            new = (*self.selected as i32 + k).clamp(0, n as i32 - 1) as usize;
        }
        if new != *self.selected {
            *self.selected = new;
            response.mark_changed();
        }
        let sel = (*self.selected).min(n - 1);
        response.widget_info(|| WidgetInfo::labeled(Role::RadioGroup, ui.is_enabled(), self.options.get(sel).copied().unwrap_or_default()));
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let accent = self.accent.unwrap_or(pal.accent);
            theme.skin.rail(p, &RailLook { path: &path, stops: &stops, selected: sel, hovered, accent }, pal);
            for (i, (o, s)) in self.options.iter().zip(&stops).enumerate() {
                let c = theme.skin.label_color(i == sel, hovered == Some(i), accent, pal);
                let (pos, anchor) = if left {
                    (Pos2::new(s.x - 14.0, s.y), Align2::RIGHT_CENTER)
                } else {
                    (Pos2::new(s.x + 14.0, s.y), Align2::LEFT_CENTER)
                };
                p.text(pos, anchor, o, font.clone(), c);
            }
        }
        response
    }
}

/// Horizontal slide switch for a boolean.
pub struct Switch<'a> {
    on: &'a mut bool,
    accent: Option<Color32>,
    size: Vec2,
}

impl<'a> Switch<'a> {
    pub fn new(on: &'a mut bool) -> Self {
        Self { on, accent: None, size: Vec2::new(46.0, 24.0) }
    }
    pub fn accent(mut self, c: Color32) -> Self {
        self.accent = Some(c);
        self
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = s;
        self
    }
}

impl Widget for Switch<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let (rect, mut response) = ui.allocate_exact_size(self.size, Sense::click());
        if response.clicked() {
            *self.on = !*self.on;
            response.mark_changed();
        }
        let on = *self.on;
        response.widget_info(|| WidgetInfo::selected(Role::Switch, ui.is_enabled(), on, ""));
        let t = ui.ctx().animate_bool(response.id, on);
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let accent = self.accent.unwrap_or(pal.accent);
            let r = rect.height() * 0.5;
            theme.skin.surface(p, &SurfaceLook { rect, radius: r, kind: SurfaceKind::Well }, pal);
            if t > 0.0 {
                let fill = Rect::from_min_max(rect.min + Vec2::splat(3.0), Pos2::new(rect.left() + 3.0 + (rect.width() - 6.0) * t, rect.bottom() - 3.0));
                p.rect_filled(fill, r - 3.0, alpha(accent, 0.35 * t));
            }
            let x = egui::lerp(rect.left() + r..=rect.right() - r, t);
            theme.skin.handle(
                p,
                &HandleLook { center: Pos2::new(x, rect.center().y), radius: r - 3.0, color: if on { accent } else { pal.text_dim }, selected: false, state: Interaction::from_response(&response) },
                pal,
            );
        }
        response
    }
}

/// Indicator LED (read-only).
pub struct Led {
    level: f32,
    color: Option<Color32>,
    radius: f32,
}

impl Led {
    /// `level` 0 (off) ..= 1 (fully lit). Use `Led::new(on as u8 as f32)` for booleans.
    pub fn new(level: f32) -> Self {
        Self { level, color: None, radius: 5.0 }
    }
    pub fn color(mut self, c: Color32) -> Self {
        self.color = Some(c);
        self
    }
    pub fn radius(mut self, r: f32) -> Self {
        self.radius = r;
        self
    }
}

impl Widget for Led {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(self.radius * 2.0 + 6.0), Sense::hover());
        if ui.is_rect_visible(rect) {
            theme.skin.led(
                ui.painter(),
                &LedLook { center: rect.center(), radius: self.radius, color: self.color.unwrap_or(crate::Accent::GREEN), level: self.level },
                &theme.palette,
            );
        }
        response
    }
}

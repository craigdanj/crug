use crate::paint::engraved_text;
use crate::skin::{FaderLook, Interaction, Orientation};
use crate::value::{format_value, Continuous, Scale};
use egui::{Align2, Color32, Pos2, Rect, Response, Sense, Ui, Vec2, Widget, WidgetInfo};
use std::ops::RangeInclusive;

/// Linear fader (vertical by default) with an optional level meter inside the slot.
///
/// Dragging is relative (the thumb never jumps). Double-click resets.
pub struct Fader<'a> {
    value: &'a mut f32,
    cont: Continuous,
    orientation: Orientation,
    length: f32,
    thickness: f32,
    label: Option<String>,
    meter: Option<f32>,
    accent: Option<Color32>,
}

impl<'a> Fader<'a> {
    pub fn new(value: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        Self {
            value,
            cont: Continuous::new(range),
            orientation: Orientation::Vertical,
            length: 240.0,
            thickness: 34.0,
            label: None,
            meter: None,
            accent: None,
        }
    }
    pub fn vertical(mut self) -> Self {
        self.orientation = Orientation::Vertical;
        self
    }
    pub fn horizontal(mut self) -> Self {
        self.orientation = Orientation::Horizontal;
        self
    }
    /// Length of the travel axis in points.
    pub fn length(mut self, l: f32) -> Self {
        self.length = l;
        self
    }
    /// Cross-axis size in points.
    pub fn thickness(mut self, t: f32) -> Self {
        self.thickness = t;
        self
    }
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    /// Show a signal level (0..=1) inside the slot.
    pub fn meter(mut self, level: f32) -> Self {
        self.meter = Some(level);
        self
    }
    pub fn accent(mut self, c: Color32) -> Self {
        self.accent = Some(c);
        self
    }
    pub fn scale(mut self, s: Scale) -> Self {
        self.cont.scale = s;
        self
    }
    pub fn default_value(mut self, v: f32) -> Self {
        self.cont.default = Some(v);
        self
    }
    pub fn step(mut self, s: f32) -> Self {
        self.cont.step = Some(s);
        self
    }
}

impl Widget for Fader<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let ty = &theme.typography;
        let vertical = self.orientation == Orientation::Vertical;
        let label_h = if self.label.is_some() { ty.label_size + 8.0 } else { 0.0 };
        let size = if vertical {
            Vec2::new(self.thickness, self.length + label_h)
        } else {
            Vec2::new(self.length, self.thickness + label_h)
        };
        let (rect, mut response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let track = if vertical {
            Rect::from_min_size(rect.min, Vec2::new(self.thickness, self.length))
        } else {
            Rect::from_min_size(rect.min, Vec2::new(self.length, self.thickness))
        };

        let mut look = FaderLook {
            rect: track,
            orientation: self.orientation,
            value: 0.0,
            meter: self.meter,
            accent: self.accent.unwrap_or(theme.palette.accent),
            state: Interaction::idle(),
        };
        let (t0, t1) = look.travel();
        let travel_len = (t1 - t0).length().max(1.0);
        let mut cont = self.cont.clone();
        cont.drag_speed = 1.0 / travel_len; // 1:1 with the pointer
        cont.handle(ui, &mut response, self.value, |d| if vertical { -d.y } else { d.x });

        let v = *self.value;
        let label = self.label.clone().unwrap_or_default();
        response.widget_info(|| WidgetInfo::slider(ui.is_enabled(), v as f64, &label));

        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            look.value = cont.norm(v);
            look.state = Interaction::from_response(&response);
            theme.skin.fader(p, &look, &theme.palette);
            if response.has_focus() {
                theme.skin.focus_ring(p, track, 6.0, &theme.palette);
            }
            let txt = if response.dragged() { format_value(v) } else { label };
            if !txt.is_empty() {
                let color = if response.dragged() { look.accent } else { theme.palette.text_dim.lerp_to_gamma(theme.palette.text, 0.5) };
                engraved_text(
                    p,
                    Pos2::new(rect.center().x, rect.bottom()),
                    Align2::CENTER_BOTTOM,
                    &txt,
                    ty.label(),
                    color,
                    false,
                );
            }
        }
        response
    }
}

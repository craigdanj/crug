use crate::icons::{paint_icon, Icon};
use crate::skin::{ButtonLook, ButtonShape, Interaction};
use egui::{Align2, Color32, Rect, Response, Sense, Ui, Vec2, Widget, WidgetInfo, Role};

enum Mode<'a> {
    Toggle(&'a mut bool),
    Momentary,
}

/// Round button with an icon — power, solo, phase, mute…
///
/// `IconButton::toggle(&mut on, Icon::Power)` latches;
/// `IconButton::new(Icon::Gear)` is momentary (check `.clicked()`).
pub struct IconButton<'a> {
    icon: Icon,
    mode: Mode<'a>,
    diameter: f32,
    accent: Option<Color32>,
    shape: ButtonShape,
    tooltip: Option<String>,
}

impl<'a> IconButton<'a> {
    pub fn new(icon: Icon) -> Self {
        Self { icon, mode: Mode::Momentary, diameter: 30.0, accent: None, shape: ButtonShape::Round, tooltip: None }
    }
    pub fn toggle(on: &'a mut bool, icon: Icon) -> Self {
        Self { mode: Mode::Toggle(on), ..Self::new(icon) }
    }
    pub fn diameter(mut self, d: f32) -> Self {
        self.diameter = d;
        self
    }
    pub fn accent(mut self, c: Color32) -> Self {
        self.accent = Some(c);
        self
    }
    /// No socket — just the icon, with a hover highlight.
    pub fn ghost(mut self) -> Self {
        self.shape = ButtonShape::Ghost;
        self
    }
    pub fn tooltip(mut self, t: impl Into<String>) -> Self {
        self.tooltip = Some(t.into());
        self
    }
}

impl Widget for IconButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let (rect, mut response) = ui.allocate_exact_size(Vec2::splat(self.diameter), Sense::click());
        let is_toggle = matches!(self.mode, Mode::Toggle(_));
        let on = match self.mode {
            Mode::Toggle(v) => {
                if response.clicked() {
                    *v = !*v;
                    response.mark_changed();
                }
                *v
            }
            Mode::Momentary => false,
        };
        let name = format!("{:?}", self.icon);
        response.widget_info(|| match is_toggle {
            true => WidgetInfo::selected(Role::CheckBox, ui.is_enabled(), on, &name),
            false => WidgetInfo::labeled(Role::Button, ui.is_enabled(), &name),
        });
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let look = ButtonLook {
                rect,
                shape: self.shape,
                on,
                accent: self.accent.unwrap_or(theme.palette.accent),
                state: Interaction::from_response(&response),
            };
            let color = theme.skin.button(p, &look, &theme.palette);
            let k = if self.shape == ButtonShape::Ghost { 0.62 } else { 0.42 };
            paint_icon(p, self.icon, Rect::from_center_size(rect.center(), Vec2::splat(self.diameter * k)), color);
            if response.has_focus() {
                theme.skin.focus_ring(p, rect, self.diameter * 0.5, &theme.palette);
            }
        }
        match self.tooltip {
            Some(t) => response.on_hover_text(t),
            None => response,
        }
    }
}

/// Pill-shaped text button ("BYPASS"). Toggle or momentary.
pub struct PillButton<'a> {
    text: String,
    mode: Mode<'a>,
    size: Option<Vec2>,
    accent: Option<Color32>,
}

impl<'a> PillButton<'a> {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), mode: Mode::Momentary, size: None, accent: None }
    }
    pub fn toggle(text: impl Into<String>, on: &'a mut bool) -> Self {
        Self { mode: Mode::Toggle(on), ..Self::new(text) }
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = Some(s);
        self
    }
    pub fn accent(mut self, c: Color32) -> Self {
        self.accent = Some(c);
        self
    }
}

impl Widget for PillButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let font = theme.typography.label();
        let galley_w = ui.painter().layout_no_wrap(self.text.clone(), font.clone(), Color32::WHITE).size().x;
        let size = self.size.unwrap_or(Vec2::new(galley_w + 34.0, 30.0));
        let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
        let is_toggle = matches!(self.mode, Mode::Toggle(_));
        let on = match self.mode {
            Mode::Toggle(v) => {
                if response.clicked() {
                    *v = !*v;
                    response.mark_changed();
                }
                *v
            }
            Mode::Momentary => false,
        };
        let text = self.text.clone();
        response.widget_info(|| match is_toggle {
            true => WidgetInfo::selected(Role::CheckBox, ui.is_enabled(), on, &text),
            false => WidgetInfo::labeled(Role::Button, ui.is_enabled(), &text),
        });
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let look = ButtonLook {
                rect,
                shape: ButtonShape::Pill,
                on,
                accent: self.accent.unwrap_or(theme.palette.accent),
                state: Interaction::from_response(&response),
            };
            let color = theme.skin.button(p, &look, &theme.palette);
            p.text(rect.center(), Align2::CENTER_CENTER, &self.text, font, color);
            if response.has_focus() {
                theme.skin.focus_ring(p, rect, size.y * 0.5, &theme.palette);
            }
        }
        response
    }
}

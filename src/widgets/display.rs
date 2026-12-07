use crate::icons::{paint_icon, Icon};
use crate::paint::{alpha, mix, shade};
use crate::skin::{DisplayLook, Interaction};
use crate::value::{format_value, Continuous, Scale};
use egui::{Align2, Color32, CursorIcon, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2, Widget, WidgetInfo};
use std::ops::RangeInclusive;

enum Content<'a> {
    Text(String),
    Value { value: &'a mut f32, cont: Continuous },
}

/// Backlit readout ("32 Hz") with optional mode tabs ("FREQ | NOTE") and a
/// level ladder. Can be read-only text or a draggable value.
pub struct ValueDisplay<'a> {
    content: Content<'a>,
    unit: Option<String>,
    tabs: Option<(&'a [&'a str], &'a mut usize)>,
    size: Vec2,
    tint: Option<Color32>,
    ladder: bool,
    lit: bool,
    formatter: Option<Box<dyn Fn(f32) -> String + 'a>>,
}

impl<'a> ValueDisplay<'a> {
    /// Read-only text.
    pub fn text(text: impl Into<String>) -> Self {
        Self::with(Content::Text(text.into()))
    }
    /// Editable value: drag vertically, wheel, or arrow keys.
    pub fn value(value: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        Self::with(Content::Value { value, cont: Continuous::new(range) })
    }
    fn with(content: Content<'a>) -> Self {
        Self {
            content,
            unit: None,
            tabs: None,
            size: Vec2::new(130.0, 92.0),
            tint: None,
            ladder: true,
            lit: true,
            formatter: None,
        }
    }
    pub fn unit(mut self, u: impl Into<String>) -> Self {
        self.unit = Some(u.into());
        self
    }
    /// Clickable mode tabs along the top edge.
    pub fn tabs(mut self, labels: &'a [&'a str], selected: &'a mut usize) -> Self {
        self.tabs = Some((labels, selected));
        self
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = s;
        self
    }
    /// Backlight colour (defaults to the palette accent).
    pub fn tint(mut self, c: Color32) -> Self {
        self.tint = Some(c);
        self
    }
    /// Show the small level ladder on the right edge.
    pub fn ladder(mut self, on: bool) -> Self {
        self.ladder = on;
        self
    }
    pub fn lit(mut self, on: bool) -> Self {
        self.lit = on;
        self
    }
    pub fn scale(mut self, s: Scale) -> Self {
        if let Content::Value { cont, .. } = &mut self.content {
            cont.scale = s;
        }
        self
    }
    pub fn default_value(mut self, v: f32) -> Self {
        if let Content::Value { cont, .. } = &mut self.content {
            cont.default = Some(v);
        }
        self
    }
    pub fn formatter(mut self, f: impl Fn(f32) -> String + 'a) -> Self {
        self.formatter = Some(Box::new(f));
        self
    }
}

impl Widget for ValueDisplay<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let tint = self.tint.unwrap_or(pal.accent);
        let editable = matches!(self.content, Content::Value { .. });
        let sense = if editable { Sense::click_and_drag() } else { Sense::hover() };
        let (rect, mut response) = ui.allocate_exact_size(self.size, sense);

        let tab_h = if self.tabs.is_some() { 20.0 } else { 0.0 };
        let mut norm = None;
        let text = match self.content {
            Content::Text(t) => t,
            Content::Value { value, cont } => {
                cont.handle(ui, &mut response, value, |d| -d.y);
                norm = Some(cont.norm(*value));
                let v = *value;
                response.widget_info(|| WidgetInfo::slider(ui.is_enabled(), v as f64, ""));
                if response.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
                }
                match &self.formatter {
                    Some(f) => f(v),
                    None => format_value(v),
                }
            }
        };

        // tabs are separate click targets
        let mut tab_rects = vec![];
        if let Some((labels, selected)) = self.tabs {
            let font = egui::FontId::proportional(theme.typography.label_size * 0.95);
            let mut x = rect.left() + 16.0;
            for (i, l) in labels.iter().enumerate() {
                let w = ui.painter().layout_no_wrap(l.to_string(), font.clone(), Color32::WHITE).size().x;
                let r = Rect::from_min_size(Pos2::new(x - 3.0, rect.top() + 8.0), Vec2::new(w + 6.0, 16.0));
                let resp = ui.interact(r, response.id.with(("tab", i)), Sense::click());
                if resp.clicked() {
                    *selected = i;
                    response.mark_changed();
                }
                tab_rects.push((r, l.to_string(), i == *selected, resp.hovered()));
                x += w + 12.0;
            }
        }

        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let look = DisplayLook {
                rect,
                radius: (self.size.y * 0.17).clamp(6.0, 16.0),
                tint,
                lit: self.lit,
                state: Interaction::from_response(&response),
            };
            theme.skin.display(p, &look, pal);
            let lit_text = if self.lit { mix(tint, Color32::WHITE, 0.25) } else { pal.text_dim };
            let dim_text = if self.lit { alpha(mix(tint, pal.text_dim, 0.5), 0.7) } else { alpha(pal.text_dim, 0.6) };

            for (r, l, active, hovered) in &tab_rects {
                let c = if *active { lit_text } else if *hovered { mix(dim_text, lit_text, 0.5) } else { dim_text };
                p.text(Pos2::new(r.left() + 3.0, r.center().y), Align2::LEFT_CENTER, l, egui::FontId::proportional(theme.typography.label_size * 0.95), c);
            }

            let ladder_w = if self.ladder { 14.0 } else { 0.0 };
            let body = Rect::from_min_max(
                Pos2::new(rect.left() + 14.0, rect.top() + tab_h + 4.0),
                Pos2::new(rect.right() - 10.0 - ladder_w, rect.bottom() - 10.0),
            );
            let vsize = (body.height() * 0.66).min(body.width() * 0.48).max(10.0);
            let vfont = theme.typography.value(vsize);
            let vgal = p.layout_no_wrap(text.clone(), vfont.clone(), lit_text);
            let ufont = theme.typography.value(vsize * 0.48);
            let ugal = self.unit.as_ref().map(|u| p.layout_no_wrap(u.clone(), ufont.clone(), lit_text));
            let total_w = vgal.size().x + ugal.as_ref().map_or(0.0, |g| g.size().x + 6.0);
            let base = Pos2::new(body.left() + ((body.width() - total_w) * 0.5).max(0.0), body.center().y + vsize * 0.08);
            // glow behind digits
            if self.lit {
                p.text(base + Vec2::new(0.0, 0.0), Align2::LEFT_CENTER, &text, vfont.clone(), alpha(tint, 0.12));
            }
            let vr = p.text(base, Align2::LEFT_CENTER, &text, vfont, lit_text);
            if let Some(u) = &self.unit {
                p.text(Pos2::new(vr.right() + 6.0, vr.bottom() - vsize * 0.2), Align2::LEFT_BOTTOM, u, ufont, mix(lit_text, tint, 0.5));
            }

            if self.ladder {
                let n = 9;
                let x0 = rect.right() - 12.0 - 8.0;
                let top = rect.top() + 12.0;
                let bot = rect.bottom() - 14.0;
                let lvl = norm.unwrap_or(0.5);
                for i in 0..n {
                    let t = i as f32 / (n - 1) as f32;
                    let y = bot - (bot - top) * t;
                    let on = t <= lvl + 1e-3 && self.lit;
                    let c = if on { alpha(shade(tint, 0.15), 0.85) } else { alpha(dim_text, 0.5) };
                    let w = if i % 4 == 0 { 8.0 } else { 5.0 };
                    p.line_segment([Pos2::new(x0 + 8.0 - w, y), Pos2::new(x0 + 8.0, y)], Stroke::new(1.3, c));
                }
            }
            if response.has_focus() {
                theme.skin.focus_ring(p, rect, look.radius, pal);
            }
        }
        response
    }
}

/// A stepped selector on a backlit display: `‹  [icon]  ›` with a caption.
/// Click the left/right half (or use arrow keys / wheel) to step.
///
/// Below 34 pt tall it switches to a single-line toolbar layout
/// (`‹ caption   value ›`), which suits transport bars and device headers.
pub struct Selector<'a> {
    selected: &'a mut usize,
    options: &'a [&'a str],
    caption: Option<&'a str>,
    icons: Option<&'a [Icon]>,
    size: Vec2,
    tint: Option<Color32>,
    wrap: bool,
}

impl<'a> Selector<'a> {
    pub fn new(selected: &'a mut usize, options: &'a [&'a str]) -> Self {
        Self { selected, options, caption: None, icons: None, size: Vec2::new(104.0, 92.0), tint: None, wrap: true }
    }
    /// Small caption along the top (used when the option name is shown large in the centre).
    pub fn caption(mut self, c: &'a str) -> Self {
        self.caption = Some(c);
        self
    }
    /// One icon per option, drawn large in the centre.
    pub fn icons(mut self, icons: &'a [Icon]) -> Self {
        self.icons = Some(icons);
        self
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = s;
        self
    }
    pub fn tint(mut self, c: Color32) -> Self {
        self.tint = Some(c);
        self
    }
    /// Wrap around at the ends (default true).
    pub fn wrap(mut self, on: bool) -> Self {
        self.wrap = on;
        self
    }
}

impl Widget for Selector<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let tint = self.tint.unwrap_or(pal.accent);
        let n = self.options.len().max(1);
        let (rect, mut response) = ui.allocate_exact_size(self.size, Sense::click());

        let mut step = 0i32;
        if response.clicked() {
            response.request_focus();
            if let Some(pos) = response.interact_pointer_pos() {
                step = if pos.x < rect.center().x { -1 } else { 1 };
            }
        }
        if response.has_focus() {
            ui.input(|i| {
                if i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::ArrowDown) {
                    step = -1;
                }
                if i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::ArrowUp) {
                    step = 1;
                }
            });
        }
        if step != 0 {
            let cur = *self.selected as i32 + step;
            let next = if self.wrap { cur.rem_euclid(n as i32) } else { cur.clamp(0, n as i32 - 1) };
            if next as usize != *self.selected {
                *self.selected = next as usize;
                response.mark_changed();
            }
        }
        let sel = (*self.selected).min(n - 1);
        let name = self.options.get(sel).copied().unwrap_or("");
        response.widget_info(|| WidgetInfo::labeled(egui::Role::ComboBox, ui.is_enabled(), name));

        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let look = DisplayLook {
                rect,
                radius: (self.size.y * 0.17).clamp(6.0, 16.0),
                tint,
                lit: true,
                state: Interaction::from_response(&response),
            };
            theme.skin.display(p, &look, pal);
            let lit_text = mix(tint, Color32::WHITE, 0.2);
            let hover_side = response.hover_pos().map(|p| p.x < rect.center().x);
            // short toolbar selectors: one line, `‹ caption value ›`
            if self.size.y < 34.0 {
                for (left, icon) in [(true, Icon::ChevronLeft), (false, Icon::ChevronRight)] {
                    let x = if left { rect.left() + 10.0 } else { rect.right() - 10.0 };
                    let c = if hover_side == Some(left) { lit_text } else { alpha(mix(tint, pal.text_dim, 0.4), 0.7) };
                    paint_icon(p, icon, Rect::from_center_size(Pos2::new(x, rect.center().y), Vec2::splat(10.0)), c);
                }
                let inner = rect.shrink2(Vec2::new(20.0, 0.0));
                let font = theme.typography.value((self.size.y * 0.5).clamp(10.0, 14.0));
                match self.caption {
                    Some(c) => {
                        let cap = egui::FontId::proportional(theme.typography.label_size * 0.85);
                        p.text(Pos2::new(inner.left(), rect.center().y), Align2::LEFT_CENTER, c, cap, alpha(lit_text, 0.6));
                        p.text(Pos2::new(inner.right(), rect.center().y), Align2::RIGHT_CENTER, name, font, lit_text);
                    }
                    None => {
                        p.text(rect.center(), Align2::CENTER_CENTER, name, font, lit_text);
                    }
                }
                if response.has_focus() {
                    theme.skin.focus_ring(p, rect, look.radius, pal);
                }
                return response;
            }
            for (left, icon) in [(true, Icon::ChevronLeft), (false, Icon::ChevronRight)] {
                let x = if left { rect.left() + 13.0 } else { rect.right() - 13.0 };
                let c = if hover_side == Some(left) { lit_text } else { alpha(mix(tint, pal.text_dim, 0.4), 0.7) };
                paint_icon(p, icon, Rect::from_center_size(Pos2::new(x, rect.center().y + 6.0), Vec2::splat(12.0)), c);
            }
            let top = if self.icons.is_some() {
                name.to_string()
            } else {
                match self.caption {
                    Some(c) => format!("{c}  {}/{}", sel + 1, n),
                    None => format!("{}/{}", sel + 1, n),
                }
            };
            p.text(
                Pos2::new(rect.center().x, rect.top() + 15.0),
                Align2::CENTER_CENTER,
                top,
                egui::FontId::proportional(theme.typography.label_size * 0.95),
                if self.icons.is_some() { lit_text } else { alpha(lit_text, 0.65) },
            );
            let body = Rect::from_center_size(Pos2::new(rect.center().x, rect.center().y + 8.0), Vec2::splat(self.size.y * 0.48));
            match self.icons.and_then(|i| i.get(sel)) {
                Some(icon) => {
                    crate::paint::soft_circle(p, body.center(), body.width() * 0.35, alpha(tint, 0.25), body.width() * 0.4);
                    paint_icon(p, *icon, body, shade(tint, 0.1));
                }
                None => {
                    let size = (self.size.y * 0.24).min(self.size.x * 0.75 / name.chars().count().max(1) as f32 * 1.8);
                    p.text(Pos2::new(rect.center().x, rect.center().y + 6.0), Align2::CENTER_CENTER, name, theme.typography.value(size), lit_text);
                }
            }
            if response.has_focus() {
                theme.skin.focus_ring(p, rect, look.radius, pal);
            }
        }
        response
    }
}

/// Small backlit waveform / activity display (read-only).
pub struct Scope<'a> {
    samples: &'a [f32],
    size: Vec2,
    tint: Option<Color32>,
    bars: bool,
}

impl<'a> Scope<'a> {
    /// `samples` in -1..=1.
    pub fn new(samples: &'a [f32]) -> Self {
        Self { samples, size: Vec2::new(104.0, 92.0), tint: None, bars: true }
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = s;
        self
    }
    pub fn tint(mut self, c: Color32) -> Self {
        self.tint = Some(c);
        self
    }
    /// Mirrored bars (default) or a continuous line.
    pub fn bars(mut self, on: bool) -> Self {
        self.bars = on;
        self
    }
}

impl Widget for Scope<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let tint = self.tint.unwrap_or(pal.accent);
        let (rect, response) = ui.allocate_exact_size(self.size, Sense::hover());
        if ui.is_rect_visible(rect) && !self.samples.is_empty() {
            let p = ui.painter();
            let radius = (self.size.y * 0.17).clamp(6.0, 16.0);
            theme.skin.display(p, &DisplayLook { rect, radius, tint, lit: true, state: Interaction::idle() }, pal);
            let inner = rect.shrink2(Vec2::new(8.0, 12.0));
            let p = p.with_clip_rect(inner);
            let n = self.samples.len();
            let cy = inner.center().y;
            let half = inner.height() * 0.5;
            if self.bars {
                let cols = (inner.width() / 2.0) as usize;
                for i in 0..cols {
                    let t = i as f32 / cols.max(1) as f32;
                    let idx = ((t * n as f32) as usize).min(n - 1);
                    let a = self.samples[idx].abs().min(1.0);
                    let x = inner.left() + i as f32 * 2.0 + 1.0;
                    let c = mix(shade(tint, -0.1), shade(tint, 0.35), a);
                    p.line_segment([Pos2::new(x, cy - a * half), Pos2::new(x, cy + a * half)], Stroke::new(1.0, c));
                }
                p.line_segment([Pos2::new(inner.left(), cy), Pos2::new(inner.right(), cy)], Stroke::new(1.0, alpha(tint, 0.35)));
            } else {
                let pts: Vec<Pos2> = (0..n)
                    .map(|i| Pos2::new(inner.left() + inner.width() * i as f32 / (n - 1).max(1) as f32, cy - self.samples[i].clamp(-1.0, 1.0) * half))
                    .collect();
                p.add(egui::Shape::line(pts.clone(), Stroke::new(4.0, alpha(tint, 0.2))));
                p.add(egui::Shape::line(pts, Stroke::new(1.5, shade(tint, 0.2))));
            }
        }
        response
    }
}

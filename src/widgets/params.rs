//! A scrolling, filterable list of parameters — for hosted plug-ins and any
//! device with more parameters than fit as knobs.

use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontId, Id, Rect, Response, Sense, Stroke,
    StrokeKind, Ui, Vec2, WidgetInfo,
};

/// One row of a [`ParameterList`].
#[derive(Clone, Debug, PartialEq)]
pub struct Param {
    /// Your identifier; reported back in [`ParamEdit`].
    pub id: u32,
    pub name: String,
    /// Normalised 0..=1.
    pub value: f32,
    /// Normalised default, restored by double-click.
    pub default: f32,
    /// Display text for the current value ("-6.0 dB"). Empty shows a percentage.
    pub text: String,
    /// Shown dimmed and cannot be edited (meters, plug-in outputs).
    pub read_only: bool,
}

impl Param {
    pub fn new(id: u32, name: impl Into<String>, value: f32) -> Self {
        Self {
            id,
            name: name.into(),
            value: value.clamp(0.0, 1.0),
            default: 0.0,
            text: String::new(),
            read_only: false,
        }
    }
    pub fn default_value(mut self, d: f32) -> Self {
        self.default = d.clamp(0.0, 1.0);
        self
    }
    pub fn text(mut self, t: impl Into<String>) -> Self {
        self.text = t.into();
        self
    }
    pub fn read_only(mut self, r: bool) -> Self {
        self.read_only = r;
        self
    }
}

/// An edit made in a [`ParameterList`]. Gestures bracket a drag so a host can
/// group automation or undo: `Begin`, any number of `Set`, then `End`.
/// A click or double-click reports `Begin`, `Set`, `End` at once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ParamEdit {
    Begin(u32),
    /// New normalised value.
    Set(u32, f32),
    End(u32),
}

/// Rows of `name · value bar · readout`, with an optional filter box.
///
/// Drag a bar sideways to change it (hold Shift for fine control), click to jump,
/// double-click to restore the default. Only visible rows are laid out, so
/// plug-ins with thousands of parameters stay cheap.
///
/// ```no_run
/// # egui::__run_test_ui(|ui| {
/// # let mut params = vec![crug::Param::new(0, "Cutoff", 0.5)];
/// # let mut filter = String::new();
/// let edits = crug::ParameterList::new(&mut params)
///     .filter(&mut filter)
///     .size(egui::vec2(280.0, 200.0))
///     .show(ui);
/// for e in edits {
///     if let crug::ParamEdit::Set(id, v) = e { /* send to the plug-in */ let _ = (id, v); }
/// }
/// # });
/// ```
pub struct ParameterList<'a> {
    params: &'a mut [Param],
    filter: Option<&'a mut String>,
    size: Vec2,
    row_height: f32,
    accent: Option<Color32>,
    id_salt: Option<Id>,
}

impl<'a> ParameterList<'a> {
    pub fn new(params: &'a mut [Param]) -> Self {
        Self {
            params,
            filter: None,
            size: vec2(260.0, 180.0),
            row_height: 20.0,
            accent: None,
            id_salt: None,
        }
    }
    /// Show a filter box bound to `text` (matches names, case-insensitive).
    pub fn filter(mut self, text: &'a mut String) -> Self {
        self.filter = Some(text);
        self
    }
    /// Overall size, including the filter box.
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = s;
        self
    }
    pub fn row_height(mut self, h: f32) -> Self {
        self.row_height = h.max(14.0);
        self
    }
    pub fn accent(mut self, c: Color32) -> Self {
        self.accent = Some(c);
        self
    }
    /// Needed when several lists share a parent.
    pub fn id_salt(mut self, id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        self.id_salt = Some(Id::unique(id));
        self
    }

    pub fn show(self, ui: &mut Ui) -> Vec<ParamEdit> {
        let theme = crate::theme(ui.ctx());
        let pal = theme.palette.clone();
        let accent = self.accent.unwrap_or(pal.accent);
        let base = ui
            .scope_id()
            .with(self.id_salt.unwrap_or_else(|| Id::unique("crug_params")));
        let mut edits = Vec::new();
        let params = self.params;
        let row_h = self.row_height;
        let font = FontId::proportional(theme.typography.label_size * 1.15);

        ui.allocate_ui(self.size, |ui| {
            ui.set_min_size(self.size);
            ui.set_max_width(self.size.x);
            let needle = match self.filter {
                Some(text) => {
                    ui.add(
                        egui::TextEdit::singleline(text)
                            .hint_text("Filter parameters")
                            .desired_width(self.size.x - 8.0)
                            .id(base.with("filter")),
                    );
                    text.trim().to_lowercase()
                }
                None => String::new(),
            };
            let shown: Vec<usize> = (0..params.len())
                .filter(|i| needle.is_empty() || params[*i].name.to_lowercase().contains(&needle))
                .collect();
            if shown.is_empty() {
                ui.label(
                    egui::RichText::new(if params.is_empty() {
                        "No parameters"
                    } else {
                        "No match"
                    })
                    .color(pal.text_dim),
                );
                return;
            }
            let height = (self.size.y - (ui.min_rect().height() + 4.0)).max(row_h * 2.0);
            egui::ScrollArea::vertical()
                .id_salt(base.with("scroll"))
                .max_height(height)
                .auto_shrink([false, true])
                .show_rows(ui, row_h, shown.len(), |ui, range| {
                    for &i in &shown[range] {
                        let p = &mut params[i];
                        let (rect, resp) = ui.allocate_exact_size(
                            vec2(ui.available_width(), row_h),
                            if p.read_only {
                                Sense::hover()
                            } else {
                                Sense::click_and_drag()
                            },
                        );
                        let resp = resp.on_hover_text(&p.name);
                        row(ui, rect, &resp, p, accent, &pal, &font, &mut edits);
                    }
                });
        });
        edits
    }
}

#[allow(clippy::too_many_arguments)]
fn row(
    ui: &Ui,
    rect: Rect,
    resp: &Response,
    p: &mut Param,
    accent: Color32,
    pal: &crate::Palette,
    font: &FontId,
    edits: &mut Vec<ParamEdit>,
) {
    let name_w = (rect.width() * 0.42).clamp(60.0, 180.0);
    let text_w = (rect.width() * 0.22).clamp(44.0, 90.0);
    let bar = Rect::from_min_max(
        pos2(rect.left() + name_w + 4.0, rect.top() + 4.0),
        pos2(rect.right() - text_w - 4.0, rect.bottom() - 4.0),
    );

    if !p.read_only {
        let set = |p: &mut Param, v: f32, edits: &mut Vec<ParamEdit>| {
            let v = v.clamp(0.0, 1.0);
            if v != p.value {
                p.value = v;
                edits.push(ParamEdit::Set(p.id, v));
            }
        };
        if resp.double_clicked() {
            edits.push(ParamEdit::Begin(p.id));
            let d = p.default;
            set(p, d, edits);
            edits.push(ParamEdit::End(p.id));
        } else if resp.drag_started() {
            edits.push(ParamEdit::Begin(p.id));
        } else if resp.dragged() {
            let fine = ui.input(|i| i.modifiers.shift);
            let dx = resp.drag_delta().x / bar.width().max(1.0) * if fine { 0.1 } else { 1.0 };
            let v = p.value + dx;
            set(p, v, edits);
        } else if resp.drag_stopped() {
            edits.push(ParamEdit::End(p.id));
        } else if resp.clicked() {
            if let Some(pos) = resp.interact_pointer_pos() {
                edits.push(ParamEdit::Begin(p.id));
                let v = (pos.x - bar.left()) / bar.width().max(1.0);
                set(p, v, edits);
                edits.push(ParamEdit::End(p.id));
            }
        }
    }
    let label = p.name.clone();
    let value = p.value;
    resp.widget_info(|| WidgetInfo::slider(ui.is_enabled() && !p.read_only, value as f64, &label));

    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter();
    let dim = if p.read_only { 0.5 } else { 1.0 };
    if resp.hovered() || resp.dragged() {
        painter.rect_filled(
            rect,
            CornerRadius::same(3),
            pal.highlight.gamma_multiply(0.25),
        );
    }
    let name = painter.layout(
        p.name.clone(),
        font.clone(),
        pal.text.gamma_multiply(dim),
        name_w - 6.0,
    );
    let name_pos = pos2(rect.left() + 4.0, rect.center().y - name.size().y / 2.0);
    painter
        .with_clip_rect(Rect::from_min_size(rect.min, vec2(name_w, rect.height())))
        .galley(name_pos, name, pal.text);

    painter.rect_filled(bar, CornerRadius::same(2), pal.well);
    let fill = Rect::from_min_max(
        bar.min,
        pos2(
            bar.left() + bar.width() * p.value.clamp(0.0, 1.0),
            bar.bottom(),
        ),
    );
    painter.rect_filled(
        fill,
        CornerRadius::same(2),
        accent.gamma_multiply(0.75 * dim),
    );
    let dx = bar.left() + bar.width() * p.default;
    painter.line_segment(
        [pos2(dx, bar.top()), pos2(dx, bar.bottom())],
        Stroke::new(1.0, pal.text_dim.gamma_multiply(0.6)),
    );
    painter.rect_stroke(
        bar,
        CornerRadius::same(2),
        Stroke::new(1.0, pal.shadow),
        StrokeKind::Inside,
    );

    let text = if p.text.is_empty() {
        format!("{:.0}%", p.value * 100.0)
    } else {
        p.text.clone()
    };
    let text_rect = Rect::from_min_max(pos2(rect.right() - text_w, rect.top()), rect.max);
    painter.with_clip_rect(text_rect).text(
        pos2(rect.right() - 4.0, rect.center().y),
        Align2::RIGHT_CENTER,
        text,
        font.clone(),
        pal.text_dim
            .gamma_multiply(if p.read_only { 0.7 } else { 1.0 }),
    );
}

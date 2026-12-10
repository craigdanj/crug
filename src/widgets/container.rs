use crate::paint::engraved_text;
use crate::skin::{SurfaceKind, SurfaceLook};
type HeaderPainter<'a> = &'a mut dyn FnMut(&mut Ui, Rect);
type HeaderFn<'h> = Box<dyn FnOnce(&mut Ui) + 'h>;

use egui::{Align, Align2, Id, InnerResponse, Layout, Margin, Pos2, Rect, Sense, Ui, UiBuilder, Vec2};

/// Shared logic for containers that paint a skinned surface behind their contents.
///
/// The surface has to be painted *before* the children, but its size is only known
/// *after*. We remember last frame's size and, if it changes, ask egui to discard the
/// frame and lay out again — so there is never a visible glitch.
#[allow(clippy::too_many_arguments)]
fn surface_container<R>(
    ui: &mut Ui,
    id: Id,
    kind: SurfaceKind,
    radius: f32,
    margin: Margin,
    min_size: Vec2,
    header: Option<HeaderPainter<'_>>,
    header_h: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    let theme = crate::theme(ui.ctx());
    let prev: Option<Vec2> = ui.data(|d| d.get_temp(id));
    let origin = ui.available_rect_before_wrap().min;
    let guess = prev.unwrap_or(min_size).max(min_size);
    let outer_guess = Rect::from_min_size(origin, guess);
    theme.skin.surface(ui.painter(), &SurfaceLook { rect: outer_guess, radius, kind }, &theme.palette);

    let m = margin;
    let inner_min = origin + Vec2::new(m.left as f32, m.top as f32);
    let avail = ui.available_size_before_wrap();
    let inner_max_w = (avail.x - m.sum().x).max(min_size.x - m.sum().x).max(0.0);
    let inner_rect = Rect::from_min_size(inner_min, Vec2::new(inner_max_w, (avail.y - m.sum().y).max(0.0)));
    let mut child = ui.new_child(UiBuilder::new().id_salt(id).max_rect(inner_rect).layout(Layout::top_down(Align::Min)));

    if let Some(h) = header {
        let w = (guess.x - m.sum().x).max(0.0);
        let hr = Rect::from_min_size(inner_min, Vec2::new(w, header_h));
        h(&mut child, hr);
        child.allocate_rect(Rect::from_min_size(inner_min, Vec2::new(1.0, header_h)), Sense::hover());
    }
    let inner = add_contents(&mut child);
    let content = child.min_rect();
    let size = (content.max - origin + Vec2::new(m.right as f32, m.bottom as f32)).max(min_size);
    let outer = Rect::from_min_size(origin, size);
    let response = ui.allocate_rect(outer, Sense::hover());

    if prev.is_none_or(|p| (p - size).length() > 0.5) {
        ui.data_mut(|d| d.insert_temp(id, size));
        ui.ctx().request_discard("crug container resized");
    }
    InnerResponse::new(inner, response)
}

/// The outer body of a device. Wrap your whole plugin UI in one.
pub struct Chassis {
    id_salt: Id,
    radius: f32,
    margin: Margin,
    min_size: Vec2,
}

impl Default for Chassis {
    fn default() -> Self {
        Self::new()
    }
}

impl Chassis {
    pub fn new() -> Self {
        Self { id_salt: Id::unique("crug_chassis"), radius: 46.0, margin: Margin::same(24), min_size: Vec2::ZERO }
    }
    pub fn id_salt(mut self, s: impl std::hash::Hash + std::fmt::Debug) -> Self {
        self.id_salt = Id::unique(s);
        self
    }
    pub fn radius(mut self, r: f32) -> Self {
        self.radius = r;
        self
    }
    pub fn margin(mut self, m: impl Into<Margin>) -> Self {
        self.margin = m.into();
        self
    }
    pub fn min_size(mut self, s: Vec2) -> Self {
        self.min_size = s;
        self
    }
    pub fn show<R>(self, ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let id = ui.scope_id().with(self.id_salt);
        let inset = crate::theme(ui.ctx()).skin.chassis_inset().round().clamp(0.0, 127.0) as i8;
        let mut margin = self.margin;
        margin.left = margin.left.saturating_add(inset);
        margin.right = margin.right.saturating_add(inset);
        surface_container(ui, id, SurfaceKind::Chassis, self.radius, margin, self.min_size, None, 0.0, add_contents)
    }
}

/// A raised module that groups related controls, with a title and optional
/// header controls (e.g. phase / solo / power buttons) on the right.
///
/// ```no_run
/// # egui::__run_test_ui(|ui| {
/// # let (mut on, mut gain) = (true, 0.0);
/// crug::Module::new("SUB 1")
///     .header(|ui| { ui.add(crug::IconButton::toggle(&mut on, crug::Icon::Power)); })
///     .show(ui, |ui| { ui.add(crug::Knob::new(&mut gain, -60.0..=12.0).large()); });
/// # });
/// ```
pub struct Module<'h> {
    title: String,
    id_salt: Option<Id>,
    radius: f32,
    margin: Margin,
    min_size: Vec2,
    header: Option<HeaderFn<'h>>,
    kind: SurfaceKind,
}

impl<'h> Module<'h> {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            id_salt: None,
            radius: 24.0,
            margin: Margin { left: 20, right: 16, top: 14, bottom: 14 },
            min_size: Vec2::ZERO,
            header: None,
            kind: SurfaceKind::Module,
        }
    }
    pub fn id_salt(mut self, s: impl std::hash::Hash + std::fmt::Debug) -> Self {
        self.id_salt = Some(Id::unique(s));
        self
    }
    pub fn radius(mut self, r: f32) -> Self {
        self.radius = r;
        self
    }
    pub fn margin(mut self, m: impl Into<Margin>) -> Self {
        self.margin = m.into();
        self
    }
    pub fn min_size(mut self, s: Vec2) -> Self {
        self.min_size = s;
        self
    }
    /// Draw the module as a recessed well instead of a raised pod.
    pub fn recessed(mut self) -> Self {
        self.kind = SurfaceKind::Well;
        self
    }
    /// Controls laid out right-to-left at the right end of the title row.
    pub fn header(mut self, f: impl FnOnce(&mut Ui) + 'h) -> Self {
        self.header = Some(Box::new(f));
        self
    }

    pub fn show<R>(self, ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let theme = crate::theme(ui.ctx());
        let id = ui.scope_id().with(self.id_salt.unwrap_or_else(|| Id::unique(("crug_module", &self.title))));
        let title = self.title.clone();
        let has_title = !title.is_empty();
        let header_h = if has_title || self.header.is_some() { theme.typography.heading_size + 18.0 } else { 0.0 };
        let mut header_fn = self.header;
        let margin = self.margin;
        let mut paint_header = |ui: &mut Ui, rect: Rect| {
            let band = Rect::from_min_max(
                rect.min - Vec2::new(margin.left as f32, margin.top as f32),
                Pos2::new(rect.right() + margin.right as f32, rect.bottom()),
            );
            theme.skin.module_header(ui.painter(), band, &theme.palette);
            if has_title {
                engraved_text(
                    ui.painter(),
                    Pos2::new(rect.left(), rect.top() + 8.0 + theme.typography.heading_size * 0.5),
                    Align2::LEFT_CENTER,
                    &title,
                    theme.typography.heading(1.0),
                    theme.palette.text,
                    theme.typography.faux_bold,
                );
            }
            if let Some(h) = header_fn.take() {
                let r = Rect::from_min_max(Pos2::new(rect.left(), rect.top() + 2.0), Pos2::new(rect.right(), rect.top() + 2.0 + 32.0));
                let mut hu = ui.new_child(UiBuilder::new().max_rect(r).layout(Layout::right_to_left(Align::Center)));
                hu.spacing_mut().item_spacing.x = 8.0;
                h(&mut hu);
            }
        };
        surface_container(
            ui,
            id,
            self.kind,
            self.radius,
            self.margin,
            self.min_size,
            if header_h > 0.0 { Some(&mut paint_header) } else { None },
            header_h,
            add_contents,
        )
    }
}

/// Paint a skinned surface in an explicit rect (no layout).
pub fn paint_surface(ui: &Ui, rect: Rect, radius: f32, kind: SurfaceKind) {
    let theme = crate::theme(ui.ctx());
    theme.skin.surface(ui.painter(), &SurfaceLook { rect, radius, kind }, &theme.palette);
}

/// Small engraved caption ("HP", "DRY", "IN").
pub fn caption(ui: &mut Ui, text: &str) -> egui::Response {
    let theme = crate::theme(ui.ctx());
    let font = theme.typography.label();
    let size = ui.painter().layout_no_wrap(text.to_string(), font.clone(), theme.palette.text).size();
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    engraved_text(ui.painter(), rect.center(), Align2::CENTER_CENTER, text, font, theme.palette.text_dim.lerp_to_gamma(theme.palette.text, 0.5), false);
    resp
}

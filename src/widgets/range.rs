use crate::paint::{alpha, area_fill, mix};
use crate::skin::{SurfaceKind, SurfaceLook};
use crate::value::format_hz;
use egui::{Align2, Color32, CursorIcon, Pos2, Response, Sense, Stroke, Ui, Vec2, Widget};

/// Compact high-pass / low-pass range strip: drag either side of the curve.
pub struct FilterRange<'a> {
    low: &'a mut f32,
    high: &'a mut f32,
    range: (f32, f32),
    size: Vec2,
    labels: Option<(String, String)>,
    accent: Option<Color32>,
}

impl<'a> FilterRange<'a> {
    pub fn new(low_cut: &'a mut f32, high_cut: &'a mut f32) -> Self {
        Self { low: low_cut, high: high_cut, range: (20.0, 20_000.0), size: Vec2::new(280.0, 36.0), labels: Some(("HP".into(), "LP".into())), accent: None }
    }
    pub fn freq_range(mut self, lo: f32, hi: f32) -> Self {
        self.range = (lo.max(1.0), hi);
        self
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = s;
        self
    }
    /// Captions under the two ends (default "HP" / "LP"). `None` to hide.
    pub fn labels(mut self, l: Option<(&str, &str)>) -> Self {
        self.labels = l.map(|(a, b)| (a.to_string(), b.to_string()));
        self
    }
    pub fn accent(mut self, c: Color32) -> Self {
        self.accent = Some(c);
        self
    }
}

impl Widget for FilterRange<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let ty = &theme.typography;
        let cap_h = if self.labels.is_some() { ty.label_size + 8.0 } else { 0.0 };
        let (outer, mut response) = ui.allocate_exact_size(self.size + Vec2::new(0.0, cap_h), Sense::click_and_drag());
        let rect = egui::Rect::from_min_size(outer.min, self.size);
        let inner = rect.shrink2(Vec2::new(rect.height() * 0.5, 4.0));
        let (lo, hi) = self.range;
        let span = (hi / lo).ln();
        let x_of = |f: f32| inner.left() + inner.width() * ((f.clamp(lo, hi) / lo).ln() / span);
        let f_of = |x: f32| lo * (span * ((x - inner.left()) / inner.width()).clamp(0.0, 1.0)).exp();

        let which_id = response.id.with("which");
        if response.drag_started() {
            if let Some(pos) = response.interact_pointer_pos() {
                let near_low = (pos.x - x_of(*self.low)).abs() <= (pos.x - x_of(*self.high)).abs();
                ui.data_mut(|d| d.insert_temp(which_id, near_low));
            }
        }
        if response.dragged() {
            let near_low: bool = ui.data(|d| d.get_temp(which_id)).unwrap_or(true);
            let dx = response.drag_delta().x;
            if near_low {
                *self.low = f_of(x_of(*self.low) + dx).min(*self.high * 0.9);
            } else {
                *self.high = f_of(x_of(*self.high) + dx).max(*self.low * 1.1);
            }
            response.mark_changed();
        }
        if response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
        }

        if ui.is_rect_visible(outer) {
            let p = ui.painter();
            theme.skin.surface(p, &SurfaceLook { rect, radius: rect.height() * 0.5, kind: SurfaceKind::Well }, pal);
            let accent = self.accent.unwrap_or(pal.text_dim);
            let (xl, xh) = (x_of(*self.low), x_of(*self.high));
            let base = inner.bottom() - 1.0;
            let peak = inner.top() + inner.height() * 0.3;
            // band-pass silhouette with soft skirts
            let pts: Vec<Pos2> = (0..=80)
                .map(|i| {
                    let x = inner.left() + inner.width() * i as f32 / 80.0;
                    let s = ((x - xl) / 14.0).tanh().max(0.0) * ((xh - x) / 14.0).tanh().max(0.0);
                    let wobble = 0.08 * ((x * 0.37).sin() * (x * 0.11).cos());
                    Pos2::new(x, base - (base - peak) * (s * (1.0 + wobble)).clamp(0.0, 1.0))
                })
                .collect();
            let fill = mix(pal.well, accent, 0.35);
            area_fill(p, &pts, |_| base, |_| fill, 0.4);
            p.add(egui::Shape::line(pts, Stroke::new(1.2, alpha(mix(accent, pal.text, 0.3), 0.7))));
            let font = egui::FontId::proportional(ty.scale_size * 0.95);
            p.text(Pos2::new(rect.left() + 12.0, rect.center().y), Align2::LEFT_CENTER, format_hz(*self.low), font.clone(), pal.text_dim);
            p.text(Pos2::new(rect.right() - 12.0, rect.center().y), Align2::RIGHT_CENTER, format_hz(*self.high), font, pal.text_dim);
            if let Some((a, b)) = &self.labels {
                let y = outer.bottom();
                let c = pal.text_dim.lerp_to_gamma(pal.text, 0.5);
                crate::paint::engraved_text(p, Pos2::new(rect.left() + 10.0, y), Align2::LEFT_BOTTOM, a, ty.label(), c, false);
                crate::paint::engraved_text(p, Pos2::new(rect.right() - 10.0, y), Align2::RIGHT_BOTTOM, b, ty.label(), c, false);
            }
        }
        response
    }
}

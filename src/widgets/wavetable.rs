use crate::paint::{alpha, fill_between, glow_curve, mix, shade};
use crate::skin::{SurfaceKind, SurfaceLook};
use egui::{Align2, Color32, CursorIcon, FontId, Pos2, Response, Sense, Stroke, Ui, Vec2, Widget};

/// 3-D wavetable display: the table's frames stacked in perspective, with the
/// frame at the current position drawn bright. Drag vertically or scroll to
/// change the position.
pub struct WavetableView<'a> {
    frames: &'a [Vec<f32>],
    position: &'a mut f32,
    live: Option<f32>,
    size: Vec2,
    accent: Option<Color32>,
    label: Option<&'a str>,
}

impl<'a> WavetableView<'a> {
    /// `frames`: one waveform per frame (any length ≥ 2, typically 64–256 points, −1..=1).
    /// `position`: 0..=1 across the frames.
    pub fn new(frames: &'a [Vec<f32>], position: &'a mut f32) -> Self {
        Self { frames, position, live: None, size: Vec2::new(320.0, 170.0), accent: None, label: None }
    }
    /// Live (modulated) position, drawn as a second highlighted frame.
    pub fn live(mut self, pos: f32) -> Self {
        self.live = Some(pos);
        self
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = s;
        self
    }
    pub fn accent(mut self, c: Color32) -> Self {
        self.accent = Some(c);
        self
    }
    /// Table name shown in the corner.
    pub fn label(mut self, l: &'a str) -> Self {
        self.label = Some(l);
        self
    }
}

/// Sample frame `pos` (0..=1) with linear interpolation between neighbouring frames.
fn frame_at(frames: &[Vec<f32>], pos: f32, i: usize) -> f32 {
    let n = frames.len();
    if n == 1 {
        return frames[0][i];
    }
    let t = pos.clamp(0.0, 1.0) * (n - 1) as f32;
    let a = t.floor() as usize;
    let b = (a + 1).min(n - 1);
    let x = frames[a][i];
    x + (frames[b][i] - x) * t.fract()
}

impl Widget for WavetableView<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let accent = self.accent.unwrap_or(pal.accent);
        let (rect, mut response) = ui.allocate_exact_size(self.size, Sense::click_and_drag());
        if response.dragged() {
            let fine = if ui.input(|i| i.modifiers.shift) { 0.1 } else { 1.0 };
            *self.position = (*self.position - response.drag_delta().y / (rect.height() * 1.5) * fine).clamp(0.0, 1.0);
            response.mark_changed();
        }
        if response.hovered() {
            let s = ui.input(|i| i.smooth_scroll_delta.y);
            if s != 0.0 {
                *self.position = (*self.position + s * 0.0015).clamp(0.0, 1.0);
                response.mark_changed();
            }
            ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
        }
        if !ui.is_rect_visible(rect) || self.frames.is_empty() || self.frames[0].len() < 2 {
            return response;
        }
        let p = ui.painter();
        theme.skin.surface(p, &SurfaceLook { rect, radius: 12.0, kind: SurfaceKind::Screen }, pal);
        let p = p.with_clip_rect(rect.shrink(2.0));
        let inner = rect.shrink2(Vec2::new(14.0, 14.0));
        // perspective: back frames sit up and to the right
        let depth = Vec2::new(inner.width() * 0.2, -inner.height() * 0.42);
        let wave_w = inner.width() - depth.x;
        let amp = inner.height() * 0.2;
        let base = Pos2::new(inner.left(), inner.bottom() - amp - 4.0);
        let len = self.frames[0].len();
        let line = |pos: f32, origin: Pos2| -> Vec<Pos2> {
            (0..len).map(|i| origin + Vec2::new(wave_w * i as f32 / (len - 1) as f32, -amp * frame_at(self.frames, pos, i))).collect()
        };
        let pos = *self.position;
        let n_lines = self.frames.len().clamp(2, 40);
        for k in (0..n_lines).rev() {
            let t = k as f32 / (n_lines - 1) as f32;
            let origin = base + depth * t;
            let near = 1.0 - ((t - pos).abs() * 3.0).min(1.0);
            let c = mix(alpha(pal.text_dim, 0.22), alpha(accent, 0.55), near);
            p.add(egui::Shape::line(line(t, origin), Stroke::new(1.0, c)));
        }
        let glow = theme.skin.glow();
        if let Some(lv) = self.live.filter(|l| (l - pos).abs() > 0.004) {
            let o = base + depth * lv.clamp(0.0, 1.0);
            p.add(egui::Shape::line(line(lv, o), Stroke::new(1.5, alpha(mix(accent, Color32::WHITE, 0.5), 0.7))));
        }
        let origin = base + depth * pos;
        let pts = line(pos, origin);
        fill_between(&p, &pts, origin.y, |_| alpha(accent, 0.3), 0.05);
        glow_curve(&p, pts, 2.0, shade(accent, 0.25), glow);
        // axis + position readout
        p.line_segment([base, base + depth], Stroke::new(1.0, alpha(pal.text_dim, 0.25)));
        let f = FontId::proportional(theme.typography.scale_size);
        p.text(rect.right_bottom() + Vec2::new(-10.0, -8.0), Align2::RIGHT_BOTTOM, format!("POS {:.0}%", pos * 100.0), f.clone(), alpha(pal.text_dim, 0.9));
        if let Some(l) = self.label {
            p.text(rect.left_top() + Vec2::new(10.0, 8.0), Align2::LEFT_TOP, l, f, alpha(pal.text, 0.75));
        }
        response
    }
}

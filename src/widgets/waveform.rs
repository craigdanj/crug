use crate::paint::{alpha, glow_line, mix, shade};
use crate::skin::{SurfaceKind, SurfaceLook};
use egui::{Align2, Color32, CursorIcon, FontId, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2, Widget};

/// Audio waveform view with zoom, scroll, selection and playhead.
///
/// * drag to select a region (normalised 0..=1 of the whole clip)
/// * Ctrl/⌘ + wheel zooms around the pointer, wheel scrolls
/// * double-click clears the selection
pub struct WaveformView<'a> {
    samples: &'a [f32],
    selection: Option<&'a mut Option<(f32, f32)>>,
    playhead: Option<f32>,
    duration: Option<f32>,
    size: Vec2,
    accent: Option<Color32>,
}

impl<'a> WaveformView<'a> {
    /// Mono samples in −1..=1.
    pub fn new(samples: &'a [f32]) -> Self {
        Self { samples, selection: None, playhead: None, duration: None, size: Vec2::new(720.0, 160.0), accent: None }
    }
    pub fn selection(mut self, sel: &'a mut Option<(f32, f32)>) -> Self {
        self.selection = Some(sel);
        self
    }
    /// Playhead position, 0..=1 of the clip.
    pub fn playhead(mut self, t: f32) -> Self {
        self.playhead = Some(t);
        self
    }
    /// Clip length in seconds, for the time ruler.
    pub fn duration(mut self, secs: f32) -> Self {
        self.duration = Some(secs);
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
}

impl Widget for WaveformView<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let accent = self.accent.unwrap_or(theme.palette.accent);
        let (rect, mut response) = ui.allocate_exact_size(self.size, Sense::click_and_drag());
        let ruler_h = 16.0;
        let plot = Rect::from_min_max(rect.min + Vec2::new(8.0, ruler_h + 4.0), rect.max - Vec2::new(8.0, 6.0));
        let view_id = response.id.with("view");
        let (mut v0, mut v1): (f32, f32) = ui.data(|d| d.get_temp(view_id)).unwrap_or((0.0, 1.0));
        if let Some(pos) = response.hover_pos() {
            let (zoom, scroll, cmd) = ui.input(|i| (i.zoom_delta(), i.smooth_scroll_delta, i.modifiers.command));
            let at = v0 + (v1 - v0) * ((pos.x - plot.left()) / plot.width()).clamp(0.0, 1.0);
            let mut factor = 1.0 / zoom;
            if cmd && scroll.y != 0.0 {
                factor *= (1.0 - scroll.y * 0.003).clamp(0.5, 2.0);
            }
            if factor != 1.0 {
                let span = ((v1 - v0) * factor).clamp(0.002, 1.0);
                let rel = (at - v0) / (v1 - v0);
                v0 = at - span * rel;
                v1 = v0 + span;
            } else if scroll != Vec2::ZERO {
                let d = -(scroll.x + scroll.y) / plot.width() * (v1 - v0);
                v0 += d;
                v1 += d;
            }
            let span = v1 - v0;
            if v0 < 0.0 {
                v0 = 0.0;
                v1 = span;
            }
            if v1 > 1.0 {
                v1 = 1.0;
                v0 = (1.0 - span).max(0.0);
            }
        }
        ui.data_mut(|d| d.insert_temp(view_id, (v0, v1)));
        let t_of = |x: f32| v0 + (v1 - v0) * ((x - plot.left()) / plot.width()).clamp(0.0, 1.0);
        let x_of = |t: f32| plot.left() + plot.width() * (t - v0) / (v1 - v0);

        let anchor_id = response.id.with("anchor");
        if let Some(sel) = self.selection {
            if response.drag_started() {
                if let Some(p) = response.interact_pointer_pos() {
                    ui.data_mut(|d| d.insert_temp(anchor_id, t_of(p.x)));
                }
            }
            if response.dragged() {
                if let (Some(a), Some(p)) = (ui.data(|d| d.get_temp::<f32>(anchor_id)), response.interact_pointer_pos()) {
                    let b = t_of(p.x);
                    *sel = Some((a.min(b), a.max(b)));
                    response.mark_changed();
                }
            }
            if response.double_clicked() {
                *sel = None;
                response.mark_changed();
            }
            let s = *sel;
            if response.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::Text);
            }
            paint(ui, &theme, rect, plot, self.samples, s, self.playhead, self.duration, accent, v0, v1, x_of);
        } else {
            paint(ui, &theme, rect, plot, self.samples, None, self.playhead, self.duration, accent, v0, v1, x_of);
        }
        response
    }
}

#[allow(clippy::too_many_arguments)]
fn paint(
    ui: &Ui,
    theme: &crate::Theme,
    rect: Rect,
    plot: Rect,
    samples: &[f32],
    sel: Option<(f32, f32)>,
    playhead: Option<f32>,
    duration: Option<f32>,
    accent: Color32,
    v0: f32,
    v1: f32,
    x_of: impl Fn(f32) -> f32,
) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let pal = &theme.palette;
    let p = ui.painter();
    theme.skin.surface(p, &SurfaceLook { rect, radius: 10.0, kind: SurfaceKind::Screen }, pal);
    let p = p.with_clip_rect(rect.shrink(2.0));
    let cy = plot.center().y;
    let half = plot.height() * 0.5;
    // ruler
    let f = FontId::proportional(theme.typography.scale_size);
    let ticks = 10;
    for i in 0..=ticks {
        let t = v0 + (v1 - v0) * i as f32 / ticks as f32;
        let x = x_of(t);
        p.line_segment([Pos2::new(x, rect.top() + 4.0), Pos2::new(x, rect.top() + 10.0)], Stroke::new(1.0, pal.text_dim));
        p.line_segment([Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())], Stroke::new(1.0, alpha(pal.grid, 0.6)));
        if i < ticks {
            let label = match duration {
                Some(d) => format!("{:.2}s", t * d),
                None => format!("{:.0}%", t * 100.0),
            };
            p.text(Pos2::new(x + 3.0, rect.top() + 2.0), Align2::LEFT_TOP, label, f.clone(), alpha(pal.text_dim, 0.8));
        }
    }
    p.line_segment([Pos2::new(plot.left(), cy), Pos2::new(plot.right(), cy)], Stroke::new(1.0, pal.grid));
    if let Some((a, b)) = sel {
        let r = Rect::from_min_max(Pos2::new(x_of(a), plot.top()), Pos2::new(x_of(b), plot.bottom()));
        p.rect_filled(r, 0.0, alpha(accent, 0.16));
        for x in [r.left(), r.right()] {
            p.line_segment([Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())], Stroke::new(1.0, alpha(accent, 0.8)));
        }
    }
    let n = samples.len();
    if n > 1 {
        let cols = plot.width() as usize;
        let lo_c = shade(accent, -0.2);
        let hi_c = mix(accent, Color32::WHITE, 0.35);
        for c in 0..cols {
            let t0 = v0 + (v1 - v0) * c as f32 / cols as f32;
            let t1 = v0 + (v1 - v0) * (c + 1) as f32 / cols as f32;
            let i0 = ((t0 * n as f32) as usize).min(n - 1);
            let i1 = ((t1 * n as f32) as usize).clamp(i0 + 1, n);
            let (mut mn, mut mx, mut rms) = (f32::MAX, f32::MIN, 0.0);
            for s in &samples[i0..i1] {
                mn = mn.min(*s);
                mx = mx.max(*s);
                rms += s * s;
            }
            rms = (rms / (i1 - i0) as f32).sqrt();
            let x = plot.left() + c as f32 + 0.5;
            let in_sel = sel.is_some_and(|(a, b)| t0 >= a && t0 <= b);
            let col = if in_sel { hi_c } else { lo_c };
            p.line_segment([Pos2::new(x, cy - mx.clamp(-1.0, 1.0) * half), Pos2::new(x, cy - mn.clamp(-1.0, 1.0) * half)], Stroke::new(1.0, alpha(col, 0.65)));
            p.line_segment([Pos2::new(x, cy - rms * half), Pos2::new(x, cy + rms * half)], Stroke::new(1.0, col));
        }
    }
    if let Some(ph) = playhead {
        if ph >= v0 && ph <= v1 {
            let x = x_of(ph);
            glow_line(&p, Pos2::new(x, rect.top() + 2.0), Pos2::new(x, plot.bottom()), 1.5, Color32::WHITE, theme.skin.glow());
        }
    }
    if v1 - v0 < 0.999 {
        // overview bar
        let bar = Rect::from_min_size(Pos2::new(plot.left(), rect.bottom() - 5.0), Vec2::new(plot.width(), 3.0));
        p.rect_filled(bar, 1.5, alpha(pal.text_dim, 0.2));
        p.rect_filled(Rect::from_x_y_ranges(bar.left() + bar.width() * v0..=bar.left() + bar.width() * v1, bar.y_range()), 1.5, alpha(pal.text_dim, 0.7));
    }
}

use crate::paint::{alpha, area_fill, engraved_text, mix, shade, soft_circle};
use crate::skin::{SurfaceKind, SurfaceLook};
use egui::{Align2, Color32, CursorIcon, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2, Widget};

/// A bell-shaped band drawn (and optionally edited) on an [`Analyzer`].
#[derive(Clone, Debug, PartialEq)]
pub struct Band {
    /// Centre frequency in Hz.
    pub freq: f32,
    /// Height, 0..=1 of the plot.
    pub gain: f32,
    /// Standard deviation in octaves.
    pub width: f32,
    /// Gradient from the low-frequency side to the high-frequency side.
    pub colors: [Color32; 2],
    pub enabled: bool,
}

impl Band {
    pub fn new(freq: f32, gain: f32, width: f32, colors: [Color32; 2]) -> Self {
        Self { freq, gain, width, colors, enabled: true }
    }
    /// Height of the bell at `f`.
    pub fn height_at(&self, f: f32) -> f32 {
        let oct = (f / self.freq).log2() / self.width.max(0.05);
        self.gain * (-0.5 * oct * oct).exp()
    }
}

/// Spectrum analyser screen with a log-frequency grid, a live spectrum and
/// draggable bands.
///
/// * drag a band's peak to change its frequency and gain
/// * scroll over a band to change its width
pub struct Analyzer<'a> {
    size: Vec2,
    range: (f32, f32),
    grid: Vec<f32>,
    spectrum: Option<&'a [f32]>,
    bands: Option<&'a mut [Band]>,
    title: Option<String>,
    radius: f32,
}

impl<'a> Analyzer<'a> {
    pub fn new() -> Self {
        Self {
            size: Vec2::new(640.0, 220.0),
            range: (20.0, 20_000.0),
            grid: vec![20.0, 50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10_000.0],
            spectrum: None,
            bands: None,
            title: None,
            radius: 22.0,
        }
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = s;
        self
    }
    /// Frequency span of the x axis (log scale).
    pub fn freq_range(mut self, lo: f32, hi: f32) -> Self {
        self.range = (lo.max(1.0), hi.max(lo + 1.0));
        self
    }
    /// Frequencies to draw grid lines + labels at.
    pub fn grid(mut self, freqs: &[f32]) -> Self {
        self.grid = freqs.to_vec();
        self
    }
    /// Magnitudes 0..=1, evenly spaced in log-frequency across the range.
    pub fn spectrum(mut self, mags: &'a [f32]) -> Self {
        self.spectrum = Some(mags);
        self
    }
    pub fn bands(mut self, bands: &'a mut [Band]) -> Self {
        self.bands = Some(bands);
        self
    }
    /// Watermark text shown faintly at the top of the screen.
    pub fn title(mut self, t: impl Into<String>) -> Self {
        self.title = Some(t.into());
        self
    }
    pub fn radius(mut self, r: f32) -> Self {
        self.radius = r;
        self
    }
}

impl Default for Analyzer<'_> {
    fn default() -> Self {
        Self::new()
    }
}

fn label_hz(f: f32) -> String {
    if f >= 1000.0 {
        let k = f / 1000.0;
        if k.fract() == 0.0 {
            format!("{k:.0}k")
        } else {
            format!("{k:.1}k")
        }
    } else {
        format!("{f:.0}")
    }
}

impl Widget for Analyzer<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let (rect, mut response) = ui.allocate_exact_size(self.size, Sense::click_and_drag());
        let plot = rect.shrink(2.0);
        let r = (self.radius - 2.0).max(0.0);
        let (lo, hi) = self.range;
        let span = (hi / lo).ln();
        let x_of = |f: f32| plot.left() + plot.width() * ((f / lo).ln() / span);
        let f_of = |x: f32| lo * (span * ((x - plot.left()) / plot.width())).exp();
        let top = plot.top() + plot.height() * 0.12;
        let y_of = |g: f32| plot.bottom() - (plot.bottom() - top) * g;
        // baseline follows the rounded bottom corners
        let baseline = |x: f32| {
            let dx = (x - plot.left()).min(plot.right() - x);
            if dx < r {
                let d = r - dx;
                plot.bottom() - (r - (r * r - d * d).max(0.0).sqrt())
            } else {
                plot.bottom()
            }
        };

        // --- interaction ---
        let drag_id = response.id.with("band");
        let mut hovered_band = None;
        if let Some(bands) = self.bands.as_deref() {
            if let Some(pos) = response.hover_pos() {
                let mut best = (f32::MAX, None);
                for (i, b) in bands.iter().enumerate().filter(|(_, b)| b.enabled) {
                    let peak = Pos2::new(x_of(b.freq), y_of(b.gain));
                    let d = peak.distance(pos);
                    if d < best.0 {
                        best = (d, Some(i));
                    }
                }
                if best.0 < 40.0 {
                    hovered_band = best.1;
                }
            }
        }
        let mut active: Option<usize> = ui.data(|d| d.get_temp(drag_id));
        if response.drag_started() {
            active = hovered_band;
            ui.data_mut(|d| d.insert_temp(drag_id, active));
        }
        if response.drag_stopped() {
            ui.data_mut(|d| d.remove::<Option<usize>>(drag_id));
        }
        if !response.dragged() {
            active = None;
        }
        if let Some(bands) = self.bands {
            if let (Some(i), true) = (active, response.dragged()) {
                if let Some(b) = bands.get_mut(i) {
                    let d = response.drag_delta();
                    let x = x_of(b.freq) + d.x;
                    b.freq = f_of(x.clamp(plot.left(), plot.right())).clamp(lo, hi);
                    b.gain = (b.gain - d.y / (plot.bottom() - top)).clamp(0.0, 1.0);
                    response.mark_changed();
                }
            }
            if let Some(i) = hovered_band.filter(|_| active.is_none()) {
                let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                if scroll != 0.0 {
                    let b = &mut bands[i];
                    b.width = (b.width * (1.0 + scroll * 0.004)).clamp(0.08, 4.0);
                    response.mark_changed();
                }
            }
            if hovered_band.is_some() || active.is_some() {
                ui.ctx().set_cursor_icon(if active.is_some() { CursorIcon::Grabbing } else { CursorIcon::Grab });
            }

            // --- paint (needs the bands, so it lives inside this branch too) ---
            paint(ui, &theme, rect, plot, r, &self.grid, self.spectrum, Some(bands), self.title.as_deref(), hovered_band.or(active), x_of, f_of, y_of, baseline);
        } else {
            paint(ui, &theme, rect, plot, r, &self.grid, self.spectrum, None, self.title.as_deref(), None, x_of, f_of, y_of, baseline);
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
    r: f32,
    grid: &[f32],
    spectrum: Option<&[f32]>,
    bands: Option<&mut [Band]>,
    title: Option<&str>,
    highlight: Option<usize>,
    x_of: impl Fn(f32) -> f32,
    f_of: impl Fn(f32) -> f32,
    y_of: impl Fn(f32) -> f32,
    baseline: impl Fn(f32) -> f32 + Copy,
) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let pal = &theme.palette;
    let p = ui.painter();
    theme.skin.surface(p, &SurfaceLook { rect, radius: r + 2.0, kind: SurfaceKind::Screen }, pal);
    let p = p.with_clip_rect(plot);

    // grid
    let font = theme.typography.scale();
    for &f in grid {
        let x = x_of(f);
        p.line_segment([Pos2::new(x, plot.top()), Pos2::new(x, baseline(x))], Stroke::new(1.0, pal.grid));
        p.text(Pos2::new(x + 4.0, plot.top() + 10.0), Align2::LEFT_TOP, label_hz(f), font.clone(), alpha(pal.text_dim, 0.8));
    }

    // watermark
    if let Some(t) = title {
        let size = plot.height() * 0.15;
        let pos = Pos2::new(plot.center().x, plot.top() + plot.height() * 0.27);
        let font = theme.typography.heading(size / theme.typography.heading_size);
        let col = mix(pal.screen, pal.text_dim, 0.4);
        let tr = engraved_text(&p, pos, Align2::CENTER_CENTER, t, font, col, theme.typography.faux_bold);
        let d = (size * 0.1).max(2.0);
        p.circle_filled(Pos2::new(tr.right() + d * 2.0, tr.center().y - d * 1.4), d, pal.accents[0]);
        p.circle_filled(Pos2::new(tr.right() + d * 2.0, tr.center().y + d * 1.0), d, pal.accents[1]);
    }

    // spectrum behind bands
    let spec_pts = |mags: &[f32]| -> Vec<Pos2> {
        let n = mags.len().max(2);
        mags.iter()
            .enumerate()
            .map(|(i, m)| {
                let x = plot.left() + plot.width() * i as f32 / (n - 1) as f32;
                Pos2::new(x, y_of(m.clamp(0.0, 1.0) * 0.98))
            })
            .collect()
    };
    if let Some(mags) = spectrum {
        let pts = spec_pts(mags);
        let c = alpha(mix(pal.screen, pal.text_dim, 0.35), 1.0);
        area_fill(&p, &pts, baseline, |_| c, 0.35);
    }

    if let Some(bands) = bands {
        let step = 2.0;
        for (i, b) in bands.iter().enumerate().filter(|(_, b)| b.enabled) {
            let x0 = x_of(b.freq * 2f32.powf(-3.2 * b.width));
            let x1 = x_of(b.freq * 2f32.powf(3.2 * b.width));
            let (xa, xb) = (x0.max(plot.left()), x1.min(plot.right()));
            if xb <= xa {
                continue;
            }
            let n = ((xb - xa) / step) as usize + 2;
            let pts: Vec<Pos2> = (0..n)
                .map(|k| {
                    let x = (xa + k as f32 * step).min(xb);
                    Pos2::new(x, y_of(b.height_at(f_of(x))))
                })
                .collect();
            let [c0, c1] = b.colors;
            let mid = mix(c0, c1, 0.5);
            let col = |x: f32| {
                let t = ((x - x0) / (x1 - x0)).clamp(0.0, 1.0);
                if t < 0.5 {
                    mix(c0, mid, t * 2.0)
                } else {
                    mix(mid, c1, (t - 0.5) * 2.0)
                }
            };
            area_fill(&p, &pts, baseline, |x| alpha(col(x), 0.84), 0.75);
            // soft bloom along the top edge
            p.add(egui::Shape::line(pts.clone(), Stroke::new(3.0, alpha(shade(mid, 0.2), 0.18))));

            if highlight == Some(i) {
                let peak = Pos2::new(x_of(b.freq), y_of(b.gain));
                soft_circle(&p, peak, 8.0, alpha(mid, 0.5), 10.0);
                p.circle_filled(peak, 5.0, shade(mid, 0.4));
                p.circle_stroke(peak, 7.5, Stroke::new(1.0, alpha(Color32::WHITE, 0.5)));
                let txt = crate::value::format_hz(b.freq);
                p.text(peak + Vec2::new(0.0, -14.0), Align2::CENTER_BOTTOM, txt, theme.typography.label(), pal.text);
            }
        }
    }

    // spectrum texture on top of the bands
    if let Some(mags) = spectrum {
        let pts = spec_pts(mags);
        p.add(egui::Shape::line(pts, Stroke::new(1.0, alpha(Color32::WHITE, 0.07))));
    }
}

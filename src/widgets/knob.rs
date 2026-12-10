use crate::paint::{alpha, engraved_text};
use crate::skin::{Interaction, KnobLook, KnobSize, KnobStyle};
use crate::value::{format_value, Continuous, Scale};
use egui::{Align2, Color32, Pos2, Response, Sense, Ui, Vec2, Widget, WidgetInfo};
use std::f32::consts::TAU;
use std::ops::RangeInclusive;

/// Rotary knob.
///
/// * drag up/down (hold **Shift** for fine control)
/// * mouse wheel
/// * double-click or ⌘/Ctrl-click to reset to the default
/// * arrow keys when focused
///
/// ```no_run
/// # egui::__run_test_ui(|ui| {
/// # let mut gain = 0.0;
/// ui.add(crug::Knob::new(&mut gain, -60.0..=12.0)
///     .label("GAIN")
///     .range_labels("-60", "+12")
///     .default_value(0.0));
/// # });
/// ```
pub struct Knob<'a> {
    value: &'a mut f32,
    cont: Continuous,
    diameter: f32,
    size: Option<KnobSize>,
    style: KnobStyle,
    label: Option<String>,
    range_labels: Option<(String, String)>,
    accent: Option<Color32>,
    bipolar: bool,
    arc: bool,
    end_dots: bool,
    show_value: bool,
    ticks: u16,
    led_ring: bool,
    inside: Option<String>,
    mod_offsets: Option<(f32, f32)>,
    mod_live: Option<f32>,
    mod_color: Option<Color32>,
    formatter: Option<Box<dyn Fn(f32) -> String + 'a>>,
}

impl<'a> Knob<'a> {
    pub fn new(value: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        Self {
            value,
            cont: Continuous::new(range),
            diameter: 56.0,
            size: None,
            style: KnobStyle::Default,
            label: None,
            range_labels: None,
            accent: None,
            bipolar: false,
            arc: false,
            end_dots: false,
            show_value: true,
            ticks: 0,
            led_ring: false,
            inside: None,
            mod_offsets: None,
            mod_live: None,
            mod_color: None,
            formatter: None,
        }
    }

    /// Knob cap diameter in points.
    pub fn diameter(mut self, d: f32) -> Self {
        self.diameter = d;
        self
    }
    /// Preset: large knob (≈ 120 pt) like a main GAIN control.
    pub fn large(self) -> Self {
        self.diameter(118.0)
    }
    /// Preset: small trim knob (≈ 30 pt) like ATTACK / DECAY.
    pub fn small(self) -> Self {
        self.diameter(30.0)
    }
    /// Override the size class the skin uses (detected from the diameter by default).
    pub fn size_class(mut self, s: KnobSize) -> Self {
        self.size = Some(s);
        self
    }
    /// Ask the skin for a particular cap (black, silver or brass). Skins
    /// without one draw their default knob.
    pub fn style(mut self, s: KnobStyle) -> Self {
        self.style = s;
        self
    }
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    /// Text shown at the bottom-left and bottom-right of the travel ("-60", "+12").
    pub fn range_labels(mut self, min: impl Into<String>, max: impl Into<String>) -> Self {
        self.range_labels = Some((min.into(), max.into()));
        self
    }
    pub fn accent(mut self, c: Color32) -> Self {
        self.accent = Some(c);
        self
    }
    /// Value arc starts at the centre (for pan, detune…).
    pub fn bipolar(mut self) -> Self {
        self.bipolar = true;
        self
    }
    /// Draw a value arc around the cap.
    pub fn arc(mut self, on: bool) -> Self {
        self.arc = on;
        self
    }
    /// Dots marking the ends of the travel.
    pub fn end_dots(mut self, on: bool) -> Self {
        self.end_dots = on;
        self
    }
    /// Scale dots spaced evenly around the travel.
    pub fn ticks(mut self, n: u16) -> Self {
        self.ticks = n;
        self
    }
    /// Segmented ring of light around the cap that fills with the value.
    pub fn led_ring(mut self, on: bool) -> Self {
        self.led_ring = on;
        self
    }
    /// Print the value (and `unit` beneath it) on the cap itself.
    pub fn value_inside(mut self, unit: impl Into<String>) -> Self {
        self.inside = Some(unit.into());
        self
    }
    /// Show a modulation span around the cap: normalised offsets below and
    /// above the current value (e.g. `(-0.2, 0.35)`).
    pub fn modulation(mut self, below: f32, above: f32) -> Self {
        self.mod_offsets = Some((below.min(0.0), above.max(0.0)));
        self
    }
    /// Live modulated position, normalised 0..=1 — drawn as a dot on the modulation ring.
    pub fn mod_live(mut self, normalised: f32) -> Self {
        self.mod_live = Some(normalised);
        self
    }
    /// Colour for the modulation ring (default: a lighter version of the accent).
    pub fn mod_color(mut self, c: Color32) -> Self {
        self.mod_color = Some(c);
        self
    }
    pub fn scale(mut self, s: Scale) -> Self {
        self.cont.scale = s;
        self
    }
    pub fn logarithmic(self) -> Self {
        self.scale(Scale::Log)
    }
    pub fn default_value(mut self, v: f32) -> Self {
        self.cont.default = Some(v);
        self
    }
    pub fn step(mut self, s: f32) -> Self {
        self.cont.step = Some(s);
        self
    }
    /// Points of vertical drag for the full range (default 220).
    pub fn drag_distance(mut self, pts: f32) -> Self {
        self.cont.drag_speed = 1.0 / pts.max(1.0);
        self
    }
    /// Show the value in place of the label while dragging (default true).
    pub fn show_value(mut self, on: bool) -> Self {
        self.show_value = on;
        self
    }
    pub fn formatter(mut self, f: impl Fn(f32) -> String + 'a) -> Self {
        self.formatter = Some(Box::new(f));
        self
    }
}

impl Widget for Knob<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let ty = &theme.typography;
        let d = self.diameter;
        let r = d * 0.5;
        let size_class = self.size.unwrap_or(if d >= 90.0 {
            KnobSize::Large
        } else if d >= 44.0 {
            KnobSize::Medium
        } else {
            KnobSize::Small
        });
        let ring = if self.arc || self.end_dots { (r * 0.16).clamp(4.0, 9.0) + 6.0 } else { 0.0 };
        let ring = ring.max(crate::skin::basic::knob_ring_extent(r, self.ticks, self.led_ring, self.arc) + 2.0);
        let ring = if self.mod_offsets.is_some() || self.mod_live.is_some() {
            ring.max(crate::skin::basic::knob_mod_radius(r) - r + 5.0)
        } else {
            ring
        };
        let side = if self.range_labels.is_some() { (r * 0.2).max(10.0) } else { 0.0 };
        let label_h = if self.label.is_some() { ty.label_size + 10.0 } else { 0.0 };
        let range_h = if self.range_labels.is_some() { ty.scale_size * 0.6 } else { 0.0 };
        let label_w = self
            .label
            .as_ref()
            .map(|l| {
                let font = if size_class == KnobSize::Large { ty.heading(0.68) } else { ty.label() };
                ui.painter().layout_no_wrap(l.clone(), font, Color32::WHITE).size().x + 6.0
            })
            .unwrap_or(0.0);
        let w = (d + 2.0 * (ring + side) + 4.0).max(label_w);
        let h = d + 2.0 * ring + range_h + label_h + 4.0;

        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click_and_drag());
        let center = Pos2::new(rect.center().x, rect.top() + 2.0 + ring + r);
        let cont = self.cont.clone();
        cont.handle(ui, &mut response, self.value, |dv| -dv.y + dv.x * 0.25);

        let label_txt = self.label.clone().unwrap_or_default();
        let v = *self.value;
        response.widget_info(|| WidgetInfo::slider(ui.is_enabled(), v as f64, &label_txt));

        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let pal = &theme.palette;
            let start = 0.375 * TAU; // 7:30 o'clock
            let look = KnobLook {
                center,
                radius: r,
                value: cont.norm(v),
                origin: if self.bipolar { 0.5 } else { 0.0 },
                start_angle: start,
                sweep: 0.75 * TAU,
                accent: self.accent.unwrap_or(pal.accent),
                size: size_class,
                style: self.style,
                arc: self.arc,
                end_dots: self.end_dots,
                ticks: self.ticks,
                led_ring: self.led_ring,
                mod_range: self.mod_offsets.map(|(a, b)| {
                    let n = cont.norm(v);
                    (n + a, n + b)
                }),
                mod_live: self.mod_live,
                mod_color: self.mod_color.unwrap_or_else(|| crate::paint::mix(self.accent.unwrap_or(pal.accent), Color32::WHITE, 0.45)),
                state: Interaction::from_response(&response),
            };
            theme.skin.knob(p, &look, pal);
            if let Some(unit) = &self.inside {
                let txt = match &self.formatter {
                    Some(f) => f(v),
                    None => format_value(v),
                };
                let vs = r * 0.42;
                let col = if response.dragged() { look.accent } else { pal.text };
                let dy = if unit.is_empty() { 0.0 } else { -r * 0.1 };
                p.text(center + Vec2::new(0.0, dy), Align2::CENTER_CENTER, &txt, ty.value(vs), col);
                if !unit.is_empty() {
                    p.text(center + Vec2::new(0.0, r * 0.28), Align2::CENTER_CENTER, unit, ty.value(r * 0.22), pal.text_dim);
                }
            }
            if response.has_focus() {
                theme.skin.focus_ring(p, egui::Rect::from_center_size(center, Vec2::splat(d)), r, pal);
            }

            if let Some((lo, hi)) = &self.range_labels {
                let y = center.y + r * 0.78;
                let font = ty.scale();
                let dx = r + side * 0.5 + 2.0;
                p.text(Pos2::new(center.x - dx, y), Align2::CENTER_TOP, lo, font.clone(), pal.text_dim);
                p.text(Pos2::new(center.x + dx, y), Align2::CENTER_TOP, hi, font, pal.text_dim);
            }

            if self.label.is_some() || self.show_value {
                let dragging = response.dragged() || (response.hovered() && ui.input(|i| i.smooth_scroll_delta != Vec2::ZERO));
                let (txt, color) = if dragging && self.show_value && self.inside.is_none() {
                    let s = match &self.formatter {
                        Some(f) => f(v),
                        None => format_value(v),
                    };
                    (s, look.accent)
                } else {
                    (self.label.clone().unwrap_or_default(), pal.text_dim.lerp_to_gamma(pal.text, 0.5))
                };
                if !txt.is_empty() {
                    let pos = Pos2::new(rect.center().x, rect.bottom() - 2.0);
                    let big = size_class == KnobSize::Large;
                    let font = if big { ty.heading(0.68) } else { ty.label() };
                    engraved_text(p, pos, Align2::CENTER_BOTTOM, &txt, font, color, big && ty.faux_bold);
                }
            }
            if !ui.is_enabled() {
                p.rect_filled(rect, 0.0, alpha(pal.chassis, 0.35));
            }
        }
        response
    }
}

use crate::skin::{MeterLook, Orientation};
use crate::Accent;
use egui::{Color32, Response, Sense, Ui, Vec2, Widget};

/// Level meter (read-only). Feed it a linear 0..=1 level, or use [`Meter::db`].
pub struct Meter {
    level: f32,
    peak: Option<f32>,
    orientation: Orientation,
    size: Vec2,
    stops: [(f32, Color32); 3],
    segments: Option<u16>,
    inverted: bool,
}

impl Meter {
    pub fn new(level: f32) -> Self {
        Self {
            level,
            peak: None,
            orientation: Orientation::Vertical,
            size: Vec2::new(10.0, 160.0),
            stops: [(0.0, Accent::GREEN), (0.75, Color32::from_rgb(240, 210, 80)), (1.0, Accent::RED)],
            segments: None,
            inverted: false,
        }
    }
    /// Map dBFS onto the meter (`floor` dB → 0, 0 dB → 1).
    pub fn db(db: f32, floor: f32) -> Self {
        Self::new(((db - floor) / -floor).clamp(0.0, 1.0))
    }
    pub fn peak(mut self, p: f32) -> Self {
        self.peak = Some(p);
        self
    }
    pub fn horizontal(mut self) -> Self {
        self.orientation = Orientation::Horizontal;
        if self.size.x < self.size.y {
            self.size = Vec2::new(self.size.y, self.size.x);
        }
        self
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = s;
        self
    }
    /// Three gradient stops (position 0..=1, colour).
    pub fn colors(mut self, stops: [(f32, Color32); 3]) -> Self {
        self.stops = stops;
        self
    }
    /// Fill from the top (vertical) / right (horizontal) — for gain reduction.
    pub fn inverted(mut self) -> Self {
        self.inverted = true;
        self
    }
    /// Gain-reduction meter: amber, filling downwards. `gr_db` is positive dB of reduction.
    pub fn gain_reduction(gr_db: f32, max_db: f32) -> Self {
        let c = Accent::ORANGE;
        Self::new((gr_db / max_db).clamp(0.0, 1.0))
            .inverted()
            .colors([(0.0, c), (0.6, c.lerp_to_gamma(Accent::RED, 0.3)), (1.0, Accent::RED)])
    }
    /// Split into LED-style segments.
    pub fn segments(mut self, n: u16) -> Self {
        self.segments = Some(n);
        self
    }
}

impl Widget for Meter {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = crate::theme(ui.ctx());
        let (rect, response) = ui.allocate_exact_size(self.size, Sense::hover());
        if ui.is_rect_visible(rect) {
            theme.skin.meter(
                ui.painter(),
                &MeterLook {
                    rect,
                    orientation: self.orientation,
                    level: self.level,
                    peak: self.peak,
                    stops: self.stops,
                    segments: self.segments,
                    inverted: self.inverted,
                },
                &theme.palette,
            );
        }
        response
    }
}

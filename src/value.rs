//! Value ranges, scaling and the shared drag/scroll/keyboard behaviour of
//! continuous controls.

use egui::{Key, Response, Ui};
use std::ops::RangeInclusive;

/// How a parameter's range maps onto the control's travel.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Scale {
    #[default]
    Linear,
    /// Logarithmic — use for frequency and time. The range must be > 0.
    Log,
    /// `norm = t^(1/exp)`; exponents > 1 give more resolution near the bottom.
    Power(f32),
}

impl Scale {
    pub fn to_norm(self, v: f32, range: &RangeInclusive<f32>) -> f32 {
        let (lo, hi) = (*range.start(), *range.end());
        if hi == lo {
            return 0.0;
        }
        let t = match self {
            Scale::Linear => (v - lo) / (hi - lo),
            Scale::Log => {
                let (lo, hi, v) = (lo.max(1e-9), hi.max(1e-9), v.max(1e-9));
                (v / lo).ln() / (hi / lo).ln()
            }
            Scale::Power(e) => ((v - lo) / (hi - lo)).clamp(0.0, 1.0).powf(1.0 / e),
        };
        t.clamp(0.0, 1.0)
    }

    pub fn from_norm(self, t: f32, range: &RangeInclusive<f32>) -> f32 {
        let (lo, hi) = (*range.start(), *range.end());
        let t = t.clamp(0.0, 1.0);
        match self {
            Scale::Linear => lo + (hi - lo) * t,
            Scale::Log => {
                let (lo, hi) = (lo.max(1e-9), hi.max(1e-9));
                lo * (hi / lo).powf(t)
            }
            Scale::Power(e) => lo + (hi - lo) * t.powf(e),
        }
    }
}

/// Behaviour shared by knobs and faders.
#[derive(Clone, Debug)]
pub(crate) struct Continuous {
    pub range: RangeInclusive<f32>,
    pub scale: Scale,
    pub default: Option<f32>,
    /// Normalised change per point of drag.
    pub drag_speed: f32,
    pub step: Option<f32>,
}

impl Continuous {
    pub fn new(range: RangeInclusive<f32>) -> Self {
        Self { range, scale: Scale::Linear, default: None, drag_speed: 1.0 / 220.0, step: None }
    }

    /// Apply pointer / wheel / keyboard input. `along` converts a drag delta into
    /// travel in points (positive = increase). Returns true if `value` changed.
    pub fn handle(&self, ui: &Ui, response: &mut Response, value: &mut f32, along: impl Fn(egui::Vec2) -> f32) -> bool {
        let old = *value;
        let mut norm = self.scale.to_norm(*value, &self.range);
        let start = norm;
        let fine = ui.input(|i| i.modifiers.shift);
        let speed = if fine { self.drag_speed * 0.1 } else { self.drag_speed };

        if response.double_clicked() || (response.clicked() && ui.input(|i| i.modifiers.command)) {
            if let Some(d) = self.default {
                norm = self.scale.to_norm(d, &self.range);
            }
        } else if response.dragged() {
            norm += along(response.drag_delta()) * speed;
        }
        if response.drag_started() || response.clicked() {
            response.request_focus();
        }
        if response.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y + i.smooth_scroll_delta.x);
            if scroll != 0.0 {
                norm += scroll * speed * 0.5;
            }
        }
        if response.has_focus() {
            let step = if fine { 0.002 } else { 0.02 };
            let (up, down) = ui.input(|i| {
                (
                    i.key_pressed(Key::ArrowUp) || i.key_pressed(Key::ArrowRight),
                    i.key_pressed(Key::ArrowDown) || i.key_pressed(Key::ArrowLeft),
                )
            });
            if up {
                norm += step;
            }
            if down {
                norm -= step;
            }
        }

        // Nothing moved the control: leave the value untouched. Round-tripping through the
        // normalised position would otherwise nudge it by float error (notably on log
        // scales) and report a change every frame.
        if norm == start {
            return false;
        }
        let mut v = self.scale.from_norm(norm.clamp(0.0, 1.0), &self.range);
        if let Some(s) = self.step {
            if s > 0.0 {
                v = (v / s).round() * s;
            }
        }
        if v != old {
            *value = v;
            response.mark_changed();
            true
        } else {
            false
        }
    }

    pub fn norm(&self, v: f32) -> f32 {
        self.scale.to_norm(v, &self.range)
    }
}

/// Default number formatting: integer when large, otherwise 1–2 decimals.
pub fn format_value(v: f32) -> String {
    let a = v.abs();
    if a >= 100.0 {
        format!("{v:.0}")
    } else if a >= 10.0 {
        format!("{v:.1}")
    } else {
        format!("{v:.2}")
    }
}

/// Format a frequency as "40 Hz" / "1.2 kHz" / "10 kHz".
pub fn format_hz(f: f32) -> String {
    if f >= 10_000.0 {
        format!("{:.0} kHz", f / 1000.0)
    } else if f >= 1000.0 {
        format!("{:.1} kHz", f / 1000.0)
    } else {
        format!("{f:.0} Hz")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_round_trip() {
        let r = -60.0..=12.0;
        for v in [-60.0, -24.0, 0.0, 12.0] {
            let n = Scale::Linear.to_norm(v, &r);
            assert!((Scale::Linear.from_norm(n, &r) - v).abs() < 1e-4);
        }
    }

    #[test]
    fn log_midpoint_is_geometric_mean() {
        let r = 20.0..=20_000.0;
        let mid = Scale::Log.from_norm(0.5, &r);
        assert!((mid - (20.0f32 * 20_000.0).sqrt()).abs() < 0.5);
    }

    #[test]
    fn hz_format() {
        assert_eq!(format_hz(40.0), "40 Hz");
        assert_eq!(format_hz(10_000.0), "10 kHz");
        assert_eq!(format_hz(2500.0), "2.5 kHz");
    }
}

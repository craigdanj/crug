//! A valve mastering console, laid out for the vintage skin.

use crug::prelude::*;
use crug::{caption, paint::*, VuBallistics};
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};

pub struct Console {
    power: bool,
    bypass: bool,
    mono: bool,
    phase: bool,
    input: f32,
    threshold: f32,
    ratio: f32,
    output: f32,
    eq_gain: [f32; 3],
    eq_freq: [f32; 3],
    q: f32,
    eq: Vec<EqBand>,
    drive: f32,
    warmth: f32,
    master: f32,
    balance: f32,
    attack: f32,
    release: f32,
    makeup: f32,
    vu: [VuBallistics; 3],
}

impl Default for Console {
    fn default() -> Self {
        let amber = Color32::from_rgb(0xFF, 0x96, 0x00);
        Self {
            power: true,
            bypass: false,
            mono: true,
            phase: false,
            input: 0.0,
            threshold: -14.0,
            ratio: 3.0,
            output: 0.0,
            eq_gain: [4.5, -2.0, 3.0],
            eq_freq: [90.0, 1200.0, 9000.0],
            q: 0.8,
            eq: vec![
                EqBand::new(FilterKind::LowShelf, 90.0, 4.5, 0.7, amber),
                EqBand::new(FilterKind::Bell, 1200.0, -2.0, 0.8, amber),
                EqBand::new(FilterKind::HighShelf, 9000.0, 3.0, 0.7, amber),
            ],
            drive: 6.0,
            warmth: 4.0,
            master: 80.0,
            balance: 0.0,
            attack: 12.0,
            release: 0.4,
            makeup: 3.0,
            vu: [VuBallistics::default(); 3],
        }
    }
}

/// Section heading flanked by engraved rules: "——— TITLE ———".
fn heading(ui: &mut egui::Ui, text: &str, width: f32) {
    let theme = crug::theme(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 22.0), egui::Sense::hover());
    let p = ui.painter();
    let font = theme.typography.heading(0.8);
    let r = engraved_text(p, rect.center(), egui::Align2::CENTER_CENTER, text, font, theme.palette.text, theme.typography.faux_bold);
    let y = rect.center().y;
    let col = alpha(theme.palette.text, 0.5);
    p.line_segment([Pos2::new(rect.left() + 8.0, y), Pos2::new(r.left() - 12.0, y)], Stroke::new(1.0, col));
    p.line_segment([Pos2::new(r.right() + 12.0, y), Pos2::new(rect.right() - 8.0, y)], Stroke::new(1.0, col));
}

/// Pilot lamp, title and a vertical toggle with its two positions above and below.
fn toggle(ui: &mut egui::Ui, title: &str, on: &mut bool, on_label: &str, off_label: &str) {
    ui.allocate_ui_with_layout(Vec2::new(84.0, 190.0), egui::Layout::top_down(egui::Align::Center), |ui| {
        ui.set_width(84.0);
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.add(Led::new(if *on { 1.0 } else { 0.0 }).color(Color32::from_rgb(255, 150, 20)).radius(6.0));
        caption(ui, title);
        ui.add_space(2.0);
        caption(ui, on_label);
        ui.add(Switch::new(on).size(Vec2::new(40.0, 64.0)));
        caption(ui, off_label);
    });
}

/// Brass grille with two glowing valves behind it (app artwork, not a skin element).
fn tube_grille(ui: &mut egui::Ui, size: Vec2, heat: f32) {
    let theme = crug::theme(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let p = ui.painter();
    let brass = Color32::from_rgb(0xC6, 0x9F, 0x60);
    soft_rect(p, rect.translate(Vec2::new(0.0, 4.0)), 8.0, Color32::from_black_alpha(160), 10.0);
    rrect_gradient(p, rect, 8.0, shade(brass, 0.3), shade(brass, -0.45));
    let inner = rect.shrink(14.0);
    p.rect_filled(inner, 4.0, Color32::from_rgb(14, 10, 8));
    // valves
    for i in 0..2 {
        let cx = inner.left() + inner.width() * (0.27 + 0.46 * i as f32);
        let c = Pos2::new(cx, inner.center().y + 6.0);
        soft_circle(p, c, inner.height() * 0.32, alpha(Color32::from_rgb(255, 120, 30), 0.5 * heat), inner.height() * 0.35);
        let glass = Rect::from_center_size(c, Vec2::new(inner.width() * 0.2, inner.height() * 0.8));
        p.rect_filled(glass, glass.width() * 0.5, Color32::from_white_alpha(10));
        for k in 0..3 {
            let y = glass.top() + glass.height() * (0.35 + 0.1 * k as f32);
            p.line_segment([Pos2::new(glass.left() + 6.0, y), Pos2::new(glass.right() - 6.0, y)], Stroke::new(1.5, alpha(Color32::from_rgb(255, 170, 80), 0.6 * heat)));
        }
        soft_circle(p, Pos2::new(cx, glass.top() + glass.height() * 0.45), 5.0, alpha(Color32::from_rgb(255, 210, 140), heat), 6.0);
    }
    // slats
    let n = 9;
    for j in 0..n {
        let y = inner.top() + inner.height() * (j as f32 + 0.5) / n as f32;
        for half in [Rect::from_min_max(Pos2::new(inner.left() + 4.0, y - 5.0), Pos2::new(inner.center().x - 3.0, y + 5.0)), Rect::from_min_max(Pos2::new(inner.center().x + 3.0, y - 5.0), Pos2::new(inner.right() - 4.0, y + 5.0))] {
            rrect_gradient(p, half, 4.0, Color32::from_gray(40), Color32::from_gray(6));
            p.line_segment([half.left_top() + Vec2::new(4.0, 1.0), half.right_top() + Vec2::new(-4.0, 1.0)], Stroke::new(1.0, Color32::from_white_alpha(30)));
        }
    }
    p.line_segment([Pos2::new(inner.center().x, inner.top()), Pos2::new(inner.center().x, inner.bottom())], Stroke::new(5.0, shade(brass, -0.2)));
    // nameplate and screws
    let plate = Rect::from_center_size(Pos2::new(rect.center().x, rect.bottom() - 18.0), Vec2::new(rect.width() * 0.7, 24.0));
    rrect_gradient(p, plate, 3.0, shade(brass, 0.25), shade(brass, -0.3));
    p.text(plate.center(), egui::Align2::CENTER_CENTER, "VACUUM TUBE DRIVE", theme.typography.heading(0.72), Color32::from_rgb(52, 36, 20));
    for c in [rect.left_top() + Vec2::splat(8.0), rect.right_top() + Vec2::new(-8.0, 8.0), rect.left_bottom() + Vec2::new(8.0, -8.0), rect.right_bottom() - Vec2::splat(8.0)] {
        disc_gradient(p, c, 4.0, shade(brass, 0.4), shade(brass, -0.5));
        p.line_segment([c - Vec2::new(3.0, 0.0), c + Vec2::new(3.0, 0.0)], Stroke::new(1.2, shade(brass, -0.7)));
    }
}

impl Console {
    pub fn show(&mut self, ui: &mut egui::Ui, t: f32, noise: impl Fn(usize, f32) -> f32) {
        let dt = ui.input(|i| i.stable_dt).min(0.1);
        let wob = |i: usize| -6.0 + 7.0 * noise(i, t * 3.0);
        let vu = [self.vu[0].update(wob(1), dt), self.vu[1].update(wob(2), dt), self.vu[2].update(-12.0 + 8.0 * noise(3, t), dt)];
        let amber = Color32::from_rgb(0xFF, 0x96, 0x00);
        Chassis::new().margin(egui::Margin::symmetric(16, 22)).show(ui, |ui| {
            ui.set_max_width(1320.0);
            ui.spacing_mut().item_spacing = Vec2::new(14.0, 14.0);
            // --- row 1: switches, VU meters, dynamics
            ui.horizontal(|ui| {
                Module::new("").id_salt("console1").margin(egui::Margin::symmetric(22, 20)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        toggle(ui, "POWER", &mut self.power, "ON", "OFF");
                        toggle(ui, "BYPASS", &mut self.bypass, "IN", "OUT");
                        toggle(ui, "MONO", &mut self.mono, "MONO", "STEREO");
                        toggle(ui, "PHASE", &mut self.phase, "180°", "0°");
                    });
                });
                ui.vertical(|ui| {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.add(VuMeter::new(vu[0]).label("dB").size(Vec2::new(204.0, 132.0)).peak(vu[0] > 0.0));
                        ui.add(VuMeter::new(vu[1]).label("dB").size(Vec2::new(204.0, 132.0)));
                    });
                    ui.horizontal(|ui| {
                        for l in ["LEFT CHANNEL VU", "RIGHT CHANNEL VU"] {
                            ui.allocate_ui_with_layout(Vec2::new(204.0, 20.0), egui::Layout::top_down(egui::Align::Center), |ui| {
                                caption(ui, l);
                            });
                        }
                    });
                });
                Module::new("").id_salt("console2").margin(egui::Margin::symmetric(22, 18)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add(Knob::new(&mut self.input, -18.0..=18.0).diameter(52.0).label("INPUT GAIN").range_labels("-18", "+18").bipolar().default_value(0.0));
                        ui.add(Knob::new(&mut self.threshold, -40.0..=0.0).diameter(52.0).label("THRESHOLD").range_labels("-40", "0"));
                        ui.add(Knob::new(&mut self.ratio, 1.0..=20.0).diameter(52.0).label("RATIO").range_labels("1:1", "LIMIT"));
                        ui.add(Knob::new(&mut self.output, -18.0..=18.0).diameter(52.0).label("OUTPUT").range_labels("-18", "+18").bipolar().default_value(0.0));
                    });
                });
            });
            // --- row 2: EQ, screen, saturation
            ui.horizontal(|ui| {
                Module::new("").id_salt("console3").margin(egui::Margin::symmetric(18, 16)).show(ui, |ui| {
                    heading(ui, "3-BAND TUBE EQUALIZER", 380.0);
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                for (i, l) in ["LOW GAIN", "MID GAIN", "HIGH GAIN"].iter().enumerate() {
                                    ui.add(Knob::new(&mut self.eq_gain[i], -12.0..=12.0).diameter(46.0).style(KnobStyle::Silver).label(*l).range_labels("-12", "+12").bipolar().default_value(0.0));
                                }
                            });
                            ui.horizontal(|ui| {
                                let ranges = [(30.0, 400.0, "30", "400"), (400.0, 4000.0, "400", "4k"), (4000.0, 20000.0, "4k", "20k")];
                                for (i, (lo, hi, a, b)) in ranges.iter().enumerate() {
                                    let l = ["LOW FREQ", "MID FREQ", "HIGH FREQ"][i];
                                    ui.add(Knob::new(&mut self.eq_freq[i], *lo..=*hi).logarithmic().diameter(46.0).style(KnobStyle::Silver).label(l).range_labels(*a, *b));
                                }
                            });
                        });
                        ui.vertical(|ui| {
                            ui.add_space(70.0);
                            ui.add(Knob::new(&mut self.q, 0.3..=4.0).small().style(KnobStyle::Brass).label("Q").ticks(7));
                        });
                    });
                });
                for (i, b) in self.eq.iter_mut().enumerate() {
                    b.freq = self.eq_freq[i];
                    b.gain_db = self.eq_gain[i];
                }
                self.eq[1].q = self.q;
                ui.vertical(|ui| {
                    ui.add_space(4.0);
                    ui.add(EqEditor::new(&mut self.eq).accent(amber).db_range(18.0).size(Vec2::new(470.0, 270.0)));
                });
                Module::new("").id_salt("console4").margin(egui::Margin::symmetric(18, 16)).show(ui, |ui| {
                    heading(ui, "VALVE SATURATION", 330.0);
                    ui.horizontal(|ui| {
                        tube_grille(ui, Vec2::new(236.0, 214.0), 0.45 + 0.05 * self.drive);
                        ui.vertical(|ui| {
                            ui.add(Knob::new(&mut self.drive, 0.0..=10.0).diameter(44.0).style(KnobStyle::Brass).label("DRIVE").range_labels("0", "10"));
                            ui.add(Knob::new(&mut self.warmth, 0.0..=10.0).diameter(44.0).style(KnobStyle::Brass).label("WARMTH").range_labels("0", "10"));
                        });
                    });
                });
            });
            // --- row 3: faders, compressor timing, GR meter
            Module::new("").id_salt("console5").margin(egui::Margin::symmetric(26, 14)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        heading(ui, "MASTER LEVEL", 400.0);
                        ui.add(Fader::new(&mut self.master, 0.0..=100.0).horizontal().length(400.0).thickness(44.0));
                    });
                    ui.add_space(30.0);
                    ui.vertical(|ui| {
                        heading(ui, "L / R BALANCE", 380.0);
                        ui.add(Fader::new(&mut self.balance, -1.0..=1.0).horizontal().length(380.0).thickness(44.0).default_value(0.0));
                    });
                    ui.add_space(30.0);
                    ui.add(Knob::new(&mut self.attack, 0.5..=100.0).logarithmic().diameter(44.0).style(KnobStyle::Silver).label("ATTACK").range_labels("0.5", "100"));
                    ui.add(Knob::new(&mut self.release, 0.05..=2.5).logarithmic().diameter(44.0).style(KnobStyle::Silver).label("RELEASE").range_labels("0.05", "2.5 s"));
                    ui.add(Knob::new(&mut self.makeup, 0.0..=12.0).diameter(44.0).style(KnobStyle::Silver).label("MAKEUP GAIN").range_labels("0", "+12"));
                    ui.add(VuMeter::new(vu[2]).label("GR dB").size(Vec2::new(130.0, 96.0)));
                });
            });
            ui.vertical_centered(|ui| {
                caption(ui, "DSP Load: 14%  •  Latency: 0.8 ms  •  True Peak Limiter: Active  •  Calibration: +4 dBu = 0 VU");
            });
        });
    }
}

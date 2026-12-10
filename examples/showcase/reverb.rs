//! A spectral diffusion reverb, laid out for the sci-fi skin.
//!
//! The 3D waterfall and the polar orbit are app artwork drawn with crug's
//! paint helpers; everything else is stock crug widgets.

use crug::prelude::*;
use crug::{caption, paint::*, paint_surface};
use eframe::egui::{self, Align2, Color32, Pos2, Stroke, Vec2};

const CYAN: Color32 = Color32::from_rgb(0x00, 0xE5, 0xFF);
const TEAL: Color32 = Color32::from_rgb(0x00, 0xFF, 0xCC);
const COBALT: Color32 = Color32::from_rgb(0x00, 0xA6, 0xFF);

pub struct Reverb {
    bypass: bool,
    stereo: usize,
    input: f32,
    low_cut: f32,
    high_cut: f32,
    filter: Vec<EqBand>,
    damping: Vec<EqBand>,
    decay: f32,
    predelay: f32,
    diffusion: f32,
    room: f32,
    early: f32,
    damp_freq: f32,
    modulation: f32,
    mix: f32,
    /// Orbit radii: width, divergence, rear-right, rear, height, front-left.
    orbit: [f32; 6],
}

impl Default for Reverb {
    fn default() -> Self {
        Self {
            bypass: false,
            stereo: 0,
            input: 2.0,
            low_cut: 60.0,
            high_cut: 12000.0,
            filter: vec![EqBand::new(FilterKind::LowCut, 60.0, 0.0, 0.7, CYAN), EqBand::new(FilterKind::HighCut, 12000.0, 0.0, 0.7, CYAN)],
            damping: vec![EqBand::new(FilterKind::LowShelf, 650.0, -12.0, 0.7, CYAN), EqBand::new(FilterKind::HighShelf, 6800.0, -8.0, 0.7, TEAL)],
            decay: 4.25,
            predelay: 24.5,
            diffusion: 82.5,
            room: 8400.0,
            early: 68.0,
            damp_freq: 6800.0,
            modulation: 35.0,
            mix: 42.0,
            orbit: [0.82, 0.35, 0.5, 0.7, 0.75, 0.48],
        }
    }
}

/// The atom mark beside the product name.
fn atom(p: &egui::Painter, c: Pos2, r: f32, col: Color32) {
    for k in 0..3 {
        let rot = k as f32 * std::f32::consts::PI / 3.0;
        let pts: Vec<Pos2> = (0..=48)
            .map(|i| {
                let a = i as f32 / 48.0 * std::f32::consts::TAU;
                let (x, y) = (a.cos() * r, a.sin() * r * 0.38);
                c + Vec2::new(x * rot.cos() - y * rot.sin(), x * rot.sin() + y * rot.cos())
            })
            .collect();
        p.add(egui::Shape::line(pts, Stroke::new(1.4, col)));
    }
    p.circle_filled(c, r * 0.18, col);
}

/// A titled value line under a knob: range then the current value.
fn knob_with_info(ui: &mut egui::Ui, knob: Knob<'_>, range: &str, value: String) {
    ui.allocate_ui_with_layout(Vec2::new(119.0, 160.0), egui::Layout::top_down(egui::Align::Center), |ui| {
        ui.set_width(119.0);
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.add(knob);
        caption(ui, range);
        caption(ui, &value);
    });
}

fn label_row(ui: &mut egui::Ui, name: &str, width: f32) {
    let theme = crug::theme(ui.ctx());
    let (r, _) = ui.allocate_exact_size(Vec2::new(width, 16.0), egui::Sense::hover());
    ui.painter().text(r.left_center(), Align2::LEFT_CENTER, name, theme.typography.heading(0.85), theme.palette.text);
}

/// Spectral decay waterfall: amplitude over frequency and time, as a lit
/// wireframe in an oblique projection, rows painted back to front so nearer
/// ridges hide the ones behind.
fn waterfall(ui: &mut egui::Ui, size: Vec2, t: f32, decay: f32, damp: f32) {
    let theme = crug::theme(ui.ctx());
    let pal = &theme.palette;
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    paint_surface(ui, rect, 6.0, SurfaceKind::Screen);
    let p = ui.painter().with_clip_rect(rect.shrink(1.0));
    let scale_font = theme.typography.scale();

    // projection: freq along F, time along T, amplitude up
    let origin = Pos2::new(rect.left() + rect.width() * 0.08, rect.bottom() - rect.height() * 0.2);
    let fv = Vec2::new(rect.width() * 0.56, rect.height() * 0.14);
    let tv = Vec2::new(rect.width() * 0.24, -rect.height() * 0.2);
    let up = Vec2::new(0.0, -rect.height() * 0.5);
    let proj = |f: f32, tm: f32, z: f32| origin + fv * f + tv * tm + up * z;

    // back walls: amplitude grid on the far time wall and the left freq wall
    let wall = alpha(COBALT, 0.22);
    for i in 0..=6 {
        let z = i as f32 / 6.0;
        p.line_segment([proj(0.0, 1.0, z), proj(1.0, 1.0, z)], Stroke::new(1.0, wall));
        p.line_segment([proj(0.0, 0.0, z), proj(0.0, 1.0, z)], Stroke::new(1.0, wall));
    }
    for i in 0..=10 {
        let f = i as f32 / 10.0;
        p.line_segment([proj(f, 1.0, 0.0), proj(f, 1.0, 1.0)], Stroke::new(1.0, wall));
        p.line_segment([proj(f, 0.0, 0.0), proj(f, 1.0, 0.0)], Stroke::new(1.0, alpha(COBALT, 0.12)));
    }
    for i in 0..=8 {
        let tm = i as f32 / 8.0;
        p.line_segment([proj(0.0, tm, 0.0), proj(0.0, tm, 1.0)], Stroke::new(1.0, wall));
        p.line_segment([proj(0.0, tm, 0.0), proj(1.0, tm, 0.0)], Stroke::new(1.0, alpha(COBALT, 0.12)));
    }

    // the surface
    let damp_at = (damp.log10() - 1.3) / (4.3 - 1.3); // damping frequency on the 0..1 axis
    let height = |f: f32, tm: f32| {
        let body = 0.78 * (-(f - 0.3).powi(2) / 0.03).exp() + 0.5 * (-(f - 0.5).powi(2) / 0.01).exp() + 0.42 * (-(f - 0.68).powi(2) / 0.006).exp() + 0.25 * (-(f - 0.12).powi(2) / 0.008).exp();
        let ripple = 0.06 * ((f * 40.0 + tm * 9.0 + t * 1.5).sin() * (f * 13.0 - tm * 5.0).cos());
        // highs above the damping frequency die away faster
        let rate = 1.4 / decay.max(0.2) * if f > damp_at { 1.0 + 3.0 * (f - damp_at) } else { 1.0 };
        ((body + ripple + 0.1) * (-tm * 10.0 * rate * 0.16).exp()).clamp(0.0, 1.0)
    };
    let (nf, nt) = (64usize, 22usize);
    let colour = |z: f32| if z < 0.5 { mix(COBALT, TEAL, z * 2.0) } else { mix(TEAL, CYAN, (z - 0.5) * 2.0) };
    for j in (0..=nt).rev() {
        let tm = j as f32 / nt as f32;
        let row: Vec<(Pos2, f32)> = (0..=nf).map(|i| {
            let f = i as f32 / nf as f32;
            let z = height(f, tm);
            (proj(f, tm, z), z)
        }).collect();
        // occlude what lies behind this row
        let mut poly: Vec<Pos2> = row.iter().map(|(q, _)| *q).collect();
        poly.push(proj(1.0, tm, 0.0));
        poly.push(proj(0.0, tm, 0.0));
        let base = pal.screen;
        fill_between(&p, &poly[..=nf], proj(0.0, tm, 0.0).y + fv.y + 2.0, |_| alpha(base, 0.92), 0.0);
        // the row line, lit by height
        for w in row.windows(2) {
            let z = (w[0].1 + w[1].1) * 0.5;
            let c = colour(z);
            p.line_segment([w[0].0, w[1].0], Stroke::new(3.0, alpha(c, 0.12)));
            p.line_segment([w[0].0, w[1].0], Stroke::new(1.1, alpha(c, 0.55 + 0.45 * z)));
        }
        // frequency columns between this row and the one behind
        if j < nt {
            let tb = (j + 1) as f32 / nt as f32;
            for i in (0..=nf).step_by(2) {
                let f = i as f32 / nf as f32;
                let (z0, z1) = (height(f, tm), height(f, tb));
                p.line_segment([proj(f, tm, z0), proj(f, tb, z1)], Stroke::new(1.0, alpha(colour((z0 + z1) * 0.5), 0.35 + 0.4 * z0)));
            }
        }
    }

    // axes
    let dim = pal.text_dim;
    for (f, l) in [(0.0, "20 Hz"), (0.23, "100 Hz"), (0.47, "500 Hz"), (0.57, "1 kHz"), (0.67, "2 kHz"), (0.8, "5 kHz"), (0.9, "10 kHz"), (1.0, "20 kHz")] {
        let q = proj(f, 0.0, 0.0);
        p.line_segment([q, q + Vec2::new(-3.0, 6.0)], Stroke::new(1.0, dim));
        p.text(q + Vec2::new(-6.0, 16.0), Align2::CENTER_CENTER, l, scale_font.clone(), dim);
    }
    for (tm, l) in [(0.0, "0s"), (0.1, "1s"), (0.2, "2s"), (0.3, "3s"), (0.4, "4s"), (0.5, "5s"), (0.6, "6s"), (0.8, "8s"), (1.0, "10s")] {
        let q = proj(1.0, tm, 0.0);
        p.text(q + Vec2::new(16.0, 6.0), Align2::LEFT_CENTER, l, scale_font.clone(), dim);
    }
    for i in 0..=6 {
        let z = 1.0 - i as f32 / 7.0;
        let q = proj(1.0, 1.0, z);
        p.line_segment([q, q + Vec2::new(6.0, 0.0)], Stroke::new(1.0, dim));
        p.text(q + Vec2::new(10.0, 0.0), Align2::LEFT_CENTER, format!("{} dB", -i * 10), scale_font.clone(), dim);
    }
    let f_mid = proj(0.5, 0.0, 0.0) + Vec2::new(-30.0, 40.0);
    p.text(f_mid, Align2::CENTER_CENTER, "Frequency", theme.typography.label(), dim);
    p.text(proj(1.0, 0.55, 0.0) + Vec2::new(70.0, 20.0), Align2::CENTER_CENTER, "Decay / Time", theme.typography.label(), dim);
}

/// Polar orbit: concentric rings, 30° spokes, and a glowing shape through
/// six draggable radii.
fn orbit(ui: &mut egui::Ui, size: Vec2, radii: &mut [f32; 6]) {
    let theme = crug::theme(ui.ctx());
    let pal = &theme.palette;
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
    let p = ui.painter();
    let c = rect.center() + Vec2::new(0.0, 6.0);
    let rmax = rect.height().min(rect.width()) * 0.4;
    let font = theme.typography.scale();
    for k in 1..=4 {
        p.circle_stroke(c, rmax * k as f32 / 4.0, Stroke::new(1.0, alpha(COBALT, if k == 4 { 0.55 } else { 0.25 })));
    }
    for k in 0..12 {
        let deg = k * 30;
        let a = (deg as f32 - 90.0).to_radians();
        let d = Vec2::angled(a);
        p.line_segment([c + d * rmax * 0.1, c + d * rmax], Stroke::new(1.0, alpha(COBALT, 0.2)));
        p.text(c + d * (rmax + 18.0), Align2::CENTER_CENTER, format!("{deg}°"), font.clone(), pal.text_dim);
    }
    // six nodes at irregular angles, like the reference
    let angles = [30.0f32, 90.0, 130.0, 180.0, 225.0, 315.0];
    let names = ["WIDTH", "DIVERGENCE", "", "REAR", "HEIGHT", ""];
    let pos = |i: usize, r: f32| c + Vec2::angled((angles[i] - 90.0).to_radians()) * rmax * r;
    if let Some(m) = response.interact_pointer_pos().filter(|_| response.dragged() || response.clicked()) {
        let i = (0..6).min_by(|a, b| pos(*a, radii[*a]).distance(m).total_cmp(&pos(*b, radii[*b]).distance(m))).unwrap();
        radii[i] = ((m - c).length() / rmax).clamp(0.08, 1.0);
    }
    let pts: Vec<Pos2> = (0..6).map(|i| pos(i, radii[i])).collect();
    // star-shaped about the centre: fill as a fan
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(c, alpha(CYAN, 0.04));
    for q in &pts {
        mesh.colored_vertex(*q, alpha(CYAN, 0.22));
    }
    for i in 0..6u32 {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % 6);
    }
    p.add(egui::Shape::mesh(mesh));
    let mut ring = pts.clone();
    ring.push(pts[0]);
    glow_curve(p, ring, 2.0, CYAN, theme.skin.glow());
    for (i, q) in pts.iter().enumerate() {
        theme.skin.handle(p, &crug::skin::HandleLook { center: *q, radius: 5.0, color: CYAN, selected: false, state: crug::skin::Interaction::idle() }, pal);
        if !names[i].is_empty() {
            let d = (*q - c).normalized();
            let off = if i == 1 { Vec2::new(52.0, 0.0) } else { d * 22.0 };
            p.text(*q + off, Align2::CENTER_CENTER, names[i], theme.typography.heading(0.7), CYAN);
        }
    }
}

impl Reverb {
    pub fn show(&mut self, ui: &mut egui::Ui, t: f32, noise: impl Fn(usize, f32) -> f32) {
        let theme = crug::theme(ui.ctx());
        Chassis::new().radius(10.0).margin(egui::Margin::symmetric(18, 16)).show(ui, |ui| {
            ui.set_max_width(1390.0);
            ui.spacing_mut().item_spacing = Vec2::new(14.0, 14.0);
            // --- header
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::new(28.0, 28.0), egui::Sense::hover());
                atom(ui.painter(), r.center(), 12.0, CYAN);
                let p = ui.painter();
                let x = p.text(r.right_center() + Vec2::new(8.0, 0.0), Align2::LEFT_CENTER, "ASTRUM", theme.typography.heading(1.35), theme.palette.text);
                let x = p.text(x.right_center() + Vec2::new(10.0, 0.0), Align2::LEFT_CENTER, "//", theme.typography.heading(1.1), theme.palette.text_dim);
                let x = p.text(x.right_center() + Vec2::new(10.0, 0.0), Align2::LEFT_CENTER, "SPECTRAL SPACE & DIFFUSION REVERB", theme.typography.heading(1.1), theme.palette.text);
                let x = p.text(x.right_center() + Vec2::new(10.0, 1.0), Align2::LEFT_CENTER, "v1.4.2", theme.typography.label(), theme.palette.text_dim);
                // painted text takes no layout space: step past it
                ui.add_space((x.right() - ui.cursor().min.x).max(0.0) + 40.0);
                ui.add(ToggleChip::new(&mut self.bypass, "Bypass").size(Vec2::new(76.0, 30.0)));
                ui.add(Segmented::new(&mut self.stereo, &["Mono", "Stereo"]).segment_width(64.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    caption(ui, "96 kHz  •  Latency: 1.2 ms  •  CPU: 4.8%");
                });
            });
            ui.horizontal_top(|ui| {
                // --- left column
                ui.vertical(|ui| {
                    ui.set_width(340.0);
                    Module::new("PRE-FILTER & SPECTRAL INPUT").id_salt("rv1").margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
                        ui.set_width(308.0);
                        ui.spacing_mut().item_spacing.y = 4.0;
                        for (name, value, range, lo, hi, log, def) in [
                            ("INPUT GAIN", &mut self.input, -60.0f32..=6.0, "-inf", "+6 dB", false, 0.0f32),
                            ("LOW CUT", &mut self.low_cut, 20.0..=500.0, "20 Hz", "500 Hz", true, 60.0),
                            ("HIGH CUT", &mut self.high_cut, 1000.0..=20000.0, "1 kHz", "20 kHz", true, 12000.0),
                        ] {
                            ui.horizontal(|ui| {
                                label_row(ui, name, 92.0);
                                ui.vertical(|ui| {
                                    let mut f = Fader::new(value, range).horizontal().length(196.0).thickness(26.0).default_value(def);
                                    if log {
                                        f = f.scale(Scale::Log);
                                    }
                                    ui.add(f);
                                    ui.horizontal(|ui| {
                                        caption(ui, lo);
                                        ui.add_space(196.0 - 80.0);
                                        caption(ui, hi);
                                    });
                                });
                            });
                        }
                        self.filter[0].freq = self.low_cut;
                        self.filter[1].freq = self.high_cut;
                        ui.add_space(6.0);
                        ui.add(EqEditor::new(&mut self.filter).accent(CYAN).db_range(24.0).size(Vec2::new(308.0, 150.0)));
                    });
                    Module::new("SPECTRAL DAMPING & ABSORPTION").id_salt("rv2").margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
                        ui.set_width(308.0);
                        ui.add(EqEditor::new(&mut self.damping).accent(CYAN).db_range(18.0).size(Vec2::new(308.0, 196.0)));
                    });
                });
                // --- middle column
                ui.vertical(|ui| {
                    Module::new("3D SPECTRAL DIFFUSION MESH").id_salt("rv3").margin(egui::Margin::symmetric(14, 12)).show(ui, |ui| {
                        waterfall(ui, Vec2::new(636.0, 384.0), t, self.decay, self.damp_freq);
                    });
                    Module::new("TECHNICAL WIDGETS & PARAMETER ARRAYS").id_salt("rv4").margin(egui::Margin::symmetric(8, 10)).show(ui, |ui| {
                        ui.set_width(648.0);
                        ui.spacing_mut().item_spacing.x = -14.0;
                        ui.horizontal(|ui| {
                            let d = 58.0;
                            let v = [format!("{:.2} s", self.decay), format!("{:.1} ms", self.predelay), format!("{:.1}%", self.diffusion), format!("{:.0} m³", self.room), format!("{:.1}%", self.early), format!("{:.1} kHz", self.damp_freq / 1000.0)];
                            let accents = [TEAL, TEAL, COBALT, COBALT, CYAN, CYAN];
                            knob_with_info(ui, Knob::new(&mut self.decay, 0.1..=12.0).logarithmic().diameter(d).accent(accents[0]).label("DECAY TIME"), "0.10 s - 12.0 s", v[0].clone());
                            knob_with_info(ui, Knob::new(&mut self.predelay, 0.0..=250.0).diameter(d).accent(accents[1]).label("PRE-DELAY"), "0 - 250 ms", v[1].clone());
                            knob_with_info(ui, Knob::new(&mut self.diffusion, 0.0..=100.0).diameter(d).accent(accents[2]).label("DIFFUSION"), "0% - 100%", v[2].clone());
                            knob_with_info(ui, Knob::new(&mut self.room, 10.0..=50000.0).logarithmic().diameter(d).accent(accents[3]).label("ROOM SIZE"), "10 - 50,000 m³", v[3].clone());
                            knob_with_info(ui, Knob::new(&mut self.early, 0.0..=100.0).diameter(d).accent(accents[4]).label("EARLY REFL."), "0% - 100%", v[4].clone());
                            knob_with_info(ui, Knob::new(&mut self.damp_freq, 100.0..=20000.0).logarithmic().diameter(d).accent(accents[5]).label("DAMPING FREQ"), "100 Hz - 20 kHz", v[5].clone());
                        });
                    });
                });
                // --- right column
                ui.vertical(|ui| {
                    ui.set_width(340.0);
                    Module::new("3D SPATIAL ORBIT & POLAR").id_salt("rv5").margin(egui::Margin::symmetric(14, 12)).show(ui, |ui| {
                        orbit(ui, Vec2::new(312.0, 336.0), &mut self.orbit);
                    });
                    Module::new("MASTER OUTPUT & CORRELATION").id_salt("rv6").margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
                        ui.set_width(308.0);
                        let stops = [(0.0, COBALT), (0.6, CYAN), (1.0, TEAL)];
                        ui.horizontal_top(|ui| {
                            for (i, name) in ["LEFT", "RIGHT", "CENTER"].iter().enumerate() {
                                let lv = 0.62 + 0.18 * noise(i + 40, t * 2.0) - if i == 2 { 0.15 } else { 0.0 };
                                ui.allocate_ui_with_layout(Vec2::new(36.0, 196.0), egui::Layout::top_down(egui::Align::Center), |ui| {
                                    ui.spacing_mut().item_spacing.y = 6.0;
                                    ui.add(Meter::new(lv).peak((lv + 0.1).min(1.0)).segments(26).colors(stops).size(Vec2::new(14.0, 168.0)));
                                    caption(ui, name);
                                });
                            }
                            ui.add_space(4.0);
                            ui.vertical(|ui| {
                                ui.add(CorrelationMeter::new(0.55 + 0.15 * noise(77, t)).width(160.0));
                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    ui.add(Knob::new(&mut self.modulation, 0.0..=100.0).diameter(46.0).accent(COBALT).label("MODULATION"));
                                    ui.add(Knob::new(&mut self.mix, 0.0..=100.0).diameter(46.0).accent(CYAN).label("DRY / WET"));
                                });
                            });
                        });
                    });
                });
            });
        });
    }
}

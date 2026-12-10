//! Showcase: a sub-bass plugin front panel built entirely from crug widgets,
//! plus a gallery page comparing skins and palettes.
//!
//! ```text
//! cargo run --example showcase
//! cargo run --example showcase -- --gallery
//! cargo run --example showcase -- --skin vintage --page console
//! cargo run --example showcase -- --skin sci-fi --page reverb
//! cargo run --example showcase -- --screenshot out.ppm     # headless capture
//! ```

mod arrange;
mod console;
mod reverb;
mod pages;

use crug::prelude::*;
use eframe::egui::{self, Align, Color32, Layout, Vec2};

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let arg = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1).cloned());
    let screenshot = arg("--screenshot");
    let page = match arg("--page").as_deref() {
        Some("gallery") => Page::Gallery,
        Some("dynamics") => Page::Dynamics,
        Some("synth") => Page::Synth,
        Some("mixer") => Page::Mixer,
        Some("editors") => Page::Editors,
        Some("arrange") => Page::Arrange,
        Some("console") => Page::Console,
        Some("reverb") => Page::Reverb,
        _ if args.iter().any(|a| a == "--gallery") => Page::Gallery,
        _ => Page::Plugin,
    };
    let skin = arg("--skin").and_then(|s| SKINS.iter().position(|n| n.eq_ignore_ascii_case(&s))).unwrap_or(0);
    // the vintage and sci-fi skins are designed around their own palettes
    let default_palette = match skin {
        2 => 4,
        3 => 5,
        _ => 0,
    };
    let palette = arg("--palette").and_then(|p| PALETTES.iter().position(|n| n.eq_ignore_ascii_case(&p))).unwrap_or(default_palette);
    // the vintage skin's walnut cheeks widen every chassis by 2 × 44 pt
    let width = if skin == 2 { 1460.0 + 88.0 } else { 1460.0 };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([width, page.height()]).with_title("crug showcase"),
        ..Default::default()
    };
    eframe::run_native(
        "crug showcase",
        options,
        Box::new(move |_cc| {
            let mut app = App::new(page, screenshot);
            app.palette = palette;
            app.skin = skin;
            Ok(Box::new(app))
        }),
    )
}

#[derive(PartialEq, Clone, Copy)]
enum Page {
    Plugin,
    Dynamics,
    Synth,
    Mixer,
    Editors,
    Arrange,
    Console,
    Reverb,
    Gallery,
}

impl Page {
    const ALL: [(Page, &'static str); 9] = [
        (Page::Plugin, "Plugin"),
        (Page::Dynamics, "Dynamics"),
        (Page::Synth, "Synth"),
        (Page::Mixer, "Mixer"),
        (Page::Editors, "Editors"),
        (Page::Arrange, "Arrange"),
        (Page::Console, "Console"),
        (Page::Reverb, "Reverb"),
        (Page::Gallery, "Gallery"),
    ];
    fn height(self) -> f32 {
        match self {
            Page::Plugin => 840.0,
            _ => 1080.0,
        }
    }
}

const PALETTES: [&str; 6] = ["Slate", "Graphite", "Amber", "Daylight", "Vintage", "Sci-Fi"];
const SKINS: [&str; 4] = ["Skeuomorphic", "Flat", "Vintage", "Sci-Fi"];

struct Sub {
    on: bool,
    phase: bool,
    solo: bool,
    gain: f32,
    freq: f32,
    mode: usize,
    a: f32,
    b: f32,
}

struct App {
    page: Page,
    skin: usize,
    palette: usize,
    screenshot: Option<String>,
    frame: u64,
    t: f32,
    // plugin state
    input: f32,
    output: f32,
    sub1: Sub,
    sub2: Sub,
    tone_on: bool,
    tone: f32,
    tone_mode: usize,
    stab_on: bool,
    stab: f32,
    hp: f32,
    lp: f32,
    mix: f32,
    bypass: bool,
    bands: Vec<Band>,
    preset: usize,
    // gallery state
    g_knobs: [f32; 4],
    g_fader: f32,
    g_toggles: [bool; 6],
    g_sel: usize,
    g_val: f32,
    demo: pages::Demo,
    arrange: arrange::ArrangeDemo,
    console: console::Console,
    reverb: reverb::Reverb,
}

const PRESETS: [&str; 4] = ["Bass Under Attack", "Deep Pressure", "808 Glue", "Clean Sub"];

impl App {
    fn new(page: Page, screenshot: Option<String>) -> Self {
        Self {
            page,
            skin: 0,
            palette: 0,
            screenshot,
            frame: 0,
            t: 0.0,
            input: 0.62,
            output: 0.66,
            sub1: Sub { on: true, phase: false, solo: false, gain: -8.0, freq: 32.0, mode: 0, a: 0.4, b: 0.55 },
            sub2: Sub { on: true, phase: false, solo: false, gain: 4.0, freq: 55.0, mode: 0, a: 0.35, b: 0.5 },
            tone_on: true,
            tone: 0.3,
            tone_mode: 0,
            stab_on: true,
            stab: 0.6,
            hp: 40.0,
            lp: 10_000.0,
            mix: 1.0,
            bypass: false,
            bands: vec![
                Band::new(32.0, 0.7, 0.55, [Accent::VIOLET.lerp_to_gamma(Accent::BLUE, 0.6), Color32::from_rgb(150, 130, 255)]),
                Band::new(55.0, 0.55, 0.75, [Accent::PINK, Accent::ORANGE]),
            ],
            preset: 0,
            g_knobs: [0.3, 0.7, 0.5, 0.15],
            g_fader: 0.6,
            g_toggles: [true, false, true, false, true, false],
            g_sel: 1,
            g_val: 440.0,
            demo: pages::Demo::default(),
            arrange: arrange::ArrangeDemo::default(),
            console: console::Console::default(),
            reverb: reverb::Reverb::default(),
        }
    }

    fn theme(&self) -> Theme {
        let base = match self.skin {
            1 => Theme::flat(),
            2 => Theme::vintage(),
            3 => Theme::scifi(),
            _ => Theme::skeuomorphic(),
        };
        base.with_palette(match self.palette {
            1 => Palette::graphite(),
            2 => Palette::amber(),
            3 => Palette::daylight(),
            4 => Palette::vintage(),
            5 => Palette::scifi(),
            _ => Palette::slate(),
        })
    }
}

/// Cheap deterministic noise so the demo animates without a DSP engine.
fn noise(i: usize, t: f32) -> f32 {
    let x = (i as f32 * 12.9898 + (t * 7.0).floor() * 78.233).sin() * 43758.547;
    x - x.floor()
}

fn spectrum(t: f32, n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| {
            let x = i as f32 / n as f32;
            let body = 0.18 + 0.32 * (x * 2.4).sin().abs() * (1.0 - x * 0.4);
            let peaks = if noise(i, t) > 0.86 { noise(i + 999, t) * 0.55 } else { 0.0 };
            let ripple = 0.08 * ((x * 90.0 + t * 3.0).sin() * (x * 31.0).cos()).abs();
            (body * (0.6 + 0.4 * noise(i / 3, t * 0.5)) + peaks + ripple).min(0.95)
        })
        .collect()
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.frame += 1;
        self.t = if self.screenshot.is_some() { 1.37 } else { ui.input(|i| i.time) as f32 };
        let theme = self.theme();
        theme.apply_to_egui(ui.ctx());
        crug::set_theme(ui.ctx(), theme.clone());

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme.palette.background).inner_margin(28))
            .show(ui, |ui| {
                self.top_bar(ui, &theme);
                ui.add_space(18.0);
                let t = self.t;
                match self.page {
                    Page::Plugin => self.plugin(ui),
                    Page::Dynamics => self.demo.dynamics(ui, t),
                    Page::Synth => self.demo.synth(ui, t),
                    Page::Mixer => self.demo.mixer(ui, t),
                    Page::Editors => self.demo.editors(ui, t),
                    Page::Arrange => self.arrange.show(ui, t),
                    Page::Console => self.console.show(ui, t, noise),
                    Page::Reverb => self.reverb.show(ui, t, noise),
                    Page::Gallery => self.gallery(ui),
                }
            });

        if self.screenshot.is_none() {
            ui.ctx().request_repaint();
        } else if self.frame == 8 {
            let path = self.screenshot.clone().unwrap();
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |img| {
                let [w, h] = img.resolution();
                let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
                for px in img.pixels() {
                    out.extend_from_slice(&[px.r(), px.g(), px.b()]);
                }
                std::fs::write(&path, out).expect("write screenshot");
                std::process::exit(0);
            })));
        } else {
            ui.ctx().request_repaint();
        }
    }
}

impl App {
    fn top_bar(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        ui.horizontal(|ui| {
            ui.set_height(36.0);
            ui.add_space(30.0);
            let font = theme.typography.heading(1.15);
            let r = ui.painter().text(
                ui.cursor().left_center(),
                egui::Align2::LEFT_CENTER,
                "SUBFORGE",
                font.clone(),
                theme.palette.text_dim,
            );
            ui.painter().text(r.left_center() + Vec2::new(0.5, 0.0), egui::Align2::LEFT_CENTER, "SUBFORGE", font, theme.palette.text_dim);
            ui.add_space(r.width() + 40.0);
            let name = PRESETS[self.preset];
            match PresetBar::new(name).width(300.0).show(ui) {
                Some(PresetAction::Next) => self.preset = (self.preset + 1) % PRESETS.len(),
                Some(PresetAction::Previous) => self.preset = (self.preset + PRESETS.len() - 1) % PRESETS.len(),
                _ => {}
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(24.0);
                ui.add(IconButton::new(Icon::Gear).ghost().diameter(30.0).tooltip("Settings"));
                ui.add_space(8.0);
                egui::ComboBox::from_id_salt("palette")
                    .selected_text(PALETTES[self.palette])
                    .show_ui(ui, |ui| {
                        for (i, n) in PALETTES.iter().enumerate() {
                            ui.selectable_value(&mut self.palette, i, *n);
                        }
                    });
                egui::ComboBox::from_id_salt("skin")
                    .selected_text(SKINS[self.skin])
                    .show_ui(ui, |ui| {
                        for (i, n) in SKINS.iter().enumerate() {
                            // the vintage skin is designed around its own palette
                            if ui.selectable_value(&mut self.skin, i, *n).changed() {
                                match i {
                                    2 => self.palette = 4,
                                    3 => self.palette = 5,
                                    _ => {}
                                }
                            }
                        }
                    });
                for (pg, name) in Page::ALL.iter().rev() {
                    ui.selectable_value(&mut self.page, *pg, *name);
                }
            });
        });
    }

    fn plugin(&mut self, ui: &mut egui::Ui) {
        let t = self.t;
        let spec = spectrum(t, 220);
        let wave: Vec<f32> = (0..96)
            .map(|i| {
                let x = i as f32 / 96.0;
                ((x * 40.0 + t * 6.0).sin() * 0.5 + (x * 13.0).sin() * 0.3) * (0.4 + 0.6 * noise(i, t * 2.0)) * self.stab
            })
            .collect();
        let lvl_in = (0.55 + 0.25 * noise(1, t * 4.0)) * self.input;
        let lvl_out = (0.5 + 0.25 * noise(2, t * 4.0)) * self.output;

        Chassis::new().margin(26).show(ui, |ui| {
            ui.set_max_width(1340.0);
            ui.spacing_mut().item_spacing = Vec2::new(10.0, 14.0);
            ui.add(
                Analyzer::new()
                    .size(Vec2::new(1340.0, 330.0))
                    .freq_range(8.0, 520.0)
                    .grid(&[10.0, 20.0, 40.0, 80.0, 160.0, 320.0])
                    .spectrum(&spec)
                    .bands(&mut self.bands)
                    .title("SUBFORGE")
                    .radius(26.0),
            );
            // keep band peaks in sync with the sub displays
            self.sub1.freq = self.bands[0].freq;
            self.sub2.freq = self.bands[1].freq;

            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                ui.add(Fader::new(&mut self.input, 0.0..=1.0).length(250.0).label("IN").meter(lvl_in).default_value(0.75));
                ui.add_space(4.0);
                sub_module(ui, "SUB 1", &mut self.sub1, Accent::BLUE, ["ATTACK", "DECAY"], &mut self.bands[0]);
                sub_module(ui, "SUB 2", &mut self.sub2, Accent::ORANGE, ["WIDTH", "SMOOTH"], &mut self.bands[1]);
                let rest = ui.available_width() - 34.0 - 24.0;
                let half = Vec2::new((rest - 10.0) * 0.5, 0.0);
                ui.vertical(|ui| {
                    ui.set_width(rest);
                    ui.spacing_mut().item_spacing.y = 10.0;
                    ui.horizontal_top(|ui| {
                        Module::new("TONE")
                            .min_size(half)
                            .header(|ui| {
                                ui.add(IconButton::toggle(&mut self.tone_on, Icon::Power).accent(Accent::ORANGE).diameter(32.0));
                            })
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.add(Knob::new(&mut self.tone, 0.0..=1.0).diameter(74.0).end_dots(true).accent(Accent::ORANGE).default_value(0.3));
                                    ui.add(
                                        Selector::new(&mut self.tone_mode, &["TUBE", "TAPE", "DIODE"])
                                            .icons(&[Icon::Tube, Icon::Tape, Icon::Diode])
                                            .tint(Accent::ORANGE)
                                            .size(Vec2::new(98.0, 86.0)),
                                    );
                                });
                            });
                        Module::new("STABILISE")
                            .min_size(half)
                            .header(|ui| {
                                ui.add(IconButton::toggle(&mut self.stab_on, Icon::Power).accent(Accent::VIOLET).diameter(32.0));
                            })
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.add(Knob::new(&mut self.stab, 0.0..=1.0).diameter(74.0).end_dots(true).accent(Accent::VIOLET));
                                    ui.add(Scope::new(&wave).tint(Accent::VIOLET).size(Vec2::new(98.0, 86.0)));
                                });
                            });
                    });
                    Module::new("").margin(egui::Margin::symmetric(20, 12)).min_size(Vec2::new(rest, 0.0)).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 22.0;
                            ui.add(FilterRange::new(&mut self.hp, &mut self.lp).freq_range(20.0, 20_000.0).size(Vec2::new(262.0, 34.0)));
                            ui.add(Knob::new(&mut self.mix, 0.0..=1.0).diameter(30.0).range_labels("DRY", "WET").default_value(1.0).accent(Color32::from_gray(225)));
                            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                                ui.add_space(8.0);
                                ui.add(PillButton::toggle("BYPASS", &mut self.bypass).size(Vec2::new(92.0, 32.0)).accent(Accent::RED));
                            });
                        });
                    });
                });
                ui.add_space(4.0);
                ui.add(Fader::new(&mut self.output, 0.0..=1.0).length(250.0).label("OUT").meter(lvl_out).default_value(0.75));
            });
        });
    }

    fn gallery(&mut self, ui: &mut egui::Ui) {
        let themes = [
            ("Skeuomorphic · Slate", Theme::skeuomorphic()),
            ("Skeuomorphic · Amber", Theme::skeuomorphic().with_palette(Palette::amber())),
            ("Skeuomorphic · Daylight", Theme::skeuomorphic().with_palette(Palette::daylight())),
            ("Flat · Slate", Theme::flat()),
            ("Vintage", Theme::vintage()),
            ("Sci-Fi", Theme::scifi()),
        ];
        let t = self.t;
        ui.spacing_mut().item_spacing = Vec2::new(16.0, 16.0);
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| self.gallery_grid(ui, themes, t));
    }

    fn gallery_grid(&mut self, ui: &mut egui::Ui, themes: [(&str, Theme); 6], t: f32) {
        egui::Grid::new("gallery").num_columns(2).spacing([16.0, 16.0]).show(ui, |ui| {
            for (i, (name, theme)) in themes.into_iter().enumerate() {
                crug::with_theme(ui, theme.clone(), |ui| {
                    ui.push_id(i, |ui| {
                        Module::new(name).min_size(Vec2::new(690.0, 0.0)).show(ui, |ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(12.0, 10.0);
                            ui.horizontal(|ui| {
                                let acc = theme.palette.accents;
                                let [k0, k1, k2, k3] = &mut self.g_knobs;
                                ui.add(Knob::new(k0, 0.0..=1.0).diameter(64.0).label("DRIVE").accent(acc[0]));
                                ui.add(Knob::new(k1, 0.0..=1.0).diameter(64.0).label("ARC").arc(true).accent(acc[1]));
                                ui.add(Knob::new(k2, -1.0..=1.0).diameter(64.0).label("PAN").arc(true).bipolar().accent(acc[2]).default_value(0.0));
                                ui.add(Knob::new(k3, 0.0..=1.0).small().label("TRIM").end_dots(true).accent(acc[3]));
                                let gl = 0.7 * self.g_fader;
                                ui.add(Fader::new(&mut self.g_fader, 0.0..=1.0).length(120.0).thickness(30.0).meter(gl));
                                for (j, m) in [0.82f32, 0.6, 0.35].iter().enumerate() {
                                    let lv = (m + 0.12 * noise(j, t * 3.0)).min(1.0);
                                    let meter = Meter::new(lv).peak((lv + 0.08).min(1.0)).size(Vec2::new(10.0, 120.0));
                                    ui.add(if j == 2 { meter.segments(14) } else { meter });
                                }
                            });
                            ui.horizontal(|ui| {
                                let [a, b, c, d, e, f] = &mut self.g_toggles;
                                ui.add(IconButton::toggle(a, Icon::Power));
                                ui.add(IconButton::toggle(b, Icon::Phase));
                                ui.add(IconButton::toggle(c, Icon::Headphones).accent(Accent::ORANGE));
                                ui.add(IconButton::toggle(d, Icon::Mute).accent(Accent::RED));
                                ui.add(IconButton::toggle(e, Icon::Loop).accent(Accent::GREEN));
                                ui.add(PillButton::toggle("SYNC", f).accent(Accent::GREEN));
                                ui.add(PillButton::new("RESET"));
                                ui.add(IconButton::new(Icon::Play).ghost());
                                ui.add(IconButton::new(Icon::Stop).ghost());
                                ui.add(IconButton::new(Icon::Record).ghost().accent(Accent::RED));
                                ui.add(Meter::new(0.66).horizontal().size(Vec2::new(150.0, 10.0)).segments(20));
                            });
                            ui.horizontal(|ui| {
                                ui.add(
                                    ValueDisplay::value(&mut self.g_val, 20.0..=20_000.0)
                                        .scale(Scale::Log)
                                        .unit("Hz")
                                        .formatter(|v| if v >= 1000.0 { format!("{:.2}k", v / 1000.0) } else { format!("{v:.0}") })
                                        .size(Vec2::new(150.0, 70.0)),
                                );
                                ui.add(
                                    Selector::new(&mut self.g_sel, &["SINE", "SAW", "SQUARE"])
                                        .icons(&[Icon::Sine, Icon::Saw, Icon::Square])
                                        .tint(theme.palette.accents[1])
                                        .size(Vec2::new(90.0, 70.0)),
                                );
                                let wave: Vec<f32> = (0..80).map(|k| ((k as f32 * 0.25) + t * 4.0).sin() * 0.8).collect();
                                ui.add(Scope::new(&wave).bars(false).tint(theme.palette.accents[2]).size(Vec2::new(150.0, 70.0)));
                                let mut fader_h = self.g_knobs[1];
                                ui.vertical(|ui| {
                                    ui.add_space(10.0);
                                    ui.add(Fader::new(&mut fader_h, 0.0..=1.0).horizontal().length(220.0).thickness(26.0).label("BLEND"));
                                });
                                self.g_knobs[1] = fader_h;
                            });
                        });
                    });
                });
                if i % 2 == 1 {
                    ui.end_row();
                }
            }
        });
    }
}

fn sub_module(ui: &mut egui::Ui, title: &str, s: &mut Sub, accent: Color32, small: [&str; 2], band: &mut Band) {
    Module::new(title)
        .header(|ui| {
            ui.add(IconButton::toggle(&mut s.on, Icon::Power).accent(accent).diameter(32.0));
            ui.add(IconButton::toggle(&mut s.solo, Icon::Headphones).accent(accent).diameter(32.0));
            ui.add(IconButton::toggle(&mut s.phase, Icon::Phase).accent(accent).diameter(32.0));
        })
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.add(
                    Knob::new(&mut s.gain, -60.0..=12.0)
                        .large()
                        .label("GAIN")
                        .range_labels("-60", "+12")
                        .accent(accent)
                        .default_value(0.0)
                        .formatter(|v| format!("{v:+.1} dB")),
                );
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;
                    let mut f = band.freq;
                    let note = |f: f32| {
                        const N: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
                        let m = (12.0 * (f / 440.0).log2() + 69.0).round() as i32;
                        format!("{}{}", N[m.rem_euclid(12) as usize], m / 12 - 1)
                    };
                    let mode = s.mode;
                    ui.add(
                        ValueDisplay::value(&mut f, 8.0..=500.0)
                            .scale(Scale::Log)
                            .tabs(&["FREQ", "NOTE"], &mut s.mode)
                            .unit(if mode == 0 { "Hz" } else { "" })
                            .formatter(move |v| if mode == 0 { format!("{v:.0}") } else { note(v) })
                            .tint(accent)
                            .size(Vec2::new(132.0, 92.0)),
                    );
                    band.freq = f;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        ui.add(Knob::new(&mut s.a, 0.0..=1.0).diameter(30.0).label(small[0]).accent(accent));
                        ui.add(Knob::new(&mut s.b, 0.0..=1.0).diameter(30.0).label(small[1]).accent(accent));
                    });
                });
            });
        });
}

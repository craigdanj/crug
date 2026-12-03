//! Extra showcase pages: dynamics, synth, mixer and editors.

use crug::prelude::*;
use crug::{
    Adsr, Channel, ChannelStrip, CompressorCurve, CorrelationMeter, DrumPads, EnvelopeEditor, EqBand, EqEditor, FilterKind, Goniometer, Keyboard, LabelSide, Led, LevelFader,
    LfoDisplay, LfoShape, MacroRing, MbBand, ModMatrix, Multiband, Note, NoteEvent, NumberBox, PianoRoll, RailSelector, RangeSlider, RingSegment, Segmented, StepSequencer, Switch,
    ToggleChip, Transport, TransportBar, Tuner, VuBallistics, VuMeter, WaveformView, Wheel, XyPad,
};
use eframe::egui::{self, Align, Color32, Layout, Vec2};

const W: f32 = 1340.0;

fn noise(i: usize, t: f32) -> f32 {
    let x = (i as f32 * 12.9898 + (t * 9.0).floor() * 78.233).sin() * 43758.547;
    x - x.floor()
}

fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

const TEAL: Color32 = Color32::from_rgb(80, 200, 200);

pub struct Demo {
    // dynamics
    mb: Vec<MbBand>,
    modes: [usize; 4],
    solo: [bool; 4],
    mute: [bool; 4],
    in_db: f32,
    out_db: f32,
    stereo: usize,
    ring: Vec<RingSegment>,
    macro_v: f32,
    fx_only: bool,
    gain_mngt: bool,
    linear: usize,
    lowpass: f32,
    highpass: f32,
    sat: f32,
    sat_mode: usize,
    thr: f32,
    ratio: f32,
    // synth
    env: Adsr,
    lfo_shape: usize,
    lfo_rate: f32,
    lfo_sync: bool,
    xy: (f32, f32),
    seq: Vec<Vec<f32>>,
    matrix: Vec<Vec<f32>>,
    pitch: f32,
    modw: f32,
    held: Vec<u8>,
    // mixer
    transport: Transport,
    channels: Vec<Channel>,
    master: f32,
    vu: [VuBallistics; 2],
    // editors
    eq: Vec<EqBand>,
    wave: Vec<f32>,
    sel: Option<(f32, f32)>,
    notes: Vec<Note>,
    lo: f32,
    hi: f32,
    num: f32,
    sw: bool,
}

impl Default for Demo {
    fn default() -> Self {
        let band = |c0: Color32, c1: Color32, thr: f32| MbBand::new(vec![0.0; 18], thr, [c0, c1]);
        let seq = |p: &[usize], n: usize| (0..n).map(|i| if p.contains(&i) { 0.6 + 0.4 * ((i * 7 % 5) as f32 / 4.0) } else { 0.0 }).collect::<Vec<f32>>();
        let mut chans = vec![
            Channel::new("Kick", Accent::ORANGE),
            Channel::new("Bass", Accent::VIOLET),
            Channel::new("Keys", TEAL),
            Channel::new("Vox", Accent::PINK),
            Channel::new("FX", Accent::BLUE),
        ];
        for (i, c) in chans.iter_mut().enumerate() {
            c.gain_db = [-2.0, -6.5, -9.0, 0.0, -14.0][i];
            c.pan = [0.0, 0.0, -0.4, 0.0, 0.5][i];
            c.sends = vec![[0.1, 0.0, 0.4, 0.55, 0.8][i], [0.0, 0.2, 0.3, 0.25, 0.6][i]];
        }
        chans[3].solo = true;
        chans[4].mute = true;
        let wave: Vec<f32> = (0..48_000)
            .map(|i| {
                let t = i as f32 / 48_000.0;
                let env = (-(t * 4.0 % 1.0) * 5.0).exp();
                let beat = ((t * 4.0).floor() as usize % 4 == 2) as u8 as f32 * 0.4;
                (((t * 55.0 * std::f32::consts::TAU).sin() * 0.7 + (t * 220.0 * std::f32::consts::TAU).sin() * 0.25) * env
                    + (noise(i, t) - 0.5) * 0.15 * (env + beat))
                    .clamp(-1.0, 1.0)
            })
            .collect();
        let notes = [(60, 0.0, 1.0), (64, 1.0, 0.5), (67, 1.5, 0.5), (72, 2.0, 2.0), (55, 4.0, 1.0), (59, 5.0, 1.0), (62, 6.0, 2.0), (65, 8.0, 0.75), (69, 9.0, 0.75), (72, 10.0, 1.5), (60, 12.0, 4.0), (67, 12.0, 4.0)]
            .iter()
            .enumerate()
            .map(|(i, (k, s, l))| Note { key: *k, start: *s, len: *l, velocity: 0.45 + 0.5 * ((i * 5 % 7) as f32 / 6.0) })
            .collect();
        Self {
            mb: vec![
                band(rgb(140, 80, 60), rgb(255, 160, 100), 0.6),
                band(rgb(150, 60, 70), rgb(255, 100, 130), 0.83),
                band(rgb(100, 50, 140), rgb(200, 90, 255), 0.45),
                band(rgb(50, 80, 150), rgb(110, 170, 255), 0.86),
            ],
            modes: [1, 1, 0, 0],
            solo: [false, false, true, true],
            mute: [true, false, false, true],
            in_db: -0.7,
            out_db: -24.0,
            stereo: 0,
            ring: vec![
                RingSegment::new(0.84, 0.9, Accent::PINK),
                RingSegment::new(0.97, 0.03, Accent::VIOLET),
                RingSegment::new(0.24, 0.4, Accent::BLUE),
                RingSegment::new(0.5, 0.62, Accent::ORANGE),
            ],
            macro_v: 0.5,
            fx_only: false,
            gain_mngt: true,
            linear: 0,
            lowpass: 75.0,
            highpass: 19.0,
            sat: 33.0,
            sat_mode: 1,
            thr: -18.0,
            ratio: 4.0,
            env: Adsr::default(),
            lfo_shape: 0,
            lfo_rate: 2.0,
            lfo_sync: true,
            xy: (0.62, 0.35),
            seq: vec![seq(&[0, 4, 8, 11, 12], 16), seq(&[4, 12], 16), seq(&[0, 2, 4, 6, 8, 10, 12, 13, 14], 16), seq(&[7, 15], 16)],
            matrix: vec![vec![0.6, 0.0, 0.0, -0.3, 0.0], vec![0.0, 0.45, 0.0, 0.0, 0.0], vec![0.0, 0.0, -0.7, 0.0, 0.2], vec![0.3, 0.0, 0.0, 0.0, 0.8]],
            pitch: 0.0,
            modw: 0.35,
            held: vec![60, 64, 67],
            transport: Transport { playing: true, looping: true, position: 13.4, bpm: 124.0, ..Default::default() },
            channels: chans,
            master: -1.5,
            vu: [VuBallistics::default(); 2],
            eq: vec![
                EqBand::new(FilterKind::LowCut, 32.0, 0.0, 0.7, Accent::ORANGE),
                EqBand::new(FilterKind::LowShelf, 110.0, 3.0, 0.8, Accent::PINK),
                EqBand::new(FilterKind::Bell, 420.0, -4.5, 1.4, Accent::VIOLET),
                EqBand::new(FilterKind::Bell, 2400.0, 2.5, 0.9, TEAL),
                EqBand::new(FilterKind::HighShelf, 9000.0, 4.0, 0.7, Accent::BLUE),
            ],
            wave,
            sel: Some((0.25, 0.5)),
            notes,
            lo: 0.2,
            hi: 0.7,
            num: 0.5,
            sw: true,
        }
    }
}

/// Centre a fixed-width row inside the available width.
fn centered(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.add_space(((ui.available_width() - width) * 0.5).max(0.0));
        add(ui);
    });
}

impl Demo {
    // -----------------------------------------------------------------------
    pub fn dynamics(&mut self, ui: &mut egui::Ui, t: f32) {
        for (bi, b) in self.mb.iter_mut().enumerate() {
            let base = [0.42, 0.62, 0.26, 0.7][bi];
            for (k, l) in b.levels.iter_mut().enumerate() {
                *l = (base + 0.28 * noise(k + bi * 50, t) - 0.08 * (k % 3) as f32).clamp(0.05, 0.98);
            }
        }
        let gr = (4.0 + 3.0 * noise(3, t)).max(0.0);
        Chassis::new().margin(26).radius(40.0).show(ui, |ui| {
            ui.set_max_width(W);
            ui.spacing_mut().item_spacing = Vec2::new(10.0, 12.0);
            ui.add(Multiband::new(&mut self.mb).size(Vec2::new(W, 260.0)).badge(|i, t| format!("{:.0}", t * 12.0 + i as f32 * 0.0)));
            let names = [["thick", "punch"], ["gentle", "warm"], ["flipped", "direct"], ["excite", "smooth"]];
            let cols = [rgb(255, 160, 100), rgb(255, 100, 130), rgb(200, 90, 255), rgb(110, 170, 255)];
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for i in 0..4 {
                    ui.allocate_ui_with_layout(Vec2::new(W / 4.0, 80.0), Layout::top_down(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.y = 10.0;
                        ui.add(Segmented::new(&mut self.modes[i], &names[i]).accent(cols[i]).segment_width(92.0));
                        centered(ui, 74.0, |ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            ui.add(ToggleChip::new(&mut self.solo[i], "S").accent(TEAL));
                            ui.add(ToggleChip::new(&mut self.mute[i], "M").accent(TEAL));
                        });
                    });
                }
            });
            ui.horizontal_top(|ui| {
                let lvl_in = -6.0 - 10.0 * noise(1, t);
                ui.add(
                    LevelFader::new(&mut self.in_db, -56.0..=0.0)
                        .levels(lvl_in, lvl_in - 1.5)
                        .height(300.0)
                        .label("in")
                        .colors([(0.0, rgb(40, 110, 110)), (0.7, TEAL), (1.0, rgb(150, 240, 240))]),
                );
                ui.add_space(70.0);
                ui.vertical(|ui| {
                    ui.add_space(40.0);
                    ui.add(RailSelector::new(&mut self.stereo, &["MID", "SIDE", "STEREO", "M + S"]).spacing(72.0).bend(30.0).accent(TEAL));
                });
                ui.add_space(46.0);
                ui.add(MacroRing::new(&mut self.ring).center_value(&mut self.macro_v).diameter(340.0));
                ui.add_space(40.0);
                ui.vertical(|ui| {
                    ui.add_space(80.0);
                    ui.add(PillButton::toggle("FX\nONLY", &mut self.fx_only).size(Vec2::splat(72.0)).accent(TEAL));
                    ui.add_space(28.0);
                    ui.add(PillButton::toggle("GAIN\nMNGT", &mut self.gain_mngt).size(Vec2::splat(72.0)).accent(TEAL));
                });
                ui.add_space(64.0);
                ui.vertical(|ui| {
                    ui.add(CompressorCurve::new(&mut self.thr, &mut self.ratio).size(Vec2::new(190.0, 190.0)).input_level(-12.0 + 6.0 * noise(9, t)).accent(TEAL));
                    ui.horizontal(|ui| {
                        ui.add(Meter::gain_reduction(gr, 18.0).horizontal().size(Vec2::new(150.0, 10.0)));
                        crug::caption(ui, &format!("GR {gr:.1}"));
                    });
                });
                ui.add_space(28.0);
                let lvl_out = -2.0 - 8.0 * noise(2, t);
                ui.add(
                    LevelFader::new(&mut self.out_db, -56.0..=0.0)
                        .levels(lvl_out, lvl_out - 1.0)
                        .height(300.0)
                        .label("out")
                        .scale_side(LabelSide::Left)
                        .colors([(0.0, rgb(230, 120, 60)), (0.6, rgb(240, 90, 70)), (1.0, rgb(255, 70, 90))]),
                );
            });
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                ui.add_space(40.0);
                ui.vertical(|ui| {
                    ui.add_space(18.0);
                    ui.add(RailSelector::new(&mut self.linear, &["ON", "OFF"]).spacing(56.0).bend(6.0).accent(TEAL));
                    ui.add_space(6.0);
                    ui.add(egui::Label::new(egui::RichText::new("Linear").size(18.0)));
                });
                let hz = |v: f32| format!("{v:.0}");
                fn label_knob<'a>(v: &'a mut f32, r: std::ops::RangeInclusive<f32>, l: &str) -> Knob<'a> {
                    Knob::new(v, r).diameter(92.0).logarithmic().arc(true).ticks(9).value_inside("Hz").formatter(|v| format!("{v:.0}")).label(l).accent(TEAL)
                }
                ui.add(label_knob(&mut self.lowpass, 20.0..=500.0, "Low-pass"));
                ui.add(label_knob(&mut self.highpass, 10.0..=200.0, "High-pass"));
                ui.add_space(120.0);
                ui.add(Knob::new(&mut self.sat, 0.0..=100.0).diameter(130.0).led_ring(true).ticks(9).value_inside("Hz").formatter(hz).label("Saturation").accent(TEAL));
                ui.vertical(|ui| {
                    ui.add_space(30.0);
                    ui.add(RailSelector::new(&mut self.sat_mode, &["TAPE", "TUBE", "TRANSFO"]).spacing(42.0).bend(8.0).labels(LabelSide::Right).accent(TEAL));
                });
            });
        });
    }

    // -----------------------------------------------------------------------
    pub fn synth(&mut self, ui: &mut egui::Ui, t: f32) {
        Chassis::new().margin(26).radius(40.0).show(ui, |ui| {
            ui.set_max_width(W);
            ui.spacing_mut().item_spacing = Vec2::new(14.0, 14.0);
            ui.horizontal_top(|ui| {
                Module::new("ENVELOPE").show(ui, |ui| {
                    ui.add(EnvelopeEditor::new(&mut self.env).size(Vec2::new(420.0, 186.0)).accent(Accent::ORANGE));
                });
                Module::new("LFO")
                    .header(|ui| {
                        ui.add(Switch::new(&mut self.lfo_sync).accent(TEAL));
                        crug::caption(ui, "SYNC");
                    })
                    .show(ui, |ui| {
                        ui.add(Segmented::new(&mut self.lfo_shape, &["SIN", "TRI", "SAW", "RMP", "SQR", "S&H"]).segment_width(48.0).height(30.0).accent(TEAL));
                        ui.horizontal(|ui| {
                            let shape = LfoShape::ALL[self.lfo_shape];
                            ui.add(LfoDisplay::new(shape, t * self.lfo_rate * 0.5).size(Vec2::new(220.0, 116.0)).accent(TEAL));
                            ui.add(Knob::new(&mut self.lfo_rate, 0.05..=20.0).logarithmic().diameter(48.0).label("RATE").accent(TEAL).formatter(|v| format!("{v:.2} Hz")));
                        });
                    });
                Module::new("FILTER").show(ui, |ui| {
                    ui.add(XyPad::new(&mut self.xy.0, &mut self.xy.1).size(Vec2::splat(186.0)).labels("CUTOFF", "RES").accent(Accent::PINK));
                });
                Module::new("OUT").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let l = 0.55 + 0.3 * noise(4, t);
                        ui.add(Meter::new(l).peak((l + 0.1).min(1.0)).size(Vec2::new(12.0, 186.0)).segments(24));
                        ui.add(Meter::new(l - 0.05).peak(l + 0.05).size(Vec2::new(12.0, 186.0)).segments(24));
                        ui.vertical(|ui| {
                            ui.add(Led::new(1.0).color(Accent::GREEN));
                            ui.add(Led::new(noise(5, t)).color(Accent::ORANGE));
                            ui.add(Led::new(0.0).color(Accent::RED));
                        });
                    });
                });
            });
            ui.horizontal_top(|ui| {
                let step = ((t * 8.0) as usize) % 16;
                Module::new("SEQUENCER").show(ui, |ui| {
                    ui.add(
                        StepSequencer::new(&mut self.seq)
                            .labels(&["KICK", "SNARE", "HAT", "CLAP"])
                            .colors(&[Accent::ORANGE, Accent::PINK, TEAL, Accent::VIOLET])
                            .playhead(step)
                            .cell_size(Vec2::new(30.0, 30.0)),
                    );
                });
                Module::new("PADS").show(ui, |ui| {
                    let lit: Vec<f32> = (0..8).map(|i| if self.seq.get(i % 4).and_then(|r| r.get(step)).is_some_and(|v| *v > 0.0) && i < 4 { 1.0 } else { 0.0 }).collect();
                    DrumPads::new(4, 2)
                        .labels(&["KICK", "SNARE", "HAT", "CLAP", "TOM", "RIM", "OPEN", "CRASH"])
                        .colors(&[Accent::ORANGE, Accent::PINK, TEAL, Accent::VIOLET])
                        .lit(&lit)
                        .pad_size(66.0)
                        .show(ui);
                });
            });
            ui.horizontal_top(|ui| {
                Module::new("MOD MATRIX").show(ui, |ui| {
                    ui.add(ModMatrix::new(&mut self.matrix, &["LFO 1", "ENV 2", "VEL", "MOD"], &["CUTOFF", "RES", "PITCH", "PAN", "DRIVE"]).accent(TEAL));
                });
                Module::new("KEYS").show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        ui.add(Wheel::pitch(&mut self.pitch));
                        ui.add(Wheel::modulation(&mut self.modw).accent(TEAL));
                        let (_, ev) = Keyboard::new(36..=84).held(&self.held).key_width(22.0).height(132.0).highlight_color(TEAL).show(ui);
                        for e in ev {
                            match e {
                                NoteEvent::On { note, .. } => self.held = vec![note],
                                NoteEvent::Off { .. } => self.held.clear(),
                            }
                        }
                    });
                });
            });
        });
    }

    // -----------------------------------------------------------------------
    pub fn mixer(&mut self, ui: &mut egui::Ui, t: f32) {
        let dt = ui.input(|i| i.stable_dt).min(0.1);
        for (i, c) in self.channels.iter_mut().enumerate() {
            let l = -30.0 + c.gain_db * 0.5 + 22.0 * noise(i * 3, t);
            c.levels_db = [l, l - 2.0 * noise(i * 3 + 1, t)];
        }
        let vl = [-6.0 + 8.0 * noise(20, t), -7.0 + 8.0 * noise(21, t)];
        let vu = [self.vu[0].update(vl[0], dt), self.vu[1].update(vl[1], dt)];
        Chassis::new().margin(26).radius(40.0).show(ui, |ui| {
            ui.set_max_width(W);
            ui.spacing_mut().item_spacing = Vec2::new(12.0, 14.0);
            Module::new("").margin(egui::Margin::symmetric(16, 10)).show(ui, |ui| {
                TransportBar::new(&mut self.transport).show(ui);
            });
            ui.horizontal_top(|ui| {
                for c in &mut self.channels {
                    ChannelStrip::new(c).fader_height(330.0).show(ui);
                }
                Module::new("").margin(egui::Margin::symmetric(10, 12)).radius(16.0).show(ui, |ui| {
                    ui.set_max_width(106.0);
                    ui.vertical_centered(|ui| {
                        ui.add_space(10.0);
                        crug::caption(ui, "MASTER");
                        ui.add_space(212.0);
                        let l = vl[0] + 4.0;
                        ui.add(
                            LevelFader::new(&mut self.master, -60.0..=6.0)
                                .levels(l, l - 1.0)
                                .height(330.0)
                                .marks(&[6.0, 0.0, -6.0, -12.0, -24.0, -36.0, -60.0])
                                .colors([(0.0, Accent::GREEN), (0.85, rgb(240, 210, 80)), (1.0, Accent::RED)]),
                        );
                    });
                });
                Module::new("METERS").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add(VuMeter::new(vu[0]).label("VU  L").size(Vec2::new(176.0, 112.0)).peak(vu[0] > 0.5));
                        ui.add(VuMeter::new(vu[1]).label("VU  R").size(Vec2::new(176.0, 112.0)));
                    });
                    ui.add(CorrelationMeter::new(0.55 + 0.35 * noise(30, t)).width(364.0));
                    ui.horizontal_top(|ui| {
                        let pts: Vec<(f32, f32)> = (0..900)
                            .map(|i| {
                                let a = i as f32 * 0.05 + t * 3.0;
                                let amp = 0.55 * (0.55 + 0.45 * noise(i % 60, t));
                                (a.sin() * amp, (a * 1.003 + 0.7).sin() * amp * 0.85 + (a * 3.1).sin() * 0.08)
                            })
                            .collect();
                        ui.add(Goniometer::new(&pts).size(176.0).tint(TEAL));
                        ui.vertical(|ui| {
                            ui.add(Tuner::new(Some(440.0 * 2f32.powf((-9.0 + 0.06 * (t * 1.3).sin()) / 12.0))).size(Vec2::new(176.0, 120.0)));
                            ui.add(NumberBox::new(&mut self.transport.bpm, 20.0..=300.0).label("BPM").width(176.0));
                        });
                    });
                });
            });
        });
    }

    // -----------------------------------------------------------------------
    pub fn editors(&mut self, ui: &mut egui::Ui, t: f32) {
        let spec: Vec<f32> = (0..160).map(|i| (0.55 - i as f32 / 400.0 + 0.2 * noise(i, t)).clamp(0.0, 1.0)).collect();
        Chassis::new().margin(26).radius(40.0).show(ui, |ui| {
            ui.set_max_width(W);
            ui.spacing_mut().item_spacing = Vec2::new(14.0, 14.0);
            ui.horizontal_top(|ui| {
                Module::new("EQUALISER").show(ui, |ui| {
                    ui.add(EqEditor::new(&mut self.eq).spectrum(&spec).size(Vec2::new(760.0, 262.0)));
                });
                Module::new("UTILITIES").min_size(Vec2::new(W - 760.0 - 36.0 - 14.0, 0.0)).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(10.0, 12.0);
                    ui.horizontal(|ui| {
                        ui.add(NumberBox::new(&mut self.num, 0.0..=1.0).label("MIX").decimals(2).width(120.0));
                        ui.add(Switch::new(&mut self.sw));
                        crug::caption(ui, "OVERSAMPLE");
                    });
                    ui.horizontal(|ui| {
                        crug::caption(ui, "ZONE");
                        ui.add(RangeSlider::new(&mut self.lo, &mut self.hi, 0.0..=1.0).length(260.0).accent(TEAL));
                    });
                    ui.horizontal(|ui| {
                        for (i, c) in [Accent::GREEN, Accent::ORANGE, Accent::RED, TEAL].iter().enumerate() {
                            ui.add(Led::new(if i as f32 <= (t * 2.0) % 4.0 { 1.0 } else { 0.1 }).color(*c));
                        }
                        crug::caption(ui, "STATUS");
                    });
                    ui.horizontal(|ui| {
                        let mut a = self.num;
                        ui.add(Knob::new(&mut a, 0.0..=1.0).diameter(46.0).led_ring(true).label("WIDTH").accent(Accent::VIOLET));
                        ui.add(Knob::new(&mut self.hi, 0.0..=1.0).diameter(46.0).arc(true).ticks(11).label("DEPTH").accent(Accent::ORANGE));
                        self.num = a;
                    });
                });
            });
            Module::new("AUDIO").show(ui, |ui| {
                ui.add(WaveformView::new(&self.wave).selection(&mut self.sel).playhead((t * 0.1) % 1.0).duration(1.0).size(Vec2::new(W - 36.0, 150.0)).accent(TEAL));
            });
            Module::new("MIDI").show(ui, |ui| {
                ui.add(PianoRoll::new(&mut self.notes).size(Vec2::new(W - 36.0, 250.0)).beats(16.0).playhead((t * 2.0) % 16.0).accent(Accent::ORANGE));
            });
        });
    }
}

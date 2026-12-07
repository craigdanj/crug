use crate::paint::{alpha, engraved_text};
use crate::{Accent, Knob, LevelFader, Module, ToggleChip};
use egui::{Align2, Color32, FontId, Rect, Response, Sense, Ui, Vec2};

/// State of one mixer channel.
#[derive(Clone, Debug, PartialEq)]
pub struct Channel {
    pub name: String,
    pub color: Color32,
    pub gain_db: f32,
    /// −1 (left) ..= 1 (right).
    pub pan: f32,
    pub mute: bool,
    pub solo: bool,
    pub arm: bool,
    /// Current L/R levels in dB.
    pub levels_db: [f32; 2],
    /// Send amounts 0..=1.
    pub sends: Vec<f32>,
}

impl Channel {
    pub fn new(name: impl Into<String>, color: Color32) -> Self {
        Self { name: name.into(), color, gain_db: 0.0, pan: 0.0, mute: false, solo: false, arm: false, levels_db: [-60.0, -60.0], sends: vec![0.0, 0.0] }
    }
}

/// A complete mixer channel strip: sends, pan, mute/solo/arm, meter-fader and name.
pub struct ChannelStrip<'a> {
    ch: &'a mut Channel,
    height: f32,
    inline_sends: bool,
}

impl<'a> ChannelStrip<'a> {
    pub fn new(ch: &'a mut Channel) -> Self {
        Self { ch, height: 300.0, inline_sends: false }
    }
    /// Put the send knobs side by side in one row (saves height in DAW mixers).
    pub fn inline_sends(mut self, on: bool) -> Self {
        self.inline_sends = on;
        self
    }
    /// Height of the meter-fader section.
    pub fn fader_height(mut self, h: f32) -> Self {
        self.height = h;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let ch = self.ch;
        let theme = crate::theme(ui.ctx());
        let id = ui.scope_id().with(("strip", ch.name.as_str()));
        ui.push_id(id, |ui| {
            Module::new("")
                .margin(egui::Margin::symmetric(10, 12))
                .radius(16.0)
                .show(ui, |ui| {
                    ui.set_max_width(106.0);
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 8.0);
                    ui.vertical_centered(|ui| {
                        if self.inline_sends && !ch.sends.is_empty() {
                            ui.horizontal(|ui| {
                                let n = ch.sends.len() as f32;
                                ui.add_space(((ui.available_width() - n * 34.0 - (n - 1.0) * 4.0) * 0.5).max(0.0));
                                for (i, s) in ch.sends.iter_mut().enumerate() {
                                    ui.add(Knob::new(s, 0.0..=1.0).diameter(24.0).ticks(0).label(format!("{}", (b'A' + i as u8) as char)).accent(Accent::VIOLET));
                                }
                            });
                        } else {
                            for (i, s) in ch.sends.iter_mut().enumerate() {
                                ui.add(Knob::new(s, 0.0..=1.0).diameter(26.0).ticks(0).label(format!("SEND {}", (b'A' + i as u8) as char)).accent(Accent::VIOLET));
                            }
                        }
                        ui.add(Knob::new(&mut ch.pan, -1.0..=1.0).diameter(34.0).bipolar().arc(true).label("PAN").default_value(0.0).accent(ch.color).formatter(|v| {
                            if v.abs() < 0.01 {
                                "C".into()
                            } else if v < 0.0 {
                                format!("L{:.0}", -v * 100.0)
                            } else {
                                format!("R{:.0}", v * 100.0)
                            }
                        }));
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            ui.add_space(((ui.available_width() - 86.0) * 0.5).max(0.0));
                            let sz = Vec2::new(26.0, 22.0);
                            ui.add(ToggleChip::new(&mut ch.mute, "M").accent(Accent::ORANGE).size(sz));
                            ui.add(ToggleChip::new(&mut ch.solo, "S").accent(Color32::from_rgb(240, 210, 80)).size(sz));
                            ui.add(ToggleChip::new(&mut ch.arm, "R").accent(Accent::RED).size(sz));
                        });
                        let (l, r) = if ch.mute { (-120.0, -120.0) } else { (ch.levels_db[0], ch.levels_db[1]) };
                        ui.add(
                            LevelFader::new(&mut ch.gain_db, -60.0..=6.0)
                                .levels(l, r)
                                .height(self.height)
                                .marks(&[6.0, 0.0, -6.0, -12.0, -24.0, -36.0, -60.0])
                                .colors([(0.0, Accent::GREEN), (0.85, Color32::from_rgb(240, 210, 80)), (1.0, Accent::RED)]),
                        );
                        let (nr, _) = ui.allocate_exact_size(Vec2::new(96.0, 26.0), Sense::hover());
                        let p = ui.painter();
                        p.rect_filled(nr, 5.0, alpha(ch.color, 0.25));
                        p.rect_filled(Rect::from_min_size(nr.min, Vec2::new(nr.width(), 3.0)), 1.5, ch.color);
                        engraved_text(p, nr.center() + Vec2::new(0.0, 1.0), Align2::CENTER_CENTER, &ch.name, FontId::proportional(theme.typography.label_size * 1.1), theme.palette.text, false);
                    });
                })
                .response
        })
        .inner
    }
}

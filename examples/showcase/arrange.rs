//! Arrangement page: ruler, track headers, timeline with clips and automation,
//! and a piano roll with a velocity lane.

use crug::prelude::*;
use crug::{AutoPoint, ClipContent, Lane, Note, PianoRoll, Ruler, RulerEvent, Timeline, TimelineClip, TimelineEvent, TimelineTool, TimelineView, TrackHeader, VelocityLane};
use eframe::egui::{self, Color32, Vec2};

struct DemoTrack {
    name: String,
    color: Color32,
    icon: Icon,
    mute: bool,
    solo: bool,
    arm: bool,
    auto: bool,
    volume: f32,
    points: Vec<AutoPoint>,
}

struct DemoClip {
    id: u64,
    track: usize,
    start: f32,
    len: f32,
    name: String,
    notes: Vec<Note>,
    peaks: Vec<[f32; 2]>,
}

pub struct ArrangeDemo {
    view: TimelineView,
    loop_range: (f32, f32),
    loop_on: bool,
    playhead: f32,
    tracks: Vec<DemoTrack>,
    clips: Vec<DemoClip>,
    selected: Vec<u64>,
    tool: TimelineTool,
    next: u64,
    roll: Vec<Note>,
}

fn melody(seed: u8) -> Vec<Note> {
    (0..16).map(|i| Note { key: 60 + ((i * 5 + seed as usize * 3) % 12) as u8, start: i as f32 * 0.5, len: 0.45, velocity: 0.5 + 0.5 * ((i * 7 % 5) as f32 / 4.0) }).collect()
}

fn peaks(n: usize) -> Vec<[f32; 2]> {
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let a = (0.25 + 0.6 * (t * 37.0).sin().abs()) * (1.0 - (t * 4.0).fract() * 0.6);
            [-a, a * 0.9]
        })
        .collect()
}

impl Default for ArrangeDemo {
    fn default() -> Self {
        let tracks = vec![
            ("Drums", Color32::from_rgb(104, 118, 255), Icon::Drum),
            ("Bass", Color32::from_rgb(255, 152, 54), Icon::Keys),
            ("Keys", Color32::from_rgb(90, 220, 150), Icon::Keys),
            ("Vocal", Color32::from_rgb(236, 120, 226), Icon::Waveform),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (n, c, icon))| DemoTrack {
            name: n.into(),
            color: c,
            icon,
            mute: false,
            solo: false,
            arm: i == 3,
            auto: i == 2,
            volume: -3.0 * i as f32,
            points: vec![AutoPoint { beat: 0.0, value: 0.2 }, AutoPoint { beat: 8.0, value: 0.8 }, AutoPoint { beat: 24.0, value: 0.6 }],
        })
        .collect();
        let mut clips = Vec::new();
        let mut id = 1;
        for (t, starts) in [(0, vec![0.0, 16.0]), (1, vec![0.0, 16.0]), (2, vec![8.0]), (3, vec![4.0, 20.0])] {
            for s in starts {
                clips.push(DemoClip { id, track: t, start: s, len: if t == 3 { 12.0 } else { 16.0 }, name: format!("Clip {id}"), notes: if t == 3 { vec![] } else { melody(id as u8) }, peaks: if t == 3 { peaks(400) } else { vec![] } });
                id += 1;
            }
        }
        Self { view: TimelineView { px_per_beat: 30.0, ..Default::default() }, loop_range: (8.0, 24.0), loop_on: true, playhead: 0.0, tracks, clips, selected: vec![3], tool: TimelineTool::Pointer, next: id, roll: melody(3) }
    }
}

impl ArrangeDemo {
    pub fn show(&mut self, ui: &mut egui::Ui, t: f32) {
        self.playhead = (t * 2.0) % 32.0;
        let header_w = 230.0;
        Chassis::new().margin(20).radius(30.0).show(ui, |ui| {
            ui.set_max_width(1360.0);
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(Vec2::new(header_w, 34.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.set_min_size(Vec2::new(header_w, 34.0));
                    for (tool, icon) in [(TimelineTool::Pointer, Icon::ArrowRight), (TimelineTool::Pencil, Icon::Pencil), (TimelineTool::Scissors, Icon::Scissors)] {
                        let mut on = self.tool == tool;
                        if ui.add(IconButton::toggle(&mut on, icon).diameter(28.0)).clicked() {
                            self.tool = tool;
                        }
                    }
                    ui.add(IconButton::new(Icon::Magnet).diameter(24.0).ghost());
                });
                let markers = [(0.0, "Intro"), (16.0, "Chorus")];
                let (_, ev) = Ruler::new(&mut self.view).playhead(self.playhead).loop_range(&mut self.loop_range, self.loop_on).markers(&markers).show(ui);
                if ev == Some(RulerEvent::ToggleLoop) {
                    self.loop_on = !self.loop_on;
                }
            });
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                ui.vertical(|ui| {
                    for (i, tr) in self.tracks.iter_mut().enumerate() {
                        TrackHeader::new(&mut tr.name, &mut tr.mute, &mut tr.solo)
                            .color(tr.color)
                            .icon(tr.icon)
                            .arm(&mut tr.arm)
                            .automation(&mut tr.auto)
                            .volume(&mut tr.volume)
                            .level(((t * 3.0 + i as f32).sin() * 0.3 + 0.55).clamp(0.0, 1.0))
                            .selected(i == 1)
                            .size(Vec2::new(header_w, 60.0))
                            .show(ui);
                        if tr.auto {
                            let (r, _) = ui.allocate_exact_size(Vec2::new(header_w, 46.0), egui::Sense::hover());
                            ui.painter().text(r.left_center() + Vec2::new(36.0, 0.0), egui::Align2::LEFT_CENTER, "Volume", egui::FontId::proportional(12.0), Accent::GREEN);
                        }
                    }
                });
                let colors: Vec<Color32> = self.tracks.iter().map(|t| t.color).collect();
                let mut lanes: Vec<Lane> = Vec::new();
                let mut lane_of = Vec::new();
                for (i, tr) in self.tracks.iter_mut().enumerate() {
                    lane_of.push(lanes.len());
                    lanes.push(Lane::clips(60.0, tr.color).selected(i == 1));
                    if tr.auto {
                        lanes.push(Lane::automation(46.0, &mut tr.points, "Volume", Accent::GREEN, 0.5));
                    }
                }
                let clips: Vec<TimelineClip> = self
                    .clips
                    .iter()
                    .map(|c| TimelineClip {
                        id: c.id,
                        lane: lane_of[c.track],
                        start: c.start,
                        len: c.len,
                        name: &c.name,
                        color: colors[c.track],
                        muted: false,
                        selected: self.selected.contains(&c.id),
                        content: if c.peaks.is_empty() { ClipContent::Notes(&c.notes) } else { ClipContent::Peaks { peaks: &c.peaks, beats_per_peak: c.len / c.peaks.len() as f32, offset: 0.0 } },
                    })
                    .collect();
                let (_, events) = Timeline::new(&mut self.view, &mut lanes, &clips).playhead(self.playhead).loop_range(self.loop_on.then_some(self.loop_range)).tool(self.tool).height(330.0).show(ui);
                drop(lanes);
                for e in events {
                    match e {
                        TimelineEvent::Select { id, additive } => {
                            if !additive {
                                self.selected.clear();
                            }
                            self.selected.push(id);
                        }
                        TimelineEvent::ClearSelection => self.selected.clear(),
                        TimelineEvent::Move { id, start, lane } => {
                            if let Some(track) = lane_of.iter().position(|l| *l == lane) {
                                if let Some(c) = self.clips.iter_mut().find(|c| c.id == id) {
                                    c.start = start;
                                    c.track = track;
                                }
                            }
                        }
                        TimelineEvent::Resize { id, start, len } => {
                            if let Some(c) = self.clips.iter_mut().find(|c| c.id == id) {
                                c.start = start;
                                c.len = len;
                            }
                        }
                        TimelineEvent::Create { lane, start, len } => {
                            if let Some(track) = lane_of.iter().position(|l| *l == lane) {
                                self.clips.push(DemoClip { id: self.next, track, start, len, name: format!("Clip {}", self.next), notes: vec![], peaks: vec![] });
                                self.next += 1;
                            }
                        }
                        TimelineEvent::Split { id, beat } => {
                            if let Some(c) = self.clips.iter_mut().find(|c| c.id == id) {
                                let right = DemoClip { id: self.next, track: c.track, start: beat, len: c.start + c.len - beat, name: c.name.clone(), notes: vec![], peaks: c.peaks.clone() };
                                c.len = beat - c.start;
                                self.clips.push(right);
                                self.next += 1;
                            }
                        }
                        _ => {}
                    }
                }
            });
            ui.add_space(14.0);
            Module::new("PIANO ROLL").show(ui, |ui| {
                ui.add(PianoRoll::new(&mut self.roll).size(Vec2::new(1280.0, 190.0)).beats(8.0).snap(0.25).playhead(self.playhead % 8.0));
                ui.add(VelocityLane::new(&mut self.roll).size(Vec2::new(1280.0, 60.0)).beats(8.0));
            });
        });
    }
}

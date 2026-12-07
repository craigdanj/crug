//! Headless interaction tests: drive widgets with synthetic pointer input.

use crug::prelude::*;
use egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};

fn input(events: Vec<Event>) -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0))),
        events,
        ..Default::default()
    }
}

fn press(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
}

/// Runs `frames` (one Vec<Event> per frame), returning the rect of the widget each frame.
fn drive(mut ui_fn: impl FnMut(&mut egui::Ui) -> egui::Response, frames: Vec<Vec<Event>>) -> Rect {
    let ctx = Context::default();
    let mut rect = Rect::NOTHING;
    for ev in frames {
        ctx.run_ui(input(ev), |ui| rect = ui_fn(ui).rect).textures_delta.clear();
    }
    rect
}

#[test]
fn knob_drag_up_increases_value() {
    let mut v = 0.0f32;
    // first, find where the knob lands
    let r = drive(|ui| ui.add(Knob::new(&mut 0.0, 0.0..=1.0)), vec![vec![]]);
    let c = r.center();
    drive(
        |ui| ui.add(Knob::new(&mut v, 0.0..=1.0)),
        vec![
            vec![Event::PointerMoved(c)],
            vec![press(c, true)],
            vec![Event::PointerMoved(c - Vec2::new(0.0, 20.0))],
            vec![Event::PointerMoved(c - Vec2::new(0.0, 60.0))],
            vec![press(c - Vec2::new(0.0, 60.0), false)],
        ],
    );
    assert!(v > 0.1, "value should increase when dragging up, got {v}");
    assert!(v <= 1.0);
}

#[test]
fn knob_double_click_resets() {
    let mut v = 0.9f32;
    let r = drive(|ui| ui.add(Knob::new(&mut 0.0, 0.0..=1.0)), vec![vec![]]);
    let c = r.center();
    let mut frames = vec![vec![Event::PointerMoved(c)]];
    for _ in 0..2 {
        frames.push(vec![press(c, true)]);
        frames.push(vec![press(c, false)]);
    }
    frames.push(vec![]);
    drive(|ui| ui.add(Knob::new(&mut v, 0.0..=1.0).default_value(0.25)), frames);
    assert!((v - 0.25).abs() < 1e-4, "double click should reset, got {v}");
}

#[test]
fn toggle_button_flips() {
    let mut on = false;
    let r = drive(|ui| ui.add(IconButton::new(Icon::Power)), vec![vec![]]);
    let c = r.center();
    drive(
        |ui| ui.add(IconButton::toggle(&mut on, Icon::Power)),
        vec![vec![Event::PointerMoved(c)], vec![press(c, true)], vec![press(c, false)], vec![]],
    );
    assert!(on);
}

#[test]
fn every_widget_renders_with_every_skin() {
    for theme in [Theme::skeuomorphic(), Theme::flat(), Theme::skeuomorphic().with_palette(Palette::daylight())] {
        let ctx = Context::default();
        crug::set_theme(&ctx, theme);
        let (mut a, mut b, mut on, mut on2, mut sel, mut tab) = (0.5f32, 30.0f32, true, false, 0usize, 0usize);
        let (mut lo, mut hi) = (40.0f32, 10_000.0f32);
        let mut bands = vec![Band::new(40.0, 0.6, 0.5, [Accent::BLUE, Accent::VIOLET])];
        let spec: Vec<f32> = (0..64).map(|i| (i as f32 * 0.3).sin().abs()).collect();
        for _ in 0..3 {
            let out = ctx.run_ui(input(vec![]), |ui| {
                Chassis::new().show(ui, |ui| {
                    ui.add(Analyzer::new().spectrum(&spec).bands(&mut bands).title("TEST"));
                    Module::new("MOD")
                        .header(|ui| {
                            ui.add(IconButton::toggle(&mut on, Icon::Power));
                        })
                        .show(ui, |ui| {
                            ui.add(Knob::new(&mut a, 0.0..=1.0).large().arc(true).end_dots(true).range_labels("0", "1"));
                            ui.add(Fader::new(&mut a, 0.0..=1.0).meter(0.4));
                            ui.add(Fader::new(&mut a, 0.0..=1.0).horizontal());
                            ui.add(ValueDisplay::value(&mut b, 8.0..=500.0).scale(Scale::Log).unit("Hz").tabs(&["A", "B"], &mut tab));
                            ui.add(Selector::new(&mut sel, &["X", "Y"]).icons(&[Icon::Tube, Icon::Tape]));
                            ui.add(Scope::new(&spec));
                            ui.add(Meter::new(0.7).peak(0.8).segments(10));
                            ui.add(FilterRange::new(&mut lo, &mut hi));
                            ui.add(PillButton::toggle("BYPASS", &mut on2));
                            PresetBar::new("Init").show(ui);
                        });
                });
            });
            let mut out = out;
            out.textures_delta.clear();
        }
    }
}

// ---------------------------------------------------------------------------
// Arrangement widgets
// ---------------------------------------------------------------------------

use crug::{AutoPoint, ClipContent, Note, Lane, Ruler, RulerEvent, Timeline, TimelineClip, TimelineEvent, TimelineView, TrackHeader, VelocityLane};

/// Run a timeline with two clip lanes and one clip at beat 0 (lane 0) for
/// `frames`, returning every event it reported.
fn drive_timeline(view: &mut TimelineView, frames: Vec<Vec<Event>>) -> Vec<TimelineEvent> {
    let ctx = Context::default();
    let mut all = Vec::new();
    for ev in frames {
        frame(&ctx, ev, |ui| {
            let mut lanes = vec![Lane::clips(60.0, Accent::BLUE), Lane::clips(60.0, Accent::ORANGE)];
            let clips = [TimelineClip { id: 7, lane: 0, start: 0.0, len: 4.0, name: "c", color: Accent::BLUE, muted: false, selected: false, content: ClipContent::None }];
            let (_, events) = Timeline::new(view, &mut lanes, &clips).show(ui);
            all.extend(events);
        });
    }
    all
}

/// One frame with `events`, discarding the paint output.
fn frame(ctx: &Context, events: Vec<Event>, mut f: impl FnMut(&mut egui::Ui)) {
    ctx.run_ui(input(events), |ui| f(ui)).textures_delta.clear();
}

fn timeline_view() -> TimelineView {
    TimelineView { start: 0.0, px_per_beat: 20.0, beats_per_bar: 4, snap: 1.0 }
}

#[test]
fn timeline_drag_moves_clip_on_the_grid_and_across_lanes() {
    let mut view = timeline_view();
    // the timeline fills the 800x600 screen from the origin
    let grab = Pos2::new(30.0, 30.0);
    let to = grab + Vec2::new(41.0, 60.0); // +2.05 beats, one lane down
    let events = drive_timeline(
        &mut view,
        vec![vec![Event::PointerMoved(grab)], vec![press(grab, true)], vec![Event::PointerMoved(grab + Vec2::new(10.0, 0.0))], vec![Event::PointerMoved(to)], vec![press(to, false)], vec![]],
    );
    let last_move = events.iter().rev().find_map(|e| match e {
        TimelineEvent::Move { id, start, lane } => Some((*id, *start, *lane)),
        _ => None,
    });
    assert_eq!(last_move, Some((7, 2.0, 1)), "events: {events:?}");
    assert!(events.contains(&TimelineEvent::DragFinished));
}

#[test]
fn timeline_double_click_on_empty_lane_creates_a_bar() {
    let mut view = timeline_view();
    let p = Pos2::new(20.0 * 9.5, 90.0); // beat 9.5, lane 1
    let mut frames = vec![vec![Event::PointerMoved(p)]];
    for _ in 0..2 {
        frames.push(vec![press(p, true)]);
        frames.push(vec![press(p, false)]);
    }
    frames.push(vec![]);
    let events = drive_timeline(&mut view, frames);
    assert!(events.contains(&TimelineEvent::Create { lane: 1, start: 8.0, len: 4.0 }), "events: {events:?}");
}

#[test]
fn timeline_ctrl_wheel_zoom_keeps_the_pointer_beat() {
    let mut view = timeline_view();
    view.start = 4.0;
    let left = 0.0;
    let x = 300.0;
    let before = view.beat_of(left, x);
    view.zoom_around(left, x, 2.0);
    assert!((view.beat_of(left, x) - before).abs() < 1e-3);
    assert_eq!(view.px_per_beat, 40.0);
}

#[test]
fn automation_double_click_adds_a_point() {
    let ctx = Context::default();
    let mut points = vec![AutoPoint { beat: 0.0, value: 0.5 }];
    let mut view = timeline_view();
    let p = Pos2::new(20.0 * 6.2, 10.0); // near the top of the lane: high value
    let mut frames = vec![vec![Event::PointerMoved(p)]];
    for _ in 0..2 {
        frames.push(vec![press(p, true)]);
        frames.push(vec![press(p, false)]);
    }
    frames.push(vec![]);
    for ev in frames {
        frame(&ctx, ev, |ui| {
            let mut lanes = vec![Lane::automation(60.0, &mut points, "Volume", Accent::GREEN, 0.5)];
            Timeline::new(&mut view, &mut lanes, &[]).show(ui);
        });
    }
    assert_eq!(points.len(), 2, "{points:?}");
    assert_eq!(points[1].beat, 6.0);
    assert!(points[1].value > 0.8);
}

#[test]
fn automation_value_interpolates() {
    let pts = [AutoPoint { beat: 0.0, value: 0.0 }, AutoPoint { beat: 4.0, value: 1.0 }];
    assert_eq!(crug::automation_value(&pts, -1.0, 0.3), 0.0);
    assert!((crug::automation_value(&pts, 1.0, 0.3) - 0.25).abs() < 1e-6);
    assert_eq!(crug::automation_value(&pts, 9.0, 0.3), 1.0);
    assert_eq!(crug::automation_value(&[], 2.0, 0.3), 0.3);
}

#[test]
fn ruler_click_seeks_and_loop_strip_draws_a_loop() {
    let ctx = Context::default();
    let mut view = timeline_view();
    let mut range = (0.0f32, 4.0f32);
    let mut events = Vec::new();
    // bottom half: seek to beat 10
    let seek = Pos2::new(200.0, 28.0);
    // top strip: drag from beat 12 to beat 16
    let a = Pos2::new(240.0, 5.0);
    let b = Pos2::new(320.0, 5.0);
    for ev in [vec![Event::PointerMoved(seek)], vec![press(seek, true)], vec![press(seek, false)], vec![Event::PointerMoved(a)], vec![press(a, true)], vec![Event::PointerMoved(a + Vec2::new(10.0, 0.0))], vec![Event::PointerMoved(b)], vec![press(b, false)], vec![]] {
        frame(&ctx, ev, |ui| {
            let (_, e) = Ruler::new(&mut view).loop_range(&mut range, true).show(ui);
            events.extend(e);
        });
    }
    assert!(events.contains(&RulerEvent::Seek(10.0)), "{events:?}");
    assert!(events.contains(&RulerEvent::LoopChanged));
    assert_eq!(range, (12.0, 16.0));
}

#[test]
fn track_header_latches_toggle() {
    let ctx = Context::default();
    let (mut name, mut mute, mut solo, mut arm) = ("Bass".to_string(), false, false, false);
    let mut rect = egui::Rect::NOTHING;
    frame(&ctx, vec![], |ui| rect = TrackHeader::new(&mut name, &mut mute, &mut solo).arm(&mut arm).show(ui).response.rect);
    // chips start 32 pt in, below the 20 pt name row: M, S, R are 25 pt apart
    let m = Pos2::new(rect.left() + 32.0 + 11.0, rect.top() + 4.0 + 20.0 + 3.0 + 8.0);
    let r = m + Vec2::new(50.0, 0.0);
    for ev in [vec![Event::PointerMoved(m)], vec![press(m, true)], vec![press(m, false)], vec![Event::PointerMoved(r)], vec![press(r, true)], vec![press(r, false)], vec![]] {
        frame(&ctx, ev, |ui| {
            TrackHeader::new(&mut name, &mut mute, &mut solo).arm(&mut arm).show(ui);
        });
    }
    assert!(mute && arm && !solo, "mute {mute} solo {solo} arm {arm}");
}

#[test]
fn velocity_lane_drag_sets_velocity() {
    let mut notes = vec![Note { key: 60, start: 1.0, len: 0.5, velocity: 0.2 }, Note { key: 62, start: 3.0, len: 0.5, velocity: 0.2 }];
    let r = drive(|ui| ui.add(VelocityLane::new(&mut notes.clone()).size(Vec2::new(444.0, 100.0)).beats(4.0)), vec![vec![]]);
    // grid: x from left+44 to right-2 over 4 beats = 99.5 px per beat
    let x1 = r.left() + 44.0 + 99.5;
    let top = Pos2::new(x1, r.top() + 10.0);
    drive(|ui| ui.add(VelocityLane::new(&mut notes).size(Vec2::new(444.0, 100.0)).beats(4.0)), vec![vec![Event::PointerMoved(top)], vec![press(top, true)], vec![press(top, false)], vec![]]);
    assert!(notes[0].velocity > 0.85, "{:?}", notes[0]);
    assert!((notes[1].velocity - 0.2).abs() < 1e-6, "the other note is untouched");
}

#[test]
fn compact_selector_still_steps() {
    let opts = ["1/16", "1/8", "1/4"];
    let mut sel = 0usize;
    let r = drive(|ui| ui.add(Selector::new(&mut 0, &opts).size(Vec2::new(96.0, 26.0))), vec![vec![]]);
    let right = Pos2::new(r.right() - 8.0, r.center().y);
    drive(|ui| ui.add(Selector::new(&mut sel, &opts).size(Vec2::new(96.0, 26.0))), vec![vec![Event::PointerMoved(right)], vec![press(right, true)], vec![press(right, false)], vec![]]);
    assert_eq!(sel, 1);
}

#[test]
fn arrangement_widgets_render_with_every_skin() {
    for theme in [Theme::skeuomorphic(), Theme::flat(), Theme::skeuomorphic().with_palette(Palette::daylight())] {
        let ctx = Context::default();
        crug::set_theme(&ctx, theme);
        let mut view = timeline_view();
        let mut range = (4.0f32, 8.0f32);
        let mut points = vec![AutoPoint { beat: 0.0, value: 0.2 }, AutoPoint { beat: 6.0, value: 0.9 }];
        let notes = vec![Note { key: 60, start: 0.0, len: 1.0, velocity: 0.8 }, Note { key: 67, start: 1.5, len: 0.5, velocity: 0.4 }];
        let peaks: Vec<[f32; 2]> = (0..200).map(|i| [-(i as f32 * 0.1).sin().abs(), (i as f32 * 0.1).sin().abs()]).collect();
        let (mut name, mut m, mut s, mut r, mut a, mut vol) = ("Track".to_string(), false, true, false, true, -6.0f32);
        let mut vel_notes = notes.clone();
        for _ in 0..3 {
            frame(&ctx, vec![], |ui| {
                Ruler::new(&mut view).playhead(3.0).loop_range(&mut range, true).markers(&[(0.0, "Intro")]).show(ui);
                TrackHeader::new(&mut name, &mut m, &mut s).arm(&mut r).automation(&mut a).volume(&mut vol).level(0.6).selected(true).show(ui);
                let mut lanes = vec![Lane::clips(60.0, Accent::BLUE).selected(true), Lane::automation(40.0, &mut points, "Volume", Accent::GREEN, 0.5), Lane::clips(60.0, Accent::ORANGE)];
                let clips = [
                    TimelineClip { id: 1, lane: 0, start: 0.0, len: 4.0, name: "notes", color: Accent::BLUE, muted: false, selected: true, content: ClipContent::Notes(&notes) },
                    TimelineClip { id: 2, lane: 2, start: 2.0, len: 6.0, name: "audio", color: Accent::ORANGE, muted: true, selected: false, content: ClipContent::Peaks { peaks: &peaks, beats_per_peak: 0.05, offset: 1.0 } },
                ];
                Timeline::new(&mut view, &mut lanes, &clips).playhead(3.0).loop_range(Some((4.0, 8.0))).recording(0, 4.0, 6.0).show(ui);
                ui.add(VelocityLane::new(&mut vel_notes).beats(4.0));
            });
        }
    }
}

fn param_frames(params: &mut [crug::Param], filter: &mut String, frames: Vec<Vec<Event>>) -> Vec<crug::ParamEdit> {
    let ctx = Context::default();
    let mut all = Vec::new();
    for ev in frames {
        ctx.run_ui(input(ev), |ui| {
            all.extend(crug::ParameterList::new(params).filter(filter).size(Vec2::new(300.0, 200.0)).show(ui));
        })
        .textures_delta
        .clear();
    }
    all
}

#[test]
fn parameter_list_drag_and_reset() {
    let mut params = vec![crug::Param::new(7, "Cutoff", 0.5).default_value(0.2), crug::Param::new(8, "Meter", 0.3).read_only(true)];
    let mut filter = String::new();
    // the first row sits under the filter box; its bar spans the middle of the row
    let y = 8.0 + 24.0 + 10.0;
    let at = Pos2::new(170.0, y);
    let edits = param_frames(
        &mut params,
        &mut filter,
        vec![
            vec![],
            vec![Event::PointerMoved(at)],
            vec![press(at, true)],
            vec![Event::PointerMoved(at + Vec2::new(10.0, 0.0))],
            vec![Event::PointerMoved(at + Vec2::new(40.0, 0.0))],
            vec![press(at + Vec2::new(40.0, 0.0), false)],
            vec![],
        ],
    );
    assert!(params[0].value > 0.5, "dragging right raises the value, got {}", params[0].value);
    assert_eq!(edits.first(), Some(&crug::ParamEdit::Begin(7)));
    assert_eq!(edits.last(), Some(&crug::ParamEdit::End(7)));
    assert!(edits.iter().any(|e| matches!(e, crug::ParamEdit::Set(7, _))));

    let mut frames = vec![vec![Event::PointerMoved(at)]];
    for _ in 0..2 {
        frames.push(vec![press(at, true)]);
        frames.push(vec![press(at, false)]);
    }
    frames.push(vec![]);
    param_frames(&mut params, &mut filter, frames);
    assert!((params[0].value - 0.2).abs() < 1e-4, "double click restores the default, got {}", params[0].value);
}

#[test]
fn parameter_list_filters_and_ignores_read_only() {
    let mut params = vec![crug::Param::new(1, "Attack", 0.5), crug::Param::new(2, "Output level", 0.4).read_only(true)];
    let mut filter = "output".to_string();
    // with the filter, the read-only row is the first one
    let at = Pos2::new(170.0, 8.0 + 24.0 + 10.0);
    let edits = param_frames(
        &mut params,
        &mut filter,
        vec![vec![], vec![Event::PointerMoved(at)], vec![press(at, true)], vec![Event::PointerMoved(at + Vec2::new(50.0, 0.0))], vec![press(at, false)]],
    );
    assert!(edits.is_empty(), "read-only rows can't be edited: {edits:?}");
    assert_eq!(params[1].value, 0.4);
    assert_eq!(params[0].value, 0.5);
}

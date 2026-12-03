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

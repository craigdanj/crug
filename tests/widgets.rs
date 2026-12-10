//! Tests for the extended widget set: maths, interaction and render smoke tests.

use crug::prelude::*;
use crug::*;
use egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};

fn input(events: Vec<Event>) -> RawInput {
    RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1400.0, 1000.0))), events, ..Default::default() }
}
fn press(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
}
fn run(ctx: &Context, ev: Vec<Event>, mut f: impl FnMut(&mut egui::Ui)) {
    ctx.run_ui(input(ev), |ui| f(ui)).textures_delta.clear();
}
fn click_at(pos: Pos2) -> Vec<Vec<Event>> {
    vec![vec![Event::PointerMoved(pos)], vec![press(pos, true)], vec![press(pos, false)], vec![]]
}

#[test]
fn eq_bell_peaks_at_its_gain() {
    let b = EqBand::new(FilterKind::Bell, 1000.0, 6.0, 1.0, Accent::BLUE);
    assert!((b.response_db(1000.0, 48_000.0) - 6.0).abs() < 0.05);
    assert!(b.response_db(50.0, 48_000.0).abs() < 0.2);
}

#[test]
fn eq_low_cut_attenuates_lows() {
    let b = EqBand::new(FilterKind::LowCut, 100.0, 0.0, 0.707, Accent::BLUE);
    assert!(b.response_db(25.0, 48_000.0) < -20.0);
    assert!(b.response_db(2000.0, 48_000.0).abs() < 0.1);
    let mut off = b.clone();
    off.enabled = false;
    assert_eq!(off.response_db(25.0, 48_000.0), 0.0);
}

#[test]
fn shelves_reach_their_gain() {
    let lo = EqBand::new(FilterKind::LowShelf, 200.0, 6.0, 0.707, Accent::BLUE);
    let hi = EqBand::new(FilterKind::HighShelf, 2000.0, -6.0, 0.707, Accent::BLUE);
    assert!((lo.response_db(20.0, 48_000.0) - 6.0).abs() < 0.3);
    assert!((hi.response_db(18_000.0, 48_000.0) + 6.0).abs() < 0.3);
}

#[test]
fn compressor_curve_math() {
    assert_eq!(compressor_gain(-30.0, -20.0, 4.0, 0.0), -30.0);
    assert!((compressor_gain(-8.0, -20.0, 4.0, 0.0) - -17.0).abs() < 1e-4);
    // soft knee is continuous at its edges
    let k = 6.0;
    let a = compressor_gain(-23.0001, -20.0, 4.0, k);
    let b = compressor_gain(-22.9999, -20.0, 4.0, k);
    assert!((a - b).abs() < 1e-2);
}

#[test]
fn lfo_shapes_are_bounded() {
    for s in LfoShape::ALL {
        for i in 0..200 {
            let v = s.eval(i as f32 / 37.0);
            assert!((-1.0001..=1.0001).contains(&v), "{s:?} -> {v}");
        }
    }
    assert!((LfoShape::Triangle.eval(0.25) - 1.0).abs() < 1e-5);
    assert!((LfoShape::Triangle.eval(0.75) + 1.0).abs() < 1e-5);
}

#[test]
fn vu_ballistics_converge() {
    let mut vu = VuBallistics::default();
    for _ in 0..200 {
        vu.update(0.0, 1.0 / 60.0);
    }
    assert!(vu.value_db.abs() < 0.1);
}

#[test]
fn note_names() {
    assert_eq!(note_name(60), "C4");
    assert_eq!(note_name(69), "A4");
    assert!(is_black(61) && !is_black(60));
}

#[test]
fn segmented_click_selects() {
    let ctx = Context::default();
    let mut sel = 0usize;
    let mut rect = Rect::NOTHING;
    run(&ctx, vec![], |ui| rect = ui.add(Segmented::new(&mut sel, &["A", "B"])).rect);
    let target = Pos2::new(rect.right() - 10.0, rect.center().y);
    for ev in click_at(target) {
        run(&ctx, ev, |ui| {
            ui.add(Segmented::new(&mut sel, &["A", "B"]));
        });
    }
    assert_eq!(sel, 1);
}

#[test]
fn step_sequencer_click_toggles() {
    let ctx = Context::default();
    let mut rows = vec![vec![0.0f32; 8]];
    let mut rect = Rect::NOTHING;
    run(&ctx, vec![], |ui| rect = ui.add(StepSequencer::new(&mut rows)).rect);
    let first = rect.min + Vec2::new(6.0 + 12.0, 6.0 + 13.0);
    for ev in click_at(first) {
        run(&ctx, ev, |ui| {
            ui.add(StepSequencer::new(&mut rows));
        });
    }
    assert!(rows[0][0] > 0.0, "first step should be on: {:?}", rows[0]);
    assert!(rows[0][1..].iter().all(|v| *v == 0.0));
}

#[test]
fn piano_roll_double_click_adds_note() {
    let ctx = Context::default();
    let mut notes: Vec<Note> = vec![];
    let mut rect = Rect::NOTHING;
    run(&ctx, vec![], |ui| rect = ui.add(PianoRoll::new(&mut notes)).rect);
    let p = rect.center();
    let mut frames = vec![vec![Event::PointerMoved(p)]];
    for _ in 0..2 {
        frames.push(vec![press(p, true)]);
        frames.push(vec![press(p, false)]);
    }
    frames.push(vec![]);
    for ev in frames {
        run(&ctx, ev, |ui| {
            ui.add(PianoRoll::new(&mut notes));
        });
    }
    assert_eq!(notes.len(), 1);
}

#[test]
fn keyboard_emits_note_on_and_off() {
    let ctx = Context::default();
    let mut rect = Rect::NOTHING;
    run(&ctx, vec![], |ui| rect = Keyboard::new(60..=72).show(ui).0.rect);
    // a white key near the bottom-left (C4)
    let p = Pos2::new(rect.left() + 10.0, rect.bottom() - 10.0);
    let mut all = vec![];
    for ev in click_at(p) {
        run(&ctx, ev, |ui| all.extend(Keyboard::new(60..=72).show(ui).1));
    }
    assert!(matches!(all.first(), Some(NoteEvent::On { note: 60, .. })), "{all:?}");
    assert!(all.iter().any(|e| matches!(e, NoteEvent::Off { note: 60 })), "{all:?}");
}

#[test]
fn every_new_widget_renders_with_every_skin() {
    for theme in [Theme::skeuomorphic(), Theme::flat(), Theme::skeuomorphic().with_palette(Palette::graphite()), Theme::vintage(), Theme::scifi()] {
        let ctx = Context::default();
        crug::set_theme(&ctx, theme);
        let (mut a, mut b, mut c, mut d) = (0.5f32, 0.2f32, -18.0f32, 4.0f32);
        let (mut i0, mut i1, mut on) = (0usize, 0usize, true);
        let mut mb = vec![MbBand::new(vec![0.5; 8], 0.6, [Accent::BLUE, Accent::VIOLET])];
        let mut ring = vec![RingSegment::new(0.1, 0.3, Accent::PINK)];
        let mut eq = vec![EqBand::new(FilterKind::Bell, 1000.0, 3.0, 1.0, Accent::BLUE)];
        let mut env = Adsr::default();
        let mut rows = vec![vec![0.5f32; 8]; 2];
        let mut mm = vec![vec![0.3f32; 3]; 2];
        let mut notes = vec![Note { key: 60, start: 0.0, len: 1.0, velocity: 0.8 }];
        let mut sel = Some((0.1, 0.4));
        let mut tr = Transport::default();
        let mut ch = Channel::new("Ch", Accent::BLUE);
        let wave: Vec<f32> = (0..2000).map(|i| (i as f32 * 0.05).sin()).collect();
        let lr: Vec<(f32, f32)> = (0..50).map(|i| ((i as f32).sin(), (i as f32).cos())).collect();
        for _ in 0..3 {
            run(&ctx, vec![], |ui| {
                egui::ScrollArea::both().show(ui, |ui| {
                    ui.add(Segmented::new(&mut i0, &["x", "y"]));
                    ui.add(ToggleChip::new(&mut on, "S"));
                    ui.add(RailSelector::new(&mut i1, &["A", "B", "C"]).bend(10.0));
                    ui.add(Switch::new(&mut on));
                    ui.add(Led::new(0.7));
                    ui.add(Knob::new(&mut a, 0.0..=1.0).led_ring(true).ticks(9).arc(true).value_inside("Hz"));
                    ui.add(MacroRing::new(&mut ring).center_value(&mut b).diameter(200.0));
                    ui.add(Multiband::new(&mut mb).size(Vec2::new(300.0, 120.0)));
                    ui.add(CompressorCurve::new(&mut c, &mut d).input_level(-10.0));
                    ui.add(Meter::gain_reduction(6.0, 18.0));
                    ui.add(LevelFader::new(&mut a, -56.0..=0.0).levels(-12.0, -14.0).label("in"));
                    ui.add(VuMeter::new(-3.0).peak(true));
                    ui.add(CorrelationMeter::new(0.4));
                    ui.add(Goniometer::new(&lr));
                    ui.add(Tuner::new(Some(441.0)));
                    ui.add(EqEditor::new(&mut eq));
                    ui.add(EnvelopeEditor::new(&mut env));
                    ui.add(XyPad::new(&mut a, &mut b).labels("X", "Y"));
                    ui.add(LfoDisplay::new(LfoShape::Triangle, 0.3));
                    ui.add(StepSequencer::new(&mut rows).playhead(2));
                    DrumPads::new(2, 2).labels(&["a", "b", "c", "d"]).show(ui);
                    ui.add(ModMatrix::new(&mut mm, &["s1", "s2"], &["d1", "d2", "d3"]));
                    Keyboard::new(48..=60).held(&[50]).scale(0, &[0, 4, 7]).show(ui);
                    ui.add(Wheel::pitch(&mut b));
                    ui.add(PianoRoll::new(&mut notes).playhead(0.5));
                    ui.add(WaveformView::new(&wave).selection(&mut sel).playhead(0.3).duration(2.0));
                    TransportBar::new(&mut tr).show(ui);
                    ui.add(NumberBox::new(&mut d, 1.0..=20.0).label("R"));
                    ui.add(RangeSlider::new(&mut a, &mut b, 0.0..=1.0));
                    ChannelStrip::new(&mut ch).show(ui);
                    let frames: Vec<Vec<f32>> = (0..8).map(|f| (0..64).map(|i| ((i as f32 * 0.1) * (1.0 + f as f32)).sin()).collect()).collect();
                    let mut pos = 0.4;
                    ui.add(WavetableView::new(&frames, &mut pos).live(0.6).label("Test"));
                    ui.add(Knob::new(&mut a, 0.0..=1.0).modulation(-0.2, 0.3).mod_live(0.7));
                    ui.add(Selector::new(&mut i0, &["One", "Two"]).caption("TABLE"));
                });
            });
        }
    }
}

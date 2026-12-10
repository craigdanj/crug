# crug

**Skinnable [egui](https://github.com/emilk/egui) controls for audio software**: plugins, synths, mixers and DAW tools.

![Plugin front panel built with crug](docs/plugin.png)

crug separates **behaviour** from **appearance**. Widgets handle input, value mapping and layout. A `Skin` draws them. If you swap the skin, every control is restyled; if you swap the `Palette`, every colour changes. The default skin is **skeuomorphic**: soft-machined pods, sculpted knobs with glowing pointers and backlit glass displays.

```bash
cargo run --example showcase                                   # plugin front panel
cargo run --example showcase -- --page dynamics --palette graphite
cargo run --example showcase -- --page synth     # also: mixer, editors, arrange, gallery
cargo run --example showcase -- --skin flat
cargo run --example showcase -- --skin vintage --page console
cargo run --example showcase -- --skin sci-fi --page reverb
cargo test
```

## Quick start

```rust
use crug::prelude::*;

// once (e.g. at startup) — optional, this is the default
crug::set_theme(ctx, Theme::skeuomorphic());

Module::new("SUB 1")
    .header(|ui| {
        ui.add(IconButton::toggle(&mut state.on, Icon::Power).accent(Accent::BLUE));
        ui.add(IconButton::toggle(&mut state.solo, Icon::Headphones));
    })
    .show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.add(Knob::new(&mut state.gain, -60.0..=12.0)
                .large()
                .label("GAIN")
                .range_labels("-60", "+12")
                .default_value(0.0));
            ui.add(ValueDisplay::value(&mut state.freq, 8.0..=500.0)
                .scale(Scale::Log)
                .unit("Hz")
                .tabs(&["FREQ", "NOTE"], &mut state.mode));
        });
    });
```

## Components

![Dynamics page](docs/dynamics.png)

### Continuous controls
| Widget | Notes |
|---|---|
| `Knob` | Large, medium and small sizes; value arc, bipolar mode, end dots, **tick ring**, **LED ring**, **modulation span + live dot**, value printed **on the cap**, range labels. Drag (Shift for fine), wheel, double-click to reset, arrow keys |
| `Fader` | Vertical or horizontal, with an optional meter in the slot. Relative drag |
| `LevelFader` | Stereo striped meter, gain fader between the bars, dB scale on either side and a value tag (the "in / out" columns) |
| `MacroRing` | Large centre knob inside a ring of independently draggable coloured spans (macro and modulation ranges) |
| `RangeSlider` | Two-thumb min/max slider |
| `NumberBox` | Scrub-to-edit numeric field; double-click to type |
| `Wheel` | Pitch wheel (springs back) and mod wheel |

### Switches
| Widget | Notes |
|---|---|
| `IconButton`, `PillButton` | Round icon buttons and text pills, toggle or momentary (`"FX\nONLY"` works) |
| `Segmented` | Two-or-more-way text switch ("thick / punch") |
| `ToggleChip` | Small square S / M / R latches |
| `RailSelector` | Vertical rail with stops, optionally bowed into an arc (MID / SIDE / STEREO / M+S, TAPE / TUBE / TRANSFO, ON / OFF) |
| `Selector` | `‹ icon ›` stepper on a backlit display; a single-line toolbar layout when under 34 pt tall |
| `Switch` | Slide switch for a boolean |
| `Led` | Indicator LED |

### Metering
| Widget | Notes |
|---|---|
| `Meter` | Gradient or LED-segment meter with peak hold; `Meter::gain_reduction` fills from the top |
| `VuMeter` + `VuBallistics` | Analogue needle meter with correct 300 ms ballistics |
| `CorrelationMeter` | −1…+1 phase correlation |
| `Goniometer` | Stereo vectorscope |
| `Tuner` | Note name and ±50 cent strip |
| `Analyzer` | Spectrum screen with draggable bell `Band`s |
| `Multiband` | Per-band bar graphs with draggable threshold lines and badges |
| `Scope`, `ValueDisplay` | Backlit waveform display and LCD readouts with mode tabs |

### Editors
| Widget | Notes |
|---|---|
| `EqEditor` | Parametric EQ with real RBJ biquad responses (bell, shelves, cuts, notch). Drag nodes, scroll for Q, double-click to bypass |
| `CompressorCurve` | Soft-knee transfer curve; drag the threshold, scroll for ratio, live input dot |
| `EnvelopeEditor` | ADSR with draggable points |
| `LfoDisplay` | Sine / triangle / saw / ramp / square / S&H with a live phase dot |
| `XyPad` | 2-D controller |
| `FilterRange` | Compact HP/LP strip |
| `WaveformView` | Min/max + RMS waveform, selection, playhead, zoom (Ctrl/⌘ + wheel) and scroll |
| `WavetableView` | 3-D stacked wavetable frames with live scan position |

### Sequencing and instruments
| Widget | Notes |
|---|---|
| `StepSequencer` | Rows × steps with velocity; click to toggle, drag to paint, scroll for velocity, playhead |
| `DrumPads` | Velocity-sensitive pads that return hits; can be lit from playback |
| `ModMatrix` | Sources × destinations bipolar amounts |
| `Keyboard` | Playable piano that returns `NoteEvent`s; glissando, velocity, held notes, scale highlighting |
| `PianoRoll` | Add, move, resize and delete notes; snap, pitch scroll, playhead |

### Arrangement (DAW)
| Widget | Notes |
|---|---|
| `TimelineView` | Shared scroll / zoom / snap state; one view drives a ruler and a timeline so they line up |
| `Ruler` | Bars and beats, markers, loop strip (draw / move / resize, double-click toggles), click or drag to seek |
| `Timeline` | Clip lanes and automation lanes under one grid. Move (across lanes), trim, Alt-drag duplicate, split (Alt-click or scissors), pencil, marquee, MIDI and audio previews, recording overlay. Reports `TimelineEvent`s; your model stays yours |
| `TrackHeader` | Colour tab, icon, rename on double-click, M / S / R / A latches, volume slider, meter |
| `VelocityLane` | Velocity stalks under a `PianoRoll`; drag to draw |
| `ParameterList` | Filterable rows of name, value bar and readout; for hosted plug-ins and other devices with many parameters. Reports `ParamEdit` begin / set / end gestures |

```rust
let mut lanes = vec![Lane::clips(60.0, Accent::BLUE), Lane::automation(46.0, &mut points, "Volume", Accent::GREEN, 0.5)];
let (_, events) = Timeline::new(&mut view, &mut lanes, &clips).playhead(beat).show(ui);
for e in events {
    match e {
        TimelineEvent::Move { id, start, lane } => { /* move clip `id` */ }
        TimelineEvent::Create { lane, start, len } => { /* new clip */ }
        _ => {}
    }
}
```

![Arrange page](docs/arrange.png)

### Layout and transport
| Widget | Notes |
|---|---|
| `Chassis`, `Module` | Device body and raised module pods with title and header controls |
| `TransportBar` | Rewind / stop / play / record / forward / loop / metronome, bar.beat.tick display, BPM and tap tempo |
| `ChannelStrip` | Sends, pan, M/S/R, meter-fader and name: a whole mixer channel. `inline_sends(true)` for compact mixers |
| `PresetBar`, `caption`, `paint_surface` | |

The icon set is `Icon::{Power, Phase, Headphones, Mute, Chevron*, Arrow*, Upload, Download, Gear, Plus, Minus, Close, Play, Stop, Record, Loop, Rewind, FastForward, Metronome, Tube, Tape, Diode, Sine, Saw, Square, Link, Waveform, Keys, Drum, Automation, Scissors, Magnet, Pencil, Folder, Sliders, Trash, Copy, Undo, Redo}`.

Helpers: `compressor_gain`, `EqBand::response_db`, `LfoShape::eval`, `note_name`, `is_black`, `format_hz`, `automation_value`.

| Synth | Mixer | Editors |
|---|---|---|
| ![](docs/synth.png) | ![](docs/mixer.png) | ![](docs/editors.png) |

## Skins

![Skins and palettes](docs/gallery.png)

```rust
crug::set_theme(ctx, Theme::skeuomorphic());                               // default
crug::set_theme(ctx, Theme::flat());                                       // minimal
crug::set_theme(ctx, Theme::vintage());                                    // valve console
crug::set_theme(ctx, Theme::scifi());                                      // deep-space panel
crug::set_theme(ctx, Theme::skeuomorphic().with_palette(Palette::graphite())); // re-colour (also amber, daylight)

// one panel in a different theme
crug::with_theme(ui, Theme::flat(), |ui| { /* … */ });
```

`SkeuoSkin` has fields you can adjust (`shadow_strength`, `glow_strength`, `highlight_strength`):

```rust
Theme::skeuomorphic().with_skin(crug::skin::SkeuoSkin { glow_strength: 0.4, ..Default::default() })
```

### Vintage

![The vintage skin](docs/vintage.png)

`Theme::vintage()` is a valve mastering console: brushed gunmetal panels held on by brass screws, walnut end cheeks, knurled bakelite knobs, chrome bat-handle toggles, chrome-capped faders, jewel pilot lamps and cream backlit VU meters, all lit in amber. It comes with its own palette (`Palette::vintage()`), and `VintageSkin` has fields you can adjust:

```rust
Theme::vintage().with_skin(crug::skin::VintageSkin { metal_caps: true, cheeks: false, ..Default::default() })
```

Knobs come in three machined styles: pick one per knob with `Knob::style(KnobStyle::Black | Silver | Brass)`. Toggles are drawn from photographs of a real nickel bat-handle switch and the end cheeks from walnut veneer (`photo_toggles: false` / `photo_wood: false` bring back the vector versions). The cheeks are `cheek_width` (44 pt) wide; `Chassis` adds that to its side margins automatically. `metal_caps` gives medium and large knobs spun-aluminium caps; leave it off if your knobs show their value inside the cap. Decorative artwork such as the tube grille in the screenshot belongs to the app (see `examples/showcase/console.rs`), not the skin.

### Sci-fi

![The sci-fi skin](docs/scifi.png)

`Theme::scifi()` is a deep-space instrument panel: navy glass cards with cobalt hairlines and lit title strips, knobs with fine tick rings and luminous value arcs, slim glowing fader rails with steel thumbs, segmented meters, scan-lined displays and haloed handles, all in cyan, teal and cobalt on void navy (`Palette::scifi()`). `SciFiSkin` has `glow_strength`, `max_radius` (how round panels may get) and `knob_ticks`:

```rust
Theme::scifi().with_skin(crug::skin::SciFiSkin { glow_strength: 0.5, knob_ticks: false, ..Default::default() })
```

The title strips come from `Skin::module_header`, which any skin can override. The 3D waterfall and polar orbit in the screenshot are app artwork (see `examples/showcase/reverb.rs`), not part of the skin.

### Bitmap artwork

Skins can mix in PNG artwork through `crug::sprite::Sprite`: embed the file with `include_bytes!`, and `paint` draws it into a rect (optionally rotated or tinted). It's decoded and uploaded once per context, with mipmaps so large art stays smooth when drawn small.

### Writing a skin

Implement `crug::skin::Skin`. Each widget sends the skin a small `*Look` struct (geometry, normalised value, accent colour, hover/active/focus state), and the skin paints it with an egui `Painter`.

Six methods are required: `surface`, `knob`, `fader`, `button`, `display` and `meter`. The rest (`handle`, `pad`, `key`, `segmented`, `rail`, `switch`, `vu_meter`, `led`, `glow`, `label_color`, `focus_ring`) have neutral defaults in `skin::basic`, so a minimal skin still draws every widget. Complex widgets such as the EQ, piano roll and mixer strip are built from these primitives, so a skin restyles them too. Methods you don't want to change can delegate to a built-in skin:

```rust
use crug::skin::*;

struct MySkin(SkeuoSkin);

impl Skin for MySkin {
    fn name(&self) -> &'static str { "mine" }
    fn knob(&self, p: &egui::Painter, k: &KnobLook, pal: &crug::Palette) {
        // completely custom knob…
    }
    // delegate the rest
    fn surface(&self, p: &egui::Painter, s: &SurfaceLook, pal: &crug::Palette) { self.0.surface(p, s, pal) }
    fn fader(&self, p: &egui::Painter, f: &FaderLook, pal: &crug::Palette) { self.0.fader(p, f, pal) }
    fn button(&self, p: &egui::Painter, b: &ButtonLook, pal: &crug::Palette) -> egui::Color32 { self.0.button(p, b, pal) }
    fn display(&self, p: &egui::Painter, d: &DisplayLook, pal: &crug::Palette) { self.0.display(p, d, pal) }
    fn meter(&self, p: &egui::Painter, m: &MeterLook, pal: &crug::Palette) { self.0.meter(p, m, pal) }
}
```

`crug::paint` contains the gradient, soft-shadow, glow and arc helpers that the built-in skins use. egui only draws flat colours, so gradients are built from vertex-coloured meshes.

## Typography

egui ships one light proportional face, so crug fakes bold headings by drawing the text several times. For proper weight, register your own font family and point `Typography` at it:

```rust
let mut t = crug::Theme::default();
t.typography.heading_family = egui::FontFamily::Name("Bold".into());
t.typography.faux_bold = false;
```

## Notes

* Targets **egui 0.38**.
* `Theme::apply_to_egui(ctx)` makes native egui popups, combo boxes and tooltips match the palette.
* Containers remember their size from the previous frame and request a discard when it changes, so backgrounds are always painted behind their children and never flash.

## Licence

MIT

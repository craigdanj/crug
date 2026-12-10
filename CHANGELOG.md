# Changelog

## 0.1.0 — unreleased

### Added — sci-fi skin
- `SciFiSkin`, `Palette::scifi` and `Theme::scifi`: a deep-space instrument panel with navy glass cards and cobalt hairlines, tick-ringed knobs with luminous value arcs, slim glowing fader rails with steel thumbs, segmented meters, scan-lined displays and a dark glass VU dial, lit in cyan, teal and cobalt. `glow_strength`, `max_radius` and `knob_ticks` can be adjusted. Its theme uses compact 15 pt module titles.
- `Skin::module_header`: decorate the title row of a titled `Module` (the sci-fi skin draws a lit strip with a hairline under it). Does nothing by default.
- Showcase: a Reverb page laid out for the sci-fi skin, with a 3D spectral waterfall and a draggable polar orbit, and a Sci-Fi choice for skin, palette and gallery.

### Added — vintage skin
- `VintageSkin`, `Palette::vintage` and `Theme::vintage`: a valve-console look with brushed gunmetal panels, brass screws, walnut end cheeks, knurled bakelite knobs, chrome bat-handle toggles and chrome-capped faders, jewel pilot lamps, incandescent lamp meters and cream backlit VU meters. `metal_caps` turns on spun-aluminium knob caps; `cheeks` and `screws` can be turned off.
- `Skin::switch` (`SwitchLook`) and `Skin::vu_meter` (`VuLook`), so skins can draw `Switch` and `VuMeter`. The defaults in `skin::basic` keep the previous look.
- `Switch` can be vertical: give it a tall size and it switches up for on. The vintage skin draws it as an up/down bat-handle toggle.
- `sprite` module: embed PNG artwork in a skin (`Sprite`), decoded once per context with mipmaps and drawn into any rect, optionally rotated or tinted. Adds a `png` dependency.
- The vintage skin draws its toggles from photographs of a nickel bat-handle switch (`TOGGLE_UP` / `TOGGLE_DOWN`), with a soft shadow on the panel; `photo_toggles: false` brings back the drawn lever.
- `KnobStyle` (`Knob::style`): ask the skin for a black, silver or brass knob. The vintage skin draws them in code: a scalloped grip or a chrome skirt with a knurled collar, around a spun-metal cap; grip and pointer turn with the value while the lighting stays put. Black is its default (`knob_style`); `KnobStyle::Default` there brings back the bakelite knob.
- `Skin::chassis_inset`: space a skin draws beside a `Chassis` (such as wooden cheeks); the chassis widens its side margins by it so the decoration never covers the contents.
- The vintage skin's end cheeks are now photographed walnut veneer (`WALNUT`, a mirrored-tiling `Sprite`) with a turned-edge shade and varnish sheen, 44 pt wide by default (`cheek_width`); `photo_wood: false` brings back the drawn grain. `Sprite::tiling` and `Sprite::fill_convex` support it.
- Showcase: a Console page laid out for the vintage skin, a Vintage choice for skin and palette, and a scrolling gallery.

### Added — for DAWs (built for Plektos)
- `TimelineView`: shared scroll/zoom/snap mapping between beats and screen space; Ctrl/⌘ + wheel zooms around the pointer, horizontal wheel scrolls.
- `Ruler`: bar/beat ruler with markers, a loop strip (draw, move and resize the loop; double-click toggles it) and click/drag seeking.
- `Timeline`: multi-lane arrangement with clip lanes and breakpoint automation lanes under one grid. Move clips (across lanes too), trim either edge, Alt-drag to duplicate, Alt-click or the scissors tool to split, pencil tool to draw clips, marquee selection, double-click to create/open, right-click context events. Clips show MIDI note or audio peak previews. Reports `TimelineEvent`s instead of owning data. `Timeline::recording` draws a growing take; `Timeline::height` bounds it.
- `AutoPoint` and `automation_value` for breakpoint curves.
- `TrackHeader`: colour tab, kind icon, double-click-to-rename name, M / S / R / A latches, inline volume slider and level meter.
- `VelocityLane`: drawable velocity stalks that line up under a `PianoRoll`.
- `ChannelStrip::inline_sends`: send knobs in one row for compact mixers.
- `Selector`: single-line toolbar layout below 34 pt tall (`‹ caption  value ›`).
- Icons: `Waveform`, `Keys`, `Drum`, `Automation`, `Scissors`, `Magnet`, `Pencil`, `Folder`, `Sliders`, `Trash`, `Copy`, `Undo`, `Redo`.
- Showcase page: Arrange.
- `ParameterList`: filterable rows of name, value bar and readout for devices with many parameters, such as hosted plug-ins. Drag (Shift for fine), click to jump, double-click for the default; read-only rows; reports `ParamEdit::{Begin, Set, End}` gestures; only visible rows are laid out.

### Fixed
- Knobs, faders and value displays no longer rewrite their value (and report `changed()`) on frames with no input. Round-tripping through the normalised position nudged values by float error every frame, most visibly on logarithmic knobs.

### Added — for synthesizers
- `WavetableView`: 3-D stacked-frame wavetable display with live position and drag/scroll to scan.
- `Knob::modulation(below, above)`, `Knob::mod_live(v)`, `Knob::mod_color(c)`: modulation span ring and live dot.
- `Selector::caption` and a text mode that shows the option name large when no icons are given.
- The prelude now exports every widget.

### Added — full audio component set
- Skin primitives with default implementations: `handle`, `pad`, `key`, `segmented`, `rail`, `led`, `glow`, `label_color`.
- Knob: tick ring, LED ring, value printed on the cap.
- Switches: `Segmented`, `ToggleChip`, `RailSelector`, `Switch`, `Led`.
- Dynamics: `MacroRing`, `Multiband`, `CompressorCurve`, `Meter::gain_reduction`.
- Metering: `LevelFader`, `VuMeter` + `VuBallistics`, `CorrelationMeter`, `Goniometer`, `Tuner`.
- Editors: `EqEditor` (RBJ biquads), `EnvelopeEditor`, `XyPad`, `LfoDisplay`, `WaveformView`.
- Instruments: `StepSequencer`, `DrumPads`, `ModMatrix`, `Keyboard`, `Wheel`, `PianoRoll`.
- Transport/mixing: `TransportBar`, `NumberBox`, `RangeSlider`, `ChannelStrip`.
- `Palette::graphite()`; icons `Rewind`, `FastForward`, `Metronome`.
- Showcase pages: Dynamics, Synth, Mixer, Editors.

### Initial

- Trait-based skin system (`Skin`) with `SkeuoSkin` (default) and `FlatSkin`.
- `Palette` presets: slate, amber, daylight. `Typography` settings.
- Widgets: `Knob`, `Fader`, `IconButton`, `PillButton`, `ValueDisplay`, `Selector`, `Scope`, `Meter`, `Analyzer` + `Band`, `FilterRange`, `PresetBar`, `Chassis`, `Module`.
- Vector icon set.
- `showcase` example with a plugin front panel and a skin gallery.

# Changelog

## 0.1.0 — unreleased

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

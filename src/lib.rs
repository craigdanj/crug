//! # crug — skinnable egui controls for audio software
//!
//! A widget kit for plugins, synths and DAW tools built on [`egui`].
//!
//! * **Behaviour and appearance are separate.** Widgets handle input, value
//!   mapping and layout; a [`Skin`](skin::Skin) draws them. Swap the skin and every
//!   control restyles.
//! * **Skeuomorphic by default.** [`SkeuoSkin`](skin::SkeuoSkin) renders soft-machined
//!   pods, sculpted knobs with glowing pointers and backlit displays.
//!   [`FlatSkin`](skin::FlatSkin) is included as a minimal alternative and a
//!   reference for writing your own, and [`VintageSkin`](skin::VintageSkin)
//!   dresses everything as a valve console, and [`SciFiSkin`](skin::SciFiSkin)
//!   as a deep-space instrument panel.
//! * **Palettes are data.** [`Palette`] holds every colour, so re-colouring
//!   never needs a new skin.
//!
//! ```no_run
//! # egui::__run_test_ui(|ui| {
//! # let (mut gain, mut on) = (0.0, true);
//! crug::set_theme(ui.ctx(), crug::Theme::skeuomorphic());
//!
//! crug::Module::new("SUB 1")
//!     .header(|ui| { ui.add(crug::IconButton::toggle(&mut on, crug::Icon::Power)); })
//!     .show(ui, |ui| {
//!         ui.add(crug::Knob::new(&mut gain, -60.0..=12.0).large().label("GAIN").range_labels("-60", "+12"));
//!     });
//! # });
//! ```
//!
//! ## Components
//!
//! | Kind | Widgets |
//! |---|---|
//! | Continuous | [`Knob`], [`Fader`], [`LevelFader`], [`MacroRing`], [`RangeSlider`], [`NumberBox`], [`Wheel`], [`ValueDisplay::value`] |
//! | Switches | [`IconButton`], [`PillButton`], [`Segmented`], [`ToggleChip`], [`RailSelector`], [`Selector`], [`Switch`], [`Led`] |
//! | Metering | [`Meter`], [`VuMeter`], [`CorrelationMeter`], [`Goniometer`], [`Tuner`], [`Analyzer`], [`Multiband`], [`Scope`] |
//! | Editors | [`EqEditor`], [`CompressorCurve`], [`EnvelopeEditor`], [`LfoDisplay`], [`XyPad`], [`FilterRange`], [`WaveformView`] |
//! | Instruments | [`StepSequencer`], [`DrumPads`], [`ModMatrix`], [`Keyboard`], [`PianoRoll`] |
//! | Parameters | [`ParameterList`] (filterable rows for hosted plug-ins) |
//! | Arrangement | [`Ruler`], [`Timeline`] (clips + automation lanes), [`TrackHeader`], [`VelocityLane`] |
//! | Layout | [`Chassis`], [`Module`], [`ChannelStrip`], [`TransportBar`], [`PresetBar`], [`caption`] |

pub mod icons;
pub mod paint;
pub mod skin;
pub mod sprite;
mod theme;
mod value;
mod widgets;

pub use icons::Icon;
pub use theme::{set_theme, theme, with_theme, Accent, Palette, Theme, Typography};
pub use value::{format_hz, format_value, Scale};
pub use widgets::*;

/// Everything you usually need: `use crug::prelude::*;`
pub mod prelude {
    pub use crate::skin::{KnobSize, KnobStyle, Orientation, Skin, SurfaceKind};
    pub use crate::{
        Accent, Adsr, Analyzer, Band, ChannelStrip, Chassis, CompressorCurve, CorrelationMeter, DrumPads, EnvelopeEditor, EqBand,
        EqEditor, Fader, FilterKind, FilterRange, Goniometer, Icon, IconButton, Keyboard, Knob, LabelSide, Led, LevelFader, LfoDisplay,
        LfoShape, MacroRing, Meter, ModMatrix, Module, Multiband, NoteEvent, NumberBox, Palette, PianoRoll, PillButton, PresetAction,
        PresetBar, RailSelector, RangeSlider, Scale, Scope, Segmented, Selector, StepSequencer, Switch, Theme, ToggleChip,
        TransportBar, Tuner, ValueDisplay, VuMeter, WaveformView, WavetableView, Wheel, XyPad, Ruler, Timeline, TimelineView,
        TimelineClip, TimelineEvent, TimelineTool, Lane, AutoPoint, ClipContent, TrackHeader, VelocityLane,
        Param, ParamEdit, ParameterList,
    };
}

//! Colours, typography and the active skin.
//!
//! A [`Theme`] combines a [`Palette`] (colours), a [`Skin`] (how surfaces are
//! drawn) and [`Typography`]. The active theme lives in the egui [`Context`], so every
//! crug widget picks it up automatically:
//!
//! ```no_run
//! # let ctx = egui::Context::default();
//! crug::set_theme(&ctx, crug::Theme::default());          // skeuomorphic
//! crug::set_theme(&ctx, crug::Theme::flat());             // flat skin
//! crug::set_theme(&ctx, crug::Theme::vintage());          // valve-console skin
//! ```
//!
//! Use [`with_theme`] to render a sub-tree with a different theme.

use crate::skin::{FlatSkin, SciFiSkin, SkeuoSkin, Skin, VintageSkin};
use egui::{Color32, Context, FontFamily, FontId, Id, Ui};
use std::sync::Arc;

/// Every colour a skin needs. Skins never hard-code colours; they read them from here.
#[derive(Clone, Debug, PartialEq)]
pub struct Palette {
    /// Window / app background behind the chassis.
    pub background: Color32,
    /// The outer device body.
    pub chassis: Color32,
    /// Bevel highlight around the chassis.
    pub chassis_rim: Color32,
    /// Raised module "pods" (SUB 1, TONE …).
    pub module: Color32,
    /// Top-edge highlight of raised surfaces.
    pub highlight: Color32,
    /// Recessed wells (button sockets, fader slots).
    pub well: Color32,
    /// Knob cap base colour.
    pub knob: Color32,
    /// Analyser / screen background.
    pub screen: Color32,
    /// Screen grid lines.
    pub grid: Color32,
    /// Primary text.
    pub text: Color32,
    /// Secondary text (units, scale labels).
    pub text_dim: Color32,
    /// Drop-shadow colour.
    pub shadow: Color32,
    /// Default accent for value indicators and lit elements.
    pub accent: Color32,
    /// Named secondary accents, used by examples and multi-band displays.
    pub accents: [Color32; 4],
}

impl Palette {
    /// Dark slate palette modelled on the "Bassmaker" reference design.
    pub fn slate() -> Self {
        Self {
            background: Color32::from_rgb(58, 61, 74),
            chassis: Color32::from_rgb(41, 43, 52),
            chassis_rim: Color32::from_rgb(84, 88, 102),
            module: Color32::from_rgb(50, 53, 63),
            highlight: Color32::from_rgb(86, 90, 106),
            well: Color32::from_rgb(29, 30, 37),
            knob: Color32::from_rgb(52, 55, 66),
            screen: Color32::from_rgb(16, 17, 22),
            grid: Color32::from_rgb(40, 42, 52),
            text: Color32::from_rgb(214, 217, 228),
            text_dim: Color32::from_rgb(140, 145, 160),
            shadow: Color32::from_black_alpha(150),
            accent: Accent::BLUE,
            accents: [Accent::BLUE, Accent::ORANGE, Accent::VIOLET, Accent::PINK],
        }
    }

    /// Warm graphite with amber lighting — vintage hardware feel.
    pub fn amber() -> Self {
        Self {
            background: Color32::from_rgb(48, 44, 40),
            chassis: Color32::from_rgb(36, 33, 30),
            chassis_rim: Color32::from_rgb(92, 84, 74),
            module: Color32::from_rgb(52, 48, 43),
            highlight: Color32::from_rgb(98, 90, 80),
            well: Color32::from_rgb(26, 24, 22),
            knob: Color32::from_rgb(56, 52, 47),
            screen: Color32::from_rgb(18, 15, 12),
            grid: Color32::from_rgb(46, 40, 34),
            text: Color32::from_rgb(232, 222, 205),
            text_dim: Color32::from_rgb(160, 148, 130),
            shadow: Color32::from_black_alpha(160),
            accent: Accent::ORANGE,
            accents: [Accent::ORANGE, Color32::from_rgb(255, 210, 90), Accent::PINK, Color32::from_rgb(120, 220, 160)],
        }
    }

    /// Neutral graphite with no colour cast — lets multi-coloured accents pop.
    pub fn graphite() -> Self {
        Self {
            background: Color32::from_rgb(24, 24, 26),
            chassis: Color32::from_rgb(40, 40, 43),
            chassis_rim: Color32::from_rgb(78, 78, 84),
            module: Color32::from_rgb(46, 46, 50),
            highlight: Color32::from_rgb(82, 82, 90),
            well: Color32::from_rgb(26, 26, 28),
            knob: Color32::from_rgb(44, 44, 48),
            screen: Color32::from_rgb(30, 30, 33),
            grid: Color32::from_rgb(46, 46, 52),
            text: Color32::from_rgb(222, 222, 228),
            text_dim: Color32::from_rgb(140, 140, 150),
            shadow: Color32::from_black_alpha(170),
            accent: Color32::from_rgb(80, 200, 200),
            accents: [Color32::from_rgb(80, 200, 200), Accent::ORANGE, Accent::VIOLET, Accent::PINK],
        }
    }

    /// Valve mastering console: brushed gunmetal, cream enamel lettering,
    /// amber incandescent lamps and brass trim. Made for [`Theme::vintage`].
    pub fn vintage() -> Self {
        Self {
            background: Color32::from_rgb(28, 29, 32),
            chassis: Color32::from_rgb(0x23, 0x25, 0x28),
            chassis_rim: Color32::from_rgb(96, 98, 103),
            module: Color32::from_rgb(43, 45, 49),
            highlight: Color32::from_rgb(112, 114, 119),
            well: Color32::from_rgb(0x18, 0x19, 0x1B),
            knob: Color32::from_rgb(0x18, 0x19, 0x1B),
            screen: Color32::from_rgb(24, 18, 12),
            grid: Color32::from_rgb(78, 58, 30),
            text: Color32::from_rgb(0xED, 0xE5, 0xD3),
            text_dim: Color32::from_rgb(166, 156, 136),
            shadow: Color32::from_black_alpha(170),
            accent: Color32::from_rgb(0xFF, 0x96, 0x00),
            accents: [
                Color32::from_rgb(0xFF, 0x96, 0x00),
                Color32::from_rgb(0xC6, 0x9F, 0x60),
                Color32::from_rgb(214, 86, 58),
                Color32::from_rgb(120, 168, 146),
            ],
        }
    }

    /// Deep-space instrument palette for the sci-fi skin: void navy, slate
    /// cards, cobalt guides, steel type and luminous cyan.
    pub fn scifi() -> Self {
        Self {
            background: Color32::from_rgb(0x07, 0x0B, 0x13),
            chassis: Color32::from_rgb(0x0B, 0x13, 0x22),
            chassis_rim: Color32::from_rgb(0x22, 0x3A, 0x5C),
            module: Color32::from_rgb(0x12, 0x22, 0x38),
            highlight: Color32::from_rgb(0x26, 0x41, 0x63),
            well: Color32::from_rgb(0x09, 0x12, 0x21),
            knob: Color32::from_rgb(0x18, 0x2C, 0x48),
            screen: Color32::from_rgb(0x08, 0x10, 0x1C),
            grid: Color32::from_rgb(0x13, 0x33, 0x5C),
            text: Color32::from_rgb(0xD8, 0xE6, 0xF4),
            text_dim: Color32::from_rgb(0x75, 0x8C, 0xA2),
            shadow: Color32::from_black_alpha(190),
            accent: Color32::from_rgb(0x00, 0xE5, 0xFF),
            accents: [
                Color32::from_rgb(0x00, 0xE5, 0xFF),
                Color32::from_rgb(0x00, 0xFF, 0xCC),
                Color32::from_rgb(0x00, 0xA6, 0xFF),
                Color32::from_rgb(0x8A, 0x7D, 0xFF),
            ],
        }
    }

    /// Light "studio daylight" palette.
    pub fn daylight() -> Self {
        Self {
            background: Color32::from_rgb(214, 217, 224),
            chassis: Color32::from_rgb(226, 229, 235),
            chassis_rim: Color32::from_rgb(250, 251, 253),
            module: Color32::from_rgb(236, 238, 243),
            highlight: Color32::from_rgb(255, 255, 255),
            well: Color32::from_rgb(196, 200, 210),
            knob: Color32::from_rgb(240, 242, 246),
            screen: Color32::from_rgb(28, 30, 38),
            grid: Color32::from_rgb(52, 55, 66),
            text: Color32::from_rgb(52, 56, 68),
            text_dim: Color32::from_rgb(120, 126, 140),
            shadow: Color32::from_black_alpha(70),
            accent: Accent::BLUE,
            accents: [Accent::BLUE, Accent::ORANGE, Accent::VIOLET, Accent::PINK],
        }
    }

    /// Is this a light palette? Skins use it to tune highlight strength.
    pub fn is_light(&self) -> bool {
        let c = self.chassis;
        (c.r() as u32 + c.g() as u32 + c.b() as u32) > 3 * 128
    }
}

impl Default for Palette {
    fn default() -> Self {
        Self::slate()
    }
}

/// Ready-made accent colours.
pub struct Accent;

impl Accent {
    pub const BLUE: Color32 = Color32::from_rgb(104, 118, 255);
    pub const ORANGE: Color32 = Color32::from_rgb(255, 152, 54);
    pub const VIOLET: Color32 = Color32::from_rgb(164, 104, 255);
    pub const PINK: Color32 = Color32::from_rgb(236, 120, 226);
    pub const GREEN: Color32 = Color32::from_rgb(90, 220, 150);
    pub const RED: Color32 = Color32::from_rgb(255, 86, 86);
}

/// Fonts used by crug widgets.
///
/// egui ships a single (light) proportional face. If you register a heavier
/// font family (e.g. `FontFamily::Name("bold".into())`) set `heading_family`
/// to it and turn `faux_bold` off.
#[derive(Clone, Debug, PartialEq)]
pub struct Typography {
    pub heading_family: FontFamily,
    pub label_family: FontFamily,
    pub value_family: FontFamily,
    /// Simulate bold headings by double-striking text.
    pub faux_bold: bool,
    /// Module titles ("SUB 1").
    pub heading_size: f32,
    /// Small control labels ("ATTACK").
    pub label_size: f32,
    /// Scale labels ("-60", "+12").
    pub scale_size: f32,
}

impl Default for Typography {
    fn default() -> Self {
        Self {
            heading_family: FontFamily::Proportional,
            label_family: FontFamily::Proportional,
            value_family: FontFamily::Proportional,
            faux_bold: true,
            heading_size: 20.0,
            label_size: 11.5,
            scale_size: 10.5,
        }
    }
}

impl Typography {
    pub fn heading(&self, scale: f32) -> FontId {
        FontId::new(self.heading_size * scale, self.heading_family.clone())
    }
    pub fn label(&self) -> FontId {
        FontId::new(self.label_size, self.label_family.clone())
    }
    pub fn scale(&self) -> FontId {
        FontId::new(self.scale_size, self.label_family.clone())
    }
    pub fn value(&self, size: f32) -> FontId {
        FontId::new(size, self.value_family.clone())
    }
}

/// Palette + skin + typography.
#[derive(Clone)]
pub struct Theme {
    pub palette: Palette,
    pub skin: Arc<dyn Skin>,
    pub typography: Typography,
}

impl Default for Theme {
    /// Skeuomorphic skin on the slate palette.
    fn default() -> Self {
        Self::skeuomorphic()
    }
}

impl std::fmt::Debug for Theme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Theme")
            .field("skin", &self.skin.name())
            .field("palette", &self.palette)
            .finish()
    }
}

impl Theme {
    /// The default skin: machined pods, sculpted knobs, glowing displays.
    pub fn skeuomorphic() -> Self {
        Self { palette: Palette::slate(), skin: Arc::new(SkeuoSkin::default()), typography: Typography::default() }
    }

    /// Minimal flat vector skin.
    pub fn flat() -> Self {
        Self { palette: Palette::slate(), skin: Arc::new(FlatSkin), typography: Typography::default() }
    }

    /// Valve-console skin on the vintage palette: walnut cheeks, bakelite
    /// knobs, chrome toggles, cream VU meters and amber lamps.
    pub fn vintage() -> Self {
        Self { palette: Palette::vintage(), skin: Arc::new(VintageSkin::default()), typography: Typography::default() }
    }

    /// Sci-fi skin on the sci-fi palette: navy glass, cobalt hairlines and
    /// cyan light, with compact title strips.
    pub fn scifi() -> Self {
        let typography = Typography { heading_size: 15.0, ..Typography::default() };
        Self { palette: Palette::scifi(), skin: Arc::new(SciFiSkin::default()), typography }
    }

    pub fn with_palette(mut self, palette: Palette) -> Self {
        self.palette = palette;
        self
    }

    pub fn with_skin(mut self, skin: impl Skin) -> Self {
        self.skin = Arc::new(skin);
        self
    }

    pub fn with_typography(mut self, typography: Typography) -> Self {
        self.typography = typography;
        self
    }

    /// Make native egui widgets (tooltips, menus, scrollbars) match this theme.
    pub fn apply_to_egui(&self, ctx: &Context) {
        let p = &self.palette;
        let mut visuals = if p.is_light() { egui::Visuals::light() } else { egui::Visuals::dark() };
        visuals.panel_fill = p.background;
        visuals.window_fill = p.module;
        visuals.extreme_bg_color = p.well;
        visuals.faint_bg_color = p.chassis;
        visuals.selection.bg_fill = crate::paint::alpha(p.accent, 0.5);
        visuals.selection.stroke.color = p.accent;
        visuals.override_text_color = Some(p.text);
        ctx.set_visuals(visuals);
    }
}

fn theme_id() -> Id {
    Id::unique("crug::theme")
}

/// Install `theme` as the active crug theme.
pub fn set_theme(ctx: &Context, theme: Theme) {
    ctx.data_mut(|d| d.insert_temp(theme_id(), theme));
}

/// The active theme (the default skeuomorphic one if none has been set).
pub fn theme(ctx: &Context) -> Theme {
    ctx.data(|d| d.get_temp::<Theme>(theme_id())).unwrap_or_default()
}

/// Render `add_contents` with a different theme, then restore the previous one.
pub fn with_theme<R>(ui: &mut Ui, theme: Theme, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    let prev = ui.ctx().data(|d| d.get_temp::<Theme>(theme_id()));
    set_theme(ui.ctx(), theme);
    let r = add_contents(ui);
    match prev {
        Some(p) => set_theme(ui.ctx(), p),
        None => ui.ctx().data_mut(|d| d.remove::<Theme>(theme_id())),
    }
    r
}

use crate::icons::{paint_icon, Icon};
use crate::paint::alpha;
use crate::skin::{ButtonLook, ButtonShape, Interaction, SurfaceKind, SurfaceLook};
use crate::IconButton;
use egui::{Align2, Pos2, Rect, Sense, Ui, Vec2};

/// What the user did with a [`PresetBar`] this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresetAction {
    Save,
    Load,
    Previous,
    Next,
    /// The name field was clicked (open your preset browser).
    Browse,
}

/// Preset name field with save / load buttons and previous / next arrows.
pub struct PresetBar<'a> {
    name: &'a str,
    width: f32,
    arrows: bool,
}

impl<'a> PresetBar<'a> {
    pub fn new(name: &'a str) -> Self {
        Self { name, width: 380.0, arrows: true }
    }
    /// Width of the name pill.
    pub fn width(mut self, w: f32) -> Self {
        self.width = w;
        self
    }
    pub fn arrows(mut self, on: bool) -> Self {
        self.arrows = on;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Option<PresetAction> {
        let theme = crate::theme(ui.ctx());
        let pal = &theme.palette;
        let h = 34.0;
        let mut action = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(self.width, h), Sense::click());
            let btn = |c: f32| Rect::from_center_size(Pos2::new(c, rect.center().y), Vec2::splat(h - 10.0));
            let save_r = btn(rect.left() + h * 0.5);
            let load_r = btn(rect.right() - h * 0.5);
            let save = ui.interact(save_r, resp.id.with("save"), Sense::click()).on_hover_text("Save preset");
            let load = ui.interact(load_r, resp.id.with("load"), Sense::click()).on_hover_text("Load preset");
            if save.clicked() {
                action = Some(PresetAction::Save);
            } else if load.clicked() {
                action = Some(PresetAction::Load);
            } else if resp.clicked() {
                action = Some(PresetAction::Browse);
            }
            if ui.is_rect_visible(rect) {
                let p = ui.painter();
                theme.skin.surface(p, &SurfaceLook { rect, radius: h * 0.5, kind: SurfaceKind::Well }, pal);
                if resp.hovered() && !save.hovered() && !load.hovered() {
                    p.rect_filled(rect.shrink(2.0), h * 0.5, alpha(pal.text, 0.03));
                }
                for (r, s, icon) in [(save_r, &save, Icon::Upload), (load_r, &load, Icon::Download)] {
                    let look = ButtonLook { rect: r, shape: ButtonShape::Ghost, on: false, accent: pal.accent, state: Interaction::from_response(s) };
                    let c = theme.skin.button(p, &look, pal);
                    paint_icon(p, icon, r.shrink(3.0), c);
                }
                p.text(rect.center(), Align2::CENTER_CENTER, self.name, theme.typography.label(), pal.text_dim.lerp_to_gamma(pal.text, 0.4));
            }
            if self.arrows {
                if ui.add(IconButton::new(Icon::ArrowLeft).ghost().diameter(26.0)).clicked() {
                    action = Some(PresetAction::Previous);
                }
                if ui.add(IconButton::new(Icon::ArrowRight).ghost().diameter(26.0)).clicked() {
                    action = Some(PresetAction::Next);
                }
            }
        });
        action
    }
}

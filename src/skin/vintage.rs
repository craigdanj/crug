//! Vintage valve-console skin.
//!
//! Visual language (taken from 1960s–70s studio outboard):
//! * brushed gunmetal panels held on by brass screws, with walnut end cheeks;
//! * black bakelite knobs with knurled skirts and spun-aluminium caps;
//! * chrome bat-handle toggles, chrome-capped faders and jewel pilot lamps;
//! * cream backlit VU meters with black needles and a red zone;
//! * amber incandescent glow instead of LEDs, cream enamel lettering.
//!
//! Pair it with [`Palette::vintage`](crate::Palette::vintage), or use
//! [`Theme::vintage`](crate::Theme::vintage) which does both.

use super::*;
use crate::paint::*;
use crate::sprite::Sprite;
use egui::{epaint::Vertex, Align2, Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use std::f32::consts::{PI, TAU};

/// The vintage skin. Tunable via its fields.
#[derive(Clone, Debug)]
pub struct VintageSkin {
    /// Walnut end cheeks on the chassis.
    pub wood: Color32,
    /// Screws, trim and fittings.
    pub brass: Color32,
    /// Ink for VU scales and needles.
    pub ink: Color32,
    /// VU-meter face (cream enamel).
    pub dial: Color32,
    /// Draw walnut cheeks on the left and right of the chassis.
    pub cheeks: bool,
    /// Width of each cheek, in points. The chassis widens its margins by this much.
    pub cheek_width: f32,
    /// Draw brass screws in the corners of modules.
    pub screws: bool,
    /// Spun-aluminium caps on medium and large knobs (black bakelite otherwise).
    /// Leave off if knobs show their value inside the cap.
    pub metal_caps: bool,
    /// Knob drawn when a [`Knob`](crate::Knob) asks for [`KnobStyle::Default`].
    /// Set it to `Default` too for the plain bakelite knob.
    pub knob_style: KnobStyle,
    /// Draw toggles from the photographed lever ([`TOGGLE_UP`] / [`TOGGLE_DOWN`])
    /// instead of vector shapes.
    pub photo_toggles: bool,
    /// Cover the end cheeks with the photographed walnut ([`WALNUT`])
    /// instead of drawn grain.
    pub photo_wood: bool,
    /// Multiplier for incandescent glows (0 = none).
    pub glow_strength: f32,
}

/// Photographed bat-handle toggle, lever up (on). The hex nut is centred, and
/// sits in the same place as in [`TOGGLE_DOWN`].
pub const TOGGLE_UP: Sprite = Sprite::new("crug/vintage/toggle-up", include_bytes!("../../assets/vintage/toggle-up.png"));
fn circle_points(c: Pos2, r: f32, n: usize) -> Vec<Pos2> {
    (0..n).map(|i| c + Vec2::angled(i as f32 / n as f32 * TAU) * r).collect()
}

/// Outline of a scalloped grip: `lobes` rounded lobes with narrower valleys
/// `depth` × `r` deep, turned by `rot`.
fn scallop_points(c: Pos2, r: f32, lobes: usize, depth: f32, rot: f32) -> Vec<Pos2> {
    let n = lobes * 18;
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32 * TAU;
            let w = 0.5 + 0.5 * ((t - rot) * lobes as f32).cos(); // 1 on a lobe
            let rr = r * (1.0 - depth * (1.0 - w).powi(2));
            c + Vec2::angled(t) * rr
        })
        .collect()
}

/// Fill a star-shaped outline around `c`, lit from the top-left: `light` on the
/// side facing the light, `dark` opposite.
fn lit_disc(p: &Painter, c: Pos2, pts: &[Pos2], light: Color32, dark: Color32) {
    let l = Vec2::new(-0.45, -0.9).normalized();
    let mut mesh = Mesh::default();
    mesh.vertices.push(Vertex { pos: c, uv: egui::epaint::WHITE_UV, color: mix(dark, light, 0.5) });
    for q in pts {
        let d = (*q - c).normalized();
        mesh.vertices.push(Vertex { pos: *q, uv: egui::epaint::WHITE_UV, color: mix(dark, light, 0.5 + 0.5 * d.dot(l)) });
    }
    let n = pts.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    p.add(Shape::mesh(mesh));
}

/// Stroke an outline, bright where its edge faces the light, dark where it faces away.
fn lit_outline(p: &Painter, c: Pos2, pts: &[Pos2], light: Color32, dark: Color32) {
    let l = Vec2::new(-0.45, -0.9).normalized();
    let n = pts.len();
    for i in 0..n {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        let e = b - a;
        let mut nrm = Vec2::new(e.y, -e.x).normalized();
        if nrm.dot((a - c).normalized()) < 0.0 {
            nrm = -nrm;
        }
        let f = nrm.dot(l);
        let col = if f >= 0.0 { alpha(light, f) } else { alpha(dark, -f) };
        p.line_segment([a, b], Stroke::new(1.2, col));
    }
}

/// Faint concentric lathe rings.
fn spun_rings(p: &Painter, c: Pos2, r: f32, strength: f32) {
    let n = ((r / 1.6) as usize).max(4);
    for j in 1..n {
        let rr = r * j as f32 / n as f32;
        let jitter = hash(j as f32 * 3.1); // uneven like real turning marks
        let col = if j % 2 == 0 { Color32::from_white_alpha(((8.0 + 14.0 * jitter) * strength) as u8) } else { Color32::from_black_alpha(((6.0 + 12.0 * jitter) * strength) as u8) };
        p.circle_stroke(c, rr, Stroke::new(0.6, col));
    }
}

/// Spun (lathe-turned) metal disc: the anisotropic "bow-tie" highlight of
/// brushed circular grain, plus fine lathe rings. `contrast` 0..1.
fn spun_disc(p: &Painter, c: Pos2, r: f32, base: Color32, contrast: f32) {
    let n = 120;
    let hi = shade(base, 0.6 * contrast + 0.15);
    let lo = shade(base, -0.55 * contrast);
    let l = Vec2::new(-0.45, -0.9).normalized();
    let mut mesh = Mesh::default();
    mesh.vertices.push(Vertex { pos: c, uv: egui::epaint::WHITE_UV, color: mix(lo, hi, 0.55) });
    for i in 0..n {
        let t = i as f32 / n as f32 * TAU;
        let d = Vec2::angled(t);
        // highlights at ±45° from the light, darker across it, slight top-lit bias
        let s = (2.0 * (t - 0.62 * TAU)).cos();
        let f = (0.5 + 0.38 * s + 0.12 * d.dot(l)).clamp(0.0, 1.0);
        mesh.vertices.push(Vertex { pos: c + d * r, uv: egui::epaint::WHITE_UV, color: mix(lo, hi, f) });
    }
    for i in 0..n as u32 {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n as u32);
    }
    p.add(Shape::mesh(mesh));
    spun_rings(p, c, r, 1.0);
}

/// Walnut veneer, grain running vertically; tiles (mirrored) in both directions.
pub const WALNUT: Sprite = Sprite::tiling("crug/vintage/walnut", include_bytes!("../../assets/vintage/walnut.png"));
/// Photographed bat-handle toggle, lever down (off).
pub const TOGGLE_DOWN: Sprite = Sprite::new("crug/vintage/toggle-down", include_bytes!("../../assets/vintage/toggle-down.png"));

impl Default for VintageSkin {
    fn default() -> Self {
        Self {
            wood: Color32::from_rgb(0x58, 0x37, 0x27),
            brass: Color32::from_rgb(0xC6, 0x9F, 0x60),
            ink: Color32::from_rgb(38, 32, 28),
            dial: Color32::from_rgb(0xED, 0xE5, 0xD3),
            cheeks: true,
            cheek_width: 44.0,
            screws: true,
            metal_caps: false,
            knob_style: KnobStyle::Black,
            photo_toggles: true,
            photo_wood: true,
            glow_strength: 0.8,
        }
    }
}

/// Cheap deterministic hash in 0..1, for texture that doesn't flicker.
fn hash(x: f32) -> f32 {
    let v = (x * 12.9898 + 4.1414).sin() * 43758.547;
    v - v.floor()
}

const CHROME_HI: Color32 = Color32::from_rgb(232, 233, 235);
const CHROME_LO: Color32 = Color32::from_rgb(92, 94, 99);
const BAKELITE: Color32 = Color32::from_rgb(24, 24, 26);

/// Vintage hardware has small corner radii, but a surface asked to be a
/// circle or pill (radius ≥ half its short side) keeps its shape.
fn corner(rect: Rect, r: f32, max: f32) -> f32 {
    let half = rect.width().min(rect.height()) * 0.5;
    if r >= half - 1.0 {
        half
    } else {
        r.min(max)
    }
}

/// Horizontal inset of a rounded rect's edge at height `y`.
fn corner_inset(rect: Rect, r: f32, y: f32) -> f32 {
    let dy = if y < rect.top() + r {
        rect.top() + r - y
    } else if y > rect.bottom() - r {
        y - (rect.bottom() - r)
    } else {
        return 0.0;
    };
    r - (r * r - dy.min(r).powi(2)).max(0.0).sqrt()
}

impl VintageSkin {
    fn shadow(&self, pal: &Palette, a: f32) -> Color32 {
        alpha(pal.shadow, a)
    }

    /// A flat plate of brushed metal: base fill plus fine horizontal streaks.
    fn brushed(&self, p: &Painter, rect: Rect, r: f32, base: Color32) {
        rrect_gradient(p, rect, r, shade(base, 0.05), shade(base, -0.06));
        let mut y = rect.top() + 1.0;
        while y < rect.bottom() - 1.0 {
            let h = hash(y.floor() * 0.731 + rect.left() * 0.013);
            let inset = corner_inset(rect, r, y) + 1.0;
            let c = if h > 0.55 { Color32::from_white_alpha((2.0 + 7.0 * (h - 0.55) / 0.45) as u8) } else { Color32::from_black_alpha((4.0 + 14.0 * h / 0.55) as u8) };
            let x0 = rect.left() + inset + hash(y * 1.37) * rect.width() * 0.08;
            let x1 = rect.right() - inset - hash(y * 2.11) * rect.width() * 0.08;
            p.line_segment([Pos2::new(x0, y), Pos2::new(x1, y)], Stroke::new(1.0, c));
            y += 1.0 + hash(y * 3.3) * 2.0;
        }
    }

    /// Raised, bevelled panel of brushed metal.
    fn plate(&self, p: &Painter, rect: Rect, r: f32, base: Color32, pal: &Palette, lift: f32) {
        if lift > 0.0 {
            soft_rect(p, rect.translate(Vec2::new(0.0, lift)), r, self.shadow(pal, 0.7), lift * 2.0);
        }
        rrect_gradient(p, rect, r, mix(base, pal.highlight, 0.7), shade(base, -0.45));
        self.brushed(p, rect.shrink(1.5), (r - 1.5).max(0.0), base);
    }

    /// A slotted brass screw head.
    fn screw(&self, p: &Painter, c: Pos2, r: f32, pal: &Palette) {
        soft_circle(p, c + Vec2::new(0.0, 1.0), r + 0.5, self.shadow(pal, 0.8), 2.0);
        disc_gradient(p, c, r + 1.0, shade(pal.well, -0.2), mix(pal.well, pal.highlight, 0.4));
        disc_gradient(p, c, r, shade(self.brass, 0.35), shade(self.brass, -0.45));
        disc_radial(p, c + Vec2::new(-r * 0.3, -r * 0.35), r * 0.7, Color32::from_white_alpha(70), Color32::TRANSPARENT);
        let a = hash(c.x * 0.37 + c.y * 0.91) * PI;
        let d = Vec2::angled(a) * r * 0.78;
        p.line_segment([c - d, c + d], Stroke::new((r * 0.32).max(1.2), shade(self.brass, -0.7)));
        p.line_segment([c - d + Vec2::new(0.0, 0.8), c + d + Vec2::new(0.0, 0.8)], Stroke::new(0.8, alpha(shade(self.brass, 0.5), 0.6)));
    }

    /// Walnut end cheek with a turned profile and running grain.
    fn cheek(&self, p: &Painter, rect: Rect, r: f32, pal: &Palette) {
        if self.photo_wood && self.photo_cheek(p, rect, r) {
            return;
        }
        let w = self.wood;
        // turned profile: dark edges, warm middle (3 columns of vertices)
        let xs = [rect.left(), rect.center().x, rect.right()];
        let cols = [shade(w, -0.5), shade(w, 0.18), shade(w, -0.4)];
        let mut mesh = Mesh::default();
        for (x, c) in xs.iter().zip(cols) {
            mesh.vertices.push(Vertex { pos: Pos2::new(*x, rect.top() + r * 0.3), uv: egui::epaint::WHITE_UV, color: c });
            mesh.vertices.push(Vertex { pos: Pos2::new(*x, rect.bottom() - r * 0.3), uv: egui::epaint::WHITE_UV, color: c });
        }
        for i in 0..2u32 {
            let a = i * 2;
            mesh.add_triangle(a, a + 1, a + 2);
            mesh.add_triangle(a + 1, a + 3, a + 2);
        }
        rrect_gradient(p, rect, r, shade(w, -0.2), shade(w, -0.45));
        p.add(Shape::mesh(mesh));
        // grain
        let clip = p.with_clip_rect(rect.shrink2(Vec2::new(1.0, r * 0.5)));
        let n = ((rect.width() / 2.2) as usize).clamp(6, 16);
        for i in 0..n {
            let fx = (i as f32 + 0.5) / n as f32;
            let seed = i as f32 * 1.7 + rect.left() * 0.01;
            let mut pts = Vec::new();
            let mut y = rect.top();
            while y <= rect.bottom() {
                let wob = (y * 0.011 + seed).sin() * rect.width() * 0.07 + (y * 0.043 + seed * 2.3).sin() * rect.width() * 0.025;
                pts.push(Pos2::new(rect.left() + rect.width() * fx + wob, y));
                y += 6.0;
            }
            let h = hash(seed);
            let c = if h > 0.65 { alpha(shade(w, 0.55), 0.45) } else { Color32::from_black_alpha((70.0 + 80.0 * h) as u8) };
            clip.add(Shape::line(pts, Stroke::new(0.8 + h, c)));
        }
        // varnish sheen and the joint lines
        let sheen = Rect::from_min_max(Pos2::new(rect.left() + rect.width() * 0.3, rect.top()), Pos2::new(rect.left() + rect.width() * 0.45, rect.bottom()));
        clip.rect_filled(sheen, 0.0, Color32::from_white_alpha(10));
        p.rect_stroke(rect, r, Stroke::new(1.0, Color32::from_black_alpha(140)), egui::StrokeKind::Inside);
        let _ = pal;
    }

    /// The machined knobs: a scalloped grip (black or silver) or a chrome skirt
    /// with a knurled collar, around a spun-metal cap. Grip, collar and pointer
    /// turn with the value; the lighting stays fixed, top-left.
    fn styled_knob(&self, p: &Painter, k: &KnobLook, style: KnobStyle, pal: &Palette) {
        let (c, r) = (k.center, k.radius);
        let a = k.angle(k.value);
        let dir = Vec2::angled(a);
        let rot = a + 0.25 * TAU; // 0 when the pointer is at 12 o'clock
        let hover = if k.state.hovered && k.state.enabled { 0.06 } else { 0.0 };
        let dim = if k.state.enabled { 0.0 } else { -0.25 };
        let lift = hover + dim;
        let small = k.size == KnobSize::Small;

        // drop shadow and contact shadow
        soft_circle(p, c + Vec2::new(0.0, r * 0.18), r * 1.0, self.shadow(pal, 0.9), r * 0.4);
        p.circle_filled(c + Vec2::new(0.0, 1.0), r + 0.5, Color32::from_black_alpha(120));

        let lobes = 8;
        let (pointer_col, cap_r) = match style {
            KnobStyle::Black => {
                // flat black skirt, then the raised scalloped grip with a lit rim
                lit_disc(p, c, &circle_points(c, r, 96), shade(Color32::from_gray(30), lift), shade(Color32::from_gray(6), lift));
                p.circle_stroke(c, r - 0.5, Stroke::new(1.0, Color32::from_white_alpha(28)));
                let outer = scallop_points(c, r * 0.9, lobes, 0.17, rot);
                lit_disc(p, c, &outer, shade(Color32::from_gray(70), lift), shade(Color32::from_gray(4), lift));
                let inner = scallop_points(c, r * 0.84, lobes, 0.17, rot);
                lit_disc(p, c, &inner, shade(Color32::from_gray(34), lift), shade(Color32::from_gray(14), lift));
                lit_outline(p, c, &outer, Color32::from_white_alpha(70), Color32::from_black_alpha(160));
                (Color32::from_gray(236), r * 0.55)
            }
            KnobStyle::Silver => {
                lit_disc(p, c, &circle_points(c, r, 96), shade(Color32::from_gray(196), lift), shade(Color32::from_gray(80), lift));
                spun_rings(p, c, r, 0.5);
                p.circle_stroke(c, r - 0.5, Stroke::new(1.0, Color32::from_black_alpha(90)));
                let outer = scallop_points(c, r * 0.9, lobes, 0.17, rot);
                lit_disc(p, c, &outer, shade(Color32::from_gray(230), lift), shade(Color32::from_gray(70), lift));
                let inner = scallop_points(c, r * 0.84, lobes, 0.17, rot);
                lit_disc(p, c, &inner, shade(Color32::from_gray(150), lift), shade(Color32::from_gray(118), lift));
                lit_outline(p, c, &outer, Color32::from_white_alpha(150), Color32::from_black_alpha(140));
                (Color32::from_gray(28), r * 0.55)
            }
            _ => {
                // brass: spun chrome skirt, dark knurled collar, brass cap
                spun_disc(p, c, r, shade(Color32::from_gray(176), lift), 0.55);
                p.circle_stroke(c, r - 0.5, Stroke::new(1.0, Color32::from_black_alpha(110)));
                p.circle_stroke(c, r - 1.5, Stroke::new(1.0, Color32::from_white_alpha(60)));
                let collar = r * 0.74;
                p.circle_filled(c, collar, shade(Color32::from_gray(36), lift));
                let teeth = if small { 24 } else { ((collar * 2.2) as usize).clamp(28, 60) };
                for i in 0..teeth {
                    let t = rot + i as f32 / teeth as f32 * TAU;
                    let d = Vec2::angled(t);
                    let lit = 0.5 - 0.5 * d.dot(Vec2::new(0.45, 0.9).normalized());
                    p.line_segment([c + d * collar * 0.82, c + d * (collar - 0.6)], Stroke::new(1.1, Color32::from_gray((70.0 + 120.0 * lit) as u8)));
                }
                p.circle_stroke(c, collar, Stroke::new(1.0, Color32::from_black_alpha(150)));
                p.circle_stroke(c, collar * 0.82, Stroke::new(1.2, Color32::from_black_alpha(170)));
                (Color32::from_gray(30), r * 0.6)
            }
        };

        // spun-metal cap
        let cap_base = match style {
            KnobStyle::Brass => Color32::from_rgb(198, 160, 92),
            _ => Color32::from_gray(184),
        };
        p.circle_filled(c + Vec2::new(0.0, 0.8), cap_r + 1.2, Color32::from_black_alpha(140));
        if style != KnobStyle::Brass {
            // turned groove where the cap sits in the grip
            p.circle_stroke(c, cap_r + 1.6, Stroke::new(1.4, Color32::from_black_alpha(150)));
        }
        spun_disc(p, c, cap_r, shade(cap_base, lift), if small { 0.45 } else { 0.6 });
        p.circle_stroke(c, cap_r - 0.4, Stroke::new(0.9, Color32::from_white_alpha(90)));

        // engraved pointer: a groove from near the centre out over the grip
        let pw = (r * 0.075).clamp(1.5, 3.2);
        let from = if small { 0.12 } else { 0.08 };
        let (p0, p1) = (c + dir * r * from, c + dir * r * 0.96);
        let nrm = Vec2::new(-dir.y, dir.x);
        let shadow_side = if nrm.dot(Vec2::new(0.45, 0.9)) > 0.0 { nrm } else { -nrm };
        if style == KnobStyle::Black {
            p.line_segment([p0 + shadow_side * 0.8, p1 + shadow_side * 0.8], Stroke::new(pw, Color32::from_black_alpha(160)));
        } else {
            p.line_segment([p0 + shadow_side * pw * 0.6, p1 + shadow_side * pw * 0.6], Stroke::new(pw * 0.7, Color32::from_white_alpha(110)));
        }
        let pointer_col = if k.state.enabled { pointer_col } else { mix(pointer_col, pal.text_dim, 0.5) };
        p.line_segment([p0, p1], Stroke::new(pw, pointer_col));
    }

    /// Cheek covered in the walnut photo: a quarter of the veneer's width spans
    /// the cheek, the grain runs its length, and each cheek uses a different
    /// part of the board. A turned-edge shade and varnish sheen go on top.
    fn photo_cheek(&self, p: &Painter, rect: Rect, r: f32) -> bool {
        let span = 0.4; // fraction of the texture's width across one cheek
        let per_point = span / rect.width(); // texture widths per point
        let aspect = WALNUT.aspect(p.ctx()); // width / height
        let u0 = if hash(rect.left() * 0.37) > 0.5 { 0.08 } else { 0.62 };
        let outline = rounded_rect_points(rect, r);
        let ok = WALNUT.fill_convex(
            p,
            &outline,
            |q| Pos2::new(u0 + (q.x - rect.left()) * per_point, (q.y - rect.top()) * per_point * aspect + u0),
            Color32::WHITE,
        );
        if !ok {
            return false;
        }
        // turned profile: darker towards both edges, so the cheek reads as rounded
        let xs = [rect.left(), rect.left() + rect.width() * 0.35, rect.right()];
        let cols = [Color32::from_black_alpha(150), Color32::from_black_alpha(0), Color32::from_black_alpha(130)];
        let mut mesh = Mesh::default();
        for (x, c) in xs.iter().zip(cols) {
            mesh.vertices.push(Vertex { pos: Pos2::new(*x, rect.top() + r * 0.3), uv: egui::epaint::WHITE_UV, color: c });
            mesh.vertices.push(Vertex { pos: Pos2::new(*x, rect.bottom() - r * 0.3), uv: egui::epaint::WHITE_UV, color: c });
        }
        for i in 0..2u32 {
            let a = i * 2;
            mesh.add_triangle(a, a + 1, a + 2);
            mesh.add_triangle(a + 1, a + 3, a + 2);
        }
        p.add(Shape::mesh(mesh));
        // satin varnish catching the light, darker at the ends
        let sheen = Rect::from_min_max(Pos2::new(rect.left() + rect.width() * 0.25, rect.top() + r), Pos2::new(rect.left() + rect.width() * 0.42, rect.bottom() - r));
        soft_rect(p, sheen, 2.0, Color32::from_white_alpha(14), rect.width() * 0.15);
        rrect_gradient(p, Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.top() + rect.width())), r, Color32::from_white_alpha(10), Color32::TRANSPARENT);
        p.rect_stroke(rect, r, Stroke::new(1.0, Color32::from_black_alpha(150)), egui::StrokeKind::Inside);
        true
    }

    /// Toggle drawn from the photographs. Tall rects stand the lever up
    /// (down = off, up = on); wide ones turn it a quarter (left = off, right = on).
    /// Returns `false` if the images are unavailable.
    fn photo_switch(&self, p: &Painter, s: &SwitchLook, pal: &Palette) -> bool {
        let rect = s.rect;
        let vertical = rect.height() >= rect.width();
        let sprite = if s.t >= 0.5 { TOGGLE_UP } else { TOGGLE_DOWN };
        let Some(_) = sprite.texture(p.ctx()) else { return false };
        let img = sprite.fit(p.ctx(), rect, !vertical);
        let angle = if vertical { 0.0 } else { PI / 2.0 };
        let nut = img.width().min(img.height()) * if vertical { 0.5 } else { 0.5 * img.height() / img.width() };
        // contact shadow under the nut, then a soft silhouette of the whole switch
        soft_circle(p, rect.center() + Vec2::new(1.0, 3.0), nut * 0.9, self.shadow(pal, 0.8), nut * 0.5);
        for (off, a) in [(Vec2::new(2.0, 4.0), 70u8), (Vec2::new(4.0, 7.0), 40), (Vec2::new(6.0, 10.0), 20)] {
            sprite.paint_tinted(p, img.translate(off), angle, Color32::from_black_alpha(a));
        }
        if s.t > 0.0 && self.glow_strength > 0.0 {
            soft_circle(p, rect.center(), nut, alpha(s.accent, 0.18 * s.t * self.glow_strength), nut * 0.8);
        }
        let tint = if s.state.hovered && s.state.enabled { Color32::WHITE } else { Color32::from_gray(238) };
        sprite.paint_tinted(p, img, angle, tint)
    }

    /// Recessed socket / slot.
    fn recess(&self, p: &Painter, rect: Rect, r: f32, floor: Color32, pal: &Palette, depth: f32) {
        rrect_gradient(p, rect, r, shade(floor, -0.4), mix(floor, pal.highlight, 0.45));
        let inner = rect.shrink(1.2);
        let ir = (r - 1.2).max(0.0);
        rrect_gradient(p, inner, ir, shade(floor, -0.2), shade(floor, 0.05));
        inner_shadow(p, inner, ir, depth);
    }

    /// Polished chrome ring (bezels, nuts, fader end caps).
    fn chrome_disc(&self, p: &Painter, c: Pos2, r: f32) {
        disc_gradient(p, c, r, CHROME_HI, CHROME_LO);
        disc_gradient(p, c, r * 0.86, shade(CHROME_LO, 0.25), shade(CHROME_HI, -0.15));
    }

    fn bakelite_cap(&self, p: &Painter, rect: Rect, r: f32, pressed: bool) {
        let base = if pressed { shade(BAKELITE, -0.2) } else { BAKELITE };
        rrect_gradient(p, rect, r, shade(base, 0.7), shade(base, -0.5));
        rrect_gradient(p, rect.shrink(1.0), (r - 1.0).max(0.0), shade(base, 0.25), shade(base, -0.2));
    }
}

impl Skin for VintageSkin {
    fn name(&self) -> &'static str {
        "vintage"
    }

    fn glow(&self) -> f32 {
        self.glow_strength
    }

    fn chassis_inset(&self) -> f32 {
        if self.cheeks {
            self.cheek_width
        } else {
            0.0
        }
    }

    fn label_color(&self, on: bool, hovered: bool, accent: Color32, pal: &Palette) -> Color32 {
        if on {
            mix(accent, pal.text, 0.15)
        } else if hovered {
            pal.text
        } else {
            pal.text_dim
        }
    }

    fn surface(&self, p: &Painter, s: &SurfaceLook, pal: &Palette) {
        let rect = s.rect;
        match s.kind {
            SurfaceKind::Chassis => {
                let r = corner(rect, s.radius, 8.0);
                soft_rect(p, rect.translate(Vec2::new(0.0, 18.0)), r, self.shadow(pal, 0.9), 50.0);
                soft_rect(p, rect.translate(Vec2::new(0.0, 4.0)), r, self.shadow(pal, 0.6), 10.0);
                let cw = if self.cheeks { self.cheek_width.min(rect.width() * 0.1) } else { 0.0 };
                let body = Rect::from_min_max(Pos2::new(rect.left() + cw, rect.top()), Pos2::new(rect.right() - cw, rect.bottom()));
                rrect_gradient(p, body, r, mix(pal.chassis_rim, Color32::WHITE, 0.1), shade(pal.chassis_rim, -0.5));
                let face = body.shrink(2.0);
                self.brushed(p, face, (r - 2.0).max(0.0), pal.chassis);
                // panel edge: a thin engraved frame just inside the bevel
                p.rect_stroke(face.shrink(5.0), (r - 5.0).max(0.0), Stroke::new(1.0, Color32::from_black_alpha(70)), egui::StrokeKind::Inside);
                p.rect_stroke(face.shrink(6.0), (r - 6.0).max(0.0), Stroke::new(1.0, Color32::from_white_alpha(8)), egui::StrokeKind::Inside);
                if self.cheeks {
                    let lw = Rect::from_min_max(rect.min, Pos2::new(rect.left() + cw, rect.bottom()));
                    let rw = Rect::from_min_max(Pos2::new(rect.right() - cw, rect.top()), rect.max);
                    for (wood, dir) in [(lw, 1.0), (rw, -1.0)] {
                        // shadow cast onto the steel by the cheek
                        let edge = if dir > 0.0 { wood.right() } else { wood.left() };
                        let strip = Rect::from_min_max(Pos2::new(edge - 3.0, wood.top() + 4.0), Pos2::new(edge + 3.0, wood.bottom() - 4.0)).translate(Vec2::new(dir * 3.0, 0.0));
                        soft_rect(p, strip, 2.0, self.shadow(pal, 0.7), 6.0);
                        self.cheek(p, wood, r.min(cw * 0.4), pal);
                    }
                }
            }
            SurfaceKind::Module => {
                let r = corner(rect, s.radius, 6.0);
                self.plate(p, rect, r, pal.module, pal, 3.0);
                if self.screws && r <= 6.0 && rect.width() > 110.0 && rect.height() > 70.0 {
                    let i = 10.0;
                    let sr = 4.2;
                    for c in [
                        Pos2::new(rect.left() + i, rect.top() + i),
                        Pos2::new(rect.right() - i, rect.top() + i),
                        Pos2::new(rect.left() + i, rect.bottom() - i),
                        Pos2::new(rect.right() - i, rect.bottom() - i),
                    ] {
                        self.screw(p, c, sr, pal);
                    }
                }
            }
            SurfaceKind::Screen => {
                let r = corner(rect, s.radius, 10.0);
                // heavy black bezel, then a deep warm glass
                soft_rect(p, rect.translate(Vec2::new(0.0, 2.0)), r, self.shadow(pal, 0.6), 6.0);
                rrect_gradient(p, rect, r, Color32::from_gray(70), Color32::from_gray(8));
                let bezel = rect.shrink(1.5);
                rrect_gradient(p, bezel, (r - 1.5).max(0.0), Color32::from_gray(34), Color32::from_gray(16));
                let glass = rect.shrink(5.0);
                let gr = (r - 5.0).max(0.0);
                rrect_gradient(p, glass, gr, shade(pal.screen, -0.15), mix(pal.screen, pal.accent, 0.05));
                inner_shadow(p, glass, gr, 1.0);
                rrect_gradient(
                    p,
                    Rect::from_min_max(glass.min, Pos2::new(glass.right(), glass.center().y)).shrink(2.0),
                    gr,
                    Color32::from_white_alpha(5),
                    Color32::TRANSPARENT,
                );
            }
            SurfaceKind::Well => self.recess(p, rect, corner(rect, s.radius, 6.0), pal.well, pal, 0.8),
        }
    }

    fn knob(&self, p: &Painter, k: &KnobLook, pal: &Palette) {
        let (c, r) = (k.center, k.radius);
        let accent = if k.state.enabled { k.accent } else { mix(k.accent, pal.text_dim, 0.7) };
        let ink = if k.state.enabled { pal.text } else { pal.text_dim };
        let ring_r = r + (r * 0.16).clamp(4.0, 9.0);

        if k.arc {
            let w = (r * 0.06).clamp(1.8, 3.0);
            arc(p, c, ring_r, k.angle(0.0), k.angle(1.0), Stroke::new(w + 1.5, shade(pal.well, -0.2)));
            let (a0, a1) = (k.angle(k.origin), k.angle(k.value));
            let (a0, a1) = if a0 <= a1 { (a0, a1) } else { (a1, a0) };
            if self.glow_strength > 0.0 {
                arc(p, c, ring_r, a0, a1, Stroke::new(w + 5.0, alpha(accent, 0.12 * self.glow_strength)));
            }
            arc(p, c, ring_r, a0, a1, Stroke::new(w, accent));
        }
        if k.end_dots {
            let dr = ring_r + if k.arc { 6.0 } else { 0.0 };
            let mut marks = vec![0.0, 1.0];
            if k.origin > 0.0 && k.origin < 1.0 {
                marks.push(k.origin);
            }
            for v in marks {
                let d = Vec2::angled(k.angle(v));
                p.line_segment([c + d * (dr - 2.5), c + d * (dr + 2.5)], Stroke::new(1.4, alpha(ink, 0.85)));
            }
        }
        // engraved scale: short radial lines instead of dots, majors at the ends and middle
        if k.ticks > 1 {
            let arc_push = if k.arc { (r * 0.16).clamp(4.0, 9.0) + 4.0 } else { 0.0 };
            let tr = arc_push + r + if k.led_ring { (r * 0.16).clamp(6.0, 12.0) + 9.0 } else { (r * 0.14).clamp(6.0, 10.0) + 2.0 };
            let n = k.ticks - 1;
            for i in 0..=n {
                let t = i as f32 / n as f32;
                let major = i == 0 || i == n || (n.is_multiple_of(2) && i == n / 2);
                let d = Vec2::angled(k.angle(t));
                let len = if major { 3.5 } else { 2.2 };
                p.line_segment([c + d * (tr - len), c + d * (tr + len)], Stroke::new(if major { 1.6 } else { 1.2 }, alpha(ink, 0.85)));
            }
        }
        let rings = KnobLook { ticks: 0, ..*k };
        basic::knob_ring(p, &rings, pal, self.glow_strength);
        basic::knob_mod(p, k, pal, self.glow_strength);

        let style = if k.style == KnobStyle::Default { self.knob_style } else { k.style };
        if style != KnobStyle::Default {
            self.styled_knob(p, k, style, pal);
            if k.state.active && self.glow_strength > 0.0 {
                p.circle_stroke(c, r + 1.5, Stroke::new(1.0, alpha(accent, 0.45 * self.glow_strength)));
            }
            return;
        }

        // shadow
        soft_circle(p, c + Vec2::new(0.0, r * 0.2), r * 0.98, self.shadow(pal, 0.95), r * 0.45);
        // knurled bakelite skirt
        let hover = if k.state.hovered && k.state.enabled { 0.08 } else { 0.0 };
        disc_gradient(p, c, r, shade(BAKELITE, 0.9 + hover), shade(BAKELITE, -0.6));
        disc_gradient(p, c, r * 0.95, shade(BAKELITE, 0.35 + hover), shade(BAKELITE, -0.35));
        let flutes = ((r * 1.3) as usize).clamp(16, 44);
        for i in 0..flutes {
            let a = i as f32 / flutes as f32 * TAU;
            let d = Vec2::angled(a);
            let lit = (-a.sin()).max(0.0);
            p.line_segment([c + d * r * 0.8, c + d * r * 0.95], Stroke::new(1.3, Color32::from_black_alpha(170)));
            let d2 = Vec2::angled(a + 0.5 * TAU / flutes as f32);
            p.line_segment([c + d2 * r * 0.8, c + d2 * r * 0.94], Stroke::new(0.9, Color32::from_white_alpha((8.0 + 40.0 * lit) as u8)));
        }
        let a = k.angle(k.value);
        let dir = Vec2::angled(a);
        let pw = (r * 0.07).clamp(1.6, 3.4);
        if k.size == KnobSize::Small || !self.metal_caps {
            // solid bakelite dome with a cream pointer line
            let cap = r * 0.8;
            if k.size != KnobSize::Small {
                // turned rings on the cap face, like a moulded bakelite top
                for j in 1..=3 {
                    p.circle_stroke(c, cap * (0.35 + 0.18 * j as f32), Stroke::new(0.8, Color32::from_white_alpha(9)));
                }
            }
            disc_gradient(p, c, cap, shade(BAKELITE, 0.5 + hover), shade(BAKELITE, -0.4));
            disc_gradient(p, c, cap * 0.92, shade(BAKELITE, 0.18 + hover), shade(BAKELITE, -0.1));
            disc_radial(p, c + Vec2::new(-cap * 0.25, -cap * 0.4), cap * 0.5, Color32::from_white_alpha(22), Color32::TRANSPARENT);
            let from = if k.size == KnobSize::Small { 0.18 } else { 0.52 };
            p.line_segment([c + dir * r * from, c + dir * r * 0.93], Stroke::new(pw, ink));
        } else {
            // spun-aluminium cap with a black pointer, cream notch on the skirt
            let cap = r * 0.68;
            disc_gradient(p, c, cap + 1.5, Color32::from_gray(16), Color32::from_gray(60));
            disc_gradient(p, c, cap, Color32::from_gray(222), Color32::from_gray(128));
            for j in 1..=((cap / 3.0) as usize).max(3) {
                let rr = cap * j as f32 / ((cap / 3.0) as usize).max(3) as f32;
                p.circle_stroke(c, rr - 0.5, Stroke::new(0.6, if j % 2 == 0 { Color32::from_white_alpha(26) } else { Color32::from_black_alpha(16) }));
            }
            // conical sheen: bright wedges where the spin catches the light
            for (off, w) in [(-0.62 * PI, 0.35), (0.38 * PI, 0.3)] {
                let pts: Vec<Pos2> = std::iter::once(c).chain(arc_points(c, cap - 0.5, off - w, off + w)).collect();
                p.add(Shape::convex_polygon(pts, Color32::from_white_alpha(34), Stroke::NONE));
            }
            p.circle_stroke(c, cap, Stroke::new(1.0, Color32::from_white_alpha(70)));
            p.line_segment([c + dir * cap * 0.12, c + dir * (cap - 2.0)], Stroke::new(pw, Color32::from_gray(20)));
            p.line_segment([c + dir * r * 0.8, c + dir * r * 0.97], Stroke::new(pw * 0.9, ink));
        }
        if k.state.active && self.glow_strength > 0.0 {
            p.circle_stroke(c, r + 1.5, Stroke::new(1.0, alpha(accent, 0.45 * self.glow_strength)));
        }
    }

    fn fader(&self, p: &Painter, f: &FaderLook, pal: &Palette) {
        let vertical = f.orientation == Orientation::Vertical;
        let r = f.rect;
        let cross = if vertical { r.width() } else { r.height() };
        let slot_w = (cross * 0.22).clamp(5.0, 9.0);
        let (t0, t1) = f.travel();
        let along = if vertical { Vec2::Y } else { Vec2::X };
        let n = if vertical { Vec2::X } else { Vec2::Y };
        let ends = (t0.min(t1) - along * 4.0, t0.max(t1) + along * 4.0);
        let slot = Rect::from_two_pos(ends.0 - n * slot_w * 0.5, ends.1 + n * slot_w * 0.5);

        // engraved scale either side of the slot
        if cross >= slot_w + 12.0 {
            let side = slot_w * 0.5 + 4.0;
            for i in 0..=20 {
                let t = i as f32 / 20.0;
                let pos = t0 + (t1 - t0) * t;
                let len = if i % 5 == 0 { 5.0 } else { 2.5 };
                for s in [-1.0, 1.0] {
                    let a = pos + n * side * s;
                    p.line_segment([a, a + n * len * s], Stroke::new(1.0, alpha(pal.text, if i % 5 == 0 { 0.7 } else { 0.4 })));
                }
            }
        }
        self.recess(p, slot, slot_w * 0.5, shade(pal.well, -0.3), pal, 1.0);
        for e in [ends.0, ends.1] {
            self.chrome_disc(p, e, slot_w * 0.75);
            p.circle_filled(e, slot_w * 0.3, shade(pal.well, -0.3));
        }
        if let Some(level) = f.meter {
            let lv = t0 + (t1 - t0) * level.clamp(0.0, 1.0);
            p.line_segment([t0, lv], Stroke::new(slot_w * 0.9, alpha(f.accent, 0.12 * self.glow_strength)));
            p.line_segment([t0, lv], Stroke::new(2.0, f.accent));
        }

        // chrome ribbed cap
        let tc = f.thumb_center();
        let (tl, tw) = (16.0_f32.min(cross * 0.7).max(12.0), (cross - 2.0).clamp(slot_w + 10.0, 40.0));
        let size = if vertical { Vec2::new(tw, tl) } else { Vec2::new(tl, tw) };
        let thumb = Rect::from_center_size(tc, size);
        soft_rect(p, thumb.translate(Vec2::new(1.0, 4.0)), 3.0, self.shadow(pal, 1.0), 7.0);
        let hl = if f.state.hovered || f.state.active { 0.06 } else { 0.0 };
        rrect_gradient(p, thumb, 3.0, shade(CHROME_HI, hl), shade(CHROME_LO, -0.2));
        rrect_gradient(p, thumb.shrink(1.2), 2.0, shade(CHROME_HI, -0.12 + hl), shade(CHROME_LO, 0.15));
        // ridges across the direction of travel
        let ridges = 5;
        for i in 0..ridges {
            let u = (i as f32 + 0.5) / ridges as f32 - 0.5;
            let mid = tc + along * u * (tl - 4.0);
            let a = mid - n * (tw * 0.5 - 3.0);
            let b = mid + n * (tw * 0.5 - 3.0);
            p.line_segment([a, b], Stroke::new(1.0, Color32::from_black_alpha(if i == ridges / 2 { 150 } else { 80 })));
            p.line_segment([a + along * 1.0, b + along * 1.0], Stroke::new(0.8, Color32::from_white_alpha(70)));
        }
    }

    fn button(&self, p: &Painter, b: &ButtonLook, pal: &Palette) -> Color32 {
        let rect = b.rect;
        let pressed = b.state.active;
        let lit = b.on && b.state.enabled;
        let content = if lit {
            mix(b.accent, Color32::WHITE, 0.2)
        } else if b.state.hovered && b.state.enabled {
            pal.text
        } else {
            pal.text_dim
        };
        match b.shape {
            ButtonShape::Ghost => {
                if b.state.hovered {
                    p.circle_filled(rect.center(), rect.width().min(rect.height()) * 0.5, Color32::from_white_alpha(8));
                }
                content
            }
            ButtonShape::Pill if rect.width() < rect.height() * 1.3 => self.button(p, &ButtonLook { shape: ButtonShape::Round, ..*b }, pal),
            ButtonShape::Round => {
                let c = rect.center();
                let r = rect.width().min(rect.height()) * 0.5;
                soft_circle(p, c + Vec2::new(0.0, 2.0), r, self.shadow(pal, 0.9), 4.0);
                self.chrome_disc(p, c, r);
                let cap = r * if pressed { 0.7 } else { 0.74 };
                disc_gradient(p, c, cap + 1.0, Color32::from_gray(10), Color32::from_gray(50));
                disc_gradient(p, c, cap, shade(BAKELITE, if pressed { 0.1 } else { 0.45 }), shade(BAKELITE, -0.3));
                if lit {
                    if self.glow_strength > 0.0 {
                        soft_circle(p, c, cap * 0.7, alpha(b.accent, 0.3 * self.glow_strength), cap * 0.6);
                    }
                    p.circle_stroke(c, cap - 1.0, Stroke::new(1.2, alpha(b.accent, 0.7)));
                }
                content
            }
            ButtonShape::Pill => {
                let r = 4.0_f32.min(rect.height() * 0.3);
                soft_rect(p, rect.translate(Vec2::new(0.0, 2.0)), r, self.shadow(pal, 0.9), 4.0);
                rrect_gradient(p, rect, r, CHROME_HI, CHROME_LO);
                let cap = rect.shrink(if pressed { 3.0 } else { 2.5 });
                self.bakelite_cap(p, cap, (r - 2.0).max(1.0), pressed);
                if lit && self.glow_strength > 0.0 {
                    soft_rect(p, cap.shrink2(Vec2::new(cap.width() * 0.2, cap.height() * 0.3)), 4.0, alpha(b.accent, 0.28 * self.glow_strength), cap.height() * 0.4);
                }
                content
            }
        }
    }

    fn display(&self, p: &Painter, d: &DisplayLook, pal: &Palette) {
        let rect = d.rect;
        let r = corner(rect, d.radius, 8.0);
        soft_rect(p, rect.translate(Vec2::new(0.0, 2.0)), r, self.shadow(pal, 0.7), 5.0);
        // chrome bezel, black lip
        rrect_gradient(p, rect, r, CHROME_HI, CHROME_LO);
        let lip = rect.shrink(2.0);
        rrect_gradient(p, lip, (r - 2.0).max(0.0), Color32::from_gray(8), Color32::from_gray(40));
        let glass = rect.shrink(3.5);
        let gr = (r - 3.5).max(0.0);
        if d.lit {
            rrect_gradient(p, glass, gr, mix(pal.screen, d.tint, 0.14), mix(pal.screen, d.tint, 0.34));
            if self.glow_strength > 0.0 {
                soft_rect(p, glass.shrink2(Vec2::new(glass.width() * 0.18, glass.height() * 0.25)), gr, alpha(d.tint, 0.14 * self.glow_strength), glass.height() * 0.35);
            }
        } else {
            rrect_gradient(p, glass, gr, shade(pal.screen, -0.1), shade(pal.screen, 0.08));
        }
        inner_shadow(p, glass, gr, 1.0);
        let upper = Rect::from_min_max(glass.min, Pos2::new(glass.right(), glass.top() + glass.height() * 0.42));
        rrect_gradient(p, upper.shrink2(Vec2::new(2.0, 1.0)), gr, Color32::from_white_alpha(14), Color32::TRANSPARENT);
    }

    fn meter(&self, p: &Painter, m: &MeterLook, pal: &Palette) {
        let vertical = m.orientation == Orientation::Vertical;
        let r = m.rect;
        self.recess(p, r, 2.0, shade(pal.well, -0.2), pal, 0.9);
        let inner = r.shrink(2.5);
        let len = if vertical { inner.height() } else { inner.width() };
        // incandescent lamp segments, always
        let n = m.segments.map(|s| s as usize).unwrap_or(((len / 7.0) as usize).max(4));
        let level = m.level.clamp(0.0, 1.0);
        let gap = 1.5;
        for i in 0..n {
            let t0 = i as f32 / n as f32;
            let t1 = (i + 1) as f32 / n as f32;
            let lit = if m.inverted { 1.0 - t1 < level } else { t0 < level };
            let tm = if m.inverted { 1.0 - (t0 + t1) * 0.5 } else { (t0 + t1) * 0.5 };
            let c = gradient_stops(&m.stops, tm);
            let seg = match (vertical, m.inverted) {
                (true, false) => Rect::from_min_max(Pos2::new(inner.left(), inner.bottom() - len * t1 + gap * 0.5), Pos2::new(inner.right(), inner.bottom() - len * t0 - gap * 0.5)),
                (true, true) => Rect::from_min_max(Pos2::new(inner.left(), inner.top() + len * t0 + gap * 0.5), Pos2::new(inner.right(), inner.top() + len * t1 - gap * 0.5)),
                (false, false) => Rect::from_min_max(Pos2::new(inner.left() + len * t0 + gap * 0.5, inner.top()), Pos2::new(inner.left() + len * t1 - gap * 0.5, inner.bottom())),
                (false, true) => Rect::from_min_max(Pos2::new(inner.right() - len * t1 + gap * 0.5, inner.top()), Pos2::new(inner.right() - len * t0 - gap * 0.5, inner.bottom())),
            };
            if lit {
                if self.glow_strength > 0.0 {
                    soft_rect(p, seg, 1.0, alpha(c, 0.25 * self.glow_strength), 3.0);
                }
                rrect_gradient(p, seg, 1.0, shade(c, 0.25), shade(c, -0.15));
            } else {
                p.rect_filled(seg, 1.0, mix(shade(pal.well, -0.2), c, 0.1));
            }
        }
        if let Some(pk) = m.peak {
            let pk = pk.clamp(0.0, 1.0);
            let c = gradient_stops(&m.stops, pk);
            let (a, b) = if vertical {
                let y = inner.bottom() - inner.height() * pk;
                (Pos2::new(inner.left(), y), Pos2::new(inner.right(), y))
            } else {
                let x = inner.left() + inner.width() * pk;
                (Pos2::new(x, inner.top()), Pos2::new(x, inner.bottom()))
            };
            p.line_segment([a, b], Stroke::new(1.5, shade(c, 0.3)));
        }
    }

    fn handle(&self, p: &Painter, h: &HandleLook, pal: &Palette) {
        let r = h.radius * if h.state.hovered || h.state.active { 1.12 } else { 1.0 };
        let c = h.center;
        soft_circle(p, c + Vec2::new(0.0, 2.0), r * 1.1, self.shadow(pal, 0.9), r * 0.8);
        if self.glow_strength > 0.0 && (h.selected || h.state.active) {
            soft_circle(p, c, r * 1.4, alpha(h.color, 0.3 * self.glow_strength), r * 1.2);
        }
        self.chrome_disc(p, c, r);
        disc_gradient(p, c, r * 0.55, shade(h.color, 0.3), shade(h.color, -0.3));
        if h.selected {
            p.circle_stroke(c, r + 3.0, Stroke::new(1.2, alpha(h.color, 0.8)));
        }
    }

    fn pad(&self, p: &Painter, d: &PadLook, pal: &Palette) {
        let rect = d.rect;
        let r = d.radius.min(4.0);
        let lvl = d.level.clamp(0.0, 1.0);
        match d.kind {
            PadKind::Chip | PadKind::Pad => {
                let pressed = d.state.active;
                soft_rect(p, rect.translate(Vec2::new(0.0, 1.5)), r, self.shadow(pal, 0.8), 3.0);
                rrect_gradient(p, rect, r, mix(pal.module, pal.highlight, 0.6), shade(pal.module, -0.5));
                let cap = rect.shrink(if pressed { 2.5 } else { 2.0 });
                self.bakelite_cap(p, cap, (r - 1.5).max(1.0), pressed);
                if d.on {
                    let g = if d.kind == PadKind::Pad { 0.25 + 0.55 * lvl } else { 0.3 };
                    if self.glow_strength > 0.0 {
                        soft_rect(p, cap.shrink(cap.height() * 0.2), 3.0, alpha(d.accent, g * self.glow_strength), cap.height() * 0.4);
                    }
                    let bar = Rect::from_min_max(Pos2::new(cap.left() + 4.0, cap.bottom() - 3.5), Pos2::new(cap.right() - 4.0, cap.bottom() - 2.0));
                    p.rect_filled(bar, 1.0, alpha(d.accent, 0.85));
                }
                if d.state.hovered && !d.on {
                    p.rect_filled(cap, r, Color32::from_white_alpha(5));
                }
            }
            PadKind::Cell => {
                if d.on {
                    let c = mix(shade(d.accent, -0.6), d.accent, 0.35 + 0.65 * lvl);
                    if self.glow_strength > 0.0 {
                        soft_rect(p, rect, r, alpha(c, 0.3 * self.glow_strength), 5.0);
                    }
                    rrect_gradient(p, rect, r, shade(c, 0.3), shade(c, -0.2));
                    disc_radial(p, rect.center(), rect.width().min(rect.height()) * 0.4, alpha(Color32::WHITE, 0.18), Color32::TRANSPARENT);
                } else {
                    let base = if d.state.hovered { shade(pal.well, 0.25) } else { pal.well };
                    self.recess(p, rect, r, base, pal, 0.5);
                }
            }
        }
    }

    fn key(&self, p: &Painter, k: &KeyLook, pal: &Palette) {
        let rect = k.rect;
        let tint = k.highlight.unwrap_or(pal.accent);
        if k.black {
            let travel = if k.pressed { 2.0 } else { 0.0 };
            soft_rect(p, rect.translate(Vec2::new(1.5, 3.0 - travel)), 2.0, self.shadow(pal, 1.0), 4.0);
            let mut base = Color32::from_gray(22);
            if k.pressed {
                base = mix(base, tint, 0.5);
            } else if let Some(h) = k.highlight {
                base = mix(base, h, 0.4);
            }
            rrect_gradient(p, rect, 2.0, shade(base, 0.2), shade(base, -0.3));
            let face = Rect::from_min_max(rect.min + Vec2::new(2.0, 0.0), Pos2::new(rect.right() - 2.0, rect.bottom() - 6.0 + travel));
            rrect_gradient(p, face, 1.5, shade(base, if k.state.hovered { 0.3 } else { 0.12 }), shade(base, 0.4));
        } else {
            // ivory
            let mut base = self.dial;
            if k.pressed {
                base = mix(base, tint, 0.45);
            } else if let Some(h) = k.highlight {
                base = mix(base, h, 0.3);
            } else if k.state.hovered {
                base = shade(base, -0.05);
            }
            rrect_gradient(p, rect, 2.5, shade(base, -0.15), shade(base, -0.35));
            let face = Rect::from_min_max(rect.min + Vec2::new(1.0, 0.0), Pos2::new(rect.right() - 1.0, rect.bottom() - if k.pressed { 2.0 } else { 5.0 }));
            rrect_gradient(p, face, 2.5, shade(base, -0.1), base);
        }
    }

    fn segmented(&self, p: &Painter, s: &SegmentedLook, pal: &Palette) {
        let r = 4.0_f32.min(s.rect.height() * 0.3);
        self.recess(p, s.rect, r, shade(pal.well, -0.2), pal, 0.9);
        let sel = s.selected.shrink(3.0);
        soft_rect(p, sel.translate(Vec2::new(0.0, 1.5)), r, self.shadow(pal, 0.9), 3.0);
        self.bakelite_cap(p, sel, (r - 1.0).max(1.0), false);
        let y = sel.bottom() - 2.5;
        let (x0, x1) = (sel.left() + 6.0, sel.right() - 6.0);
        if self.glow_strength > 0.0 {
            p.line_segment([Pos2::new(x0, y), Pos2::new(x1, y)], Stroke::new(4.0, alpha(s.accent, 0.15 * self.glow_strength)));
        }
        p.line_segment([Pos2::new(x0, y), Pos2::new(x1, y)], Stroke::new(1.2, alpha(s.accent, 0.85)));
    }

    fn rail(&self, p: &Painter, r: &RailLook<'_>, pal: &Palette) {
        if r.path.len() >= 2 {
            let pts = r.path.to_vec();
            p.add(Shape::line(pts.clone(), Stroke::new(6.0, shade(pal.well, -0.4))));
            p.add(Shape::line(pts.iter().map(|q| *q + Vec2::new(0.0, 1.0)).collect::<Vec<_>>(), Stroke::new(4.0, alpha(pal.highlight, 0.25))));
            p.add(Shape::line(pts, Stroke::new(4.0, shade(pal.well, -0.2))));
        }
        for (i, s) in r.stops.iter().enumerate() {
            if i == r.selected {
                self.led(p, &LedLook { center: *s, radius: 4.5, color: r.accent, level: 1.0 }, pal);
            } else {
                let c = if r.hovered == Some(i) { shade(CHROME_LO, 0.3) } else { CHROME_LO };
                disc_gradient(p, *s, 4.5, shade(c, 0.6), shade(c, -0.4));
            }
        }
    }

    fn led(&self, p: &Painter, l: &LedLook, pal: &Palette) {
        let lv = l.level.clamp(0.0, 1.0);
        let c = l.center;
        let r = l.radius;
        // chrome bezel, faceted jewel
        soft_circle(p, c + Vec2::new(0.0, 1.0), r + 2.5, self.shadow(pal, 0.8), 3.0);
        self.chrome_disc(p, c, r + 2.2);
        if lv > 0.0 && self.glow_strength > 0.0 {
            soft_circle(p, c, r * 1.8, alpha(l.color, 0.4 * lv * self.glow_strength), r * 2.4);
        }
        let hot = mix(l.color, Color32::from_rgb(255, 244, 214), 0.55);
        disc_radial(p, c, r, mix(shade(l.color, -0.75), hot, lv), mix(shade(l.color, -0.85), shade(l.color, -0.1), lv));
        for i in 0..6 {
            let a = i as f32 / 6.0 * TAU + 0.3;
            p.line_segment([c, c + Vec2::angled(a) * r * 0.9], Stroke::new(0.6, Color32::from_black_alpha((30.0 + 30.0 * (1.0 - lv)) as u8)));
        }
        p.circle_filled(c + Vec2::new(-r * 0.32, -r * 0.38), r * 0.26, Color32::from_white_alpha((60.0 + 140.0 * lv) as u8));
    }

    fn switch(&self, p: &Painter, s: &SwitchLook, pal: &Palette) {
        if self.photo_toggles && self.photo_switch(p, s, pal) {
            return;
        }
        // Bat-handle toggle. A tall rect swings the lever down (off) to up (on);
        // a wide one swings it left (off) to right (on).
        let rect = s.rect;
        let c = rect.center();
        let vertical = rect.height() > rect.width();
        let (long, short) = if vertical { (rect.height(), rect.width()) } else { (rect.width(), rect.height()) };
        let rh = short * 0.5;
        let on_dir = if vertical { Vec2::new(0.0, -1.0) } else { Vec2::new(1.0, 0.0) };
        // escutcheon plate
        let plate = if vertical { Rect::from_center_size(c, Vec2::new(short, long * 0.92)) } else { Rect::from_center_size(c, Vec2::new(long * 0.9, short)) };
        self.recess(p, plate, 4.0, shade(pal.well, 0.1), pal, 0.6);
        if s.t > 0.0 && self.glow_strength > 0.0 {
            soft_circle(p, c, rh * 0.9, alpha(s.accent, 0.3 * s.t * self.glow_strength), rh * 0.8);
        }
        // threaded bushing and hex nut
        self.chrome_disc(p, c, rh * 0.8);
        let hex: Vec<Pos2> = (0..6).map(|i| c + Vec2::angled(i as f32 / 6.0 * TAU + PI / 6.0) * rh * 0.62).collect();
        fill_convex(p, &hex, |q| mix(CHROME_HI, CHROME_LO, ((q.y - (c.y - rh)) / (2.0 * rh)).clamp(0.0, 1.0)));
        p.add(Shape::closed_line(hex, Stroke::new(0.8, Color32::from_black_alpha(110))));
        p.circle_filled(c, rh * 0.36, Color32::from_gray(30));
        // lever: -1 = off, +1 = on; it foreshortens as it passes the viewer
        let pos = 2.0 * s.t - 1.0;
        let sign = if pos >= 0.0 { 1.0 } else { -1.0 };
        let reach = long * 0.42 * pos.abs().max(0.14);
        let dir = on_dir * sign;
        let lift = if vertical { Vec2::ZERO } else { Vec2::new(0.0, -rh * 0.15 * (1.0 - pos.abs())) };
        let tip = c + dir * reach + lift;
        let w0 = rh * 0.5;
        let w1 = rh * 0.34;
        // the lever's shadow falls down and to the right
        p.line_segment([c + Vec2::new(2.0, 3.0), tip + Vec2::new(3.0, 4.0)], Stroke::new(w0, self.shadow(pal, 0.7)));
        let nperp = Vec2::new(-dir.y, dir.x);
        let quad = vec![c + nperp * w0 * 0.5, tip + nperp * w1 * 0.5, tip - nperp * w1 * 0.5, c - nperp * w0 * 0.5];
        // shade across the lever: lit from the upper left
        let across = if vertical { Vec2::X } else { Vec2::Y };
        let lo = (c - across * w0 * 0.5).to_vec2().dot(across);
        fill_convex(p, &quad, |q| mix(CHROME_HI, CHROME_LO, ((q.to_vec2().dot(across) - lo) / w0).clamp(0.0, 1.0)));
        p.line_segment([c - across * w0 * 0.18, tip - across * w1 * 0.18], Stroke::new(1.0, Color32::from_white_alpha(170)));
        // ball end, bigger when it points towards the viewer
        let ball = w1 * (0.8 + 0.25 * (1.0 - pos.abs()));
        soft_circle(p, tip + Vec2::new(1.5, 2.5), ball, self.shadow(pal, 0.6), 3.0);
        disc_gradient(p, tip, ball, CHROME_HI, CHROME_LO);
        p.circle_filled(tip + Vec2::new(-ball * 0.3, -ball * 0.35), ball * 0.28, Color32::from_white_alpha(210));
        if s.state.hovered {
            p.circle_stroke(c, rh * 0.86, Stroke::new(1.0, alpha(pal.text, 0.25)));
        }
    }

    fn vu_meter(&self, p: &Painter, v: &VuLook<'_>, pal: &Palette) {
        let rect = v.rect;
        // bakelite bezel
        soft_rect(p, rect.translate(Vec2::new(0.0, 3.0)), 6.0, self.shadow(pal, 0.9), 8.0);
        rrect_gradient(p, rect, 6.0, Color32::from_gray(68), Color32::from_gray(6));
        rrect_gradient(p, rect.shrink(1.5), 5.0, Color32::from_gray(30), Color32::from_gray(14));
        let face = rect.shrink(6.0);
        rrect_gradient(p, face.expand(1.0), 4.0, Color32::from_gray(4), Color32::from_gray(40));
        // backlit cream enamel, warmest at the bottom where the lamp sits
        let warm = mix(self.dial, v.tint, 0.28);
        rrect_gradient(p, face, 3.0, mix(self.dial, warm, 0.3), shade(warm, -0.04));
        if self.glow_strength > 0.0 {
            let pool = Rect::from_min_max(Pos2::new(face.left() + face.width() * 0.15, face.center().y), Pos2::new(face.right() - face.width() * 0.15, face.bottom()));
            soft_rect(p, pool, 6.0, alpha(v.tint, 0.22 * self.glow_strength), face.height() * 0.35);
        }
        let ink = self.ink;
        let red = Color32::from_rgb(196, 44, 32);
        let pivot = Pos2::new(face.center().x, face.bottom() + face.height() * 0.22);
        let rad = face.height() * 0.88;
        let p2 = p.with_clip_rect(face.shrink(1.0));
        let ang = basic::vu_angle;
        arc(&p2, pivot, rad, ang(-0.01), ang(v.zero), Stroke::new(1.2, ink));
        arc(&p2, pivot, rad + 3.0, ang(v.zero), ang(1.01), Stroke::new(5.0, red));
        arc(&p2, pivot, rad, ang(v.zero), ang(1.01), Stroke::new(1.2, red));
        // minor ticks between the marks
        for w in v.marks.windows(2) {
            let m = (w[0].0 + w[1].0) * 0.5;
            let d = Vec2::angled(ang(m));
            p2.line_segment([pivot + d * rad, pivot + d * (rad + 4.0)], Stroke::new(0.8, if m > v.zero { red } else { ink }));
        }
        for (t, l) in v.marks {
            let d = Vec2::angled(ang(*t));
            let c = if *t > v.zero + 1e-3 { red } else { ink };
            p2.line_segment([pivot + d * rad, pivot + d * (rad + 8.0)], Stroke::new(1.4, c));
            if !l.is_empty() {
                p2.text(pivot + d * (rad + 16.0), Align2::CENTER_CENTER, *l, v.scale_font.clone(), c);
            }
        }
        p2.text(Pos2::new(face.center().x, face.bottom() - face.height() * 0.34), Align2::CENTER_CENTER, v.label, v.label_font.clone(), alpha(ink, 0.85));
        // needle with a soft shadow on the dial
        let a = ang(v.needle);
        let tip = pivot + Vec2::angled(a) * (rad + 12.0);
        let base = pivot + Vec2::angled(a) * (face.height() * 0.3);
        p2.line_segment([base + Vec2::new(2.0, 3.0), tip + Vec2::new(2.0, 3.0)], Stroke::new(2.2, Color32::from_black_alpha(45)));
        p2.line_segment([base, tip], Stroke::new(1.6, Color32::from_rgb(16, 14, 12)));
        // pivot hood
        let hood = Rect::from_min_max(Pos2::new(face.left(), face.bottom() - face.height() * 0.13), face.max);
        rrect_gradient(p, hood, 2.0, Color32::from_gray(42), Color32::from_gray(10));
        p.line_segment([hood.left_top(), hood.right_top()], Stroke::new(1.0, Color32::from_white_alpha(30)));
        // glass
        let upper = Rect::from_min_max(face.min, Pos2::new(face.right(), face.top() + face.height() * 0.45));
        rrect_gradient(p, upper.shrink(1.0), 3.0, Color32::from_white_alpha(40), Color32::TRANSPARENT);
        if v.peak {
            self.led(p, &LedLook { center: Pos2::new(face.right() - 11.0, face.top() + 11.0), radius: 3.5, color: Color32::from_rgb(255, 70, 50), level: 1.0 }, pal);
        }
    }
}

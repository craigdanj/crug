//! Bitmap artwork for skins: PNG decoding, a texture cache and drawing.
//!
//! Skins normally paint with vector shapes, but photographic parts (toggle
//! levers, knob caps) look best as images. A [`Sprite`] is a PNG embedded in
//! the binary; it is decoded and uploaded once per egui context, then drawn
//! into any rect, optionally rotated.
//!
//! ```no_run
//! # let painter: egui::Painter = unimplemented!();
//! use crug::sprite::Sprite;
//! const LEVER: Sprite = Sprite::new("my-skin/lever", include_bytes!("../assets/vintage/toggle-up.png"));
//! let rect = egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(30.0, 48.0));
//! LEVER.paint(&painter, rect, 0.0);
//! ```

use egui::{emath::Rot2, Color32, ColorImage, Context, Id, Mesh, Painter, Pos2, Rect, Shape, TextureFilter, TextureHandle, TextureOptions, TextureWrapMode, Vec2};
use std::io::Cursor;

/// A PNG embedded in the binary, uploaded to the GPU on first use.
#[derive(Clone, Copy, Debug)]
pub struct Sprite {
    /// Unique name; also the texture's debug name.
    pub key: &'static str,
    pub png: &'static [u8],
    /// Texture coordinates outside 0..1 mirror the image (for tiling textures).
    pub mirrored_repeat: bool,
}

impl Sprite {
    pub const fn new(key: &'static str, png: &'static [u8]) -> Self {
        Self { key, png, mirrored_repeat: false }
    }

    /// A texture that tiles: UVs beyond 0..1 repeat it, mirrored each time so
    /// there is never a hard seam.
    pub const fn tiling(key: &'static str, png: &'static [u8]) -> Self {
        Self { key, png, mirrored_repeat: true }
    }

    /// The uploaded texture, or `None` if the PNG could not be decoded.
    pub fn texture(&self, ctx: &Context) -> Option<TextureHandle> {
        let id = Id::unique(("crug::sprite", self.key));
        if let Some(cached) = ctx.data(|d| d.get_temp::<Option<TextureHandle>>(id)) {
            return cached;
        }
        let tex = decode_png(self.png).map(|img| {
            // mipmaps keep large artwork smooth when drawn small
            let wrap_mode = if self.mirrored_repeat { TextureWrapMode::MirroredRepeat } else { TextureWrapMode::ClampToEdge };
            let opts = TextureOptions { mipmap_mode: Some(TextureFilter::Linear), wrap_mode, ..TextureOptions::LINEAR };
            ctx.load_texture(self.key, img, opts)
        });
        ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
        tex
    }

    /// Width / height of the image (1.0 if it can't be decoded).
    pub fn aspect(&self, ctx: &Context) -> f32 {
        self.texture(ctx).map(|t| t.aspect_ratio()).unwrap_or(1.0)
    }

    /// Draw the whole image into `rect`, rotated by `angle` radians about its
    /// centre. Returns `false` (drawing nothing) if the image is unusable.
    pub fn paint(&self, p: &Painter, rect: Rect, angle: f32) -> bool {
        self.paint_tinted(p, rect, angle, Color32::WHITE)
    }

    /// As [`paint`](Self::paint), multiplied by `tint` (use alpha to fade).
    pub fn paint_tinted(&self, p: &Painter, rect: Rect, angle: f32, tint: Color32) -> bool {
        let Some(tex) = self.texture(p.ctx()) else { return false };
        let mut mesh = Mesh::with_texture(tex.id());
        mesh.add_rect_with_uv(rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), tint);
        if angle != 0.0 {
            mesh.rotate(Rot2::from_angle(angle), rect.center());
        }
        p.add(Shape::mesh(mesh));
        true
    }

    /// Fill a convex polygon with the image, `uv` giving the texture coordinate
    /// of each point (go beyond 0..1 to tile a [`tiling`](Self::tiling) sprite).
    pub fn fill_convex(&self, p: &Painter, pts: &[Pos2], uv: impl Fn(Pos2) -> Pos2, tint: Color32) -> bool {
        let Some(tex) = self.texture(p.ctx()) else { return false };
        if pts.len() < 3 {
            return true;
        }
        let mut mesh = Mesh::with_texture(tex.id());
        for q in pts {
            mesh.vertices.push(egui::epaint::Vertex { pos: *q, uv: uv(*q), color: tint });
        }
        for i in 1..pts.len() as u32 - 1 {
            mesh.add_triangle(0, i, i + 1);
        }
        p.add(Shape::mesh(mesh));
        true
    }

    /// The largest rect with the image's aspect ratio that fits in `bounds`
    /// (with the image turned by a quarter turn if `quarter_turn`), centred.
    pub fn fit(&self, ctx: &Context, bounds: Rect, quarter_turn: bool) -> Rect {
        let a = self.aspect(ctx);
        let (bw, bh) = if quarter_turn { (bounds.height(), bounds.width()) } else { (bounds.width(), bounds.height()) };
        let size = if bw / bh > a { Vec2::new(bh * a, bh) } else { Vec2::new(bw, bw / a) };
        Rect::from_center_size(bounds.center(), size)
    }
}

/// Decode a PNG of any colour type into an sRGB [`ColorImage`].
pub fn decode_png(bytes: &[u8]) -> Option<ColorImage> {
    let mut dec = png::Decoder::new(Cursor::new(bytes));
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let (w, h) = (info.width as usize, info.height as usize);
    let data = &buf[..info.buffer_size()];
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => data.to_vec(),
        png::ColorType::Rgb => data.as_chunks::<3>().0.iter().flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => data.as_chunks::<2>().0.iter().flat_map(|c| [c[0], c[0], c[0], c[1]]).collect(),
        png::ColorType::Grayscale => data.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return None, // expanded by normalize_to_color8
    };
    (rgba.len() == w * h * 4).then(|| ColorImage::from_rgba_unmultiplied([w, h], &rgba))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_the_vintage_toggles() {
        for png in [&include_bytes!("../assets/vintage/toggle-up.png")[..], &include_bytes!("../assets/vintage/toggle-down.png")[..]] {
            let img = decode_png(png).expect("decodes");
            assert_eq!(img.resolution(), [242, 384]);
            // corners are transparent, the nut in the middle is opaque
            assert_eq!(img.pixels()[0].a(), 0);
            assert_eq!(img.pixels()[img.width() * img.height() / 2 + img.width() / 2].a(), 255);
        }
    }

    #[test]
    fn rejects_garbage() {
        assert!(decode_png(b"not a png").is_none());
    }
}

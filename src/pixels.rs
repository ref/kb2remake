//! Pictures in memory and on the canvas: what all screens do with pixels.

use crate::rules::Pos;
use macroquad::prelude::*;

/// A tile, a creature or an icon in the sheets of 1993. Its pixels were taller
/// than wide.
pub const TILE_W: usize = 96;
pub const TILE_H: usize = 60;

pub type Pixel = [u8; 4];

pub fn vec(p: Pos) -> Vec2 {
    vec2(p.0 as f32, p.1 as f32)
}

pub fn rgb(c: u32) -> Pixel {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]
}

/// Reads a picture that is a part of the program.
pub fn decode(bytes: &[u8]) -> Image {
    Image::from_file_with_format(bytes, Some(ImageFormat::Png)).expect("embedded art is valid")
}

/// The pixels of a part of a picture: left, top, width and height.
pub fn cut(image: &Image, (left, top, w, h): (usize, usize, usize, usize)) -> Vec<Pixel> {
    let data = image.get_image_data();
    (0..w * h).map(|i| data[(top + i / w) * image.width() + left + i % w]).collect()
}

/// A tile of a sheet with four of them in a row.
pub fn cut_tile(sheet: &Image, n: usize) -> Vec<Pixel> {
    cut(sheet, (n % 4 * TILE_W, n / 4 * TILE_H, TILE_W, TILE_H))
}

pub fn enlarge(pixels: &[Pixel], w: usize, by: (usize, usize)) -> Image {
    let h = pixels.len() / w;
    let mut bytes = Vec::with_capacity(pixels.len() * by.0 * by.1 * 4);
    for y in 0..h * by.1 {
        for x in 0..w * by.0 {
            bytes.extend(pixels[y / by.1 * w + x / by.0]);
        }
    }
    Image { bytes, width: (w * by.0) as u16, height: (h * by.1) as u16 }
}

pub fn upload(image: &Image, filter: FilterMode) -> Texture2D {
    let texture = Texture2D::from_image(image);
    texture.set_filter(filter);
    texture
}

/// A picture whose pixels are seen.
pub fn crisp(pixels: &[Pixel], w: usize) -> Texture2D {
    let texture = Texture2D::from_rgba8(w as u16, (pixels.len() / w) as u16, pixels.as_flattened());
    texture.set_filter(FilterMode::Nearest);
    texture
}

/// Enlarged by whole pixels first, so that a smooth fit to the window stays crisp.
pub fn smooth(pixels: &[Pixel], w: usize, by: (usize, usize)) -> Texture2D {
    upload(&enlarge(pixels, w, by), FilterMode::Linear)
}

/// The redrawn land is drawn here in art pixels, then enlarged by a whole number.
/// This keeps every pixel on the screen square and equally large.
pub struct Canvas {
    target: RenderTarget,
    size: Vec2,
}

impl Canvas {
    pub fn new(size: Vec2) -> Self {
        let target = render_target(size.x as u32, size.y as u32);
        target.texture.set_filter(FilterMode::Nearest);
        Canvas { target, size }
    }
    pub fn begin(&mut self, size: Vec2) {
        if size != self.size {
            *self = Canvas::new(size);
        }
        let mut camera = Camera2D::from_display_rect(Rect::new(0.0, 0.0, size.x, size.y));
        camera.render_target = Some(self.target.clone());
        set_camera(&camera);
    }
    pub fn show(&self, at: Vec2, unit: f32) {
        set_default_camera();
        let params = DrawTextureParams {
            dest_size: Some(self.size * unit),
            // Rendered pictures are stored bottom row first.
            flip_y: true,
            ..Default::default()
        };
        draw_texture_ex(&self.target.texture, at.x, at.y, WHITE, params);
    }
}

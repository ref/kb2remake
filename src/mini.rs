//! Small figures for the maps: a picture of the game made smaller, with a dark
//! line and a bright one around it, so that it stands out on any ground.

use crate::pixels::{Pixel, crisp, rgb};
use macroquad::prelude::*;

const DARK: Pixel = [20, 16, 24, 255];

/// Left, top, width and height of a part of a picture in pixels.
pub type Part = (usize, usize, usize, usize);

pub struct Mini {
    pixels: Vec<Pixel>,
    w: usize,
}

/// A part of a picture without its empty borders.
pub fn solid(image: &Image, (left, top, w, h): Part) -> Part {
    let data = image.get_image_data();
    let full = |x: usize, y: usize| data[y * image.width as usize + x][3] == 255;
    let (mut x0, mut y0, mut x1, mut y1) = (left + w, top + h, left, top);
    for (x, y) in (top..top + h).flat_map(|y| (left..left + w).map(move |x| (x, y))) {
        if full(x, y) {
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
        }
    }
    if x0 < x1 { (x0, y0, x1 - x0, y1 - y0) } else { (left, top, w, h) }
}

impl Mini {
    /// Every new pixel is the average of what it covers, a little brighter.
    pub fn new(image: &Image, (left, top, wide, high): Part, size: Vec2) -> Mini {
        const LOOKS: usize = 8;
        let data = image.get_image_data();
        let (w, h) = (size.x.round().max(1.0) as usize, size.y.round().max(1.0) as usize);
        let pixels = (0..w * h)
            .map(|i| {
                let mut sum = [0u32; 4];
                for n in 0..LOOKS * LOOKS {
                    let x = left + ((i % w) * LOOKS + n % LOOKS) * wide / (w * LOOKS);
                    let y = top + ((i / w) * LOOKS + n / LOOKS) * high / (h * LOOKS);
                    let p = data[y * image.width as usize + x];
                    // Shadows are see-through and do not belong to the figure.
                    if p[3] == 255 {
                        (0..3).for_each(|c| sum[c] += p[c] as u32);
                        sum[3] += 1;
                    }
                }
                if sum[3] < 28 {
                    return [0; 4];
                }
                let [r, g, b] = [0, 1, 2].map(|c| (sum[c] * 9 / 8 / sum[3]).min(255) as u8);
                [r, g, b, 255]
            })
            .collect();
        Mini { pixels, w }
    }

    /// Other colours for red, green and blue from 0 to 255.
    pub fn recolored(mut self, change: impl Fn([f32; 3]) -> [f32; 3]) -> Mini {
        for p in self.pixels.iter_mut().filter(|p| p[3] > 0) {
            let [r, g, b] = change([p[0], p[1], p[2]].map(f32::from)).map(|v| v.clamp(0.0, 255.0) as u8);
            *p = [r, g, b, 255];
        }
        self
    }

    /// The dark line and outside of it the bright one, `thick` pixels wide.
    pub fn outlined(self, bright: u32, thick: usize) -> Mini {
        (0..thick).fold(self.ringed(DARK), |mini, _| mini.ringed(rgb(bright)))
    }

    fn ringed(self, color: Pixel) -> Mini {
        let (w, h) = (self.w as i32, (self.pixels.len() / self.w) as i32);
        let at = |x: i32, y: i32| {
            let inside = (0..w).contains(&x) && (0..h).contains(&y);
            if inside { self.pixels[(y * w + x) as usize] } else { [0; 4] }
        };
        let pixels = (-1..=h)
            .flat_map(|y| (-1..=w).map(move |x| (x, y)))
            .map(|(x, y)| {
                let beside = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| at(x + d.0, y + d.1)[3] > 0);
                if at(x, y)[3] == 0 && beside { color } else { at(x, y) }
            })
            .collect();
        Mini { pixels, w: self.w + 2 }
    }

    pub fn texture(&self) -> Texture2D {
        crisp(&self.pixels, self.w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_figure_gets_both_lines() {
        let mut image = Image::gen_image_color(12, 12, Color::new(0.0, 0.0, 0.0, 0.0));
        (0..16).for_each(|i| image.set_pixel(4 + i % 4, 2 + i / 4, RED));
        let part = solid(&image, (0, 0, 12, 12));
        assert_eq!(part, (4, 2, 4, 4));
        let mini = Mini::new(&image, part, vec2(2.0, 2.0)).outlined(0xf4f3e8, 2);
        assert_eq!((mini.w, mini.pixels.len()), (8, 64));
        let row: Vec<_> = mini.pixels[24..32].iter().map(|p| p[2]).collect();
        let (red, dark, white) = (mini.pixels[27][2], DARK[2], 0xe8);
        assert_eq!(row, [white, white, dark, red, red, dark, white, white]);
        assert_eq!(mini.pixels[0], [0; 4]);
    }
}

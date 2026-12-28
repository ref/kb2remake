//! Makes the small pictures of `assets/ready`, which are built into the game, from
//! the large ones of `assets/hd`. Only a tool of the developer: it is a part of the
//! tests, never of the game. After a large picture has changed:
//!
//!     cargo test --release bake_pictures -- --ignored

use crate::battle_view::{NEW_FRAME, REDRAWN};
use crate::palette::shared;
use crate::ready;
use crate::sprites::{KINDS, masks, shrink_crisp, shrink_whole, solid};
use crate::rules::ARMY;
use crate::status::{BIG, BIG_H, FILES};
use crate::terrain::{GRID, Style};
use macroquad::prelude::*;
use std::path::{Path, PathBuf};

type Pixels = Vec<[u8; 4]>;

fn folder(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join(name)
}

/// Reads `assets/hd/<name>`.
fn large(name: &str) -> Image {
    let files = ["png", "jpg", "jpeg"].map(|e| folder("hd").join(format!("{name}.{e}")));
    let file = files.iter().find(|f| f.exists()).unwrap_or_else(|| panic!("assets/hd has no {name}"));
    Image::from_file_with_format(&std::fs::read(file).unwrap(), None).unwrap()
}

/// Shrinks a part of a picture (left, top, right, bottom) to `ow` x `oh` art
/// pixels. Colours are averaged, so thin lines get lighter but never vanish and
/// never turn into specks; then contrast is restored and colours are reduced.
fn shrink(
    image: &Image,
    (x0, y0, x1, y1): (usize, usize, usize, usize),
    (ow, oh): (usize, usize),
) -> Vec<[u8; 4]> {
    let data = image.get_image_data();
    let w = image.width as usize;
    let (figure, clean) = masks(image);
    let mut soft: Vec<Option<[f32; 3]>> = vec![None; ow * oh];
    for (i, target) in soft.iter_mut().enumerate() {
        let range = |o: usize, start: usize, end: usize, count: usize| {
            let a = start + o * (end - start) / count;
            a..(start + (o + 1) * (end - start) / count).max(a + 1)
        };
        let (mut sum, mut trusted, mut hit, mut all) = ([0.0f32; 3], 0.0f32, 0u32, 0u32);
        for y in range(i / ow, y0, y1, oh) {
            for x in range(i % ow, x0, x1, ow) {
                let n = y * w + x;
                all += 1;
                hit += figure[n] as u32;
                if clean[n] {
                    trusted += 1.0;
                    for c in 0..3 {
                        sum[c] += (data[n][c] as f32).powi(2);
                    }
                }
            }
        }
        if hit * 5 > all * 2 && trusted > 0.0 {
            *target = Some(sum.map(|v| (v / trusted).sqrt()));
        }
    }
    // Sharpen against the neighbours that belong to the figure.
    let sharp: Vec<[u8; 4]> = (0..soft.len())
        .map(|i| {
            let Some(own) = soft[i] else { return [0; 4] };
            let (x, y) = (i % ow, i / ow);
            let (mut sum, mut count) = ([0.0f32; 3], 0.0f32);
            for ny in y.saturating_sub(1)..(y + 2).min(oh) {
                for nx in x.saturating_sub(1)..(x + 2).min(ow) {
                    if let Some(c) = soft[ny * ow + nx] {
                        count += 1.0;
                        (0..3).for_each(|k| sum[k] += c[k]);
                    }
                }
            }
            let c: [u8; 3] =
                std::array::from_fn(|k| (own[k] + (own[k] - sum[k] / count) * 0.45).clamp(0.0, 255.0) as u8);
            [c[0], c[1], c[2], 255]
        })
        .collect();
    let solids: Vec<[u8; 4]> = sharp.iter().filter(|p| p[3] > 0).copied().collect();
    let palette = palette(&solids);
    let flat = |p: &[u8; 4]| {
        let c = palette[nearest(&palette, p)].map(|v| v as u8);
        [c[0], c[1], c[2], 255]
    };
    sharp.iter().map(|p| if p[3] == 0 { *p } else { flat(p) }).collect()
}

/// A redrawn picture for a frame of `size`: one with a magenta background is put
/// into the middle, another one fills the frame and loses what is too wide or high.
fn framed(image: &Image, size: (usize, usize)) -> Vec<[u8; 4]> {
    let (w, h) = (image.width as usize, image.height as usize);
    let (x0, y0, x1, y1) = figure_bounds(image).unwrap_or((0, 0, w, h));
    if (x1 - x0) * (y1 - y0) * 100 > w * h * 97 {
        let wide = (h * size.0 / size.1).min(w);
        let high = (w * size.1 / size.0).min(h);
        let (left, top) = ((w - wide) / 2, (h - high) / 2);
        return shrink_crisp(image, (left, top, left + wide, top + high), size);
    }
    let scale = (size.0 as f32 / (x1 - x0) as f32).min(size.1 as f32 / (y1 - y0) as f32) * 0.94;
    let (ow, oh) = (((x1 - x0) as f32 * scale) as usize, ((y1 - y0) as f32 * scale) as usize);
    let small = shrink_crisp(image, (x0, y0, x1, y1), (ow, oh));
    let mut out = vec![[0; 4]; size.0 * size.1];
    let (left, top) = ((size.0 - ow) / 2, (size.1 - oh) / 2);
    for (i, p) in small.into_iter().enumerate() {
        out[(top + i / ow) * size.0 + left + i % ow] = p;
    }
    out
}

/// Left, top, right and bottom of what is not background.
fn figure_bounds(image: &Image) -> Option<(usize, usize, usize, usize)> {
    let (w, h) = (image.width as usize, image.height as usize);
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for (i, p) in image.get_image_data().iter().enumerate() {
        if solid(p) {
            let (x, y) = (i % w, i / w);
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
        }
    }
    (x0 < x1).then_some((x0, y0, x1, y1))
}

/// Makes sure that the figure has a dark outline all around.
fn outline(pixels: &mut [[u8; 4]], w: usize) {
    let source = pixels.to_vec();
    let h = source.len() / w;
    let empty = |x: i32, y: i32| {
        x < 0 || y < 0 || x >= w as i32 || y >= h as i32 || source[y as usize * w + x as usize][3] == 0
    };
    for (i, p) in pixels.iter_mut().enumerate() {
        let (x, y) = ((i % w) as i32, (i / w) as i32);
        if p[3] > 0 && (empty(x - 1, y) || empty(x + 1, y) || empty(x, y - 1) || empty(x, y + 1)) {
            // Pictures have their own outline; darken only where it is too pale.
            let light = p[0].max(p[1]).max(p[2]) as f32;
            for c in &mut p[..3] {
                *c = (*c as f32 * (42.0 / light.max(1.0)).min(1.0)) as u8;
            }
        }
    }
}

/// Generated stone is peppered with dark and bright dots. Fills small spots with
/// the usual colour around them; long cracks and ridges stay.
fn smooth_specks(pixels: &mut [[u8; 4]], w: usize, scale: f32) {
    let source = pixels.to_vec();
    let h = source.len() / w;
    let light = |p: &[u8; 4]| p[0] as u32 * 3 + p[1] as u32 * 5 + p[2] as u32;
    let reach = (4.0 * scale).round().max(2.0) as usize;
    let around = |i: usize, r: usize| {
        let (x, y) = (i % w, i / w);
        (y.saturating_sub(r)..(y + r + 1).min(h))
            .flat_map(move |ny| (x.saturating_sub(r)..(x + r + 1).min(w)).map(move |nx| ny * w + nx))
    };
    let usual: Vec<[u8; 4]> = (0..source.len())
        .map(|i| {
            let mut near: Vec<_> = around(i, reach).map(|n| source[n]).filter(|p| p[3] > 0).collect();
            near.sort_by_key(light);
            near.get(near.len() / 2).copied().unwrap_or([0; 4])
        })
        .collect();
    // 1 for darker than usual, 2 for brighter.
    let odd: Vec<u8> = (0..source.len())
        .map(|i| {
            let (own, mid) = (light(&source[i]), light(&usual[i]));
            let differs = source[i][3] > 0;
            if differs && own * 100 < mid * 78 { 1 } else if differs && own * 100 > mid * 128 { 2 } else { 0 }
        })
        .collect();
    let most = (45.0 * scale * scale) as usize;
    let mut seen = vec![false; source.len()];
    for start in 0..source.len() {
        if odd[start] == 0 || seen[start] {
            continue;
        }
        let (mut group, mut stack, mut inner) = (vec![], vec![start], true);
        seen[start] = true;
        while let Some(i) = stack.pop() {
            group.push(i);
            for n in around(i, 1) {
                inner &= source[n][3] > 0;
                if odd[n] == odd[start] && !seen[n] {
                    seen[n] = true;
                    stack.push(n);
                }
            }
        }
        if inner && group.len() < most {
            group.iter().for_each(|&i| pixels[i] = usual[i]);
        }
    }
}

/// Colours per picture.
const COLORS: usize = 48;

fn nearest(palette: &[[f32; 3]], p: &[u8; 4]) -> usize {
    let distance = |c: &[f32; 3]| (0..3).map(|i| (c[i] - p[i] as f32).powi(2)).sum::<f32>();
    let mut best = (0, f32::MAX);
    for (i, c) in palette.iter().enumerate() {
        let d = distance(c);
        if d < best.1 {
            best = (i, d);
        }
    }
    best.0
}

/// A small palette for a picture: k-means over a sample of its pixels.
fn palette(pixels: &[[u8; 4]]) -> Vec<[f32; 3]> {
    let sample: Vec<_> = pixels.iter().step_by((pixels.len() / 6000).max(1)).collect();
    // Start from colours that are far apart, so that small bright details
    // such as a flag keep their own colour.
    let mut colors = vec![[20.0, 16.0, 24.0]];
    while colors.len() < COLORS {
        let gap = |p: &[u8; 4]| {
            let c = colors[nearest(&colors, p)];
            (0..3).map(|i| (c[i] - p[i] as f32).powi(2)).sum::<f32>()
        };
        let Some(far) = sample.iter().max_by(|a, b| gap(a).total_cmp(&gap(b))) else { break };
        colors.push([far[0] as f32, far[1] as f32, far[2] as f32]);
    }
    for _ in 0..8 {
        let mut sums = vec![[0.0f32; 4]; colors.len()];
        for p in &sample {
            let sum = &mut sums[nearest(&colors, p)];
            for i in 0..3 {
                sum[i] += p[i] as f32;
            }
            sum[3] += 1.0;
        }
        for (color, sum) in colors.iter_mut().zip(&sums) {
            if sum[3] > 0.0 {
                *color = [sum[0] / sum[3], sum[1] / sum[3], sum[2] / sum[3]];
            }
        }
    }
    colors
}

/// An object of the map in its room, given in tiles.
fn object(name: &str, room: Vec2) -> (usize, Pixels) {
    let image = large(name);
    let (x0, y0, x1, y1) = figure_bounds(&image).expect("there is a figure");
    let (cw, ch) = ((x1 - x0) as f32, (y1 - y0) as f32);
    let scale = (room * GRID / vec2(cw, ch)).min_element();
    let (ow, oh) = ((cw * scale).ceil() as usize, (ch * scale).ceil() as usize);
    let mut out = shrink_crisp(&image, (x0, y0, x1, y1), (ow, oh));
    outline(&mut out, ow);
    (ow, out)
}

/// The joined picture of the mountains: crisp for the map, smooth for the battle.
fn ground(name: &str, style: Style) -> (usize, Pixels) {
    let image = large(name);
    let whole = (0, 0, image.width(), image.height());
    // The battlefield still has the first, smooth ground with finer pixels.
    let grid = if style == Style::Crisp { GRID } else { vec2(126.0, 108.0) };
    let (w, h) = (grid.x as usize * 4, grid.y as usize * 4);
    let shrink = if style == Style::Crisp { shrink_crisp } else { shrink };
    let mut pixels = shrink(&image, whole, (w, h));
    smooth_specks(&mut pixels, w, grid.x / 126.0);
    (w, pixels)
}

/// A creature on the field of battle.
fn figure(name: &str) -> (usize, Pixels) {
    let (w, h) = (NEW_FRAME.x as usize, NEW_FRAME.y as usize);
    (w, shrink_whole(&large(name), (w, h)))
}

/// A picture of the side panel. Its colours are dimmed in the game.
fn icon(name: &str) -> (usize, Pixels) {
    let (w, h) = (GRID.x as usize, GRID.y as usize);
    (w, framed(&large(name), (w, h)))
}

/// A big picture in its own shape.
fn big(name: &str) -> (usize, Pixels) {
    let image = large(name);
    let w = BIG_H * image.width() / image.height();
    (w, shared(&shrink_whole(&image, (w, BIG_H))))
}

type Recipe = (String, Box<dyn Fn() -> (usize, Pixels) + Send>);

/// Every picture of the game and how it is made.
fn recipes() -> Vec<Recipe> {
    let mut all: Vec<Recipe> = vec![];
    let mut add = |name: &str, make: Box<dyn Fn() -> (usize, Pixels) + Send>| all.push((name.into(), make));
    for k in &KINDS {
        add(k.file, Box::new(|| object(k.file, k.room)));
        if k.tile == ARMY {
            add("army_calm", Box::new(|| object("army_calm", k.room)));
        }
    }
    add(Style::Crisp.rocks(), Box::new(|| ground("mountain", Style::Crisp)));
    add(Style::Smooth.rocks(), Box::new(|| ground("mountain", Style::Smooth)));
    for name in REDRAWN {
        add(name, Box::new(move || figure(name)));
    }
    for name in FILES {
        // The siege engine of the panel is another picture than the one of the map.
        let source = name.strip_prefix("panel_").expect("the panel has its own names");
        add(name, Box::new(move || icon(source)));
    }
    for name in BIG {
        add(name, Box::new(move || big(name)));
    }
    all
}

/// Makes all pictures, some at the same time.
fn make_all() -> Vec<(String, usize, Pixels)> {
    let (tasks, threads) = (std::sync::Mutex::new(recipes()), 8);
    std::thread::scope(|scope| {
        let worker = || {
            let mut done = vec![];
            loop {
                let Some((name, make)) = tasks.lock().unwrap().pop() else { return done };
                let (w, pixels) = make();
                done.push((name, w, pixels));
            }
        };
        let workers: Vec<_> = (0..threads).map(|_| scope.spawn(worker)).collect();
        workers.into_iter().flat_map(|w| w.join().unwrap()).collect()
    })
}

#[test]
#[ignore = "a tool"]
fn bake_pictures() {
    use image::codecs::png::{CompressionType, FilterType, PngEncoder};
    use image::{ColorType, ImageEncoder};
    for (name, w, pixels) in make_all() {
        let mut file = vec![];
        PngEncoder::new_with_quality(&mut file, CompressionType::Best, FilterType::Adaptive)
            .write_image(pixels.as_flattened(), w as u32, (pixels.len() / w) as u32, ColorType::Rgba8)
            .unwrap();
        std::fs::write(folder("ready").join(format!("{name}.png")), file).unwrap();
    }
}

/// Slow without `--release`. Only on the Mac where they were made: other systems
/// round some colours differently.
#[test]
#[ignore = "reads all large pictures"]
fn the_ready_pictures_are_those_of_the_large_ones() {
    for (name, w, pixels) in make_all() {
        let image = ready::picture(&name);
        assert_eq!((image.width(), image.height()), (w, pixels.len() / w), "{name}");
        assert!(image.bytes == pixels.as_flattened(), "{name} is out of date");
    }
}

#[test]
fn every_picture_is_built_in_and_none_is_spare() {
    let mut made: Vec<_> = recipes().into_iter().map(|r| r.0).collect();
    let mut built_in: Vec<_> = ready::names().map(String::from).collect();
    made.sort();
    built_in.sort();
    assert_eq!(made, built_in);
    for name in &made {
        assert!(ready::picture(name).width > 0);
    }
}

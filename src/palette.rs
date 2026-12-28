//! One small set of colours for the whole map, used by the crisp looks. The
//! finished canvas goes through a table that turns every colour into the nearest
//! one of the set, so the ground, objects, shadows and smoke all match.

use crate::pixels::crisp;
use macroquad::prelude::*;

/// Colours that every island shares, dark to light within each row.
const SHARED: [&[u32]; 12] = [
    // Outlines and the unknown.
    &[0x0b0d17, 0x1c1620],
    // Rock, wood and leather.
    &[0x3a1f1b, 0x5a3020, 0x7f4826, 0xa46a35, 0xc9904e, 0xe2ae66],
    // Sand and straw.
    &[0xb98a3f, 0xd9ac54, 0xecc870, 0xf8e19c],
    // Water.
    &[0x263f94, 0x3357c0, 0x4577dc, 0x68a4ec, 0xa9d8f8],
    // Forest.
    &[0x0e2c20, 0x174d27, 0x246b2c, 0x3f8f35, 0x6db348],
    // Stone and steel.
    &[0x2f3440, 0x4d5462, 0x737c88, 0x9da5aa, 0xc8cdca, 0xf4f3e8],
    // Red cloth.
    &[0x6e1a26, 0xb22a31, 0xe8513f],
    // Gold.
    &[0x9a5a1c, 0xdc9226, 0xf9cc3e, 0xfff09a],
    // Blue armour and shields.
    &[0x1b2a66, 0x2a5fb0, 0x35a3cf, 0x86e0ea],
    // Patina on metal.
    &[0x2c5f68, 0x2a939c, 0x5fb8b4],
    // Purple.
    &[0x46306e, 0x8a6fd0],
    // Skin.
    &[0xb8685c, 0xf2a898],
];

const LEVELS: usize = 32;

const VERTEX: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
varying highp vec2 uv;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    uv = texcoord;
    gl_Position = Projection * Model * vec4(position, 1);
}";
const FRAGMENT: &str = "#version 100
precision highp float;
varying vec2 uv;
uniform sampler2D Texture;
uniform sampler2D Table;
void main() {
    vec3 c = floor(texture2D(Texture, uv).rgb * 31.0 + 0.5);
    gl_FragColor = vec4(texture2D(Table, vec2((c.r + c.g * 32.0 + 0.5) / 1024.0, (c.b + 0.5) / 32.0)).rgb, 1.0);
}";

pub struct Palette {
    material: Material,
    /// The table and the island it was made for.
    table: Option<(usize, Texture2D)>,
}

/// Lightness and two colour axes that match how the eye sees differences.
fn oklab(c: [f32; 3]) -> [f32; 3] {
    let [r, g, b] = c.map(|v| v.powf(2.2));
    let l = (0.4122 * r + 0.5363 * g + 0.0515 * b).cbrt();
    let m = (0.2119 * r + 0.6807 * g + 0.1074 * b).cbrt();
    let s = (0.0883 * r + 0.2817 * g + 0.6300 * b).cbrt();
    [
        0.2105 * l + 0.7936 * m - 0.0041 * s,
        1.9780 * l - 2.4286 * m + 0.4506 * s,
        0.0259 * l + 0.7828 * m - 0.8087 * s,
    ]
}

impl Palette {
    pub fn new() -> Self {
        let material = load_material(
            ShaderSource::Glsl { vertex: VERTEX, fragment: FRAGMENT },
            MaterialParams { textures: vec!["Table".into()], ..Default::default() },
        )
        .expect("the palette shader compiles");
        Palette { material, table: None }
    }

    /// Starts drawing through the colours of an island. `ground` are its own.
    pub fn begin(&mut self, island: usize, ground: &[[f32; 3]]) {
        if self.table.as_ref().is_none_or(|t| t.0 != island) {
            self.table = Some((island, table(ground)));
        }
        if let Some((_, table)) = &self.table {
            self.material.set_texture("Table", table.clone());
        }
        gl_use_material(&self.material);
    }
}

fn shared_colors() -> impl Iterator<Item = [f32; 3]> {
    SHARED.iter().flat_map(|row| row.iter()).map(|&c| {
        [(c >> 16 & 255) as f32 / 255.0, (c >> 8 & 255) as f32 / 255.0, (c & 255) as f32 / 255.0]
    })
}

/// How different two colours look.
fn gap(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    (a[0] - b[0]).powi(2) + 2.0 * ((a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2))
}

/// Turns the colours of a picture outside the map into the shared ones.
pub fn shared(pixels: &[[u8; 4]]) -> Vec<[u8; 4]> {
    let colors: Vec<_> = shared_colors().map(|c| (c, oklab(c))).collect();
    let mut known = std::collections::HashMap::new();
    let mut nearest = |p: [u8; 4]| {
        *known.entry(p).or_insert_with(|| {
            let own = oklab([p[0], p[1], p[2]].map(|v| v as f32 / 255.0));
            let best = colors.iter().min_by(|a, b| gap(&own, &a.1).total_cmp(&gap(&own, &b.1)));
            let c = best.expect("there are colours").0.map(|v| (v * 255.0).round() as u8);
            [c[0], c[1], c[2], p[3]]
        })
    };
    pixels.iter().map(|&p| nearest(p)).collect()
}

fn table(ground: &[[f32; 3]]) -> Texture2D {
    let colors: Vec<_> =
        shared_colors().chain(ground.iter().copied()).map(|c| (c, oklab(c))).collect();
    let mut pixels = Vec::with_capacity(LEVELS.pow(3));
    for b in 0..LEVELS {
        for g in 0..LEVELS {
            for r in 0..LEVELS {
                let own = oklab([r, g, b].map(|v| v as f32 / (LEVELS - 1) as f32));
                let best = colors.iter().min_by(|a, b| gap(&own, &a.1).total_cmp(&gap(&own, &b.1)));
                let c = best.expect("there are colours").0.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
                pixels.push([c[0], c[1], c[2], 255]);
            }
        }
    }
    crisp(&pixels, LEVELS * LEVELS)
}

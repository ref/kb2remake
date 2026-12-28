//! The fog over the land that nobody has seen yet.

use super::*;
use crate::pixels::upload;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};

/// One dark pixel per map tile, stretched smoothly over the map.
pub(super) struct Fog {
    image: Image,
    texture: Texture2D,
    material: Material,
}

const FOG_VERTEX: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
varying highp vec2 at;
varying highp vec2 uv;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    at = position.xy;
    uv = texcoord;
    gl_Position = Projection * Model * vec4(position, 1);
}";
/// The edge of the fog is dithered instead of blurred.
const FOG_FRAGMENT: &str = "#version 100
precision highp float;
varying vec2 at;
varying vec2 uv;
uniform sampler2D Texture;
void main() {
    vec4 fog = texture2D(Texture, uv);
    vec2 px = floor(at), a = mod(px, 2.0), b = mod(floor(px / 2.0), 2.0);
    float lo = mod(2.0 * a.x + 3.0 * a.y, 4.0), hi = mod(2.0 * b.x + 3.0 * b.y, 4.0);
    float level = (lo * 4.0 + hi + 0.5) / 16.0;
    gl_FragColor = vec4(fog.rgb, step(level, fog.a));
}";

impl Fog {
    pub(super) fn new() -> Self {
        let image = Image::gen_image_color(SIZE as u16, SIZE as u16, FOG_COLOR);
        let texture = upload(&image, FilterMode::Linear);
        let material = load_material(
            ShaderSource::Glsl { vertex: FOG_VERTEX, fragment: FOG_FRAGMENT },
            MaterialParams {
                pipeline_params: PipelineParams {
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    )),
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .expect("the fog shader compiles");
        Fog { image, texture, material }
    }
    pub(super) fn draw(&self, at: Vec2, size: Vec2, dithered: bool) {
        if dithered {
            gl_use_material(&self.material);
        }
        let params = DrawTextureParams { dest_size: Some(size), ..Default::default() };
        draw_texture_ex(&self.texture, at.x, at.y, WHITE, params);
        gl_use_default_material();
    }
    pub(super) fn update(&mut self, map: &Island, hidden: bool, dt: f32) {
        let mut changed = false;
        for y in 0..SIZE as u32 {
            for x in 0..SIZE as u32 {
                let clear = hidden || map.is_seen((x as i32, y as i32));
                let mut c = self.image.get_pixel(x, y);
                let target = if clear { 0.0 } else { 1.0 };
                if c.a == target {
                    continue;
                }
                changed = true;
                c.a += (target - c.a) * (dt * 7.0).min(1.0);
                if (c.a - target).abs() < 0.02 {
                    c.a = target;
                }
                self.image.set_pixel(x, y, c);
            }
        }
        if changed {
            self.texture.update(&self.image);
        }
    }
}

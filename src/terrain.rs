//! The redrawn ground: feeds the map to the shader in `terrain.frag`.

use crate::pixels::upload;
use crate::rules::*;
use crate::ready;
use crate::sprites::joined_place;
use macroquad::prelude::*;

/// Art pixels per tile on the map. An original tile is 7:6 on screen, so art
/// pixels are square. Both sides must be even, so that tile centres fall
/// between pixels.
pub const GRID: Vec2 = Vec2::new(84.0, 72.0);

/// The two ways to draw the ground.
#[derive(Clone, Copy, PartialEq)]
pub enum Style {
    /// The map: grainy, few tones, one set of colours.
    Crisp,
    /// The battlefield.
    Smooth,
}

impl Style {
    /// The picture of the mountains.
    pub fn rocks(self) -> &'static str {
        match self {
            Style::Crisp => "mountain_map",
            Style::Smooth => "mountain_battle",
        }
    }
}

/// The grass and soil colours of an island for the common palette.
pub fn ground_colors(island: usize) -> Vec<[f32; 3]> {
    let b = &BIOMES[island];
    let times = |c: [f32; 3], k: f32| c.map(|v| v * k);
    let mut colors = vec![
        times(b.dark, 0.74), b.dark, b.mid, b.light, times(b.light, 1.16), b.odd,
        times(b.soil, 0.70), times(b.soil, 0.87), b.soil, times(b.soil, 1.25),
    ];
    match island {
        // Puddles and their glints.
        1 => colors.extend([[0.165, 0.275, 0.270], [0.130, 0.220, 0.235], [0.360, 0.500, 0.450]]),
        // Fallen needles.
        2 => colors.push([0.560, 0.335, 0.170]),
        _ => {}
    }
    colors
}

/// The ground of an island. Colours are red, green, blue.
struct Biome {
    dark: [f32; 3],
    mid: [f32; 3],
    light: [f32; 3],
    /// Patches of another plant.
    odd: [f32; 3],
    soil: [f32; 3],
    /// Where bare soil begins: less means more of it.
    bare: f32,
}

const BIOMES: [Biome; ISLANDS] = [
    // Ravnolesye: juicy meadows in bloom, hardly any bare earth.
    Biome {
        dark: [0.190, 0.490, 0.225],
        mid: [0.290, 0.625, 0.245],
        light: [0.455, 0.750, 0.290],
        odd: [0.640, 0.780, 0.300],
        soil: [0.545, 0.445, 0.265],
        bare: 0.800,
    },
    // Zabolotia: murky olive sedge, wet peat and puddles.
    Biome {
        dark: [0.200, 0.325, 0.215],
        mid: [0.315, 0.430, 0.225],
        light: [0.435, 0.525, 0.255],
        odd: [0.500, 0.470, 0.230],
        soil: [0.270, 0.235, 0.165],
        bare: 0.690,
    },
    // Taigania: deep cold green, moss and fallen needles.
    Biome {
        dark: [0.120, 0.330, 0.235],
        mid: [0.175, 0.435, 0.275],
        light: [0.265, 0.530, 0.320],
        odd: [0.420, 0.590, 0.330],
        soil: [0.395, 0.260, 0.150],
        bare: 0.735,
    },
    // Alpia: pale highland grass and grey scree.
    Biome {
        dark: [0.300, 0.490, 0.330],
        mid: [0.415, 0.595, 0.365],
        light: [0.550, 0.695, 0.425],
        odd: [0.640, 0.690, 0.480],
        soil: [0.520, 0.520, 0.490],
        bare: 0.710,
    },
    // Sakharia: sun-burnt steppe and cracked clay.
    Biome {
        dark: [0.480, 0.485, 0.215],
        mid: [0.610, 0.585, 0.265],
        light: [0.720, 0.675, 0.330],
        odd: [0.780, 0.640, 0.320],
        soil: [0.700, 0.510, 0.320],
        bare: 0.700,
    },
];

const VERTEX: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying highp vec2 screen;
varying highp vec2 slice;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    screen = position.xy;
    slice = color0.xy / 255.0;
    gl_Position = Projection * Model * vec4(position, 1.0);
}";

pub struct Terrain {
    material: Material,
    image: Image,
    map: Texture2D,
    /// The mountain picture, when there is one.
    rocks: Texture2D,
    style: Style,
}

/// Terrain class and object kind, as the shader expects them.
fn classify(tile: u8) -> (u8, u8) {
    match tile {
        SAND..=47 => (1, 0),
        48..=63 => (2, 0),
        64..=79 => (3, 0),
        80..=95 => (4, 0),
        SHIP => (2, 0),
        GRASS | ROAD => (0, 0),
        CASTLE_LEFT..=CASTLE_RIGHT | OWN_CASTLE_GATE => (0, 2),
        _ => (0, 1),
    }
}

impl Terrain {
    pub fn new(style: Style) -> Self {
        let uniforms = [
            ("View", UniformType::Float2),
            ("Center", UniformType::Float2),
            ("Tile", UniformType::Float2),
            ("Grid", UniformType::Float2),
            ("Time", UniformType::Float1),
            ("Pines", UniformType::Float1),
            ("Pictured", UniformType::Float1),
            ("Biome", UniformType::Float1),
            ("GrassDark", UniformType::Float3),
            ("GrassMid", UniformType::Float3),
            ("GrassLight", UniformType::Float3),
            ("GrassOdd", UniformType::Float3),
            ("Soil", UniformType::Float3),
            ("Bare", UniformType::Float1),
            ("Crisp", UniformType::Float1),
        ];
        let material = load_material(
            ShaderSource::Glsl { vertex: VERTEX, fragment: include_str!("terrain.frag") },
            MaterialParams {
                uniforms: uniforms.iter().map(|&(n, t)| UniformDesc::new(n, t)).collect(),
                textures: vec!["Map".into(), "Rocks".into()],
                ..Default::default()
            },
        )
        .expect("the ground shader compiles");
        let image = Image::gen_image_color(SIZE as u16, SIZE as u16, BLACK);
        let map = upload(&image, FilterMode::Nearest);
        Terrain { material, image, map, rocks: upload(&ready::picture(style.rocks()), FilterMode::Nearest), style }
    }

    /// Fills a canvas of the given size in art pixels.
    /// `pictured` takes mountains from the picture instead of computing them.
    pub fn draw(
        &mut self,
        game: &Game,
        pictured: bool,
        view: Vec2,
        canvas: Vec2,
        time: f32,
    ) {
        // A road lies on the ground it was built through.
        let tile = |x, y| match game.map().tile((x, y)) {
            ROAD => match under_road(game, (x, y)) {
                1 => SAND + 4,
                2 => WATER + 4,
                _ => ROAD,
            },
            tile => tile,
        };
        self.draw_map(tile, game.island, pictured, GRID, view, canvas, time);
    }

    /// The same for any map, such as a battlefield, with any tile size in art
    /// pixels. `pictured` asks for mountains from the picture, if there is one.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_map(
        &mut self,
        tile_at: impl Fn(i32, i32) -> u8,
        island: usize,
        pictured: bool,
        grid: Vec2,
        view: Vec2,
        canvas: Vec2,
        time: f32,
    ) {
        for y in 0..SIZE as u32 {
            for x in 0..SIZE as u32 {
                let tile = tile_at(x as i32, y as i32);
                let (class, object) = classify(tile);
                let (column, row) = joined_place(tile & 15);
                let place = (column + row * 4) * 16;
                self.image.set_pixel(x, y, Color::from_rgba(class * 40, object * 40, place, 255));
            }
        }
        self.map.update(&self.image);
        let m = &self.material;
        m.set_texture("Map", self.map.clone());
        m.set_texture("Rocks", if pictured { &self.rocks } else { &self.map }.clone());
        m.set_uniform("Pictured", pictured as u8 as f32);
        let biome = &BIOMES[island];
        m.set_uniform("Biome", island as f32);
        m.set_uniform("GrassDark", biome.dark);
        m.set_uniform("GrassMid", biome.mid);
        m.set_uniform("GrassLight", biome.light);
        m.set_uniform("GrassOdd", biome.odd);
        m.set_uniform("Soil", biome.soil);
        m.set_uniform("Bare", biome.bare);
        m.set_uniform("Crisp", (self.style == Style::Crisp) as u8 as f32);
        m.set_uniform("View", view);
        m.set_uniform("Center", (canvas / 2.0).floor());
        m.set_uniform("Tile", grid);
        m.set_uniform("Grid", grid);
        m.set_uniform("Time", time);
        m.set_uniform("Pines", [0.0f32, 0.08, 0.45, 0.3, 0.0][island]);
        gl_use_material(m);
        draw_rectangle(0.0, 0.0, canvas.x, canvas.y, WHITE);
        gl_use_default_material();
    }

    /// Draws once more the trees standing in front of the given places, so that
    /// they cover whatever stands there. A place is the corner of a tile on the
    /// canvas and its row on the map, which is fractional while the hero moves.
    /// Call after `draw` in the same frame.
    pub fn draw_front(&self, places: &[(Vec2, f32)]) {
        let grid = GRID;
        // Art may be a little wider than its tile.
        let side = (grid.x * 0.2).round();
        gl_use_material(&self.material);
        for &(at, row) in places {
            let color = Color::new(row.rem_euclid(1.0), 0.0, 0.0, 1.0);
            draw_rectangle(at.x - side, at.y, grid.x + side * 2.0, grid.y, color);
        }
        gl_use_default_material();
    }
}

/// The ground a road was built through, guessed by the neighbours.
fn under_road(game: &Game, (x, y): Pos) -> u8 {
    DIRECTIONS
        .iter()
        .map(|d| classify(game.tile((x + d.0, y + d.1))).0)
        .find(|class| [1, 2].contains(class))
        .unwrap_or(0)
}

/// Whether trees of the row below may rise into this tile.
pub fn behind_trees(game: &Game, (x, y): Pos) -> bool {
    let class = |x, y| if Island::inside((x, y)) { classify(game.map().tile((x, y))).0 } else { 2 };
    class(x, y) < 2 && (x - 1..=x + 1).any(|x| class(x, y + 1) == 3)
}

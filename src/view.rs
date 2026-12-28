//! The map on the screen: ground, objects, fog, the hero and the route.

use crate::decor::Decor;
use crate::hud;
use crate::look::classic;
use crate::palette::Palette;
use crate::pixels::{Canvas, crisp, decode, vec};
use crate::rules::*;
use crate::sprites::{self, Sprites};
use crate::terrain::{self, GRID, Style, Terrain};
use macroquad::prelude::*;
use std::f32::consts::PI;

mod fog;
mod marks;
mod objects;
mod original;

use fog::Fog;
use marks::{draw_hover, draw_labels, draw_route};
use objects::{banners, bridge, dust, smoke, sparkle};
use original::{Art, SHEETS, WATER_FRAMES};

const STEP_TIME: f32 = 0.15;
pub const FOG_COLOR: Color = Color::new(0.045, 0.05, 0.09, 1.0);

/// A place that slides to its new position.
#[derive(Clone, Copy)]
struct Slide {
    from: Vec2,
    to: Vec2,
    progress: f32,
}

impl Slide {
    fn at(p: Pos) -> Self {
        Slide { from: vec(p), to: vec(p), progress: 1.0 }
    }
    fn update(&mut self, p: Pos, dt: f32) {
        self.progress += dt / STEP_TIME;
        let to = vec(p);
        if to != self.to {
            let far = (to - self.to).abs().max_element() > 1.5;
            // Carry the remainder over so that long walks stay even.
            let rest = if self.progress < 2.0 { self.progress.fract() } else { 0.0 };
            *self = Slide { from: if far { to } else { self.to }, to, progress: rest };
        }
    }
    fn now(&self) -> Vec2 {
        self.from.lerp(self.to, self.progress.min(1.0))
    }
}

/// Screen geometry of the last frame.
#[derive(Clone, Copy, Default)]
struct Geometry {
    view: Vec2,
    tile: Vec2,
    center: Vec2,
}

impl Geometry {
    /// The top left corner of a tile on the screen.
    fn corner(&self, p: Vec2) -> Vec2 {
        self.center + (p - self.view - 0.5) * self.tile
    }
}

/// What the parts of one picture of the map need to know. The map of 1993 is
/// drawn on the screen itself, the redrawn one on the canvas with a unit for
/// every art pixel.
struct Frame {
    classic: bool,
    geometry: Geometry,
    /// The first and the last tile on the screen, across and down.
    across: (i32, i32),
    down: (i32, i32),
    /// Points of the screen for an art pixel.
    scale: f32,
    /// The canvas, and the view moved to a whole pixel of the map.
    size: Vec2,
    whole_view: Vec2,
    /// An art pixel and a tile where the map is drawn.
    unit: f32,
    cell: Vec2,
}

impl Frame {
    fn new(camera: Vec2, scale: f32) -> Frame {
        let screen = vec2(screen_width(), screen_height());
        let tile = GRID * scale;
        let half = screen / tile / 2.0;
        let limit = |v: f32, half: f32| {
            let last = SIZE as f32 - 0.5;
            if half * 2.0 > SIZE as f32 {
                SIZE as f32 / 2.0 - 0.5
            } else {
                v.clamp(half - 0.5, last - half)
            }
        };
        let view = vec2(limit(camera.x, half.x), limit(camera.y, half.y));
        let classic = classic();
        let (unit, cell) = if classic { (scale, tile) } else { (1.0, GRID) };
        Frame {
            classic,
            geometry: Geometry { view, tile, center: screen / 2.0 },
            across: ((view.x - half.x).floor() as i32, (view.x + half.x).ceil() as i32),
            down: ((view.y - half.y).floor() as i32, (view.y + half.y).ceil() as i32),
            scale,
            size: (screen / scale / 2.0).ceil() * 2.0 + 4.0,
            whole_view: (view * GRID).floor() / GRID,
            unit,
            cell,
        }
    }

    /// The top left corner of a tile where the map is drawn.
    fn place(&self, p: Vec2) -> Vec2 {
        if self.classic {
            self.geometry.corner(p)
        } else {
            (self.size / 2.0 + (p - self.whole_view - 0.5) * GRID).round()
        }
    }

    /// The tiles on the screen, row by row, with so many more to the left, to the
    /// right, above and below.
    fn tiles(&self, left: i32, right: i32, above: i32, below: i32) -> impl Iterator<Item = Pos> + use<> {
        let ((x0, x1), (y0, y1)) = (self.across, self.down);
        (y0 - above..=y1 + below).flat_map(move |y| (x0 - left..=x1 + right).map(move |x| (x, y)))
    }
}

/// To a whole pixel of the screen.
fn snapped(v: Vec2) -> Vec2 {
    let dpi = screen_dpi_scale();
    (v * dpi).round() / dpi
}

pub struct MapView {
    art: Art,
    fog: Fog,
    terrain: Terrain,
    pub sprites: Sprites,
    decor: Decor,
    palette: Palette,
    canvas: Canvas,
    hero: Slide,
    armies: Vec<Slide>,
    wizard: Slide,
    mage: Slide,
    camera: Vec2,
    island: usize,
    faces_right: bool,
    geometry: Geometry,
    dust: Vec<(Vec2, f32)>,
    /// Mountains from the picture, not computed ones.
    pub pictured: bool,
    /// Real pixels per art pixel; chosen by the window size until the wheel
    /// turns.
    pub enlarge: Option<f32>,
    wheel: f32,
    pub fog_off: bool,
    /// How many times faster than usual everything slides.
    pub pace: f32,
}

impl MapView {
    pub fn load(export_references: bool) -> Self {
        let sheet = |n: usize| decode(SHEETS[n].1);
        if export_references {
            sprites::export_objects(&sheet(0), &sheet(1));
            for (n, name) in [(2, "sand"), (3, "water"), (4, "forest"), (5, "mountain")] {
                sprites::export_ground(&sheet(n), name);
            }
        }
        let nowhere = Slide::at((0, 0));
        MapView {
            art: Art::load(),
            fog: Fog::new(),
            terrain: Terrain::new(Style::Crisp),
            sprites: Sprites::load(),
            decor: Decor::load(),
            palette: Palette::new(),
            canvas: Canvas::new(vec2(64.0, 64.0)),
            hero: nowhere,
            armies: vec![],
            wizard: nowhere,
            mage: nowhere,
            camera: Vec2::ZERO,
            island: usize::MAX,
            faces_right: false,
            geometry: Geometry::default(),
            dust: vec![],
            pictured: true,
            enlarge: None,
            wheel: 0.0,
            fog_off: false,
            pace: 1.0,
        }
    }

    /// Forgets the old world, so that nothing slides across the new one.
    pub fn reset(&mut self) {
        self.island = usize::MAX;
    }
    /// The hero has finished the last step.
    pub fn arrived(&self) -> bool {
        self.hero.progress >= 1.0
    }
    pub fn face(&mut self, dx: i32) {
        if dx != 0 {
            self.faces_right = dx > 0;
        }
    }
    pub fn tile_at(&self, mouse: Vec2) -> Pos {
        let g = self.geometry;
        let p = ((mouse - g.center) / g.tile + g.view).round();
        (p.x as i32, p.y as i32)
    }
    /// The middle of a tile on the screen and the size of a tile.
    pub fn on_screen(&self, p: Pos) -> (Vec2, Vec2) {
        let g = self.geometry;
        (g.center + (vec(p) - g.view) * g.tile, g.tile)
    }
    pub fn zoom(&mut self, wheel: f32) {
        self.wheel += wheel.clamp(-1.0, 1.0);
        if self.wheel.abs() >= 3.0 {
            let now = self.enlarge.unwrap_or_else(|| self.fitting());
            self.enlarge = Some((now + self.wheel.signum()).clamp(1.0, 10.0));
            self.wheel = 0.0;
        }
    }
    /// About nine tiles across the window.
    fn fitting(&self) -> f32 {
        (screen_width() * screen_dpi_scale() / 9.0 / GRID.x).round().max(1.0)
    }

    fn follow(&mut self, game: &Game, dt: f32) {
        let dt = dt * self.pace;
        let armies = armies_of(game);
        if self.island != game.island || self.armies.len() != armies.len() {
            self.island = game.island;
            self.armies = armies.map(Slide::at).collect();
            self.hero = Slide::at(game.hero);
            self.wizard = Slide::at(game.wizard.at);
            self.mage = Slide::at(game.mage.at);
            self.camera = self.hero.to;
            self.dust.clear();
            self.fog = Fog::new();
        }
        for (slide, at) in self.armies.iter_mut().zip(armies_of(game)) {
            slide.update(at, dt);
        }
        self.wizard.update(game.wizard.at, dt);
        self.mage.update(game.mage.at, dt);
        let before = self.hero.to;
        self.hero.update(game.hero, dt);
        if self.hero.to != before && !game.aboard && self.hero.from == before {
            self.dust.push((before, 0.0));
        }
    }

    /// Where the thing on a tile is drawn while it slides there.
    fn sliding(&self, game: &Game, tile: u8, p: Pos) -> Vec2 {
        match tile {
            ARMY => game.map().army_at(p).map_or(vec(p), |n| self.armies[n].now()),
            WIZARD if game.wizard.at == p => self.wizard.now(),
            MAGE if game.mage.at == p => self.mage.now(),
            _ => vec(p),
        }
    }

    /// A tile of 1993 with its ground, as large as fits and in the old shape.
    pub fn original_tile(&self, game: &Game, tile: u8, area: Rect) {
        let (texture, over) = self.art.tile(game, tile, 0);
        let size = texture.size() * (area.size() / texture.size()).min_element();
        let at = (area.point() + (area.size() - size) / 2.0).round();
        let params = DrawTextureParams { dest_size: Some(size), ..Default::default() };
        draw_texture_ex(texture, at.x, at.y, WHITE, params.clone());
        if let Some(over) = over {
            draw_texture_ex(over, at.x, at.y, WHITE, params);
        }
    }

    /// Draws the map around the hero. `pointed` is the tile under the mouse.
    pub fn draw(&mut self, game: &Game, path: &[Pos], pointed: Option<Pos>) {
        let dt = get_frame_time().min(0.05);
        self.follow(game, dt);
        self.camera = self.camera.lerp(self.hero.now(), 1.0 - (-dt * 9.0).exp());
        let scale = self.enlarge.unwrap_or_else(|| self.fitting()) / screen_dpi_scale();
        let frame = Frame::new(self.camera, scale);
        self.geometry = frame.geometry;
        self.fog.update(game.map(), self.fog_off, dt);

        clear_background(FOG_COLOR);
        if frame.classic {
            self.draw_old_tiles(game, &frame);
        } else {
            self.draw_land(game, &frame);
        }
        for step in &mut self.dust {
            step.1 += dt * 1.8;
            if !frame.classic {
                dust(frame.place(step.0), GRID, step.1);
            }
        }
        self.dust.retain(|d| d.1 < 1.0);
        if !frame.classic {
            let hidden = frame.tiles(1, 1, 1, 1).filter(|&p| terrain::behind_trees(game, p));
            let hidden: Vec<_> = hidden.map(|p| (frame.place(vec(p)), 0.0)).collect();
            self.terrain.draw_front(&hidden);
        }

        let labels = draw_route(game, &frame, path);
        let shown = |p: &Pos| Island::inside(*p) && (self.fog_off || game.map().is_seen(*p));
        if let Some(hovered) = pointed.filter(shown) {
            draw_hover(&frame, hovered);
        }
        self.draw_hero(game, &frame);
        self.fog.draw(frame.place(Vec2::ZERO), frame.cell * SIZE as f32, !frame.classic);
        if !frame.classic {
            self.show_canvas(game, &frame);
        }
        draw_labels(&frame.geometry, &labels);
    }

    /// The land around the hero as a picture for a place of this size. Draws over the
    /// whole screen, so everything else of the frame has to come later.
    pub fn portrait(&mut self, game: &Game, size: Vec2) -> Texture2D {
        self.reset();
        self.follow(game, 0.0);
        // Long enough for the fog to be gone at once.
        self.fog.update(game.map(), self.fog_off, 1.0);
        let enlarge = self.enlarge;
        self.enlarge = Some((self.fitting() * 0.75).round().max(1.0));
        self.draw(game, &[], None);
        self.enlarge = enlarge;
        let (hero, _) = self.on_screen(game.hero);
        self.reset();
        // From below, as the screen gives its rows.
        let screen = get_screen_data();
        let whole = vec2(screen.width() as f32, screen.height() as f32);
        let dpi = screen_dpi_scale();
        let size = (size * dpi).round().min(whole);
        let corner = (hero * dpi - size / 2.0).clamp(Vec2::ZERO, whole - size).floor();
        let (w, h) = (size.x as usize, size.y as usize);
        let (left, top) = (corner.x as usize, corner.y as usize);
        let from = screen.get_image_data();
        let mut pixels = Vec::with_capacity(w * h);
        for y in top..top + h {
            let row = (screen.height() - 1 - y) * screen.width() + left;
            // What was drawn half transparent has left holes in the screen.
            pixels.extend(from[row..row + w].iter().map(|p| [p[0], p[1], p[2], 255]));
        }
        crisp(&pixels, w)
    }

    /// The land and the things of 1993.
    fn draw_old_tiles(&self, game: &Game, frame: &Frame) {
        let water_frame = (get_time() * 2.5) as usize % WATER_FRAMES;
        for (x, y) in frame.tiles(0, 0, 0, 0).filter(|&(x, y)| Island::inside((x, y))) {
            let a = snapped(frame.geometry.corner(vec((x, y))));
            let b = snapped(frame.geometry.corner(vec((x + 1, y + 1))));
            let (texture, over) = self.art.tile(game, game.map().tile((x, y)), water_frame);
            let params = DrawTextureParams { dest_size: Some(b - a), ..Default::default() };
            draw_texture_ex(texture, a.x, a.y, WHITE, params.clone());
            if let Some(over) = over {
                draw_texture_ex(over, a.x, a.y, WHITE, params);
            }
        }
    }

    /// The redrawn land with everything that stands on it, on the canvas.
    fn draw_land(&mut self, game: &Game, frame: &Frame) {
        let time = get_time() as f32;
        self.canvas.begin(frame.size);
        self.terrain.draw(game, self.pictured, frame.whole_view, frame.size, time);
        for p in frame.tiles(1, 1, 1, 1) {
            if Island::inside(p) && game.map().tile(p) == GRASS {
                self.decor.draw(game.island, p, frame.place(vec(p)), GRID);
            }
        }
        // Castles are three tiles wide and tall art rises above its tile.
        for p in frame.tiles(1, 1, 0, 1) {
            let id = game.map().tile(p);
            let at = frame.place(vec(p));
            if id == ROAD {
                bridge(game, p, at, GRID);
                continue;
            }
            let shown = if id == ARMY && game.enemy_grace > 0 { sprites::CALM_ARMY } else { id };
            self.sprites.draw(shown, frame.place(self.sliding(game, id, p)), false);
            let offset = (p.0 * 7 + p.1 * 13) as f32 * 0.37;
            match id {
                OWN_CASTLE_GATE => banners(at, GRID, time),
                TOWN => smoke(at, GRID, time, offset),
                TREASURE => sparkle(at, GRID, time, offset),
                _ => {}
            }
        }
    }

    fn draw_hero(&self, game: &Game, frame: &Frame) {
        let (hero, t) = (self.hero.now(), self.hero.progress.min(1.0));
        let (cell, unit) = (frame.cell, frame.unit);
        let p = frame.place(hero);
        let hop = if t < 1.0 { (t * PI).sin() * cell.y * 0.05 } else { 0.0 };
        if !game.aboard {
            let shadow = Color::new(0.0, 0.0, 0.0, 0.35);
            for row in -3..=3 {
                let wide = ((1.0 - (row as f32 / 3.5).powi(2)).sqrt() * 30.0).round();
                let at = p + cell * vec2(0.5, 0.94) + vec2(-wide, row as f32) * unit;
                draw_rectangle(at.x, at.y, wide * 2.0 * unit, unit, shadow);
            }
        }
        let at = vec2(p.x, p.y - hop);
        if frame.classic {
            let params =
                DrawTextureParams { dest_size: Some(cell), flip_x: self.faces_right, ..Default::default() };
            let figure = if game.aboard { &self.art.sailor } else { &self.art.hero };
            let at = snapped(at);
            draw_texture_ex(figure, at.x, at.y, WHITE, params);
        } else {
            self.sprites.draw(if game.aboard { SAILING_HERO } else { HERO }, at, self.faces_right);
            self.terrain.draw_front(&[(p, hero.y)]);
        }
    }

    /// Puts the canvas on the screen. It shows whole pixels of the map; `shift`
    /// keeps scrolling smooth.
    fn show_canvas(&mut self, game: &Game, frame: &Frame) {
        let Geometry { view, center, .. } = frame.geometry;
        let shift = center / frame.scale - frame.size / 2.0 - (view - frame.whole_view) * GRID;
        set_default_camera();
        self.palette.begin(game.island, &terrain::ground_colors(game.island));
        self.canvas.show(shift * frame.scale, frame.scale);
        gl_use_default_material();
    }
}

fn armies_of(game: &Game) -> impl ExactSizeIterator<Item = Pos> + '_ {
    game.map().armies.iter().map(|a| a.at.unwrap_or((0, 0)))
}

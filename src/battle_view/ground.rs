//! The ground under the battle: the tiles of 1993 or the shader of the map.

use super::*;

/// The ground of the original battlefield is the first tile of a sheet, without
/// joints: grass, and what may lie on it on the islands.
pub(super) const GROUNDS: [(u8, &[u8]); 4] = [
    (GRASS, include_bytes!("../../assets/original/subject1.png")),
    (WATER, include_bytes!("../../assets/original/water.png")),
    (FOREST, include_bytes!("../../assets/original/wood.png")),
    (MOUNTAIN, include_bytes!("../../assets/original/mountain.png")),
];

impl BattleView {
    /// `PaintBattleTerrain`: a tile for every cell.
    pub(super) fn draw_old_ground(&self, battle: &Battle, field: Rect, cell: Vec2) {
        for at in field_cells() {
            let wanted = match battle.cell(at) {
                Cell::Obstacle(tile) => tile,
                _ => GRASS,
            };
            let known = self.old_ground.iter().find(|g| g.0 == wanted);
            let (_, sheet) = known.unwrap_or(&self.old_ground[0]);
            let params = DrawTextureParams {
                dest_size: Some(cell),
                source: Some(Rect::new(0.0, 0.0, FRAME.x, FRAME.y)),
                ..Default::default()
            };
            let corner = field.point() + vec(at) * cell;
            draw_texture_ex(sheet, corner.x, corner.y, WHITE, params);
        }
    }

    /// The ground with the obstacles, drawn by the shader of the island map.
    pub(super) fn draw_ground(
        &mut self,
        game: &Game,
        battle: &Battle,
        scene: &BattleScene,
        screen: Vec2,
        field: Rect,
    ) {
        // Where the field stands on the imagined map.
        const LEFT: i32 = 20;
        const UP: i32 = 20;
        let dpi = screen_dpi_scale();
        let cell = field.size() / vec2(COLUMNS as f32, ROWS as f32);
        // Screen pixels per art pixel, close to what the island map uses.
        let pixel = (cell.y * dpi / 100.0).round().max(1.0);
        let grid = cell * dpi / pixel;
        let unit = pixel / dpi;
        let size = (screen / unit).ceil();
        let middle = vec2(LEFT as f32, UP as f32)
            + vec2(COLUMNS as f32 - 1.0, ROWS as f32 - 1.0) / 2.0;
        let center = (size / 2.0).floor();
        let view = middle + (center - (field.point() + field.size() / 2.0) / unit) / grid;

        let mut obstacles = [[None; ROWS]; COLUMNS];
        for (x, column) in battle.field.iter().enumerate() {
            for (y, cell) in column.iter().enumerate() {
                if let Cell::Obstacle(tile) = *cell {
                    obstacles[x][y] = Some(tile);
                }
            }
        }
        let island = game.island.min(4);
        let around = [FOREST, WATER, FOREST, MOUNTAIN, MOUNTAIN][island];
        let ground = |x: i32, y: i32| {
            let (column, row) = (x - LEFT, y - UP);
            let obstacle = |c: i32, r: i32| {
                let inside = (0..COLUMNS as i32).contains(&c) && (0..ROWS as i32).contains(&r);
                if inside {
                    return obstacles[c as usize][r as usize];
                }
                // A rim of wild land, one empty tile away from the field.
                let far = c < -1 || c > COLUMNS as i32 || r < -1 || r > ROWS as i32;
                (far && scatter(c, r) % 5 < 3).then_some(around)
            };
            let Some(base) = obstacle(column, row) else { return GRASS };
            // The same bits as on the island map: equal ground above, below,
            // left and right.
            [(0, -1, 1), (0, 1, 2), (-1, 0, 4), (1, 0, 8)]
                .iter()
                .filter(|&&(dx, dy, _)| obstacle(column + dx, row + dy) == Some(base))
                .fold(base, |tile, &(_, _, bit)| tile + bit)
        };

        self.canvas.begin(size);
        self.terrain.draw_map(ground, island, true, grid, view, size, scene.time);
        for row in -3..ROWS as i32 + 3 {
            for column in -4..COLUMNS as i32 + 4 {
                let at = (column + LEFT, row + UP);
                let inside = (0..COLUMNS as i32).contains(&column)
                    && (0..ROWS as i32).contains(&row);
                // Fewer plants on the field itself, so that troops stand out.
                let wanted = !inside || scatter(column, row).is_multiple_of(4);
                if wanted && ground(at.0, at.1) == GRASS {
                    let place = vec(at);
                    let corner = (center + (place - view - 0.5) * grid).round();
                    self.decor.draw(island, at, corner, grid);
                }
            }
        }
        self.canvas.show(Vec2::ZERO, unit);
    }
}

/// A steady random number for a place outside or inside the field.
fn scatter(x: i32, y: i32) -> u32 {
    let n = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77);
    n.wrapping_mul(0x27d4_eb2f) >> 16
}

/// The border of the original field with the hints around it.
pub(super) fn draw_old_frame(field: Rect) {
    for (grow, color) in [(6.0, look::GREY), (4.0, WHITE), (2.0, look::GREY)] {
        let size = field.size() + grow * 2.0;
        draw_rectangle(field.x - grow, field.y - grow, size.x, size.y, color);
    }
}

/// Shades the land around the field and rules the field into cells.
pub(super) fn draw_frame(screen: Vec2, field: Rect, cell: Vec2) {
    let shade = Color::new(0.02, 0.04, 0.08, 0.42);
    draw_rectangle(0.0, 0.0, screen.x, field.y, shade);
    draw_rectangle(0.0, field.bottom(), screen.x, screen.y - field.bottom(), shade);
    draw_rectangle(0.0, field.y, field.x, field.h, shade);
    draw_rectangle(field.right(), field.y, screen.x - field.right(), field.h, shade);
    let dark = Color::new(0.03, 0.08, 0.05, 0.38);
    let light = Color::new(1.0, 1.0, 0.85, 0.16);
    for column in 1..COLUMNS {
        let x = field.x + column as f32 * cell.x;
        draw_rectangle(x - 1.0, field.y, 2.0, field.h, dark);
        draw_rectangle(x + 1.0, field.y, 1.0, field.h, light);
    }
    for row in 1..ROWS {
        let y = field.y + row as f32 * cell.y;
        draw_rectangle(field.x, y - 1.0, field.w, 2.0, dark);
        draw_rectangle(field.x, y + 1.0, field.w, 1.0, light);
    }
    let edge = Color::new(0.04, 0.05, 0.10, 0.9);
    draw_rectangle_lines(field.x - 4.0, field.y - 4.0, field.w + 8.0, field.h + 8.0, 8.0, edge);
    let trim = Color::new(0.80, 0.66, 0.34, 0.9);
    draw_rectangle_lines(field.x - 6.0, field.y - 6.0, field.w + 12.0, field.h + 12.0, 4.0, trim);
}

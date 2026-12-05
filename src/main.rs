use std::fmt::format;
use raylib::prelude::*;

// GameOfLife: ROWS, COLS, CELLS and an HUD would be nice
const COLS: usize = 80;
const ROWS: usize = 50;

// Pixel sizes
const CELL: i32 = 12;
const HUD: i32 = 30;

struct GameOfLife {
    // Only needs to store current and next state
    // A cell is just 0 or 1, dead or alive
    cells: Vec<bool>,
    next: Vec<bool>
}

// The game will be implemented within the GameOfLife struct
impl GameOfLife {
    fn new() -> Self {
        // Only dead cells at the start
        Self { cells: vec!{false; COLS * ROWS }, next: vec!{false; COLS * ROWS} }
    }

    fn clear(&mut self) {
        self.cells.fill(false);
    }

    // One dimensional array index
    fn idx(x: usize, y: usize) -> usize { return y * COLS + x; }

    // Number of neighbors of a certain cell
    fn neighbors(&self, x: usize, y: usize) -> u8 {
        let mut n = 0;
        for dy in [ROWS - 1, 0, 1] {
            for dx in [COLS - 1, 0, 1] {
                // Skip current cell
                if dx == 0 && dy == 0 { continue; }
                let nx = (x + dx) % COLS;
                let ny = (y + dy) % ROWS;
                // "as" is like a type cast
                n += self.cells[Self::idx(nx, ny)] as u8;
            }
        }
        // return not needed lol
        n
    }

    // Frame step by one
    fn step(&mut self) {
        for y in 0..ROWS {
            for x in 0..COLS {
                let alive = self.cells[Self::idx(x, y)];
                // 2 or 3 neighbors: alive -> alive
                // Exactly 3 neighbors: dead -> alive
                // Otherwise: dead -> dead
                self.next[Self::idx(x, y)] =
                    matches!((alive, self.neighbors(x, y)), (true, 2) | (_, 3));
            }
        }
        // Swap next and current frame
        std::mem::swap(&mut self.cells, &mut self.next);
    }
}

fn main() {
    // Init raylib
    let (mut handle, thread) = raylib::init()
        .size(COLS as i32 * CELL, ROWS as i32 * CELL + HUD)
        .title("Conway's Game of Life")
        .build();
    handle.set_target_fps(60);

    let mut game_of_life = GameOfLife::new();
    let mut running = false;

    // Game control
    let mut step_interval = 0.10f32;
    let mut accum = 0.0f32; // Frame times sum
    let mut generation = 0u64;

    while !handle.window_should_close() {
        // Events
        {
            // Game state controls
            {
                if handle.is_key_pressed(KeyboardKey::KEY_SPACE) { running = !running; }
                // Step
                if handle.is_key_pressed(KeyboardKey::KEY_N) && !running {
                    game_of_life.step();
                    generation += 1u64;
                }
                // Clear
                if handle.is_key_pressed(KeyboardKey::KEY_C) {
                    game_of_life.clear();
                    generation = 0u64;
                    running = false;
                }
                // Speed control
                if handle.is_key_pressed(KeyboardKey::KEY_UP) { step_interval = (step_interval * 0.5f32).max(0.01f32); }
                if handle.is_key_pressed(KeyboardKey::KEY_DOWN) { step_interval = (step_interval * 2.0f32).min(2.0f32); }
            }

            // User drawing
            {
                let paint = handle.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT);
                let clear = handle.is_mouse_button_down(MouseButton::MOUSE_BUTTON_RIGHT);

                if paint || clear {
                    let pos = handle.get_mouse_position();
                    let (cell_x, cell_y) = ((pos.x as i32) / CELL, (pos.y as i32 - HUD) / CELL);
                    if pos.y >= HUD as f32 && cell_x >= 0 && cell_y >= 0 && ((cell_x as usize) < COLS && (cell_y as usize) < ROWS) {
                        game_of_life.cells[GameOfLife::idx(cell_x as usize, cell_y as usize)] = paint;
                    }
                }
            }
        }

        // Game update
        {
            if running {
                accum += handle.get_frame_time();
                while accum >= step_interval {
                    game_of_life.step();
                    generation += 1u64;
                    accum -= step_interval;
                }
            }
        }

        // Draw
        {
            let mut surface = handle.begin_drawing(&thread);
            surface.clear_background(Color::BLACK);

            // Drawing the cells
            for y in 0..ROWS {
                for x in 0..COLS {
                    let pos_x = x as i32 * CELL;
                    let pos_y = y as i32 * CELL + HUD;
                    // Cell is alive
                    if game_of_life.cells[GameOfLife::idx(x, y)] {
                        surface.draw_rectangle(pos_x, pos_y, CELL - 1, CELL - 1, Color::RAYWHITE);
                    }
                    else {
                        surface.draw_rectangle_lines(pos_x, pos_y, CELL, CELL, Color::GRAY);
                    }
                }
            }

            let hud = format!(
                "{} | Gen: {} | {:.2}s/step | LMB draw, RMB erase, SPACE run, N step, C clear, UP/DOWN speed",
                if running { "RUNNING" } else { "PAUSED" }, generation, step_interval
            );
            surface.draw_text(&hud, 8, 8, 14, Color::LIGHTGRAY);
        }
    }
}

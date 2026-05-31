use macroquad::prelude::*;

mod app;
mod puzzle;

use crate::{app::App, puzzle::Puzzle};

pub const CURSOR_SIZE: f32 = 15.;
pub const CURSOR_COLOR: Color = Color::from_rgba(255, 255, 255, 200);

pub const PUZZLE_START_CIRCLE_SIZE: f32 = CURSOR_SIZE * 1.5;
pub const PUZZLE_INACTIVE_BACKGROUND: Color = Color::from_hex(0x555555);
pub const PUZZLE_ACTIVE_BACKGROUND: Color = Color::from_hex(0x333333);

pub const PUZZLE_TRAIL_COLOR: Color = Color::from_hex(0xcccc00);

pub const PUZZLE_WIDTH_PX: f32 = 500.;
pub const PUZZLE_HEIGHT_PX: f32 = PUZZLE_WIDTH_PX;

fn window_conf() -> Conf {
    Conf {
        window_title: env!("CARGO_PKG_NAME").into(),
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut app = App::new(Puzzle {
        num_columns: 3,
        num_rows: 3,
    });

    loop {
        app.handle_user_input();

        clear_background(BLACK);

        app.draw();

        next_frame().await
    }
}

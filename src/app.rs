use macroquad::prelude::*;

use crate::{
    CURSOR_COLOR, CURSOR_SIZE, PUZZLE_ACTIVE_BACKGROUND, PUZZLE_HEIGHT_PX,
    PUZZLE_INACTIVE_BACKGROUND, PUZZLE_TRAIL_COLOR, PUZZLE_WIDTH_PX,
    puzzle::{Puzzle, PuzzleCorner, get_puzzle_left_and_top_px},
};

#[derive(Debug)]
pub struct App {
    pub puzzle: Puzzle,
    pub puzzle_trail: Vec<PuzzleCorner>,
}

impl App {
    pub fn new(puzzle: Puzzle) -> Self {
        Self {
            puzzle_trail: Vec::new(),
            puzzle,
        }
    }

    pub fn draw(&self) {
        let (screen_center_x_px, screen_center_y_px) = (screen_width() / 2., screen_height() / 2.);

        let Self {
            puzzle,
            puzzle_trail,
        } = self;

        let (puzzle_left_px, puzzle_top_px) =
            get_puzzle_left_and_top_px(screen_center_x_px, screen_center_y_px);
        let puzzle_right_px = puzzle_left_px + PUZZLE_WIDTH_PX;
        let puzzle_bottom_px = puzzle_top_px + PUZZLE_HEIGHT_PX;

        draw_rectangle(
            puzzle_left_px,
            puzzle_top_px,
            PUZZLE_WIDTH_PX,
            PUZZLE_HEIGHT_PX,
            if puzzle_trail.is_empty() {
                PUZZLE_INACTIVE_BACKGROUND
            } else {
                PUZZLE_ACTIVE_BACKGROUND
            },
        );

        const GRID_LINE_THICKNESS: f32 = 15.;
        const GRID_LINE_COLOR: Color = Color::from_hex(0x888888);
        assert_eq!(
            puzzle.num_columns, puzzle.num_rows,
            "grid lines drawing is hardcoded for samesized num columns && rows"
        );
        for i in 0..self.puzzle.num_columns + 1 {
            let x = puzzle_left_px + i as f32 * PUZZLE_WIDTH_PX / self.puzzle.num_columns as f32;
            draw_line(
                x,
                puzzle_top_px,
                x,
                puzzle_bottom_px,
                GRID_LINE_THICKNESS,
                GRID_LINE_COLOR,
            );
            let y = puzzle_top_px + i as f32 * PUZZLE_HEIGHT_PX / self.puzzle.num_rows as f32;
            draw_line(
                puzzle_left_px,
                y,
                puzzle_right_px,
                y,
                GRID_LINE_THICKNESS,
                GRID_LINE_COLOR,
            );
        }

        const END_NUB_LENGTH: f32 = 40.;
        draw_line(
            puzzle_right_px,
            puzzle_top_px,
            puzzle_right_px,
            puzzle_top_px - END_NUB_LENGTH,
            GRID_LINE_THICKNESS,
            GRID_LINE_COLOR,
        );

        draw_circle(
            puzzle_left_px,
            puzzle_bottom_px,
            CURSOR_SIZE * 1.5,
            if puzzle_trail.is_empty() {
                GRID_LINE_COLOR
            } else {
                PUZZLE_TRAIL_COLOR
            },
        );

        let (mouse_x_px, mouse_y_px) = mouse_position();

        let Some(last_corner) = puzzle_trail.last() else {
            draw_circle(mouse_x_px, mouse_y_px, CURSOR_SIZE, CURSOR_COLOR);
            return;
        };

        let (last_corner_x_px, last_corner_y_px) = last_corner.as_px(&self.puzzle);
        let (projected_mouse_x, projected_mouse_y) =
            if (mouse_x_px - last_corner_x_px).abs() > (mouse_y_px - last_corner_y_px).abs() {
                (
                    mouse_x_px.clamp(puzzle_left_px, puzzle_right_px),
                    last_corner_y_px,
                )
            } else {
                (
                    last_corner_x_px,
                    mouse_y_px.clamp(puzzle_top_px, puzzle_bottom_px),
                )
            };

        for [corner1, corner2] in puzzle_trail.array_windows() {
            let (corner1_x_px, corner1_y_px) = corner1.as_px(&self.puzzle);
            let (corner2_x_px, corner2_y_px) = corner2.as_px(&self.puzzle);

            draw_line(
                corner1_x_px,
                corner1_y_px,
                corner2_x_px,
                corner2_y_px,
                GRID_LINE_THICKNESS,
                PUZZLE_TRAIL_COLOR,
            );
        }

        #[cfg(all(true, debug_assertions))]
        for (i, corner) in puzzle_trail.iter().enumerate() {
            let (x_px, y_px) = corner.as_px(&self.puzzle);
            let PuzzleCorner { column, row } = corner;
            draw_text(
                format!("({i}) {},{}", column, row),
                x_px + 10.,
                y_px - 10.,
                20.,
                GREEN,
            );
        }

        let (last_corner_x_px, last_corner_y_px) = last_corner.as_px(&self.puzzle);
        draw_line(
            last_corner_x_px,
            last_corner_y_px,
            projected_mouse_x,
            projected_mouse_y,
            GRID_LINE_THICKNESS,
            PUZZLE_TRAIL_COLOR,
        );

        draw_circle(
            projected_mouse_x,
            projected_mouse_y,
            CURSOR_SIZE,
            PUZZLE_TRAIL_COLOR,
        );
    }

    pub fn handle_user_input(&mut self) {
        if is_mouse_button_pressed(MouseButton::Right) || is_key_pressed(KeyCode::Escape) {
            self.puzzle_trail.clear();
            return;
        }

        // FIXME: unreadable shit
        if self
            .puzzle_trail
            .iter()
            .nth_back(1)
            .is_some_and(|c| c.is_being_touched_by_cursor(&self.puzzle))
        {
            self.puzzle_trail.pop();
        } else if let Some(last_corner) = self.puzzle_trail.last()
            && let Some(closest) = PuzzleCorner::closest(&self.puzzle)
            && closest.is_being_touched_by_cursor(&self.puzzle)
            && !self.puzzle_trail.contains(&closest)
            && let Some(straight_trail) = &mut last_corner.straight_trail_to(&closest)
        {
            self.puzzle_trail.append(straight_trail);
        } else if is_mouse_button_pressed(MouseButton::Left) {
            let start = PuzzleCorner::new(0, self.puzzle.num_rows);
            if start.is_being_touched_by_cursor(&self.puzzle) {
                self.puzzle_trail.push(start);
            }
        }
    }
}

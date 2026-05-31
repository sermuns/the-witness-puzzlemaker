use std::cmp::Ordering;

use macroquad::{miniquad::window::screen_size, prelude::*};

use crate::{PUZZLE_HEIGHT_PX, PUZZLE_START_CIRCLE_SIZE, PUZZLE_WIDTH_PX};

#[derive(Debug, PartialEq)]
pub struct PuzzleCorner {
    pub column: usize,
    pub row: usize,
}

impl PuzzleCorner {
    pub fn new(column: usize, row: usize) -> Self {
        Self { column, row }
    }

    pub fn as_px(&self, puzzle: &Puzzle) -> (f32, f32) {
        let (screen_center_x_px, screen_center_y_px) = (screen_size().0 / 2., screen_size().1 / 2.);

        let (puzzle_left_px, puzzle_top_px) =
            get_puzzle_left_and_top_px(screen_center_x_px, screen_center_y_px);

        (
            puzzle_left_px + self.column as f32 * PUZZLE_WIDTH_PX / puzzle.num_columns as f32,
            puzzle_top_px + self.row as f32 * PUZZLE_HEIGHT_PX / puzzle.num_rows as f32,
        )
    }

    pub fn closest(puzzle: &Puzzle) -> Option<Self> {
        let (mouse_x, mouse_y) = mouse_position();
        let (screen_center_x_px, screen_center_y_px) = (screen_width() / 2., screen_height() / 2.);

        let (puzzle_left_px, puzzle_top_px) =
            get_puzzle_left_and_top_px(screen_center_x_px, screen_center_y_px);

        let puzzle_local_mouse_x = mouse_x - puzzle_left_px;
        let puzzle_local_mouse_y = mouse_y - puzzle_top_px;

        if puzzle_local_mouse_x.is_sign_negative()
            || puzzle_local_mouse_y.is_sign_negative()
            || puzzle_local_mouse_x > PUZZLE_WIDTH_PX
            || puzzle_local_mouse_y > PUZZLE_HEIGHT_PX
        {
            // out of bounds
            return None;
        }

        let column = (puzzle_local_mouse_x / (PUZZLE_WIDTH_PX / puzzle.num_columns as f32)).round();
        let row = (puzzle_local_mouse_y / (PUZZLE_HEIGHT_PX / puzzle.num_rows as f32)).round();

        Some(Self {
            column: column as usize,
            row: row as usize,
        })
    }

    pub fn is_being_touched_by_cursor(&self, puzzle: &Puzzle) -> bool {
        let (puzzle_corner_x_px, puzzle_corner_y_px) = self.as_px(puzzle);

        let (mouse_x, mouse_y) = mouse_position();
        let dx = mouse_x - puzzle_corner_x_px;
        let dy = mouse_y - puzzle_corner_y_px;
        dx * dx + dy * dy <= (2. * PUZZLE_START_CIRCLE_SIZE).powi(2)
    }

    pub fn straight_trail_to(&self, other: &PuzzleCorner) -> Option<Vec<PuzzleCorner>> {
        match (self.column.cmp(&other.column), self.row.cmp(&other.row)) {
            (Ordering::Equal, Ordering::Greater) => Some(
                (other.row..self.row)
                    .map(|row| PuzzleCorner::new(self.column, row))
                    .rev()
                    .collect(),
            ),
            (Ordering::Equal, Ordering::Less) => Some(
                (self.row + 1..=other.row)
                    .map(|row| PuzzleCorner::new(self.column, row))
                    .collect(),
            ),
            (Ordering::Greater, Ordering::Equal) => Some(
                (other.column..=self.column)
                    .map(|column| PuzzleCorner::new(column, self.row))
                    .collect(),
            ),
            (Ordering::Less, Ordering::Equal) => Some(
                (self.column + 1..=other.column)
                    .map(|column| PuzzleCorner::new(column, self.row))
                    .collect(),
            ),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct Puzzle {
    pub num_columns: usize,
    pub num_rows: usize,
}

pub fn get_puzzle_left_and_top_px(screen_center_x_px: f32, screen_center_y_px: f32) -> (f32, f32) {
    (
        screen_center_x_px - PUZZLE_WIDTH_PX / 2.,
        screen_center_y_px - PUZZLE_HEIGHT_PX / 2.,
    )
}

//! How a cell should look, worked out without any GPUI types.

use std::collections::HashSet;

use sudoku_gpui::board::{Cell, Position};
use sudoku_gpui::game::Game;

/// What a cell holds, as far as its look is concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellKind {
    /// No digit.
    Empty,
    /// A digit that is part of the puzzle.
    Given,
    /// A digit the player entered.
    Entered,
}

/// The look of one cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellStyle {
    /// What the cell holds.
    pub kind: CellKind,
    /// Whether this is the selected cell.
    pub selected: bool,
    /// Whether the cell's digit is repeated in its row, column or box.
    pub conflict: bool,
    /// Whether a box edge runs along the right side.
    pub thick_right: bool,
    /// Whether a box edge runs along the bottom.
    pub thick_bottom: bool,
}

/// The style of the cell at `position`. `conflicts` holds the board's
/// conflicting positions, so they are worked out once for all cells.
pub fn cell_style(game: &Game, conflicts: &HashSet<Position>, position: Position) -> CellStyle {
    let shape = game.board().shape();
    let kind = match game.board().cell(position) {
        Ok(Cell::Given(_)) => CellKind::Given,
        Ok(Cell::Entered(_)) => CellKind::Entered,
        // A position from another board has nothing to show.
        Ok(Cell::Empty) | Err(_) => CellKind::Empty,
    };
    CellStyle {
        kind,
        selected: position == game.selection(),
        conflict: conflicts.contains(&position),
        thick_right: is_inner_box_edge(position.col(), shape.box_cols(), shape.side()),
        thick_bottom: is_inner_box_edge(position.row(), shape.box_rows(), shape.side()),
    }
}

/// Whether a box edge inside the board follows row or column `index`, for
/// boxes `box_length` cells long in that direction.
fn is_inner_box_edge(index: u8, box_length: u8, side: u8) -> bool {
    let next = index + 1;
    next.is_multiple_of(box_length) && next < side
}

#[cfg(test)]
mod tests {
    use super::*;
    use sudoku_gpui::board::Shape;
    use sudoku_gpui::puzzle::parse_puzzle;

    /// A 2×3-box game with a single given 1 at row 0, column 0.
    fn game() -> Game {
        let shape = Shape::new(2, 3).unwrap();
        let text = format!("1.....\n{}", "......\n".repeat(5));
        Game::new(parse_puzzle(shape, &text).unwrap())
    }

    fn at(game: &Game, row: u8, col: u8) -> Position {
        game.board().shape().position(row, col).unwrap()
    }

    fn style(game: &Game, row: u8, col: u8) -> CellStyle {
        let conflicts = game.board().conflicts().into_iter().collect();
        cell_style(game, &conflicts, at(game, row, col))
    }

    fn enter(game: &mut Game, row: u8, col: u8, symbol: char) {
        game.select(at(game, row, col)).unwrap();
        game.type_char(symbol);
    }

    #[test]
    fn tells_given_entered_and_empty_apart() {
        let mut game = game();
        enter(&mut game, 0, 1, '2');
        assert_eq!(style(&game, 0, 0).kind, CellKind::Given);
        assert_eq!(style(&game, 0, 1).kind, CellKind::Entered);
        assert_eq!(style(&game, 0, 2).kind, CellKind::Empty);
    }

    #[test]
    fn marks_only_the_selected_cell() {
        let mut game = game();
        game.select(at(&game, 3, 4)).unwrap();
        assert!(style(&game, 3, 4).selected);
        assert!(!style(&game, 0, 0).selected);
        assert!(!style(&game, 4, 3).selected);
    }

    #[test]
    fn marks_both_conflicting_cells_including_the_selected_one() {
        let mut game = game();
        enter(&mut game, 1, 2, '1');
        assert!(style(&game, 0, 0).conflict);
        assert!(style(&game, 1, 2).conflict);
        assert!(style(&game, 1, 2).selected);
        assert!(!style(&game, 1, 1).conflict);
    }

    #[test]
    fn puts_thick_right_edges_between_boxes_three_wide() {
        let game = game();
        let thick: Vec<u8> = (0..6).filter(|&c| style(&game, 0, c).thick_right).collect();
        assert_eq!(thick, [2]);
    }

    #[test]
    fn puts_thick_bottom_edges_between_boxes_two_high() {
        let game = game();
        let thick: Vec<u8> = (0..6)
            .filter(|&r| style(&game, r, 0).thick_bottom)
            .collect();
        assert_eq!(thick, [1, 3]);
    }
}

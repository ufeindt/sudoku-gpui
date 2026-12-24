//! A puzzle being played: the board and the selected cell.

use std::fmt;

use crate::board::{Board, Position};
use crate::symbols::from_symbol;

/// A direction the selection can move in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Towards row 0.
    Up,
    /// Towards the last row.
    Down,
    /// Towards column 0.
    Left,
    /// Towards the last column.
    Right,
}

/// A game session on one board.
#[derive(Debug, Clone)]
pub struct Game {
    board: Board,
    selection: Position,
}

impl Game {
    /// Starts a session on `board` with the top-left cell selected.
    pub fn new(board: Board) -> Self {
        // Cannot fail: the smallest side is 4, so row 0, column 0 exists on
        // every board.
        let selection = board
            .shape()
            .position(0, 0)
            .expect("every board has a top-left cell");
        Self { board, selection }
    }

    /// The board in its current state.
    pub fn board(&self) -> &Board {
        &self.board
    }

    /// The selected cell.
    pub fn selection(&self) -> Position {
        self.selection
    }

    /// Selects the cell at `position`.
    ///
    /// # Errors
    ///
    /// Returns [`GameError::ShapeMismatch`] if `position` was made for another
    /// shape; the selection stays as it was.
    pub fn select(&mut self, position: Position) -> Result<(), GameError> {
        if position.shape() != self.board.shape() {
            return Err(GameError::ShapeMismatch);
        }
        self.selection = position;
        Ok(())
    }

    /// Selects the neighboring cell in `direction`. At the edge of the board
    /// the selection stays where it is.
    pub fn move_selection(&mut self, direction: Direction) {
        let (row, col) = (self.selection.row(), self.selection.col());
        let (row, col) = match direction {
            Direction::Up => (row.saturating_sub(1), col),
            Direction::Down => (row + 1, col),
            Direction::Left => (row, col.saturating_sub(1)),
            Direction::Right => (row, col + 1),
        };
        // A position past the last row or column is refused, which leaves the
        // selection at the edge.
        if let Ok(position) = self.board.shape().position(row, col) {
            self.selection = position;
        }
    }

    /// Enters the digit that `symbol` stands for into the selected cell. Does
    /// nothing if it is not a symbol for this board or the cell is a given.
    pub fn type_char(&mut self, symbol: char) {
        if let Ok(digit) = from_symbol(self.board.shape(), symbol) {
            // The selection and digit fit the board, so the only possible
            // error is that the cell holds a given, which is ignored.
            let _ = self.board.enter(self.selection, digit);
        }
    }

    /// Empties the selected cell. Does nothing if the cell is a given.
    pub fn clear(&mut self) {
        // The selection fits the board, so the only possible error is that
        // the cell holds a given, which is ignored.
        let _ = self.board.clear(self.selection);
    }
}

/// Errors from a game session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameError {
    /// A position was made for a different shape than the board's.
    ShapeMismatch,
}

impl fmt::Display for GameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ShapeMismatch => write!(f, "position was made for a different board shape"),
        }
    }
}

impl std::error::Error for GameError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Cell, Shape};
    use crate::puzzle::parse_puzzle;

    /// A 2×3-box game with a single given 1 at row 0, column 0.
    fn game() -> Game {
        let shape = Shape::new(2, 3).unwrap();
        let text = format!("1.....\n{}", "......\n".repeat(5));
        Game::new(parse_puzzle(shape, &text).unwrap())
    }

    fn empty_game(box_rows: u8, box_cols: u8) -> Game {
        let shape = Shape::new(box_rows, box_cols).unwrap();
        Game::new(Board::new(shape, []).unwrap())
    }

    fn at(game: &Game, row: u8, col: u8) -> Position {
        game.board().shape().position(row, col).unwrap()
    }

    fn selected(game: &Game) -> (u8, u8) {
        (game.selection().row(), game.selection().col())
    }

    /// The selected cell, as its digit's value and whether it is a given.
    fn selected_cell(game: &Game) -> Option<(u8, bool)> {
        match game.board().cell(game.selection()).unwrap() {
            Cell::Empty => None,
            Cell::Given(digit) => Some((digit.value(), true)),
            Cell::Entered(digit) => Some((digit.value(), false)),
        }
    }

    fn select(game: &mut Game, row: u8, col: u8) {
        let position = at(game, row, col);
        game.select(position).unwrap();
    }

    #[test]
    fn starts_with_the_puzzle_and_top_left_selected() {
        let shape = Shape::new(2, 3).unwrap();
        let board = Board::new(shape, []).unwrap();
        let game = Game::new(board.clone());
        assert_eq!(game.board(), &board);
        assert_eq!(selected(&game), (0, 0));
    }

    #[test]
    fn selects_any_cell() {
        let mut game = game();
        select(&mut game, 4, 2);
        assert_eq!(selected(&game), (4, 2));
    }

    #[test]
    fn rejects_position_from_another_shape() {
        let mut game = game();
        select(&mut game, 4, 2);
        let other = Shape::new(3, 3).unwrap().position(1, 1).unwrap();
        assert_eq!(game.select(other), Err(GameError::ShapeMismatch));
        assert_eq!(selected(&game), (4, 2));
    }

    #[test]
    fn moves_one_cell_in_each_direction() {
        let mut game = game();
        game.move_selection(Direction::Right);
        assert_eq!(selected(&game), (0, 1));
        game.move_selection(Direction::Down);
        assert_eq!(selected(&game), (1, 1));
        game.move_selection(Direction::Left);
        assert_eq!(selected(&game), (1, 0));
        game.move_selection(Direction::Up);
        assert_eq!(selected(&game), (0, 0));
    }

    #[test]
    fn moves_down_across_a_box_edge() {
        let mut game = game();
        select(&mut game, 1, 3);
        game.move_selection(Direction::Down);
        assert_eq!(selected(&game), (2, 3));
    }

    #[test]
    fn stops_at_the_top_left_corner() {
        let mut game = game();
        game.move_selection(Direction::Up);
        game.move_selection(Direction::Left);
        assert_eq!(selected(&game), (0, 0));
    }

    #[test]
    fn stops_at_the_bottom_right_corner() {
        let mut game = game();
        select(&mut game, 5, 5);
        game.move_selection(Direction::Down);
        game.move_selection(Direction::Right);
        assert_eq!(selected(&game), (5, 5));
    }

    #[test]
    fn typing_a_digit_enters_it() {
        let mut game = game();
        select(&mut game, 2, 2);
        game.type_char('4');
        assert_eq!(selected_cell(&game), Some((4, false)));
    }

    #[test]
    fn typing_a_hexadecimal_letter_enters_its_digit() {
        let mut game = empty_game(4, 4);
        game.type_char('b');
        assert_eq!(selected_cell(&game), Some((12, false)));
    }

    #[test]
    fn ignores_characters_that_are_no_symbol() {
        let mut game = game();
        select(&mut game, 2, 2);
        let before = game.board().clone();
        game.type_char('7');
        game.type_char('x');
        assert_eq!(game.board(), &before);
    }

    #[test]
    fn ignores_typing_into_a_given() {
        let mut game = game();
        game.type_char('2');
        assert_eq!(selected_cell(&game), Some((1, true)));
    }

    #[test]
    fn keeps_a_conflicting_entry() {
        let mut game = game();
        select(&mut game, 0, 5);
        game.type_char('1');
        assert_eq!(selected_cell(&game), Some((1, false)));
        assert_eq!(game.board().conflicts(), [at(&game, 0, 0), at(&game, 0, 5)]);
    }

    #[test]
    fn clears_an_entry() {
        let mut game = game();
        select(&mut game, 2, 2);
        game.type_char('4');
        game.clear();
        assert_eq!(selected_cell(&game), None);
    }

    #[test]
    fn does_not_clear_a_given() {
        let mut game = game();
        game.clear();
        assert_eq!(selected_cell(&game), Some((1, true)));
    }
}

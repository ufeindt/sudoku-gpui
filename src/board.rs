//! The Sudoku board: its shape, positions, digits and cells.

mod digit;
mod position;
mod shape;

use std::collections::HashMap;
use std::fmt;

pub use digit::Digit;
pub use position::Position;
pub use shape::{MAX_BOX_DIMENSION, MIN_BOX_DIMENSION, Shape, ShapeError};

/// The contents of one cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    /// The cell holds no digit.
    Empty,
    /// The cell holds a digit that is part of the puzzle and can't change.
    Given(Digit),
    /// The cell holds a digit the player entered.
    Entered(Digit),
}

/// A Sudoku board: a shape and the contents of each of its cells.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    shape: Shape,
    /// The cells in row-major order.
    cells: Vec<Cell>,
}

impl Board {
    /// Creates a board of `shape` holding `givens`; every other cell is empty.
    ///
    /// # Errors
    ///
    /// - [`BoardError::ShapeMismatch`] if a given's position or digit was
    ///   made for another shape.
    /// - [`BoardError::DuplicateGiven`] if two givens share a position.
    /// - [`BoardError::ConflictingGivens`] if the givens repeat a digit in a
    ///   row, column or box.
    pub fn new(
        shape: Shape,
        givens: impl IntoIterator<Item = (Position, Digit)>,
    ) -> Result<Self, BoardError> {
        let mut board = Self {
            shape,
            cells: vec![Cell::Empty; shape.cell_count()],
        };
        for (position, digit) in givens {
            board.check_shape(position)?;
            board.check_shape_of_digit(digit)?;
            let cell = &mut board.cells[position.index()];
            if *cell != Cell::Empty {
                return Err(BoardError::DuplicateGiven(position));
            }
            *cell = Cell::Given(digit);
        }
        let conflicts = board.conflicts();
        if conflicts.is_empty() {
            Ok(board)
        } else {
            Err(BoardError::ConflictingGivens(conflicts))
        }
    }

    /// The shape of this board.
    pub fn shape(&self) -> Shape {
        self.shape
    }

    /// The contents of the cell at `position`.
    ///
    /// # Errors
    ///
    /// Returns [`BoardError::ShapeMismatch`] if `position` was made for
    /// another shape.
    pub fn cell(&self, position: Position) -> Result<Cell, BoardError> {
        self.check_shape(position)?;
        Ok(self.cells[position.index()])
    }

    /// Puts `digit` into the cell at `position` as an entered digit,
    /// replacing any digit entered there before. The digit may conflict with
    /// other cells; [`Board::conflicts`] reports that.
    ///
    /// # Errors
    ///
    /// - [`BoardError::ShapeMismatch`] if `position` or `digit` was made for
    ///   another shape.
    /// - [`BoardError::GivenCellChanged`] if the cell holds a given.
    pub fn enter(&mut self, position: Position, digit: Digit) -> Result<(), BoardError> {
        self.check_shape_of_digit(digit)?;
        *self.changeable_cell(position)? = Cell::Entered(digit);
        Ok(())
    }

    /// Empties the cell at `position`.
    ///
    /// # Errors
    ///
    /// - [`BoardError::ShapeMismatch`] if `position` was made for another
    ///   shape.
    /// - [`BoardError::GivenCellChanged`] if the cell holds a given.
    pub fn clear(&mut self, position: Position) -> Result<(), BoardError> {
        *self.changeable_cell(position)? = Cell::Empty;
        Ok(())
    }

    /// The cell at `position`, if the player may change it.
    fn changeable_cell(&mut self, position: Position) -> Result<&mut Cell, BoardError> {
        self.check_shape(position)?;
        let cell = &mut self.cells[position.index()];
        if let Cell::Given(_) = cell {
            Err(BoardError::GivenCellChanged(position))
        } else {
            Ok(cell)
        }
    }

    /// Every position whose digit also appears elsewhere in the same row,
    /// column or box, in reading order.
    pub fn conflicts(&self) -> Vec<Position> {
        let mut counts: HashMap<(Unit, Digit), usize> = HashMap::new();
        for (position, digit) in self.digits() {
            for unit in Unit::containing(position) {
                *counts.entry((unit, digit)).or_default() += 1;
            }
        }
        self.digits()
            .filter(|&(position, digit)| {
                Unit::containing(position)
                    .into_iter()
                    .any(|unit| counts.get(&(unit, digit)).is_some_and(|&count| count > 1))
            })
            .map(|(position, _)| position)
            .collect()
    }

    /// Whether every cell holds a digit and no cell is in conflict.
    pub fn is_solved(&self) -> bool {
        !self.cells.contains(&Cell::Empty) && self.conflicts().is_empty()
    }

    /// Every filled cell with its digit, in reading order.
    fn digits(&self) -> impl Iterator<Item = (Position, Digit)> {
        self.shape
            .positions()
            .zip(&self.cells)
            .filter_map(|(position, cell)| match *cell {
                Cell::Empty => None,
                Cell::Given(digit) | Cell::Entered(digit) => Some((position, digit)),
            })
    }

    /// Checks that `position` belongs to this board's shape, which also
    /// makes its index valid for `cells`.
    fn check_shape(&self, position: Position) -> Result<(), BoardError> {
        if position.shape() == self.shape {
            Ok(())
        } else {
            Err(BoardError::ShapeMismatch)
        }
    }

    /// Checks that `digit` belongs to this board's shape.
    fn check_shape_of_digit(&self, digit: Digit) -> Result<(), BoardError> {
        if digit.shape() == self.shape {
            Ok(())
        } else {
            Err(BoardError::ShapeMismatch)
        }
    }
}

/// A row, column or box: a group of cells that must not repeat a digit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Unit {
    Row(u8),
    Column(u8),
    Box(u8),
}

impl Unit {
    /// The row, column and box that contain `position`.
    fn containing(position: Position) -> impl IntoIterator<Item = Self> {
        [
            Self::Row(position.row()),
            Self::Column(position.col()),
            Self::Box(position.box_index()),
        ]
    }
}

/// Errors from creating or changing a board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoardError {
    /// A position or digit was made for a different shape than the board's.
    ShapeMismatch,
    /// The player tried to change a cell that holds a given.
    GivenCellChanged(Position),
    /// Two givens were placed at the same position.
    DuplicateGiven(Position),
    /// The givens repeat a digit in a row, column or box. Holds every
    /// position involved, in reading order.
    ConflictingGivens(Vec<Position>),
}

impl fmt::Display for BoardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ShapeMismatch => {
                write!(f, "position or digit was made for a different board shape")
            }
            Self::GivenCellChanged(position) => write!(
                f,
                "row {}, column {} holds a given and can't be changed",
                position.row(),
                position.col()
            ),
            Self::DuplicateGiven(position) => write!(
                f,
                "two givens at row {}, column {}",
                position.row(),
                position.col()
            ),
            Self::ConflictingGivens(positions) => {
                write!(f, "givens conflict at")?;
                for (i, position) in positions.iter().enumerate() {
                    let separator = if i == 0 { " " } else { ", " };
                    write!(f, "{separator}({}, {})", position.row(), position.col())?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for BoardError {}

/// Helpers for building boards in tests.
#[cfg(test)]
pub(crate) mod test_support {
    use super::*;
    use crate::symbols::from_symbol;

    /// The character that marks an empty cell in [`board_from_rows`].
    pub(crate) const EMPTY: char = '.';

    /// Builds a board of `box_rows × box_cols` boxes from one string of
    /// symbols per row, with [`EMPTY`] for empty cells. Every digit is a
    /// given.
    pub(crate) fn board_from_rows(box_rows: u8, box_cols: u8, rows: &[&str]) -> Board {
        let shape = Shape::new(box_rows, box_cols).unwrap();
        assert_eq!(rows.len(), usize::from(shape.side()), "row count");
        let mut givens = Vec::new();
        for (row, line) in (0..).zip(rows) {
            assert_eq!(line.chars().count(), usize::from(shape.side()), "row {row}");
            for (col, symbol) in (0..).zip(line.chars()) {
                if symbol != EMPTY {
                    let digit = from_symbol(shape, symbol).unwrap();
                    givens.push((shape.position(row, col).unwrap(), digit));
                }
            }
        }
        Board::new(shape, givens).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::board_from_rows;
    use super::*;

    #[test]
    fn board_from_rows_matches_explicit_givens() {
        let shape = wide();
        let from_rows = board_from_rows(
            2,
            3,
            &["1.....", "......", "....5.", "......", "......", ".....6"],
        );
        let explicit = Board::new(
            shape,
            [
                (pos(shape, 0, 0), digit(shape, 1)),
                (pos(shape, 2, 4), digit(shape, 5)),
                (pos(shape, 5, 5), digit(shape, 6)),
            ],
        )
        .unwrap();
        assert_eq!(from_rows, explicit);
    }

    fn wide() -> Shape {
        Shape::new(2, 3).unwrap()
    }

    fn pos(shape: Shape, row: u8, col: u8) -> Position {
        shape.position(row, col).unwrap()
    }

    fn digit(shape: Shape, value: u8) -> Digit {
        shape.digit(value).unwrap()
    }

    #[test]
    fn new_board_reports_givens_and_empty_cells() {
        let shape = wide();
        let givens = [
            (pos(shape, 0, 0), digit(shape, 1)),
            (pos(shape, 2, 4), digit(shape, 5)),
            (pos(shape, 5, 5), digit(shape, 6)),
        ];
        let board = Board::new(shape, givens).unwrap();

        for row in 0..shape.side() {
            for col in 0..shape.side() {
                let position = pos(shape, row, col);
                let expected = givens
                    .iter()
                    .find(|(given_at, _)| *given_at == position)
                    .map_or(Cell::Empty, |&(_, digit)| Cell::Given(digit));
                assert_eq!(board.cell(position), Ok(expected), "at {position:?}");
            }
        }
    }

    #[test]
    fn board_without_givens_is_empty() {
        let shape = wide();
        let board = Board::new(shape, []).unwrap();
        assert_eq!(board.shape(), shape);
        for row in 0..shape.side() {
            for col in 0..shape.side() {
                assert_eq!(board.cell(pos(shape, row, col)), Ok(Cell::Empty));
            }
        }
    }

    #[test]
    fn rejects_two_givens_at_one_position() {
        let shape = wide();
        let at = pos(shape, 1, 2);
        let result = Board::new(shape, [(at, digit(shape, 1)), (at, digit(shape, 2))]);
        assert_eq!(result, Err(BoardError::DuplicateGiven(at)));
    }

    #[test]
    fn rejects_given_position_from_another_shape() {
        let shape = wide();
        let other = Shape::new(3, 2).unwrap();
        let result = Board::new(shape, [(pos(other, 0, 0), digit(shape, 1))]);
        assert_eq!(result, Err(BoardError::ShapeMismatch));
    }

    #[test]
    fn rejects_given_digit_from_another_shape() {
        let shape = wide();
        let other = Shape::new(3, 2).unwrap();
        let result = Board::new(shape, [(pos(shape, 0, 0), digit(other, 1))]);
        assert_eq!(result, Err(BoardError::ShapeMismatch));
    }

    #[test]
    fn reading_a_cell_from_another_shape_fails() {
        let board = Board::new(wide(), []).unwrap();
        let other = Shape::new(6, 6).unwrap();
        assert_eq!(
            board.cell(pos(other, 35, 35)),
            Err(BoardError::ShapeMismatch)
        );
    }

    #[test]
    fn board_without_duplicates_has_no_conflicts() {
        let board = board_from_rows(
            2,
            3,
            &["123456", "456123", "......", "......", "......", "......"],
        );
        assert_eq!(board.conflicts(), []);
    }

    /// A board with `first` and `second` given the same digit. Givens can't
    /// conflict, so the second digit is entered instead.
    fn board_with_pair(first: (u8, u8), second: (u8, u8)) -> Board {
        let shape = wide();
        let mut board =
            Board::new(shape, [(pos(shape, first.0, first.1), digit(shape, 4))]).unwrap();
        board
            .enter(pos(shape, second.0, second.1), digit(shape, 4))
            .unwrap();
        board
    }

    #[test]
    fn reports_duplicate_in_row() {
        let board = board_with_pair((3, 1), (3, 5));
        let shape = board.shape();
        assert_eq!(board.conflicts(), [pos(shape, 3, 1), pos(shape, 3, 5)]);
    }

    #[test]
    fn reports_duplicate_in_column() {
        let board = board_with_pair((5, 2), (0, 2));
        let shape = board.shape();
        assert_eq!(board.conflicts(), [pos(shape, 0, 2), pos(shape, 5, 2)]);
    }

    #[test]
    fn reports_duplicate_in_non_square_box() {
        let board = board_with_pair((0, 0), (1, 2));
        let shape = board.shape();
        assert_eq!(board.conflicts(), [pos(shape, 0, 0), pos(shape, 1, 2)]);
    }

    #[test]
    fn reports_each_conflicting_cell_once() {
        // (0, 0) clashes with (0, 1) in its row and box and with (1, 0) in
        // its column and box.
        let shape = wide();
        let mut board = Board::new(shape, [(pos(shape, 0, 0), digit(shape, 2))]).unwrap();
        board.enter(pos(shape, 0, 1), digit(shape, 2)).unwrap();
        board.enter(pos(shape, 1, 0), digit(shape, 2)).unwrap();
        assert_eq!(
            board.conflicts(),
            [pos(shape, 0, 0), pos(shape, 0, 1), pos(shape, 1, 0)]
        );
    }

    #[test]
    fn rejects_conflicting_givens() {
        let shape = wide();
        let result = Board::new(
            shape,
            [
                (pos(shape, 4, 0), digit(shape, 3)),
                (pos(shape, 4, 5), digit(shape, 3)),
            ],
        );
        assert_eq!(
            result,
            Err(BoardError::ConflictingGivens(vec![
                pos(shape, 4, 0),
                pos(shape, 4, 5)
            ]))
        );
    }

    /// A 2×3-box board with a single given 1 at row 0, column 0.
    fn board_with_given() -> Board {
        let shape = wide();
        Board::new(shape, [(pos(shape, 0, 0), digit(shape, 1))]).unwrap()
    }

    #[test]
    fn enters_digit_into_empty_cell() {
        let mut board = board_with_given();
        let shape = board.shape();
        board.enter(pos(shape, 3, 3), digit(shape, 4)).unwrap();
        assert_eq!(
            board.cell(pos(shape, 3, 3)),
            Ok(Cell::Entered(digit(shape, 4)))
        );
    }

    #[test]
    fn replaces_entered_digit() {
        let mut board = board_with_given();
        let shape = board.shape();
        board.enter(pos(shape, 3, 3), digit(shape, 4)).unwrap();
        board.enter(pos(shape, 3, 3), digit(shape, 2)).unwrap();
        assert_eq!(
            board.cell(pos(shape, 3, 3)),
            Ok(Cell::Entered(digit(shape, 2)))
        );
    }

    #[test]
    fn clears_entered_digit() {
        let mut board = board_with_given();
        let shape = board.shape();
        board.enter(pos(shape, 3, 3), digit(shape, 4)).unwrap();
        board.clear(pos(shape, 3, 3)).unwrap();
        assert_eq!(board.cell(pos(shape, 3, 3)), Ok(Cell::Empty));
    }

    #[test]
    fn refuses_to_enter_into_given() {
        let mut board = board_with_given();
        let shape = board.shape();
        let at = pos(shape, 0, 0);
        assert_eq!(
            board.enter(at, digit(shape, 2)),
            Err(BoardError::GivenCellChanged(at))
        );
        assert_eq!(board.cell(at), Ok(Cell::Given(digit(shape, 1))));
    }

    #[test]
    fn refuses_to_clear_given() {
        let mut board = board_with_given();
        let shape = board.shape();
        let at = pos(shape, 0, 0);
        assert_eq!(board.clear(at), Err(BoardError::GivenCellChanged(at)));
        assert_eq!(board.cell(at), Ok(Cell::Given(digit(shape, 1))));
    }

    #[test]
    fn refuses_position_or_digit_from_another_shape() {
        let mut board = board_with_given();
        let shape = board.shape();
        let other = Shape::new(6, 6).unwrap();
        let before = board.clone();
        assert_eq!(
            board.enter(pos(other, 35, 35), digit(shape, 1)),
            Err(BoardError::ShapeMismatch)
        );
        assert_eq!(
            board.enter(pos(shape, 1, 1), digit(other, 1)),
            Err(BoardError::ShapeMismatch)
        );
        assert_eq!(
            board.clear(pos(other, 35, 35)),
            Err(BoardError::ShapeMismatch)
        );
        assert_eq!(board, before);
    }

    #[test]
    fn conflicting_entry_is_reported_until_cleared() {
        let mut board = board_with_given();
        let shape = board.shape();
        board.enter(pos(shape, 0, 4), digit(shape, 1)).unwrap();
        assert_eq!(board.conflicts(), [pos(shape, 0, 0), pos(shape, 0, 4)]);
        board.clear(pos(shape, 0, 4)).unwrap();
        assert_eq!(board.conflicts(), []);
    }

    /// A solved 2×3-box board, as rows of symbols.
    const SOLUTION: [&str; 6] = ["123456", "456123", "231564", "564231", "312645", "645312"];

    /// The solution with its last cell left empty; the missing digit is 2.
    const ALMOST_SOLVED: [&str; 6] = ["123456", "456123", "231564", "564231", "312645", "64531."];

    #[test]
    fn complete_board_without_conflicts_is_solved() {
        assert!(board_from_rows(2, 3, &SOLUTION).is_solved());
    }

    #[test]
    fn board_completed_by_entries_is_solved() {
        let mut board = board_from_rows(2, 3, &ALMOST_SOLVED);
        let shape = board.shape();
        board.enter(pos(shape, 5, 5), digit(shape, 2)).unwrap();
        assert!(board.is_solved());
    }

    #[test]
    fn board_with_empty_cell_is_not_solved() {
        assert!(!board_from_rows(2, 3, &ALMOST_SOLVED).is_solved());
    }

    #[test]
    fn full_board_with_conflict_is_not_solved() {
        let mut board = board_from_rows(2, 3, &ALMOST_SOLVED);
        let shape = board.shape();
        board.enter(pos(shape, 5, 5), digit(shape, 1)).unwrap();
        assert!(!board.is_solved());
    }
}
